//! Per-app settings at `~/Library/Application Support/<App>/settings.json`.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    Auto,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Original,
    Ko,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub crewboard_url: String,
    pub appearance: Appearance,
    pub lang: Lang,
    pub last_doc: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            crewboard_url: crate::api::DEFAULT_BASE.into(),
            appearance: Appearance::Auto,
            lang: Lang::Original,
            last_doc: None,
        }
    }
}

/// `~/Library/Application Support/<app>/settings.json`.
pub fn default_path(app: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library/Application Support")
            .join(app)
            .join("settings.json"),
    )
}

impl Settings {
    /// Load, or defaults when the file is missing. A corrupt file is kept aside
    /// as `settings.json.corrupt` and defaults are returned.
    pub fn load(path: &Path) -> Self {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                log::warn!("settings unreadable ({e}); keeping a copy and using defaults");
                let _kept = fs::rename(path, path.with_extension("json.corrupt"));
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// Save atomically (write a sibling, then rename).
    ///
    /// # Errors
    /// The I/O error from creating the folder, writing or renaming.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.saving");
        fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(io::Error::other)?,
        )?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "native-core-settings-{name}-{}",
            std::process::id()
        ));
        let _fresh = fs::remove_dir_all(&dir);
        dir.join("settings.json")
    }

    #[test]
    fn round_trips_and_defaults() {
        let path = scratch("rt");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings {
            lang: Lang::Ko,
            appearance: Appearance::Dark,
            last_doc: Some("doc-1".into()),
            ..Settings::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
    }

    #[test]
    fn corrupt_file_is_kept_aside() {
        let path = scratch("bad");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"{not json").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        assert!(path.with_extension("json.corrupt").exists());
    }
}
