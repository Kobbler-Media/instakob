mod docker;
mod envfile;
mod host;
mod kobbler_config;
mod kobload_extras;
mod launch;
mod render;
mod routes;
mod state;
mod uninstall;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context;
use tokio::sync::Notify;
use tower_http::services::{ServeDir, ServeFile};

pub struct App {
    /// The install dir, mounted at the same absolute path it has on the host.
    pub dir: PathBuf,
    pub token: String,
    pub host_ip_hint: Option<String>,
    pub timezone: String,
    /// Host uid/gid that should own what the installer creates (it runs as root).
    pub owner: Option<(u32, u32)>,
    pub keep: bool,
    pub launcher: launch::Launcher,
    pub shutdown: Notify,
}

impl App {
    /// `create_dir_all`, handing every directory it makes to the owner, not just the last.
    pub fn create_dirs(&self, path: &Path) -> std::io::Result<()> {
        let missing: Vec<PathBuf> = path
            .ancestors()
            .take_while(|p| !p.exists())
            .map(Path::to_path_buf)
            .collect();
        std::fs::create_dir_all(path)?;
        for p in missing {
            self.give_to_owner(&p);
        }
        Ok(())
    }

    pub fn give_to_owner(&self, path: &Path) {
        #[cfg(unix)]
        if let Some((uid, gid)) = self.owner {
            let _ = std::os::unix::fs::chown(path, Some(uid), Some(gid));
        }
    }
}

fn env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_target(false).init();

    let dir = PathBuf::from(env("INSTAKOB_DIR").context("INSTAKOB_DIR is not set")?);
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let owner = env("INSTAKOB_UID")
        .zip(env("INSTAKOB_GID"))
        .and_then(|(u, g)| Some((u.parse().ok()?, g.parse().ok()?)));
    let app = Arc::new(App {
        dir,
        token: env("INSTAKOB_TOKEN").unwrap_or_else(|| envfile::random_hex()[..32].to_string()),
        host_ip_hint: env("INSTAKOB_HOST_IP"),
        timezone: env("INSTAKOB_TZ").unwrap_or_else(|| "UTC".into()),
        owner,
        keep: env("INSTAKOB_KEEP").is_some(),
        launcher: launch::Launcher::default(),
        shutdown: Notify::new(),
    });

    let web_dir = PathBuf::from(env("INSTAKOB_WEB_DIR").unwrap_or_else(|| "/app/web".into()));
    let spa = ServeDir::new(&web_dir).not_found_service(ServeFile::new(web_dir.join("index.html")));
    let router = routes::api(app.clone()).fallback_service(spa);

    let port: u16 = env("INSTAKOB_PORT")
        .and_then(|p| p.parse().ok())
        .unwrap_or(8099);
    let bind: std::net::IpAddr = env("INSTAKOB_BIND")
        .and_then(|b| b.parse().ok())
        .unwrap_or([127, 0, 0, 1].into());
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(bind, port)).await?;

    let public = env("INSTAKOB_PUBLIC_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
    println!();
    println!("  Kobbler setup is ready. Open this link in your browser:");
    println!();
    println!("    {}/#token={}", public.trim_end_matches('/'), app.token);
    println!();
    println!("  The link is the key: anyone with it can set up this computer. Ctrl-C stops setup.");
    println!();

    let shutdown_app = app.clone();
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = shutdown_app.shutdown.notified() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
        })
        .await?;
    println!(
        "  Setup closed. Run {} again any time.",
        app.dir.join("instakob").display()
    );
    Ok(())
}
