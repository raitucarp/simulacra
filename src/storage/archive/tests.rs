use super::files::target_of;
use super::*;
use crate::domain::{Post, Profile};
use crate::storage::Database;
use std::path::{Path, PathBuf};

/// A vault folder with a database holding one post, a media image and an avatar photo.
fn vault() -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("simulacra_archive_{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(dir.join("media/imports")).unwrap();
    std::fs::create_dir_all(dir.join("avatars")).unwrap();
    std::fs::write(dir.join("media/imports/book.epub"), b"an imported original").unwrap();
    std::fs::write(dir.join("avatars/user_main.png"), vec![7u8; 200_000]).unwrap();
    std::fs::write(dir.join("unrelated.txt"), b"not carried").unwrap();
    let db_path = dir.join(DATABASE_ENTRY);
    let db = Database::open(&db_path).unwrap();
    let author = Profile::new_primary("u1", "Ada", "@ada");
    db.save_profile(&author).unwrap();
    db.save_post(&Post::create("p1", "net", &author, "kept in the backup").unwrap()).unwrap();
    (dir, db_path)
}

fn written(dir: &Path, db_path: &Path) -> (PathBuf, ArchiveSummary) {
    let out = dir.join("backup.zip");
    let progress = Progress::default();
    let summary = write_archive(db_path, dir, &out, 1_700_000_000, &progress).unwrap();
    assert!((progress.fraction() - 1.0).abs() < f32::EPSILON, "every byte is counted");
    (out, summary)
}

#[test]
fn a_backup_carries_the_database_and_the_media_and_restores_checked() {
    let (dir, db_path) = vault();
    let (out, summary) = written(&dir, &db_path);
    assert_eq!((summary.database.posts, summary.media_files), (1, 2));
    assert!(!dir.join("backup.zip.partial").exists() && !dir.join("backup.zip.db.partial").exists());
    let staging = dir.join("staging");
    let staged = stage_archive(std::fs::File::open(&out).unwrap(), &staging, &Progress::default()).unwrap();
    assert_eq!((staged.summary, staged.created_at), (summary, 1_700_000_000));
    assert_eq!(std::fs::read(staging.join("avatars/user_main.png")).unwrap(), vec![7u8; 200_000]);
    assert!(!staging.join("unrelated.txt").exists(), "only the media folders are carried");
    let moved = swap_in_media(&staging, &dir).unwrap();
    assert_eq!(moved, vec!["media".to_string(), "avatars".to_string()]);
    assert!(dir.join("media.pre-restore/imports/book.epub").exists(), "the replaced folder is kept");
    assert!(dir.join("media/imports/book.epub").exists() && !staging.exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_tampered_archive_is_refused_and_nothing_is_left_staged() {
    let (dir, db_path) = vault();
    let (out, _) = written(&dir, &db_path);
    let mut bytes = std::fs::read(&out).unwrap();
    let at = bytes.windows(20).position(|window| window == b"an imported original").expect("stored as is");
    bytes[at] = b'A';
    let staging = dir.join("staging");
    assert!(stage_archive(std::io::Cursor::new(bytes), &staging, &Progress::default()).is_err());
    assert!(!staging.exists());
    assert!(stage_archive(std::io::Cursor::new(b"PK\x03\x04 not a zip".to_vec()), &staging, &Progress::default()).is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn only_the_database_and_media_folders_are_extracted() {
    let root = Path::new("staging");
    assert_eq!(target_of(root, "simulacra.db"), Some(root.join("simulacra.db")));
    assert_eq!(target_of(root, "media/a/b.png"), Some(root.join("media/a/b.png")));
    for unsafe_path in ["../evil.db", "media/../../evil", "packs/x.svg", "media", "/etc/passwd", "C:/x"] {
        assert_eq!(target_of(root, unsafe_path), None, "{unsafe_path}");
    }
    assert!(is_archive(b"PK\x03\x04rest") && !is_archive(b"SQLite format 3\0"));
}

#[test]
fn an_in_memory_vault_cannot_be_backed_up() {
    let dir = std::env::temp_dir();
    assert!(write_archive(Path::new(""), &dir, &dir.join("never.zip"), 0, &Progress::default()).is_err());
}

#[test]
fn a_snapshot_and_a_backup_stage_the_media_beside_the_database() {
    use crate::storage::data::{create_snapshot, open_backup, open_snapshot};
    let (dir, db_path) = vault();
    let (out, summary) = written(&dir, &db_path);
    let (sealed, plain) = (dir.join("vault.simsnap"), dir.join("plain.zip"));
    std::fs::copy(&out, &plain).unwrap();
    let passphrase = zeroize::Zeroizing::new("a long passphrase".to_string());
    create_snapshot(&plain, &sealed, &passphrase, 42).unwrap();
    let staged = dir.join("simulacra.db.restore");
    let restore = open_snapshot(&sealed, &passphrase, &staged, &Progress::default()).unwrap();
    assert_eq!((restore.created_at, restore.media_files, restore.summary), (42, 2, summary.database));
    let folder = restore.files.clone().expect("staged media");
    assert!(folder.join("avatars/user_main.png").exists());
    restore.discard();
    assert!(!folder.exists());
    let backup = open_backup(&out, &staged, &Progress::default()).unwrap();
    assert_eq!((backup.media_files, backup.created_at), (2, 1_700_000_000));
    backup.discard();
    let _ = std::fs::remove_dir_all(dir);
}
