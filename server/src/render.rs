use std::fmt::Write;
use std::path::Path;

use crate::kobload_extras;
use crate::state::{HwAccel, InstallState};

pub const PROJECT: &str = "instakob";
pub const DIR_LABEL: &str = "dev.kobbler.instakob.dir";

const NATS_IMAGE: &str = "nats:2.15.4-alpine";
const MEILI_IMAGE: &str = "getmeili/meilisearch:v1.60.2";
const POSTGRES_IMAGE: &str = "postgres:18.7";

/// Renders the one compose project for this box. Host paths are written out absolute because
/// the host's Docker daemon resolves them, not the installer container. Secrets stay as
/// `${VAR}` references into `.env`. Env var names match the kobbler and kobload repos' own
/// compose files so their docs keep applying. `owner` is the uid and gid the install belongs to.
pub fn compose(state: &InstallState, dir: &Path, owner: (u32, u32)) -> String {
    let dir_s = dir.display().to_string();
    let p = &state.ports;
    let img = &state.images;
    let mut y = String::new();

    let _ = write!(
        y,
        r#"# Written by instakob from instakob.json. Re-run ./instakob to change it; hand edits are
# overwritten. \`docker compose\` works on it directly too.
name: {PROJECT}

x-logging: &logging
  driver: json-file
  options:
    max-size: "50m"
    max-file: "3"

x-labels: &labels
  {DIR_LABEL}: {dir_q}

services:
  nats:
    image: {NATS_IMAGE}
    restart: unless-stopped
    command: ["--jetstream", "--store_dir=/data", "-m", "8222", "--auth", "${{NATS_TOKEN}}"]
    volumes:
      - nats_data:/data
    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD", "wget", "-qO-", "http://localhost:8222/healthz"]
      interval: 5s
      timeout: 3s
      retries: 10

  meilisearch:
    image: {MEILI_IMAGE}
    restart: unless-stopped
    environment:
      MEILI_MASTER_KEY: ${{MEILI_MASTER_KEY}}
      MEILI_EXPERIMENTAL_ALLOWED_IP_NETWORKS: any
      MEILI_UPGRADE_DB: "true"
    volumes:
      - meili_data:/meili_data
    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:7700/health"]
      interval: 5s
      timeout: 5s
      retries: 10
      start_period: 10s

  db:
    image: {POSTGRES_IMAGE}
    restart: unless-stopped
    environment:
      POSTGRES_DB: kobbler
      POSTGRES_USER: kobbler
      POSTGRES_PASSWORD: ${{POSTGRES_PASSWORD}}
    volumes:
      - kobbler_pg:/var/lib/postgresql
    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U kobbler -d kobbler"]
      interval: 2s
      timeout: 3s
      retries: 15
      start_period: 5s

  api:
    image: {registry}/kobbler:{kobbler_tag}
    init: true
    restart: unless-stopped
    environment:
      DATABASE_URL: postgres://kobbler:${{POSTGRES_PASSWORD}}@db:5432/kobbler
      STORAGE_ROOT: /data
      CONFIG_PATH: /config/kobbler.toml
      ADMIN_EMAIL: ${{ADMIN_EMAIL}}
      ADMIN_PASSWORD: ${{ADMIN_PASSWORD:-}}
      NATS_URL: nats://${{NATS_TOKEN}}@nats:4222
      MEILI_URL: http://meilisearch:7700
      MEILI_MASTER_KEY: ${{MEILI_MASTER_KEY}}
      TZ: ${{TZ}}
    ports:
      - "{api}:8080"
      - "{kobo_proxy}:6767"
    volumes:
      - kobbler_data:/data
      - {config_q}
"#,
        dir_q = yq(&dir_s),
        registry = img.registry,
        kobbler_tag = img.kobbler_tag,
        api = p.api,
        kobo_proxy = p.kobo_proxy,
        config_q = yq(&format!("{}:/config", dir.join("config").display())),
    );
    for (folder, target) in state.mounts() {
        let ro = if folder.read_only { ":ro" } else { "" };
        let _ = writeln!(
            y,
            "      - {}",
            yq(&format!("{}:{target}{ro}", folder.host_path.trim()))
        );
    }
    match state.hw_accel {
        HwAccel::None => {}
        HwAccel::Dri => y.push_str("    devices:\n      - /dev/dri:/dev/dri\n"),
        HwAccel::Nvidia => y.push_str(
            "    deploy:\n      resources:\n        reservations:\n          devices:\n            - driver: nvidia\n              count: 1\n              capabilities: [gpu, video]\n",
        ),
    }
    let _ = write!(
        y,
        r#"    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD", "curl", "-sf", "http://localhost:8080/health"]
      interval: 10s
      timeout: 5s
      retries: 3
      start_period: 120s
    depends_on:
      db:
        condition: service_healthy
      nats:
        condition: service_healthy
      meilisearch:
        condition: service_healthy

  web:
    image: {registry}/kobbler-web:{kobbler_tag}
    restart: unless-stopped
    ports:
      - "{web}:80"
    labels: *labels
    logging: *logging
    depends_on:
      - api
"#,
        registry = img.registry,
        kobbler_tag = img.kobbler_tag,
        web = p.web,
    );

    if state.setup.runs_kobload() {
        let downloads = state.downloads_dir(dir).display().to_string();
        let _ = write!(
            y,
            r#"
  kobload-db:
    image: {POSTGRES_IMAGE}
    restart: unless-stopped
    environment:
      POSTGRES_DB: kobload
      POSTGRES_USER: kobload
      POSTGRES_PASSWORD: ${{KOBLOAD_POSTGRES_PASSWORD}}
    volumes:
      - kobload_pg:/var/lib/postgresql
    networks: [kobload]
    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U kobload -d kobload"]
      interval: 2s
      timeout: 3s
      retries: 15
      start_period: 5s

  kobload-api:
    image: {registry}/kobload:{kobload_tag}
    restart: unless-stopped
    environment:
      DATABASE_URL: postgres://kobload:${{KOBLOAD_POSTGRES_PASSWORD}}@kobload-db:5432/kobload
      KOBLOAD_API_KEY: ${{KOBLOAD_API_KEY}}
      KOBLOAD_PUBLIC_URL: http://{host_ip}:{kobload_api}
      ADMIN_EMAIL: ${{ADMIN_EMAIL}}
      ADMIN_PASSWORD: ${{ADMIN_PASSWORD:-}}
      NATS_URL: nats://${{NATS_TOKEN}}@nats:4222
      TZ: ${{TZ}}
{extras_env}    ports:
      - "{kobload_api}:7080"
    volumes:
      - {downloads_q}
    # kobload-web's nginx proxies to "api", which on the default network is kobbler's api.
    # On its own network kobload answers to that name; it joins the default one for NATS.
    networks:
      default:
      kobload:
        aliases: [api]
    labels: *labels
    logging: *logging
    healthcheck:
      test: ["CMD", "curl", "-sf", "http://localhost:7080/health"]
      interval: 10s
      timeout: 5s
      retries: 3
      start_period: 60s
    depends_on:
      kobload-db:
        condition: service_healthy
      nats:
        condition: service_healthy

  kobload-web:
    image: {registry}/kobload-web:{kobload_tag}
    restart: unless-stopped
    ports:
      - "{kobload_web}:80"
    networks: [kobload]
    labels: *labels
    logging: *logging
    depends_on:
      - kobload-api
"#,
            registry = img.registry,
            kobload_tag = img.kobload_tag,
            host_ip = state.host_ip,
            kobload_api = p.kobload_api,
            kobload_web = p.kobload_web,
            downloads_q = yq(&format!("{downloads}:/downloads")),
            extras_env = kobload_extras::api_env(state),
        );
        y.push_str(&kobload_extras::services(state, dir, owner));
    }

    y.push_str("\nvolumes:\n  nats_data:\n  meili_data:\n  kobbler_pg:\n  kobbler_data:\n");
    if state.setup.runs_kobload() {
        y.push_str("  kobload_pg:\n\nnetworks:\n  kobload:\n");
    }
    y
}

// Double-quoted YAML scalar. Compose interpolates $ even inside quotes, hence $$.
pub fn yq(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "$$");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Folder, KobloadExtras, MediaKind, Setup};

    const OWNER: (u32, u32) = (1000, 1000);
    const EXTRAS: KobloadExtras = KobloadExtras {
        browser_checks: true,
        usenet: true,
        torrents: true,
    };

    fn state() -> InstallState {
        let mut s = InstallState::fresh("192.168.1.20".into(), "UTC".into());
        s.folders = vec![
            Folder {
                kind: MediaKind::Movies,
                host_path: "/srv/My Movies".into(),
                read_only: true,
            },
            Folder {
                kind: MediaKind::Tv,
                host_path: "/srv/tv$weird".into(),
                read_only: false,
            },
        ];
        s
    }

    #[test]
    fn all_in_one_runs_kobload_on_the_shared_nats() {
        let y = compose(&state(), Path::new("/home/me/kobbler"), OWNER);
        assert!(y.contains("kobload-api:"));
        assert!(y.contains("KOBLOAD_PUBLIC_URL: http://192.168.1.20:7080"));
        assert_eq!(
            y.matches("NATS_URL: nats://${NATS_TOKEN}@nats:4222")
                .count(),
            2
        );
        assert!(y.contains(r#"- "/home/me/kobbler/downloads:/downloads""#));
        assert!(
            !y.contains("4222:4222"),
            "NATS stays unpublished on one box"
        );
    }

    #[test]
    fn media_only_has_no_kobload() {
        let mut s = state();
        s.setup = Setup::MediaOnly;
        let y = compose(&s, Path::new("/k"), OWNER);
        assert!(!y.contains("kobload"));
    }

    #[test]
    fn folders_mount_under_media_with_quoting() {
        let y = compose(&state(), Path::new("/k"), OWNER);
        assert!(y.contains(r#"- "/srv/My Movies:/media/movies:ro""#));
        assert!(y.contains(r#"- "/srv/tv$$weird:/media/tv""#));
        assert!(y.contains(r#"- "/k/config:/config""#));
    }

    #[test]
    fn hardware_acceleration_variants() {
        let mut s = state();
        s.hw_accel = HwAccel::Dri;
        assert!(compose(&s, Path::new("/k"), OWNER).contains("- /dev/dri:/dev/dri"));
        s.hw_accel = HwAccel::Nvidia;
        assert!(compose(&s, Path::new("/k"), OWNER).contains("driver: nvidia"));
    }

    #[test]
    fn every_service_carries_the_install_label() {
        let mut s = state();
        s.kobload_extras = EXTRAS;
        let y = compose(&s, Path::new("/k"), OWNER);
        let services = [
            "nats",
            "meilisearch",
            "db",
            "api",
            "web",
            "kobload-db",
            "kobload-api",
            "kobload-web",
            "byparr",
            "byparr-updater",
            "kobload-usenet",
            "kobload-torrent",
        ];
        assert_eq!(y.matches(": *labels").count(), services.len());
    }

    /// Runs the real \`docker compose config\` over a rendered install, so YAML or .env quoting
    /// mistakes fail here rather than on someone's first launch. Skipped without Docker.
    #[test]
    fn docker_compose_accepts_the_rendered_files() {
        let has_compose = std::process::Command::new("docker")
            .args(["compose", "version"])
            .output()
            .is_ok_and(|o| o.status.success());
        if !has_compose {
            eprintln!("docker compose not available; skipping");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let password = "pa$s 'w\"ord\\1 ${HOME}";
        let mut env = crate::envfile::EnvFile::default();
        env.ensure_secrets();
        env.set("ADMIN_EMAIL", "owner@home.lan");
        env.set("ADMIN_PASSWORD", password);
        env.set("TZ", "Europe/London");
        env.write(&dir.path().join(".env")).unwrap();
        let mut s = state();
        s.hw_accel = HwAccel::Dri;
        s.kobload_extras = EXTRAS;
        std::fs::write(
            dir.path().join("compose.yml"),
            compose(&s, dir.path(), OWNER),
        )
        .unwrap();

        let out = std::process::Command::new("docker")
            .args(["compose", "--project-directory"])
            .arg(dir.path())
            .args(["config", "--format", "json"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let cfg: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let api = &cfg["services"]["api"];
        // `config` re-escapes $ as $$ in what it prints; containers get the single $.
        let printed = password.replace('$', "$$");
        assert_eq!(api["environment"]["ADMIN_PASSWORD"], printed.as_str());
        assert_eq!(
            cfg["services"]["kobload-api"]["environment"]["ADMIN_PASSWORD"],
            printed.as_str()
        );
        let volume = |target: &str| {
            api["volumes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["target"] == target)
                .unwrap_or_else(|| panic!("no {target} mount"))
                .clone()
        };
        assert!(
            volume("/config")["source"]
                .as_str()
                .unwrap()
                .ends_with("/config")
        );
        assert_eq!(volume("/media/movies")["source"], "/srv/My Movies");
        assert_eq!(volume("/media/movies")["read_only"], true);
        assert_eq!(volume("/media/tv")["source"], "/srv/tv$$weird");
    }
}
