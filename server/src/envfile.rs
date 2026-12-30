use std::path::Path;

use rand::RngExt;

/// The stack's `.env`: generated secrets plus a few values compose interpolates. Order is kept
/// so a re-render diffs cleanly against the previous file.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct EnvFile {
    entries: Vec<(String, String)>,
}

pub const SECRETS: [&str; 10] = [
    "NATS_TOKEN",
    "MEILI_MASTER_KEY",
    "POSTGRES_PASSWORD",
    "KOBLOAD_POSTGRES_PASSWORD",
    "KOBLOAD_API_KEY",
    "USENET_CONTROL_KEY",
    "USENET_STREAM_SECRET",
    "USENET_METRICS_KEY",
    "TORRENT_CONTROL_KEY",
    "TORRENT_STREAM_SECRET",
];

impl EnvFile {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(s) => Ok(Self::parse(&s)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn parse(text: &str) -> Self {
        let entries = text
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    return None;
                }
                let (k, v) = line.split_once('=')?;
                Some((k.trim().to_string(), unquote(v.trim())))
            })
            .collect();
        EnvFile { entries }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        match self.entries.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key.to_string(), value)),
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.entries.retain(|(k, _)| k != key);
    }

    /// Fills in any missing secret and never touches one that exists: Postgres only reads its
    /// password on first init, so regenerating one would lock the app out of its own database.
    pub fn ensure_secrets(&mut self) {
        for key in SECRETS {
            if self.get(key).is_none_or(str::is_empty) {
                self.set(key, random_hex());
            }
        }
    }

    pub fn render(&self) -> String {
        let mut out = String::from(
            "# Written by instakob. Secrets here are the only copy: back this file up.\n",
        );
        for (k, v) in &self.entries {
            out.push_str(k);
            out.push('=');
            out.push_str(&quote(v));
            out.push('\n');
        }
        out
    }

    pub fn write(&self, path: &Path) -> anyhow::Result<()> {
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.render())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(tmp, path)?;
        Ok(())
    }
}

pub fn random_hex() -> String {
    let bytes: [u8; 32] = rand::rng().random();
    hex::encode(bytes)
}

// Compose reads single-quoted .env values literally (no ${} interpolation), so anything a user
// typed (a password with a $ in it) survives intact. A value holding a single quote falls back to
// double quotes, where compose wants \\, \" and $$ escaped.
fn quote(v: &str) -> String {
    if v.chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_.@/:+".contains(c))
    {
        v.to_string()
    } else if !v.contains('\'') {
        format!("'{v}'")
    } else {
        let escaped = v
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('$', "$$");
        format!("\"{escaped}\"")
    }
}

fn unquote(v: &str) -> String {
    if v.len() >= 2 && v.starts_with('\'') && v.ends_with('\'') {
        v[1..v.len() - 1].to_string()
    } else if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        v[1..v.len() - 1]
            .replace("$$", "$")
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_secrets_survive_and_missing_ones_appear() {
        let mut env = EnvFile::parse("POSTGRES_PASSWORD=keepme\nTZ=UTC\n");
        env.ensure_secrets();
        assert_eq!(env.get("POSTGRES_PASSWORD"), Some("keepme"));
        for key in SECRETS {
            assert!(env.get(key).is_some_and(|v| !v.is_empty()), "{key}");
        }
        assert_eq!(env.get("NATS_TOKEN").unwrap().len(), 64);
    }

    #[test]
    fn awkward_values_round_trip() {
        for value in [
            "plain",
            "with space",
            "d$ollar{x}",
            "it's",
            "q\"uo'te$\\",
            "",
        ] {
            let mut env = EnvFile::default();
            env.set("ADMIN_PASSWORD", value);
            let back = EnvFile::parse(&env.render());
            assert_eq!(back.get("ADMIN_PASSWORD"), Some(value), "{value}");
        }
    }

    #[test]
    fn set_replaces_in_place_and_remove_drops() {
        let mut env = EnvFile::parse("A=1\nB=2\n");
        env.set("A", "3");
        env.remove("B");
        assert_eq!(env.render().lines().skip(1).collect::<Vec<_>>(), ["A=3"]);
    }
}
