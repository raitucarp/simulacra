//! Storage and local database persistence module.

pub mod archive; // U-12: backups and snapshots with the media
pub mod avatars;
pub mod data; // sb F2: export zip and snapshot files
pub mod db;
pub mod media;
pub mod publish; // publications: files to disk, the user's git
pub mod vault;

pub use db::{location::DB_PATH_ENV, BundleSpec, Database, DocumentText, MoveSpec, SettingKey};
pub use vault::Vault;
