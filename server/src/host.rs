use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::docker::{self, PROBE_IMAGE};

#[derive(Serialize, Debug, Default)]
pub struct HostReport {
    pub docker_version: String,
    pub compose_version: String,
    pub os: String,
    pub cpus: u64,
    pub memory_bytes: u64,
    pub disk_free_bytes: Option<u64>,
    pub host_ip: String,
    pub nvidia: bool,
    pub dri: bool,
    pub ports_in_use: Vec<u16>,
    /// Reasons the install can't go ahead; empty means good to go.
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Info {
    #[serde(rename = "NCPU")]
    ncpu: u64,
    #[serde(rename = "MemTotal")]
    mem_total: u64,
    #[serde(rename = "OperatingSystem")]
    operating_system: String,
    #[serde(rename = "Runtimes")]
    runtimes: serde_json::Map<String, serde_json::Value>,
    #[serde(rename = "ServerVersion")]
    server_version: String,
}

const GB: u64 = 1024 * 1024 * 1024;

pub async fn probe(
    install_dir: &Path,
    host_ip_hint: Option<&str>,
    own_ports: &[u16],
) -> HostReport {
    let mut r = HostReport::default();

    let info: Info = match docker::output(&["info", "--format", "json"]).await {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(e) => {
            r.blockers.push(format!("Docker isn't answering: {e}"));
            return r;
        }
    };
    r.docker_version = info.server_version;
    r.os = info.operating_system;
    r.cpus = info.ncpu;
    r.memory_bytes = info.mem_total;
    r.nvidia = info.runtimes.contains_key("nvidia");

    match docker::output(&["compose", "version", "--short"]).await {
        Ok(v) => r.compose_version = v.trim().trim_start_matches('v').to_string(),
        Err(_) => r.blockers.push("Docker Compose v2 is missing.".into()),
    }

    if let Err(e) = docker::output(&["image", "inspect", PROBE_IMAGE]).await
        && let Err(pull) = docker::output(&["pull", "-q", PROBE_IMAGE]).await
    {
        r.warnings.push(format!(
            "Couldn't fetch the helper image ({e}; {pull}), so folder checks won't work."
        ));
    }

    let (ip, dri, ports) = tokio::join!(lan_ip(host_ip_hint), has_dri(), listening_ports(),);
    r.host_ip = ip.unwrap_or_default();
    r.dri = dri;
    r.ports_in_use = ports
        .into_iter()
        .filter(|p| !own_ports.contains(p))
        .collect();
    r.disk_free_bytes = disk_free(install_dir).await;

    if r.memory_bytes > 0 && r.memory_bytes < 2 * GB {
        r.blockers
            .push("Docker has less than 2 GB of memory. Kobbler needs at least that.".into());
    }
    if let Some(free) = r.disk_free_bytes
        && free < 10 * GB
    {
        r.blockers.push(format!(
            "Only {:.1} GB free where Kobbler would be installed. It needs at least 10 GB.",
            free as f64 / GB as f64
        ));
    }
    if r.host_ip.is_empty() {
        r.warnings.push(
            "Couldn't work out this computer's network address; other devices will need it.".into(),
        );
    }
    r
}

async fn lan_ip(hint: Option<&str>) -> Option<String> {
    if let Some(h) = hint.filter(|h| !h.is_empty()) {
        return Some(h.to_string());
    }
    let out = docker::output(&[
        "run",
        "--rm",
        "--network",
        "host",
        PROBE_IMAGE,
        "ip",
        "route",
        "get",
        "1.1.1.1",
    ])
    .await
    .ok()?;
    parse_route_src(&out)
}

pub fn parse_route_src(out: &str) -> Option<String> {
    let mut words = out.split_whitespace();
    while let Some(w) = words.next() {
        if w == "src" {
            return words.next().map(str::to_string);
        }
    }
    None
}

async fn has_dri() -> bool {
    docker::output(&[
        "run",
        "--rm",
        "--network",
        "none",
        "-v",
        "/dev:/hostdev:ro",
        PROBE_IMAGE,
        "ls",
        "/hostdev/dri",
    ])
    .await
    .is_ok_and(|s| s.contains("renderD"))
}

async fn listening_ports() -> Vec<u16> {
    let out = docker::output(&[
        "run",
        "--rm",
        "--network",
        "host",
        PROBE_IMAGE,
        "netstat",
        "-ltn",
    ])
    .await
    .unwrap_or_default();
    parse_netstat(&out)
}

pub fn parse_netstat(out: &str) -> Vec<u16> {
    let mut ports: Vec<u16> = out
        .lines()
        .filter(|l| l.starts_with("tcp"))
        .filter_map(|l| l.split_whitespace().nth(3))
        .filter_map(|addr| addr.rsplit(':').next()?.parse().ok())
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

async fn disk_free(dir: &Path) -> Option<u64> {
    let probe = std::iter::successors(Some(dir), |d| d.parent()).find(|d| d.exists())?;
    let out = tokio::process::Command::new("df")
        .args(["-Pk"])
        .arg(probe)
        .output()
        .await
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let kb: u64 = text
        .lines()
        .nth(1)?
        .split_whitespace()
        .nth(3)?
        .parse()
        .ok()?;
    Some(kb * 1024)
}

/// First port at or after `from` that's neither taken on the host nor already handed out.
pub fn next_free(from: u16, taken: &[u16], handed_out: &[u16]) -> u16 {
    (from..=u16::MAX)
        .find(|p| !taken.contains(p) && !handed_out.contains(p))
        .unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_source_address() {
        assert_eq!(
            parse_route_src("1.1.1.1 via 192.168.1.1 dev eth0 src 192.168.1.20 uid 0"),
            Some("192.168.1.20".into())
        );
        assert_eq!(parse_route_src("garbage"), None);
    }

    #[test]
    fn netstat_listening_ports() {
        let out = "Active Internet connections (only servers)
Proto Recv-Q Send-Q Local Address           Foreign Address         State
tcp        0      0 0.0.0.0:5173            0.0.0.0:*               LISTEN
tcp        0      0 127.0.0.1:631           0.0.0.0:*               LISTEN
tcp        0      0 :::5173                 :::*                    LISTEN";
        assert_eq!(parse_netstat(out), [631, 5173]);
    }

    #[test]
    fn next_free_skips_taken_and_handed_out() {
        assert_eq!(next_free(5173, &[5173, 5174], &[5175]), 5176);
        assert_eq!(next_free(7080, &[], &[]), 7080);
    }
}
