use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const STATE_FILE: &str = "instakob.json";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Setup {
    AllInOne,
    MediaOnly,
}

impl Setup {
    pub fn runs_kobload(self) -> bool {
        matches!(self, Setup::AllInOne)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum MediaKind {
    Movies,
    Tv,
    Sports,
    Books,
    Audiobooks,
}

impl MediaKind {
    pub fn slug(self) -> &'static str {
        match self {
            MediaKind::Movies => "movies",
            MediaKind::Tv => "tv",
            MediaKind::Sports => "sports",
            MediaKind::Books => "books",
            MediaKind::Audiobooks => "audiobooks",
        }
    }
}

/// The parts of Kobbler that can be switched off, by the ids its `disabled_sections` takes.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Movies,
    Tv,
    Sports,
    Livetv,
    Iptv,
    Audiobooks,
    Books,
}

impl Section {
    const ALL: [Section; 7] = [
        Section::Movies,
        Section::Tv,
        Section::Sports,
        Section::Livetv,
        Section::Iptv,
        Section::Audiobooks,
        Section::Books,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Section::Movies => "movies",
            Section::Tv => "tv",
            Section::Sports => "sports",
            Section::Livetv => "livetv",
            Section::Iptv => "iptv",
            Section::Audiobooks => "audiobooks",
            Section::Books => "books",
        }
    }

    pub fn parse(id: &str) -> Option<Section> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Folder {
    pub kind: MediaKind,
    pub host_path: String,
    #[serde(default)]
    pub read_only: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum HwAccel {
    #[default]
    None,
    Dri,
    Nvidia,
}

/// What Kobload can use beside its download client. Left out by default: each is another
/// download, and the engines need an account of the user's own.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(default)]
pub struct KobloadExtras {
    pub browser_checks: bool,
    pub usenet: bool,
    pub torrents: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Admin {
    pub name: String,
    pub email: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ports {
    pub web: u16,
    pub api: u16,
    pub kobo_proxy: u16,
    pub kobload_web: u16,
    pub kobload_api: u16,
}

impl Default for Ports {
    fn default() -> Self {
        Ports {
            web: 5173,
            api: 6766,
            kobo_proxy: 6767,
            kobload_web: 5174,
            kobload_api: 7080,
        }
    }
}

impl Ports {
    pub fn in_use_by(&self, setup: Setup) -> Vec<u16> {
        let mut ports = vec![self.web, self.api, self.kobo_proxy];
        if setup.runs_kobload() {
            ports.extend([self.kobload_web, self.kobload_api]);
        }
        ports
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Images {
    pub registry: String,
    pub kobbler_tag: String,
    pub kobload_tag: String,
}

impl Default for Images {
    fn default() -> Self {
        Images {
            registry: "ghcr.io/kobbler-media".into(),
            kobbler_tag: option_env!("INSTAKOB_KOBBLER_TAG")
                .unwrap_or("latest")
                .into(),
            kobload_tag: option_env!("INSTAKOB_KOBLOAD_TAG")
                .unwrap_or("latest")
                .into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct InstallState {
    pub setup: Setup,
    pub admin: Admin,
    pub folders: Vec<Folder>,
    /// Where kobload's download client leaves finished files; empty means `<dir>/downloads`.
    #[serde(default)]
    pub downloads_dir: String,
    #[serde(default)]
    pub hw_accel: HwAccel,
    #[serde(default)]
    pub kobload_extras: KobloadExtras,
    #[serde(default)]
    pub ports: Ports,
    #[serde(default)]
    pub images: Images,
    pub timezone: String,
    /// The LAN address other devices use to reach this box.
    pub host_ip: String,
    /// The address people open Kobbler at, such as a domain behind their own proxy. Blank means
    /// this computer's LAN address.
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub launched: bool,
}

impl InstallState {
    pub fn fresh(host_ip: String, timezone: String) -> Self {
        InstallState {
            setup: Setup::AllInOne,
            admin: Admin {
                name: String::new(),
                email: "admin@localhost".into(),
            },
            folders: Vec::new(),
            downloads_dir: String::new(),
            hw_accel: HwAccel::None,
            kobload_extras: KobloadExtras::default(),
            ports: Ports::default(),
            images: Images::default(),
            timezone,
            host_ip,
            address: String::new(),
            launched: false,
        }
    }

    /// None without Kobload, whatever was picked before.
    pub fn extras(&self) -> KobloadExtras {
        if self.setup.runs_kobload() {
            self.kobload_extras
        } else {
            KobloadExtras::default()
        }
    }

    pub fn downloads_dir(&self, install_dir: &Path) -> PathBuf {
        if self.downloads_dir.trim().is_empty() {
            install_dir.join("downloads")
        } else {
            PathBuf::from(self.downloads_dir.trim())
        }
    }

    /// Container path for each folder: `/media/movies`, then `/media/movies-2` for a second
    /// movies folder. Kobbler's media roots are created against these paths, so they must stay
    /// stable across re-runs for the same folder list.
    pub fn mounts(&self) -> Vec<(&Folder, String)> {
        let mut seen: Vec<MediaKind> = Vec::new();
        self.folders
            .iter()
            .map(|f| {
                let n = seen.iter().filter(|k| **k == f.kind).count();
                seen.push(f.kind);
                let target = if n == 0 {
                    format!("/media/{}", f.kind.slug())
                } else {
                    format!("/media/{}-{}", f.kind.slug(), n + 1)
                };
                (f, target)
            })
            .collect()
    }

    pub fn kobbler_url(&self) -> String {
        let chosen = self.address.trim().trim_end_matches('/');
        if !chosen.is_empty() {
            return chosen.to_string();
        }
        let host = if self.host_ip.is_empty() {
            "localhost"
        } else {
            &self.host_ip
        };
        format!("http://{host}:{}", self.ports.web)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.admin.email.trim().is_empty() {
            return Err("An email (or any login name) is needed for the admin account.".into());
        }
        for f in &self.folders {
            if !is_absolute(&f.host_path) {
                return Err(format!(
                    "\"{}\" isn't a full path. Use one that starts with / (or a drive letter on Windows).",
                    f.host_path
                ));
            }
        }
        let address = self.address.trim();
        if !address.is_empty() {
            let host = address
                .strip_prefix("https://")
                .or_else(|| address.strip_prefix("http://"))
                .map(|rest| rest.split('/').next().unwrap_or_default());
            if host.is_none_or(str::is_empty) || address.contains(char::is_whitespace) {
                return Err(
                    "The address needs to look like https://kobbler.example.com (http or https, then the name)."
                        .into(),
                );
            }
        }
        if !self.downloads_dir.trim().is_empty() && !is_absolute(&self.downloads_dir) {
            return Err("The downloads folder needs a full path.".into());
        }
        let mut ports = self.ports.in_use_by(self.setup);
        ports.sort_unstable();
        if ports.windows(2).any(|w| w[0] == w[1]) {
            return Err("Two services can't share a port.".into());
        }
        if ports.contains(&0) {
            return Err("Port 0 isn't a usable port.".into());
        }
        Ok(())
    }
}

fn is_absolute(p: &str) -> bool {
    let p = p.trim();
    p.starts_with('/')
        || (p.len() > 2 && p.as_bytes()[1] == b':' && p.as_bytes()[0].is_ascii_alphabetic())
}

pub fn load(dir: &Path) -> anyhow::Result<Option<InstallState>> {
    let path = dir.join(STATE_FILE);
    match std::fs::read_to_string(&path) {
        Ok(s) => Ok(Some(serde_json::from_str(&s)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn save(dir: &Path, state: &InstallState) -> anyhow::Result<()> {
    let tmp = dir.join(format!("{STATE_FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_string_pretty(state)? + "\n")?;
    std::fs::rename(tmp, dir.join(STATE_FILE))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(kind: MediaKind, path: &str) -> Folder {
        Folder {
            kind,
            host_path: path.into(),
            read_only: false,
        }
    }

    #[test]
    fn second_folder_of_a_kind_gets_a_numbered_mount() {
        let mut s = InstallState::fresh("10.1.1.1".into(), "UTC".into());
        s.folders = vec![
            folder(MediaKind::Movies, "/a"),
            folder(MediaKind::Tv, "/b"),
            folder(MediaKind::Movies, "/c"),
        ];
        let targets: Vec<String> = s.mounts().into_iter().map(|(_, t)| t).collect();
        assert_eq!(targets, ["/media/movies", "/media/tv", "/media/movies-2"]);
    }

    #[test]
    fn validation_rejects_bad_answers() {
        let base = InstallState::fresh("10.1.1.1".into(), "UTC".into());
        type Change = Box<dyn Fn(&mut InstallState)>;
        let cases: Vec<(&str, Change)> = vec![
            ("blank email", Box::new(|s| s.admin.email = " ".into())),
            (
                "relative folder",
                Box::new(|s| s.folders = vec![folder(MediaKind::Tv, "media/tv")]),
            ),
            (
                "relative downloads",
                Box::new(|s| s.downloads_dir = "dl".into()),
            ),
            (
                "address without a scheme",
                Box::new(|s| s.address = "kobbler.home".into()),
            ),
            (
                "address without a host",
                Box::new(|s| s.address = "https://".into()),
            ),
            (
                "address with a space",
                Box::new(|s| s.address = "https://my kobbler".into()),
            ),
            (
                "port clash",
                Box::new(|s| s.ports.kobload_web = s.ports.web),
            ),
        ];
        for (name, change) in cases {
            let mut s = base.clone();
            change(&mut s);
            assert!(s.validate().is_err(), "{name} should fail");
        }
        assert!(base.validate().is_ok());
    }

    #[test]
    fn kobbler_url_is_the_chosen_address_or_the_lan_one() {
        let mut s = InstallState::fresh("10.1.1.1".into(), "UTC".into());
        assert_eq!(s.kobbler_url(), "http://10.1.1.1:5173");
        s.host_ip.clear();
        assert_eq!(s.kobbler_url(), "http://localhost:5173");
        s.address = " https://kobbler.home.example/ ".into();
        assert_eq!(s.kobbler_url(), "https://kobbler.home.example");
        assert!(s.validate().is_ok());
    }

    #[test]
    fn kobload_port_clash_is_fine_without_kobload() {
        let mut s = InstallState::fresh("10.1.1.1".into(), "UTC".into());
        s.setup = Setup::MediaOnly;
        s.ports.kobload_web = s.ports.web;
        assert!(s.validate().is_ok());
    }

    #[test]
    fn windows_drive_paths_are_absolute() {
        assert!(is_absolute("D:\\Media"));
        assert!(is_absolute("/srv/media"));
        assert!(!is_absolute("Media"));
    }

    #[test]
    fn state_round_trips_through_disk() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path()).unwrap().is_none());
        let s = InstallState::fresh("10.1.1.1".into(), "Europe/London".into());
        save(dir.path(), &s).unwrap();
        assert_eq!(load(dir.path()).unwrap(), Some(s));
    }
}
