//! Generating pack art through the Gemini API (`illustration-gemini`): each sheet or single is
//! one `generateContent` request with the pack's anchor, the reference and the prompt; the image
//! lands in the inbox for `illustration-process`, and every request's cost is recorded.

pub mod batch;
pub mod batch_cli;
pub mod batch_client;
pub mod cli;
pub mod client;
pub mod cost;
pub mod jobs;
pub mod keep;
pub mod ledger;
pub mod plan;
pub mod request;
pub mod response;
