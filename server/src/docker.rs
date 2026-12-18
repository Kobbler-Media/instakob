use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::render::PROJECT;

/// Throwaway helper for probes that must run *as a container* (folder visibility, host ports),
/// because that's the view the stack itself will get.
pub const PROBE_IMAGE: &str = "busybox:1.37";

pub async fn output(args: &[&str]) -> anyhow::Result<String> {
    let out = Command::new("docker")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .await
        .context("running docker")?;
    if !out.status.success() {
        bail!(
            "{}",
            String::from_utf8_lossy(&out.stderr).trim().to_string()
                + String::from_utf8_lossy(&out.stdout).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub struct Compose {
    pub dir: PathBuf,
}

impl Compose {
    pub fn new(dir: &Path) -> Self {
        Compose {
            dir: dir.to_path_buf(),
        }
    }

    fn base_args(&self) -> Vec<String> {
        vec![
            "compose".into(),
            "--project-name".into(),
            PROJECT.into(),
            "--project-directory".into(),
            self.dir.display().to_string(),
            "-f".into(),
            self.dir.join("compose.yml").display().to_string(),
        ]
    }

    /// Runs a compose command, handing each output line (stdout and stderr) to `on_line`.
    pub async fn stream(
        &self,
        args: &[&str],
        mut on_line: impl FnMut(String),
    ) -> anyhow::Result<()> {
        let mut child = Command::new("docker")
            .args(self.base_args())
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("starting docker compose")?;
        let mut out = BufReader::new(child.stdout.take().expect("piped")).lines();
        let mut err = BufReader::new(child.stderr.take().expect("piped")).lines();
        let (mut out_done, mut err_done) = (false, false);
        while !(out_done && err_done) {
            tokio::select! {
                line = out.next_line(), if !out_done => match line? {
                    Some(l) => on_line(l),
                    None => out_done = true,
                },
                line = err.next_line(), if !err_done => match line? {
                    Some(l) => on_line(l),
                    None => err_done = true,
                },
            }
        }
        let status = child.wait().await?;
        if !status.success() {
            bail!("docker compose {} failed ({status})", args.join(" "));
        }
        Ok(())
    }

    pub async fn ps(&self) -> anyhow::Result<Vec<ServiceStatus>> {
        let mut args = self.base_args();
        args.extend([
            "ps".into(),
            "--all".into(),
            "--format".into(),
            "json".into(),
        ]);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        Ok(parse_ps(&output(&refs).await?))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ServiceStatus {
    #[serde(rename = "Service")]
    pub service: String,
    #[serde(rename = "State")]
    pub state: String,
    #[serde(rename = "Health", default)]
    pub health: String,
    #[serde(rename = "ExitCode", default)]
    pub exit_code: i64,
}

impl ServiceStatus {
    /// Running, and healthy when the service has a healthcheck at all.
    pub fn is_ready(&self) -> bool {
        self.state == "running" && (self.health.is_empty() || self.health == "healthy")
    }

    pub fn has_failed(&self) -> bool {
        self.state == "exited" || self.state == "dead" || self.health == "unhealthy"
    }
}

// Compose prints one JSON object per line; older releases printed a single array.
pub fn parse_ps(text: &str) -> Vec<ServiceStatus> {
    let text = text.trim();
    if text.starts_with('[') {
        return serde_json::from_str(text).unwrap_or_default();
    }
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

#[derive(Serialize, Debug, Default)]
pub struct FolderCheck {
    pub ok: bool,
    pub entries: usize,
    pub sample: Vec<String>,
    pub writable: bool,
    pub error: Option<String>,
}

/// Proves a host path is visible from a container, the thing that matters (on Docker Desktop
/// that includes its file-sharing settings). A bind *mount*, unlike `-v`, fails on a missing
/// path instead of quietly creating it as root.
pub async fn check_folder(path: &str) -> FolderCheck {
    let mount = format!("type=bind,src={path},dst=/p");
    let listed = output(&[
        "run",
        "--rm",
        "--network",
        "none",
        "--mount",
        &format!("{mount},readonly"),
        PROBE_IMAGE,
        "sh",
        "-c",
        "test -d /p || exit 3; ls -A /p",
    ])
    .await;
    let names = match listed {
        Ok(out) => out.lines().map(str::to_string).collect::<Vec<_>>(),
        Err(e) => {
            let msg = e.to_string();
            let error = if msg.contains("does not exist") || msg.contains("not found") {
                "That folder doesn't exist on this computer.".to_string()
            } else if msg.contains("exit status 3") || msg.contains("not a directory") {
                "That's a file, not a folder.".to_string()
            } else if msg.contains("mounts denied") || msg.contains("is not shared") {
                "Docker isn't allowed to see that folder. Add it under Docker Desktop → Settings → Resources → File sharing.".to_string()
            } else {
                msg
            };
            return FolderCheck {
                error: Some(error),
                ..Default::default()
            };
        }
    };
    let writable = output(&[
        "run",
        "--rm",
        "--network",
        "none",
        "--mount",
        &mount,
        PROBE_IMAGE,
        "sh",
        "-c",
        "touch /p/.instakob-write-test && rm /p/.instakob-write-test",
    ])
    .await
    .is_ok();
    FolderCheck {
        ok: true,
        entries: names.len(),
        sample: names
            .into_iter()
            .filter(|n| !n.starts_with('.'))
            .take(6)
            .collect(),
        writable,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps_parses_both_output_shapes() {
        let ndjson = r#"{"Service":"api","State":"running","Health":"starting","ExitCode":0}
{"Service":"web","State":"running","Health":"","ExitCode":0}"#;
        let array = r#"[{"Service":"db","State":"exited","Health":"","ExitCode":1}]"#;
        let a = parse_ps(ndjson);
        assert_eq!(a.len(), 2);
        assert!(!a[0].is_ready());
        assert!(a[1].is_ready());
        let b = parse_ps(array);
        assert!(b[0].has_failed());
        assert!(parse_ps("").is_empty());
    }
}
