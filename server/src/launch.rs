use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use futures_util::{Stream, StreamExt, stream};
use serde::Serialize;
use tokio::sync::broadcast;

use crate::App;
use crate::docker::{Compose, ServiceStatus};
use crate::envfile::EnvFile;
use crate::kobbler_config;
use crate::kobload_extras;
use crate::render;
use crate::state::{self, InstallState, Section};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Prepare,
    Pull,
    Start,
    Wait,
}

#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum LaunchEvent {
    Phase { phase: Phase },
    Line { text: String },
    Services { services: Vec<ServiceStatus> },
    Done,
    Failed { message: String, logs: String },
}

impl LaunchEvent {
    fn is_terminal(&self) -> bool {
        matches!(self, LaunchEvent::Done | LaunchEvent::Failed { .. })
    }
}

#[derive(Default)]
struct Log {
    running: bool,
    events: Vec<LaunchEvent>,
}

pub struct Launcher {
    log: Mutex<Log>,
    tx: broadcast::Sender<LaunchEvent>,
}

impl Default for Launcher {
    fn default() -> Self {
        Launcher {
            log: Mutex::default(),
            tx: broadcast::channel(1024).0,
        }
    }
}

impl Launcher {
    /// Everything so far, then live events, ending right after the launch finishes (or at once
    /// when none is running). Backlog and subscription are taken under one lock so no event
    /// falls between them.
    pub fn follow(&self) -> impl Stream<Item = LaunchEvent> + Send + 'static {
        let (backlog, rx, live) = {
            let log = self.log.lock().expect("launch log");
            (log.events.clone(), self.tx.subscribe(), log.running)
        };
        let live = stream::unfold((rx, !live), |(mut rx, ended)| async move {
            if ended {
                return None;
            }
            loop {
                match rx.recv().await {
                    Ok(e) => {
                        let end = e.is_terminal();
                        return Some((e, (rx, end)));
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
        });
        stream::iter(backlog).chain(live)
    }

    pub fn is_running(&self) -> bool {
        self.log.lock().expect("launch log").running
    }

    fn begin(&self) -> bool {
        let mut log = self.log.lock().expect("launch log");
        if log.running {
            return false;
        }
        log.running = true;
        log.events.clear();
        true
    }

    fn emit(&self, event: LaunchEvent) {
        let mut log = self.log.lock().expect("launch log");
        if event.is_terminal() {
            log.running = false;
        }
        log.events.push(event.clone());
        let _ = self.tx.send(event);
    }
}

const READY_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// Answers that go straight to their own files and are never kept in `instakob.json`.
#[derive(Default)]
pub struct Once {
    pub admin_password: Option<String>,
    /// The sections to switch off for everyone; `None` leaves Kobbler's setting alone.
    pub disabled_sections: Option<Vec<Section>>,
}

/// Starts a launch in the background; false when one is already going.
pub fn start(app: Arc<App>, state: InstallState, once: Once) -> bool {
    if !app.launcher.begin() {
        return false;
    }
    tokio::spawn(async move {
        let launcher = &app.launcher;
        match run(&app, state, once).await {
            Ok(()) => launcher.emit(LaunchEvent::Done),
            Err(Failure { message, logs }) => launcher.emit(LaunchEvent::Failed { message, logs }),
        }
    });
    true
}

struct Failure {
    message: String,
    logs: String,
}

impl From<anyhow::Error> for Failure {
    fn from(e: anyhow::Error) -> Self {
        Failure {
            message: format!("{e:#}"),
            logs: String::new(),
        }
    }
}

async fn run(app: &App, mut st: InstallState, once: Once) -> Result<(), Failure> {
    let l = &app.launcher;
    let dir = app.dir.as_path();
    let compose = Compose::new(dir);

    l.emit(LaunchEvent::Phase {
        phase: Phase::Prepare,
    });
    let config_changed = write_files(app, &st, &once)?;
    l.emit(LaunchEvent::Line {
        text: format!(
            "Wrote compose.yml, .env and instakob.json in {}",
            dir.display()
        ),
    });

    l.emit(LaunchEvent::Phase { phase: Phase::Pull });
    compose
        .stream(&["pull", "--quiet"], |text| {
            l.emit(LaunchEvent::Line { text })
        })
        .await?;

    l.emit(LaunchEvent::Phase {
        phase: Phase::Start,
    });
    compose
        .stream(&["up", "--detach", "--remove-orphans"], |text| {
            l.emit(LaunchEvent::Line { text })
        })
        .await?;

    // Kobbler reads kobbler.toml at startup, and `up` leaves a container alone when only a
    // mounted file changed.
    if config_changed && st.launched {
        compose
            .stream(&["restart", "api"], |text| {
                l.emit(LaunchEvent::Line { text })
            })
            .await?;
    }

    l.emit(LaunchEvent::Phase { phase: Phase::Wait });
    wait_ready(app, &compose).await?;

    // The apps only read ADMIN_PASSWORD while they have no users, so once both are up it has
    // done its job and shouldn't sit in plain text on disk.
    let env_path = dir.join(".env");
    let mut env = EnvFile::load(&env_path)?;
    env.remove("ADMIN_PASSWORD");
    env.write(&env_path)?;
    app.give_to_owner(&env_path);

    st.launched = true;
    state::save(dir, &st)?;
    app.give_to_owner(&dir.join(state::STATE_FILE));
    Ok(())
}

/// Returns whether Kobbler's own config changed.
fn write_files(app: &App, st: &InstallState, once: &Once) -> anyhow::Result<bool> {
    let dir = app.dir.as_path();
    let mut created = vec![dir.join("config")];
    if st.setup.runs_kobload() {
        created.push(st.downloads_dir(dir));
    }
    created.extend(kobload_extras::data_dirs(st, dir));
    // Only folders inside the install dir are ours to create; anything else was checked to
    // exist in the folders step.
    created.extend(
        st.folders
            .iter()
            .map(|f| Path::new(f.host_path.trim()).to_path_buf())
            .filter(|p| p.starts_with(dir)),
    );
    for path in &created {
        app.create_dirs(path)?;
    }

    let env_path = dir.join(".env");
    let before = EnvFile::load(&env_path)?;
    let mut env = before.clone();
    env.ensure_secrets();
    env.set("ADMIN_EMAIL", st.admin.email.trim());
    env.set("TZ", st.timezone.trim());
    match once.admin_password.as_deref() {
        Some(p) if !st.launched => env.set("ADMIN_PASSWORD", p),
        _ => env.remove("ADMIN_PASSWORD"),
    }
    if env != before && env_path.exists() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let backup = dir.join(format!(".env.{stamp}"));
        std::fs::copy(&env_path, &backup)?;
        app.give_to_owner(&backup);
    }
    env.write(&env_path)?;
    app.give_to_owner(&env_path);

    let kobbler_toml = dir.join("config").join("kobbler.toml");
    let config_changed = kobbler_config::apply(
        &kobbler_toml,
        &st.kobbler_url(),
        once.disabled_sections.as_deref(),
    )?;
    app.give_to_owner(&kobbler_toml);

    let compose_path = dir.join("compose.yml");
    std::fs::write(
        &compose_path,
        render::compose(st, dir, app.owner.unwrap_or((0, 0))),
    )?;
    app.give_to_owner(&compose_path);
    state::save(dir, st)?;
    app.give_to_owner(&dir.join(state::STATE_FILE));
    Ok(config_changed)
}

async fn wait_ready(app: &App, compose: &Compose) -> Result<(), Failure> {
    let started = Instant::now();
    let mut last: Vec<ServiceStatus> = Vec::new();
    loop {
        let services = compose.ps().await?;
        if services != last {
            app.launcher.emit(LaunchEvent::Services {
                services: services.clone(),
            });
            last = services.clone();
        }
        if !services.is_empty() && services.iter().all(ServiceStatus::is_ready) {
            return Ok(());
        }
        if let Some(bad) = services.iter().find(|s| s.has_failed()) {
            return Err(failure_with_logs(compose, &bad.service, "didn't start").await);
        }
        if started.elapsed() > READY_TIMEOUT {
            let slow = services
                .iter()
                .find(|s| !s.is_ready())
                .map_or("api".to_string(), |s| s.service.clone());
            return Err(failure_with_logs(compose, &slow, "is taking too long to start").await);
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn failure_with_logs(compose: &Compose, service: &str, what: &str) -> Failure {
    let mut logs = String::new();
    let _ = compose
        .stream(&["logs", "--no-color", "--tail", "50", service], |l| {
            logs.push_str(&l);
            logs.push('\n');
        })
        .await;
    Failure {
        message: format!("{service} {what}."),
        logs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn collect(s: impl Stream<Item = LaunchEvent>) -> Vec<LaunchEvent> {
        tokio::time::timeout(Duration::from_secs(2), s.collect::<Vec<_>>())
            .await
            .expect("stream should end by itself")
    }

    #[tokio::test]
    async fn a_follower_gets_the_backlog_and_live_events_then_the_stream_ends() {
        let l = Launcher::default();
        assert!(l.begin());
        l.emit(LaunchEvent::Phase { phase: Phase::Pull });
        let follower = l.follow();
        l.emit(LaunchEvent::Line { text: "x".into() });
        l.emit(LaunchEvent::Failed {
            message: "boom".into(),
            logs: String::new(),
        });
        let got = collect(follower).await;
        assert_eq!(got.len(), 3);
        assert!(got[2].is_terminal());
        assert!(!l.is_running());
    }

    #[tokio::test]
    async fn following_a_finished_or_idle_launch_ends_at_once() {
        let l = Launcher::default();
        assert!(collect(l.follow()).await.is_empty());
        assert!(l.begin());
        assert!(!l.begin(), "only one launch at a time");
        l.emit(LaunchEvent::Done);
        assert_eq!(collect(l.follow()).await.len(), 1);
    }
}
