//! Putting a staged archive's media folders in place after its database was restored: each
//! folder the archive carried replaces the vault's, which is kept beside it as
//! `<folder>.pre-restore` (time-stamped when an earlier one is there). Folders the archive did
//! not carry are left as they are.

use super::{io_err, MEDIA_FOLDERS};
use crate::error::Result;
use std::path::{Path, PathBuf};

const PRE_RESTORE_SUFFIX: &str = ".pre-restore";
const STAMP_FORMAT: &str = "%Y%m%d-%H%M%S";

/// Where `folder` is kept before the restore replaces it.
fn kept_name(vault_dir: &Path, folder: &str) -> PathBuf {
    let plain = vault_dir.join(format!("{folder}{PRE_RESTORE_SUFFIX}"));
    if !plain.exists() {
        return plain;
    }
    vault_dir.join(format!("{folder}.{}{PRE_RESTORE_SUFFIX}", crate::time::local_now().strftime(STAMP_FORMAT)))
}

/// Moves the media folders of `staging` into `vault_dir`; the folders moved in.
pub fn swap_in_media(staging: &Path, vault_dir: &Path) -> Result<Vec<String>> {
    let mut moved = Vec::new();
    for folder in MEDIA_FOLDERS {
        let staged = staging.join(folder);
        if !staged.is_dir() {
            continue;
        }
        let live = vault_dir.join(folder);
        if live.exists() {
            std::fs::rename(&live, kept_name(vault_dir, folder)).map_err(io_err)?;
        }
        std::fs::rename(&staged, &live).map_err(io_err)?;
        moved.push(folder.to_string());
    }
    let _ = std::fs::remove_dir_all(staging);
    Ok(moved)
}
