use std::path::Path;

use toml_edit::{Array, DocumentMut, value};

use crate::state::Section;

fn read(path: &Path) -> anyhow::Result<DocumentMut> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t.parse()?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(DocumentMut::new()),
        Err(e) => Err(e.into()),
    }
}

/// The sections Kobbler has switched off for everyone, or `None` where the file doesn't say.
/// Names this installer doesn't know are left out.
pub fn disabled_sections(path: &Path) -> anyhow::Result<Option<Vec<Section>>> {
    Ok(sections_in(&read(path)?))
}

fn sections_in(doc: &DocumentMut) -> Option<Vec<Section>> {
    let ids = doc.get("disabled_sections")?.as_array()?;
    Some(
        ids.iter()
            .filter_map(|v| Section::parse(v.as_str()?))
            .collect(),
    )
}

/// Sets the keys setup is asked about and keeps the rest of the file as it is: the Settings UI
/// owns that file too. `off` is `None` when the choice of sections wasn't changed. Returns
/// whether anything was written.
pub fn apply(path: &Path, url: &str, off: Option<&[Section]>) -> anyhow::Result<bool> {
    let mut doc = read(path)?;
    let mut changed = false;
    if doc.get("public_url").and_then(|v| v.as_str()) != Some(url) {
        doc["public_url"] = value(url);
        changed = true;
    }
    if let Some(off) = off
        && sections_in(&doc).as_deref() != Some(off)
    {
        doc["disabled_sections"] = value(off.iter().map(|s| s.id()).collect::<Array>());
        changed = true;
    }
    if changed {
        std::fs::write(path, doc.to_string())?;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kobbler.toml");
        if !text.is_empty() {
            std::fs::write(&path, text).unwrap();
        }
        (dir, path)
    }

    fn text(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn creates_the_file_when_kobbler_has_not_yet() {
        let (_dir, path) = file("");
        let off = [Section::Books, Section::Iptv];
        assert!(apply(&path, "http://10.1.1.1:5173", Some(&off)).unwrap());
        assert_eq!(
            text(&path),
            "public_url = \"http://10.1.1.1:5173\"\ndisabled_sections = [\"books\", \"iptv\"]\n"
        );
        assert_eq!(disabled_sections(&path).unwrap(), Some(off.to_vec()));
    }

    #[test]
    fn changes_only_its_own_keys_and_only_when_they_differ() {
        let before = "# my notes\npublic_url = \"http://old\"\nkobo_mode = \"proxy\"\n\n[tmdb]\napi_key = \"abc\"\n";
        let (_dir, path) = file(before);
        assert!(apply(&path, "https://kobbler.example", None).unwrap());
        assert_eq!(
            text(&path),
            before.replace("http://old", "https://kobbler.example")
        );
        assert!(!apply(&path, "https://kobbler.example", None).unwrap());
    }

    #[test]
    fn sections_changed_in_settings_stay_unless_the_wizard_changes_them() {
        let (_dir, path) = file("public_url = \"u\"\ndisabled_sections = [\"sports\"]\n");
        assert!(!apply(&path, "u", None).unwrap());
        assert!(!apply(&path, "u", Some(&[Section::Sports])).unwrap());
        assert!(apply(&path, "u", Some(&[])).unwrap());
        assert_eq!(disabled_sections(&path).unwrap(), Some(vec![]));
    }

    #[test]
    fn reads_what_the_file_says() {
        for (content, want) in [
            ("", None),
            ("kobo_mode = \"proxy\"\n", None),
            ("disabled_sections = []\n", Some(vec![])),
            (
                "disabled_sections = [\"tv\", \"radio\"]\n",
                Some(vec![Section::Tv]),
            ),
        ] {
            let (_dir, path) = file(content);
            assert_eq!(disabled_sections(&path).unwrap(), want, "{content:?}");
        }
    }

    #[test]
    fn new_keys_land_above_the_tables() {
        let (_dir, path) = file("[tmdb]\napi_key = \"abc\"\n");
        apply(&path, "https://k.example", Some(&[Section::Livetv])).unwrap();
        let doc: DocumentMut = text(&path).parse().unwrap();
        assert_eq!(doc["public_url"].as_str(), Some("https://k.example"));
        assert_eq!(doc["disabled_sections"].as_array().unwrap().len(), 1);
        assert_eq!(doc["tmdb"]["api_key"].as_str(), Some("abc"));
    }
}
