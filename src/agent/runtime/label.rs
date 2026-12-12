//! Where an agent's text goes, as the spend confirm and the trigger dialog name it (P12):
//! "OpenAI · gpt-4o", or the host of a custom request (never its path, which may hold a key).

use super::plan::{text_settings, EnginePlan};
use crate::agent::credentials::CredentialStore;
use crate::agent::llm::LlmSettings;
use crate::domain::engine::{EngineConfig, RequestMode};

const SEPARATOR: &str = " · ";
const SCHEME: &str = "://";

/// "Provider · model" of `settings` (the provider alone without a model).
pub fn model_label(settings: &LlmSettings) -> String {
    let model = settings.model.trim();
    if model.is_empty() { settings.provider.to_string() } else { format!("{}{SEPARATOR}{model}", settings.provider) }
}

/// The host of `url` (`https://host/path?key=…` → `host`).
fn host_of(url: &str) -> String {
    let rest = url.trim().split_once(SCHEME).map_or(url.trim(), |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or_default().to_string()
}

impl EnginePlan {
    /// Where `engine`'s text goes, and the most tokens one of its replies may take.
    pub fn model_of(engine: &EngineConfig, global: &LlmSettings, credentials: &CredentialStore) -> (String, u32) {
        let (settings, _, _) = text_settings(&engine.text, global, credentials);
        match &engine.request {
            RequestMode::Native => (model_label(&settings), settings.max_tokens),
            RequestMode::Custom(request) => (host_of(&request.url), settings.max_tokens),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_custom_address_is_named_by_its_host_only() {
        assert_eq!(super::host_of("https://api.example.test/v1/chat?key=secret"), "api.example.test");
        assert_eq!(super::host_of("localhost:8080/run"), "localhost:8080");
    }
}
