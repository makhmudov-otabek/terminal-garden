use std::{
    fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;

use crate::garden::Garden;

/// The save location for this system. Sped-up gardens get their own file,
/// so testing never touches the real garden.
pub fn default_path(sped_up: bool) -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", "terminal-garden")
        .ok_or_else(|| io::Error::other("could not find your home folder"))?;
    let name = if sped_up {
        "garden-test.json"
    } else {
        "garden.json"
    };
    Ok(dirs.data_dir().join(name))
}

/// Returns `None` if there is no save yet. A damaged save is an error, so it
/// is never silently replaced with a new garden.
pub fn load(path: &Path) -> io::Result<Option<Garden>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(describe("could not read", path, error)),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| describe("could not understand", path, error.into()))
}

pub fn save(path: &Path, garden: &Garden) -> io::Result<()> {
    write(path, garden).map_err(|error| describe("could not save", path, error))
}

fn write(path: &Path, garden: &Garden) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // Write a second file and swap it in, so a crash can't leave half a save.
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_string_pretty(garden)?)?;
    fs::rename(&temporary, path)
}

fn describe(action: &str, path: &Path, error: io::Error) -> io::Error {
    io::Error::new(
        error.kind(),
        format!("{action} {}: {error}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    /// A folder unique to one test, removed when the test ends.
    struct TestFolder(PathBuf);

    impl TestFolder {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            Self(std::env::temp_dir().join(format!("terminal-garden-{name}-{id}")))
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_save_is_not_an_error() {
        let folder = TestFolder::new("missing");
        assert!(load(&folder.0.join("garden.json")).unwrap().is_none());
    }

    #[test]
    fn save_and_load_round_trip_and_overwrite() {
        let folder = TestFolder::new("round-trip");
        let path = folder.0.join("nested").join("garden.json");
        let mut garden = Garden::new(u64::MAX, Utc::now());
        save(&path, &garden).unwrap();
        garden.spots[0] = garden.spots[3].take();
        save(&path, &garden).unwrap();
        assert_eq!(load(&path).unwrap(), Some(garden));
    }

    #[test]
    fn damaged_save_is_reported_and_kept() {
        let folder = TestFolder::new("damaged");
        fs::create_dir_all(&folder.0).unwrap();
        let path = folder.0.join("garden.json");
        fs::write(&path, "{ not json").unwrap();
        assert!(load(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");
    }
}
