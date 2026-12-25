use std::{
    fs, io,
    path::{Path, PathBuf},
};

use directories::{BaseDirs, ProjectDirs};
use serde::Deserialize;

const TEMPLATE: &str = "\
# Terminal Garden settings

# Git repositories that feed your garden. Your commits give every plant extra
# growth, and committing several days in a row unlocks rare species.
# The garden only reads them, and nothing leaves your computer.
#
# Example:
#   repos = ['~/Projects/my-app', '~/Projects/website']
repos = []

# Only your own commits count. They are recognized by the user.email of each
# repository. If you have used other addresses too, list all of them here:
#   emails = ['me@example.com', 'me@work.example']
";

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub repos: Vec<PathBuf>,
    #[serde(default)]
    pub emails: Vec<String>,
}

pub fn default_path() -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", "terminal-garden")
        .ok_or_else(|| io::Error::other("could not find your home folder"))?;
    Ok(dirs.config_dir().join("config.toml"))
}

/// Reads the settings. If there are none yet, creates a file that explains them.
pub fn load_or_create(path: &Path) -> io::Result<Config> {
    let describe =
        |error: String| io::Error::other(format!("problem with {}: {error}", path.display()));
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|error| describe(error.to_string())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder).map_err(|error| describe(error.to_string()))?;
            }
            fs::write(path, TEMPLATE).map_err(|error| describe(error.to_string()))?;
            Ok(Config::default())
        }
        Err(error) => Err(describe(error.to_string())),
    }
}

/// Replaces a leading `~` with the home folder.
pub fn expand_home(path: &Path) -> PathBuf {
    match (path.strip_prefix("~"), BaseDirs::new()) {
        (Ok(rest), Some(dirs)) => dirs.home_dir().join(rest),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestFolder;

    #[test]
    fn creates_a_template_once_and_never_overwrites_it() {
        let folder = TestFolder::new("config");
        let path = folder.0.join("nested").join("config.toml");
        assert_eq!(load_or_create(&path).unwrap(), Config::default());
        assert_eq!(fs::read_to_string(&path).unwrap(), TEMPLATE);
        assert_eq!(load_or_create(&path).unwrap(), Config::default());

        fs::write(&path, "repos = ['~/a', '/b']\nemails = ['me@x.y']").unwrap();
        let config = load_or_create(&path).unwrap();
        assert_eq!(config.repos, [PathBuf::from("~/a"), PathBuf::from("/b")]);
        assert_eq!(config.emails, ["me@x.y"]);
    }

    #[test]
    fn mistakes_are_reported_with_the_file_name() {
        let folder = TestFolder::new("bad-config");
        fs::create_dir_all(&folder.0).unwrap();
        let path = folder.0.join("config.toml");
        for text in ["repos = [", "repo = ['typo']", "repos = 5"] {
            fs::write(&path, text).unwrap();
            let error = load_or_create(&path).unwrap_err().to_string();
            assert!(error.contains("config.toml"), "{error}");
        }
    }

    #[test]
    fn only_a_leading_tilde_means_home() {
        let expanded = expand_home(Path::new("~/code"));
        assert!(expanded.ends_with("code") && !expanded.starts_with("~"));
        assert_eq!(expand_home(Path::new("/a/~b")), PathBuf::from("/a/~b"));
    }
}
