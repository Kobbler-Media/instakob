use std::path::{Path, PathBuf};

/// Everything setup wrote into the install folder. Media and download folders are never
/// touched, even when they sit inside it.
pub fn remove_install_files(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_ours(&name) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
        removed.push(path);
    }
    Ok(removed)
}

fn is_ours(name: &str) -> bool {
    let env_backup = name
        .strip_prefix(".env.")
        .is_some_and(|stamp| !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit()));
    env_backup
        || matches!(
            name,
            "compose.yml"
                | ".env"
                | "config"
                | "engines"
                | "instakob"
                | "instakob.json"
                | "instakob.json.tmp"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_setup_files_and_leaves_media_and_downloads() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        for f in [
            "compose.yml",
            ".env",
            ".env.1734500000",
            "instakob.json",
            "instakob",
            "config/kobbler.toml",
            "engines/usenet/servers.json",
            "media/movies/a.mkv",
            "downloads/b.mkv",
            "notes.txt",
            ".env.example",
        ] {
            let p = d.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        }
        let mut removed: Vec<String> = remove_install_files(d)
            .unwrap()
            .iter()
            .map(|p| p.strip_prefix(d).unwrap().display().to_string())
            .collect();
        removed.sort();
        assert_eq!(
            removed,
            [
                ".env",
                ".env.1734500000",
                "compose.yml",
                "config",
                "engines",
                "instakob",
                "instakob.json"
            ]
        );
        for kept in [
            "media/movies/a.mkv",
            "downloads/b.mkv",
            "notes.txt",
            ".env.example",
        ] {
            assert!(d.join(kept).exists(), "{kept} should stay");
        }
    }

    #[test]
    fn a_second_run_finds_nothing_to_remove() {
        let dir = tempfile::tempdir().unwrap();
        assert!(remove_install_files(dir.path()).unwrap().is_empty());
    }
}
