//! Where the game keeps its save files.
//!
//! `std` only: the user-data directory comes from the environment variables each
//! platform already defines, so no extra crate is needed.
//!
//! - Windows: `%APPDATA%\rustplatypus`
//! - macOS: `~/Library/Application Support/rustplatypus`
//! - Linux and other Unix: `$XDG_DATA_HOME/rustplatypus`, else
//!   `~/.local/share/rustplatypus`
//!
//! When none of those variables is set the working directory is used instead, so
//! a save always has somewhere to go and the game never fails to start.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Folder the game creates inside the user-data directory.
pub const APP_FOLDER: &str = "rustplatypus";

/// Reads an environment variable, treating an empty value as unset.
fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// User-data folder for `os`, built from the values that platform uses.
///
/// Split out from [`data_dir`] so the rules can be tested without touching the
/// process environment.
pub fn data_root(
    os: &str,
    appdata: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    let folder = |base: &str| {
        let base = base.trim();
        if base.is_empty() {
            None
        } else {
            Some(Path::new(base).join(APP_FOLDER))
        }
    };

    match os {
        "windows" => folder(appdata?),
        "macos" => Some(
            Path::new(home?)
                .join("Library")
                .join("Application Support")
                .join(APP_FOLDER),
        ),
        _ => match folder(xdg_data_home.unwrap_or_default()) {
            Some(path) => Some(path),
            None => Some(
                Path::new(home?)
                    .join(".local")
                    .join("share")
                    .join(APP_FOLDER),
            ),
        },
    }
}

/// Directory the game writes its saves to, created on first use.
///
/// Falls back to the working directory when the platform variables are missing.
pub fn data_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();

    DIR.get_or_init(|| {
        let root = data_root(
            std::env::consts::OS,
            var("APPDATA").as_deref(),
            var("XDG_DATA_HOME").as_deref(),
            var("HOME").as_deref(),
        )
        .unwrap_or_else(|| {
            log::warn!("no user-data directory found; saves go to the working directory");
            PathBuf::from(".")
        });

        if let Err(error) = fs::create_dir_all(&root) {
            log::warn!("could not create {}: {error}", root.display());
        }
        root
    })
    .clone()
}

/// Full path of save file `name`, after migrating an old copy once.
pub fn data_file(name: &str) -> PathBuf {
    let path = data_dir().join(name);
    migrate_legacy(name, &path);
    path
}

/// Copies a save left in the working directory by an older build into `path`.
///
/// The old file is kept: only a copy is written, so nothing is lost if the user
/// downgrades. Runs once, because the target then exists.
fn migrate_legacy(name: &str, path: &Path) {
    if path.exists() {
        return;
    }

    let legacy = Path::new(name);
    if !legacy.is_file() {
        return;
    }

    match fs::copy(legacy, path) {
        Ok(_) => log::info!("copied the old save {name} to {}", path.display()),
        Err(error) => log::warn!("could not copy the old save {name}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{APP_FOLDER, data_root};
    use std::path::Path;

    #[test]
    fn windows_uses_appdata() {
        let root = data_root("windows", Some("/appdata"), None, Some("/home/me"));

        assert_eq!(root, Some(Path::new("/appdata").join(APP_FOLDER)));
    }

    #[test]
    fn macos_uses_application_support() {
        let root = data_root("macos", None, None, Some("/Users/me"));

        assert_eq!(
            root,
            Some(
                Path::new("/Users/me")
                    .join("Library")
                    .join("Application Support")
                    .join(APP_FOLDER)
            )
        );
    }

    #[test]
    fn linux_prefers_the_xdg_folder() {
        let root = data_root("linux", None, Some("/xdg"), Some("/home/me"));

        assert_eq!(root, Some(Path::new("/xdg").join(APP_FOLDER)));
    }

    #[test]
    fn linux_without_xdg_uses_the_local_share_folder() {
        let root = data_root("linux", None, None, Some("/home/me"));

        assert_eq!(
            root,
            Some(
                Path::new("/home/me")
                    .join(".local")
                    .join("share")
                    .join(APP_FOLDER)
            )
        );
    }

    #[test]
    fn empty_values_are_ignored() {
        assert_eq!(data_root("linux", None, Some(""), None), None);
        assert_eq!(data_root("windows", Some(""), None, Some("/home/me")), None);
        assert_eq!(data_root("unknown", None, None, None), None);
    }
}
