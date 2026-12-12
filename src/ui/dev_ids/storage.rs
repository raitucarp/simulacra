//! Honest storage (U-10, U-12): the pill of a background job, the "Show in folder" button of
//! a finished backup and the "Undo import" button of an imported document; see the parent
//! module for the rules.

/// A running job's pill `job-pill-<n>` (backups, snapshots, checking a restore, imports).
pub const JOB_PILL: &str = "job-pill";
/// "Show in folder" on the toast of a finished backup.
pub const TOAST_SHOW_FOLDER: &str = "toast-show-folder";
/// "Undo import" on an imported document's entry in the vault.
pub const VAULT_ENTRY_UNDO_IMPORT: &str = "vault-entry-undo-import";

/// Every id above (chained to the catalogue by the capture targets).
pub const STORAGE_IDS: &[&str] = &[JOB_PILL, TOAST_SHOW_FOLDER, VAULT_ENTRY_UNDO_IMPORT];
