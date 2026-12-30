//! The optional services beside Kobload: browser checks, and the engines that stream.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::render::yq;
use crate::state::InstallState;

struct Engine {
    service: &'static str,
    prefix: &'static str,
    port: u16,
    env: &'static str,
    more: &'static str,
}

const USENET: Engine = Engine {
    service: "kobload-usenet",
    prefix: "USENET",
    port: 7090,
    env: "      USENET_DOWNLOAD_DIR: /downloads\n      USENET_METRICS_KEY: ${USENET_METRICS_KEY}\n",
    // Idle pooled connections otherwise restart TCP slow start, which delays every first play.
    more: "    sysctls:\n      net.ipv4.tcp_slow_start_after_idle: 0\n",
};

const TORRENT: Engine = Engine {
    service: "kobload-torrent",
    prefix: "TORRENT",
    port: 7091,
    env: "      TORRENT_DOWNLOAD_DIR: /downloads/torrents\n",
    // Trackers get a few seconds to hear that we are leaving.
    more: "    stop_grace_period: 15s\n",
};

fn engines(state: &InstallState) -> Vec<&'static Engine> {
    let extras = state.extras();
    [(extras.usenet, &USENET), (extras.torrents, &TORRENT)]
        .into_iter()
        .filter_map(|(on, engine)| on.then_some(engine))
        .collect()
}

fn data_dir(dir: &Path, engine: &Engine) -> PathBuf {
    dir.join("engines").join(engine.prefix.to_lowercase())
}

/// The engines run as the owner of the install folder, so what they write to must exist and
/// be theirs before Docker makes it as root.
pub fn data_dirs(state: &InstallState, dir: &Path) -> Vec<PathBuf> {
    engines(state).iter().map(|e| data_dir(dir, e)).collect()
}

/// What Kobload's own container needs to know of them.
pub fn api_env(state: &InstallState) -> String {
    let mut y = String::new();
    if state.extras().browser_checks {
        y.push_str("      SOLVER_URL: http://byparr:8191\n");
    }
    for Engine {
        service,
        prefix,
        port,
        ..
    } in engines(state)
    {
        // Kobbler fetches streams itself, over the compose network, so no port is published.
        let _ = write!(
            y,
            r#"      {prefix}_ENGINE_URL: http://{service}:{port}
      {prefix}_STREAM_BASE_URL: http://{service}:{port}
      {prefix}_CONTROL_KEY: ${{{prefix}_CONTROL_KEY}}
      {prefix}_STREAM_SECRET: ${{{prefix}_STREAM_SECRET}}
"#
        );
    }
    y
}

pub fn services(state: &InstallState, dir: &Path, owner: (u32, u32)) -> String {
    let mut y = String::new();
    if state.extras().browser_checks {
        // Checks change often, so Byparr is updated every night. The scope keeps the updater off
        // every other container. Byparr's own health check opens a web page every time.
        y.push_str(
            r#"
  byparr:
    image: ghcr.io/thephaseless/byparr:latest
    restart: unless-stopped
    shm_size: 1g
    mem_limit: 3g
    networks: [kobload]
    labels:
      <<: *labels
      com.centurylinklabs.watchtower.scope: instakob-byparr
    logging: *logging
    healthcheck:
      test: ["CMD", "curl", "-fsS", "-o", "/dev/null", "http://127.0.0.1:8191/docs"]
      interval: 10s
      timeout: 10s
      retries: 6
      start_period: 60s

  byparr-updater:
    image: ghcr.io/nicholas-fedor/watchtower:latest
    restart: unless-stopped
    environment:
      WATCHTOWER_SCOPE: instakob-byparr
      WATCHTOWER_SCHEDULE: "0 0 4 * * *"
      WATCHTOWER_CLEANUP: "true"
      TZ: ${TZ}
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
    labels:
      <<: *labels
      com.centurylinklabs.watchtower.scope: instakob-byparr
    logging: *logging
"#,
        );
    }
    let downloads = state.downloads_dir(dir).display().to_string();
    for engine in engines(state) {
        let Engine {
            service,
            prefix,
            port,
            env,
            more,
        } = engine;
        let _ = write!(
            y,
            r#"
  {service}:
    image: {registry}/{service}:{tag}
    restart: unless-stopped
    user: "{uid}:{gid}"
    environment:
      {prefix}_PORT: {port}
      {prefix}_DATA_DIR: /data
      KOBLOAD_URL: http://kobload-api:7080
      {prefix}_CONTROL_KEY: ${{{prefix}_CONTROL_KEY}}
      {prefix}_STREAM_SECRET: ${{{prefix}_STREAM_SECRET}}
{env}{more}    volumes:
      - {data}
      - {downloads}
    labels: *labels
    logging: *logging
    # Any answer will do: until it has a VPN or a server list the engine calls itself unwell.
    healthcheck:
      test: ["CMD", "curl", "-sS", "-o", "/dev/null", "http://localhost:{port}/healthz"]
      interval: 10s
      timeout: 3s
      retries: 6
      start_period: 90s
"#,
            registry = state.images.registry,
            tag = state.images.kobload_tag,
            uid = owner.0,
            gid = owner.1,
            data = yq(&format!("{}:/data", data_dir(dir, engine).display())),
            downloads = yq(&format!("{downloads}:/downloads")),
        );
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::compose;
    use crate::state::{KobloadExtras, Setup};

    const ALL: KobloadExtras = KobloadExtras {
        browser_checks: true,
        usenet: true,
        torrents: true,
    };

    fn with(extras: KobloadExtras) -> InstallState {
        let mut state = InstallState::fresh("192.168.1.20".into(), "UTC".into());
        state.kobload_extras = extras;
        state
    }

    #[test]
    fn only_what_was_picked_is_run_and_told_to_kobload() {
        let none = KobloadExtras::default();
        let pick = |change: fn(&mut KobloadExtras)| {
            let mut extras = none;
            change(&mut extras);
            extras
        };
        for (extras, service, setting) in [
            (pick(|e| e.browser_checks = true), "byparr", "SOLVER_URL"),
            (
                pick(|e| e.browser_checks = true),
                "byparr-updater",
                "WATCHTOWER_SCOPE",
            ),
            (
                pick(|e| e.usenet = true),
                "kobload-usenet",
                "USENET_ENGINE_URL",
            ),
            (
                pick(|e| e.torrents = true),
                "kobload-torrent",
                "TORRENT_ENGINE_URL",
            ),
        ] {
            for (state, on) in [(with(extras), true), (with(none), false)] {
                let y = compose(&state, Path::new("/k"), (1000, 1000));
                assert_eq!(y.contains(&format!("\n  {service}:\n")), on, "{service}");
                assert_eq!(y.contains(setting), on, "{setting}");
            }
        }
    }

    #[test]
    fn engines_run_as_the_owner_and_publish_nothing() {
        let y = services(&with(ALL), Path::new("/home/me/kobbler"), (1001, 1002));
        assert_eq!(y.matches(r#"user: "1001:1002""#).count(), 2);
        assert!(y.contains(r#"- "/home/me/kobbler/engines/usenet:/data""#));
        assert!(!y.contains("ports:"));
        assert!(
            !y.contains("-fsS\", \"http://localhost"),
            "not set up yet is not a failure"
        );
        let dirs = data_dirs(&with(ALL), Path::new("/k"));
        assert_eq!(
            dirs,
            [
                Path::new("/k/engines/usenet"),
                Path::new("/k/engines/torrent")
            ]
        );
    }

    #[test]
    fn kobbler_alone_has_no_use_for_them() {
        let mut state = with(ALL);
        state.setup = Setup::MediaOnly;
        let y = compose(&state, Path::new("/k"), (1000, 1000));
        assert!(!y.contains("byparr") && !y.contains("ENGINE_URL"));
        assert!(data_dirs(&state, Path::new("/k")).is_empty());
    }
}
