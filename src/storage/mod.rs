//! Storage and local database persistence module.

pub mod avatars;
pub mod data; // sb F2: export zip and snapshot files
pub mod db;
pub mod media;
pub mod publish; // publications: files to disk, the user's git
pub mod vault;

pub use db::{location::DB_PATH_ENV, Database, DocumentText, SettingKey};
pub use vault::Vault;
