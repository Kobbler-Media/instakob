use std::path::Path;

use toml_edit::{DocumentMut, value};

/// Sets kobbler's `public_url`, keeping the rest of the file as it is: the Settings UI owns
/// that file too. Returns whether anything changed.
pub fn set_public_url(path: &Path, url: &str) -> anyhow::Result<bool> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    let mut doc: DocumentMut = text.parse()?;
    if doc.get("public_url").and_then(|v| v.as_str()) == Some(url) {
        return Ok(false);
    }
    doc["public_url"] = value(url);
    std::fs::write(path, doc.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_the_file_when_kobbler_has_not_yet() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kobbler.toml");
        assert!(set_public_url(&path, "http://10.1.1.1:5173").unwrap());
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "public_url = \"http://10.1.1.1:5173\"\n"
        );
    }

    #[test]
    fn keeps_other_settings_and_comments() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kobbler.toml");
        let before = "# my notes\npublic_url = \"http://old\"\nkobo_mode = \"proxy\"\n\n[tmdb]\napi_key = \"abc\"\n";
        std::fs::write(&path, before).unwrap();
        assert!(set_public_url(&path, "https://kobbler.example").unwrap());
        let after = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            after,
            before.replace("http://old", "https://kobbler.example")
        );
        assert!(!set_public_url(&path, "https://kobbler.example").unwrap());
    }

    #[test]
    fn a_new_key_lands_above_the_tables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kobbler.toml");
        std::fs::write(&path, "[tmdb]\napi_key = \"abc\"\n").unwrap();
        set_public_url(&path, "https://k.example").unwrap();
        let doc: toml_edit::DocumentMut = std::fs::read_to_string(&path).unwrap().parse().unwrap();
        assert_eq!(doc["public_url"].as_str(), Some("https://k.example"));
        assert_eq!(doc["tmdb"]["api_key"].as_str(), Some("abc"));
    }
}
