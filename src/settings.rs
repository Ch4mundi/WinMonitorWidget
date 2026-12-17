//! What the widget remembers: `%APPDATA%\WinMonitorWidget\settings.json`.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use serde::{Deserialize, Serialize};

/// A field that is missing in the file gets its default value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub always_on_top: bool,
    /// `None` until the widget was open once.
    pub position: Option<Position>,
}

/// The top left corner of the visible window in physical pixels. Negative on a monitor left of
/// or above the primary one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Settings {
    /// Reads the file. If it is missing or broken, the widget starts with default settings.
    pub fn load() -> Self {
        file().map(|path| read(&path)).unwrap_or_default()
    }

    /// Writes the file. If that fails, the widget works on and only forgets the change.
    pub fn save(&self) {
        let result = match file() {
            Some(path) => write(&path, self),
            None => Err(io::Error::other("APPDATA is not set")),
        };
        if let Err(error) = result {
            eprintln!("Cannot save the settings: {error}");
        }
    }
}

fn file() -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os("APPDATA")?);
    Some(folder.join("WinMonitorWidget").join("settings.json"))
}

fn read(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    serde_json::from_str(&text)
        .inspect_err(|error| eprintln!("Ignoring {}: {error}", path.display()))
        .unwrap_or_default()
}

/// Writes a second file and puts it in place of the first, so a crash cannot leave half a file.
fn write(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new");
    fs::write(&new, serde_json::to_string_pretty(settings)?)?;
    fs::rename(&new, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own for each test, deleted at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let name = format!("WinMonitorWidget-{}-{test}", std::process::id());
            Self(env::temp_dir().join(name))
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn settings_survive_a_restart() {
        let folder = Folder::new("restart");
        let mut settings = Settings {
            always_on_top: true,
            position: Some(Position { x: -1500, y: 12 }),
        };
        write(&folder.file(), &settings).unwrap();
        assert_eq!(read(&folder.file()), settings);

        // Over an existing file
        settings.always_on_top = false;
        write(&folder.file(), &settings).unwrap();
        assert_eq!(read(&folder.file()), settings);
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn a_missing_file_gives_default_settings() {
        let folder = Folder::new("missing");
        assert_eq!(read(&folder.file()), Settings::default());
    }

    #[test]
    fn a_broken_file_gives_default_settings() {
        let folder = Folder::new("broken");
        fs::create_dir_all(&folder.0).unwrap();
        for text in ["", "{\"always_on_top\": tr", "[]", "{\"position\": 7}"] {
            fs::write(folder.file(), text).unwrap();
            assert_eq!(read(&folder.file()), Settings::default(), "{text}");
        }
    }

    #[test]
    fn missing_and_unknown_fields_do_not_matter() {
        let folder = Folder::new("fields");
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.file(), r#"{"always_on_top": true, "color": "red"}"#).unwrap();
        let expected = Settings {
            always_on_top: true,
            position: None,
        };
        assert_eq!(read(&folder.file()), expected);
    }
}
