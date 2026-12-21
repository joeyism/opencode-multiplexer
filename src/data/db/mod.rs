pub mod models;
pub mod reader;
pub mod writer;

use anyhow::Context;
use std::ffi::OsString;
use std::path::PathBuf;

/// Location of OpenCode's SQLite database. OpenCode keeps its data under
/// `$XDG_DATA_HOME/opencode`, falling back to `~/.local/share/opencode` when
/// the variable is unset or empty, so look in the same place.
pub fn default_db_path() -> anyhow::Result<PathBuf> {
    db_path_from(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
}

fn db_path_from(
    xdg_data_home: Option<OsString>,
    home: Option<OsString>,
) -> anyhow::Result<PathBuf> {
    let data_home = match xdg_data_home.filter(|value| !value.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(home.context("HOME is not set")?).join(".local/share"),
    };
    Ok(data_home.join("opencode/opencode.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_path_uses_xdg_data_home_when_set() {
        let path = db_path_from(Some("/tmp/xdg-data".into()), None).unwrap();
        assert_eq!(path, PathBuf::from("/tmp/xdg-data/opencode/opencode.db"));
    }

    #[test]
    fn db_path_falls_back_to_local_share() {
        let home = Some("/home/u".into());
        let expected = PathBuf::from("/home/u/.local/share/opencode/opencode.db");
        assert_eq!(db_path_from(None, home.clone()).unwrap(), expected);
        assert_eq!(db_path_from(Some("".into()), home).unwrap(), expected);
    }
}
