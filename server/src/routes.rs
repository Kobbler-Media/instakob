use std::convert::Infallible;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::App;
use crate::docker::{self, Compose, ServiceStatus};
use crate::host::{self, HostReport};
use crate::kobbler_config;
use crate::launch::{self, Once};
use crate::state::{self, InstallState, Ports, Section};
use crate::uninstall;

pub fn api(app: Arc<App>) -> Router {
    Router::new()
        .route("/api/session", get(session))
        .route("/api/host", get(host_report))
        .route("/api/folders/check", post(check_folder))
        .route("/api/launch", post(launch_stack))
        .route("/api/launch/events", get(launch_events))
        .route("/api/overview", get(overview))
        .route("/api/finish", post(finish))
        .route("/api/uninstall", post(remove_stack))
        .layer(middleware::from_fn_with_state(app.clone(), require_token))
        .with_state(app)
}

async fn require_token(State(app): State<Arc<App>>, req: Request, next: Next) -> Response {
    let presented = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if presented.is_some_and(|t| constant_time_eq(t.as_bytes(), app.token.as_bytes())) {
        next.run(req).await
    } else {
        error(
            StatusCode::UNAUTHORIZED,
            "Open the link printed in your terminal to continue.",
        )
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({ "error": message.into() }))).into_response()
}

fn internal(e: anyhow::Error) -> Response {
    error(StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}"))
}

#[derive(Serialize)]
struct Session {
    dir: String,
    version: &'static str,
    state: Option<InstallState>,
    defaults: InstallState,
    /// Read from Kobbler's config every time, since its Settings page may have changed it.
    disabled_sections: Option<Vec<Section>>,
}

async fn session(State(app): State<Arc<App>>) -> Response {
    match state::load(&app.dir) {
        Ok(existing) => Json(Session {
            dir: app.dir.display().to_string(),
            version: env!("CARGO_PKG_VERSION"),
            state: existing,
            defaults: InstallState::fresh(
                app.host_ip_hint.clone().unwrap_or_default(),
                app.timezone.clone(),
            ),
            disabled_sections: kobbler_config::disabled_sections(
                &app.dir.join("config").join("kobbler.toml"),
            )
            .unwrap_or_default(),
        })
        .into_response(),
        Err(e) => internal(e),
    }
}

#[derive(Serialize)]
struct HostAnswer {
    #[serde(flatten)]
    report: HostReport,
    /// Default ports moved past anything already listening on this computer.
    suggested_ports: Ports,
}

async fn host_report(State(app): State<Arc<App>>) -> Response {
    let existing = state::load(&app.dir).ok().flatten();
    let own = existing
        .as_ref()
        .filter(|s| s.launched)
        .map(|s| s.ports.in_use_by(s.setup))
        .unwrap_or_default();
    let report = host::probe(&app.dir, app.host_ip_hint.as_deref(), &own).await;
    let suggested_ports = match existing.filter(|s| s.launched) {
        Some(s) => s.ports,
        None => suggest_ports(&report.ports_in_use),
    };
    Json(HostAnswer {
        report,
        suggested_ports,
    })
    .into_response()
}

fn suggest_ports(taken: &[u16]) -> Ports {
    let d = Ports::default();
    let mut handed = Vec::new();
    let mut pick = |from: u16| {
        let p = host::next_free(from, taken, &handed);
        handed.push(p);
        p
    };
    Ports {
        web: pick(d.web),
        api: pick(d.api),
        kobo_proxy: pick(d.kobo_proxy),
        kobload_web: pick(d.kobload_web),
        kobload_api: pick(d.kobload_api),
    }
}

#[derive(Deserialize)]
struct FolderQuery {
    path: String,
}

async fn check_folder(Json(q): Json<FolderQuery>) -> Response {
    Json(docker::check_folder(q.path.trim()).await).into_response()
}

#[derive(Deserialize)]
struct LaunchRequest {
    state: InstallState,
    admin_password: Option<String>,
    #[serde(default)]
    disabled_sections: Option<Vec<Section>>,
}

async fn launch_stack(State(app): State<Arc<App>>, Json(req): Json<LaunchRequest>) -> Response {
    let mut st = req.state;
    if let Err(msg) = st.validate() {
        return error(StatusCode::UNPROCESSABLE_ENTITY, msg);
    }
    let previous = match state::load(&app.dir) {
        Ok(p) => p,
        Err(e) => return internal(e),
    };
    // `launched` is the installer's own record, never the browser's say-so.
    st.launched = previous.is_some_and(|p| p.launched);
    let password = req.admin_password.filter(|p| !p.is_empty());
    if !st.launched && password.as_ref().is_none_or(|p| p.chars().count() < 8) {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Pick a password of at least 8 characters for your account.",
        );
    }
    let once = Once {
        admin_password: password,
        disabled_sections: req.disabled_sections,
    };
    if launch::start(app, st, once) {
        StatusCode::ACCEPTED.into_response()
    } else {
        error(StatusCode::CONFLICT, "Setup is already running.")
    }
}

/// Newline-delimited JSON over fetch rather than SSE, because EventSource can't send the
/// bearer token.
async fn launch_events(State(app): State<Arc<App>>) -> Response {
    let body = app.launcher.follow().map(|e| {
        let mut line = serde_json::to_vec(&e).unwrap_or_default();
        line.push(b'\n');
        Ok::<_, Infallible>(Bytes::from(line))
    });
    Response::builder()
        .header(header::CONTENT_TYPE, "application/x-ndjson")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[derive(Serialize)]
struct Overview {
    state: Option<InstallState>,
    services: Vec<ServiceStatus>,
    services_error: Option<String>,
    urls: Urls,
}

#[derive(Serialize, Default)]
struct Urls {
    kobbler: String,
    player: String,
    kobload: Option<String>,
}

async fn overview(State(app): State<Arc<App>>) -> Response {
    let st = match state::load(&app.dir) {
        Ok(s) => s,
        Err(e) => return internal(e),
    };
    let (services, services_error) = match &st {
        Some(_) => match Compose::new(&app.dir).ps().await {
            Ok(s) => (s, None),
            Err(e) => (Vec::new(), Some(format!("{e:#}"))),
        },
        None => (Vec::new(), None),
    };
    let urls = st.as_ref().map(urls_for).unwrap_or_default();
    Json(Overview {
        state: st,
        services,
        services_error,
        urls,
    })
    .into_response()
}

fn urls_for(s: &InstallState) -> Urls {
    let host = if s.host_ip.is_empty() {
        "localhost"
    } else {
        &s.host_ip
    };
    let kobbler = s.kobbler_url();
    Urls {
        player: format!("{kobbler}/player/"),
        kobload: s
            .setup
            .runs_kobload()
            .then(|| format!("http://{host}:{}", s.ports.kobload_web)),
        kobbler,
    }
}

async fn finish(State(app): State<Arc<App>>) -> Response {
    if app.launcher.is_running() {
        return error(StatusCode::CONFLICT, "Setup is still running.");
    }
    if !app.keep {
        app.shutdown.notify_one();
    }
    Json(json!({ "exiting": !app.keep })).into_response()
}

#[derive(Deserialize)]
struct UninstallRequest {
    delete_data: bool,
}

/// Stops and removes the containers. With `delete_data` the databases, settings and setup's
/// own files go too; media and download folders always stay.
async fn remove_stack(State(app): State<Arc<App>>, Json(req): Json<UninstallRequest>) -> Response {
    if app.launcher.is_running() {
        return error(StatusCode::CONFLICT, "Setup is still running.");
    }
    let compose = Compose::new(&app.dir);
    if app.dir.join("compose.yml").exists() {
        let mut args = vec!["down", "--remove-orphans"];
        if req.delete_data {
            args.push("--volumes");
        }
        let mut output = String::new();
        if let Err(e) = compose
            .stream(&args, |line| {
                output.push_str(&line);
                output.push('\n');
            })
            .await
        {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("{e:#}\n{output}"),
            );
        }
    }
    if req.delete_data
        && let Err(e) = uninstall::remove_install_files(&app.dir)
    {
        return internal(e);
    }
    if !app.keep {
        app.shutdown.notify_one();
    }
    Json(json!({ "exiting": !app.keep })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_ports_step_past_taken_ones_without_colliding() {
        let p = suggest_ports(&[5173, 5174, 6766]);
        assert_eq!(p.web, 5175);
        assert_eq!(p.kobload_web, 5176);
        assert_eq!(p.api, 6767);
        assert_eq!(p.kobo_proxy, 6768);
        assert_eq!(p.kobload_api, 7080);
    }

    #[test]
    fn token_comparison() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }
}
