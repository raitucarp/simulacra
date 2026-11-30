//! Supported LLM providers and their static metadata.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Supported LLM providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LlmProvider {
    #[default]
    Gemini,
    OpenAi,
    Anthropic,
    OpenRouter,
    Groq,
    Custom,
}

/// Static metadata describing one provider.
pub(super) struct ProviderMeta {
    pub provider: LlmProvider,
    /// Stable identifier persisted to the settings table.
    pub id: &'static str,
    /// Human-readable display label.
    pub label: &'static str,
    /// Recommended default model.
    pub default_model: &'static str,
    /// Popular model presets offered in the settings UI.
    pub presets: &'static [&'static str],
    /// Models earlier versions offered that the provider serves no more.
    pub retired: &'static [&'static str],
}

/// Provider metadata, indexed by enum discriminant (same order as [`LlmProvider::ALL`]).
pub(super) const PROVIDER_META: [ProviderMeta; 6] = [
    ProviderMeta {
        provider: LlmProvider::Gemini,
        id: "gemini",
        label: "Google Gemini",
        default_model: "gemini-4-hydrogen",
        presets: &["gemini-4-hydrogen", "gemini-4-neon", "gemini-4-argon", "gemini-4-carbon", "gemini-3.5-flash-lite"],
        retired: &["gemini-1.5-flash", "gemini-1.5-pro", "gemini-2.0-flash-exp"],
    },
    ProviderMeta {
        provider: LlmProvider::OpenAi,
        id: "openai",
        label: "OpenAI",
        default_model: "gpt-4o-mini",
        presets: &["gpt-4o-mini", "gpt-4o", "o3-mini"],
        retired: &[],
    },
    ProviderMeta {
        provider: LlmProvider::Anthropic,
        id: "anthropic",
        label: "Anthropic",
        default_model: "claude-sonnet-5-5",
        presets: &["claude-sonnet-5-5", "claude-opus-5-5", "claude-haiku-5-5"],
        retired: &["claude-3-5-sonnet-20241022", "claude-3-5-haiku-20241022"],
    },
    ProviderMeta {
        provider: LlmProvider::OpenRouter,
        id: "openrouter",
        label: "OpenRouter",
        default_model: "google/gemini-2.5-flash",
        presets: &[
            "google/gemini-2.5-flash",
            "anthropic/claude-sonnet-4.5",
            "meta-llama/llama-3.3-70b-instruct",
        ],
        retired: &["google/gemini-flash-1.5", "anthropic/claude-3.5-sonnet"],
    },
    ProviderMeta {
        provider: LlmProvider::Groq,
        id: "groq",
        label: "Groq",
        default_model: "llama-3.3-70b-versatile",
        presets: &["llama-3.3-70b-versatile", "llama-3.1-8b-instant"],
        retired: &[],
    },
    ProviderMeta {
        provider: LlmProvider::Custom,
        id: "custom",
        label: "Custom Endpoint",
        default_model: "default-model",
        presets: &["default-model"],
        retired: &[],
    },
];

impl fmt::Display for LlmProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.meta().label)
    }
}

impl LlmProvider {
    pub const ALL: [LlmProvider; 6] = [
        LlmProvider::Gemini,
        LlmProvider::OpenAi,
        LlmProvider::Anthropic,
        LlmProvider::OpenRouter,
        LlmProvider::Groq,
        LlmProvider::Custom,
    ];

    /// Static metadata row for this provider.
    pub(super) fn meta(&self) -> &'static ProviderMeta {
        &PROVIDER_META[*self as usize]
    }

    /// Returns the provider identifier string.
    pub fn id_str(&self) -> &'static str {
        self.meta().id
    }

    /// Parses a provider identifier (case-insensitive); unknown ids fall back to the default.
    pub fn from_id(id: &str) -> Self {
        let id = id.to_lowercase();
        PROVIDER_META
            .iter()
            .find(|meta| meta.id == id)
            .map_or_else(Self::default, |meta| meta.provider)
    }

    /// Recommended default model name for the provider.
    pub fn default_model(&self) -> &'static str {
        self.meta().default_model
    }

    /// The model to ask for `model`: the default in place of a blank or a retired one.
    pub fn served_model<'a>(&self, model: &'a str) -> &'a str {
        let model = model.trim();
        if model.is_empty() || self.meta().retired.contains(&model) { self.default_model() } else { model }
    }

    /// Popular recommended model presets.
    pub fn preset_models(&self) -> &'static [&'static str] {
        self.meta().presets
    }
}
