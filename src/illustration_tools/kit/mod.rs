//! The kit for generating a pack in Google Flow by hand (`illustration-kit`): a checklist page
//! with every job's ingredients, aspect and prompt, and the filing of downloaded images into the
//! pack's inbox for `illustration-process`.

pub mod cli;
pub mod file;
pub mod html;
pub mod jobs;
pub mod ledger;
pub mod page;

pub use file::{downloads_since, file_as, file_in_order, Download, Filing};
pub use jobs::{anchor_asset, aspect_fits, flow_aspect, kit_jobs, reference_asset, KitJob};
pub use ledger::Ledger;
pub use page::{render_page, PageContext};
