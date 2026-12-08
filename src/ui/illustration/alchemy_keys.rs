//! The pictures of Alchemy, all in `illustrations/alchemy/` on the card canvas: one card per
//! node family (keys match `Family`, shown on its Add menu shelf and node headers' tooltips),
//! one per starter recipe (`recipe_<key>`), and the bench itself.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};

art_keys! {
    /// A card of the alchemist's bench.
    AlchemyArt in "alchemy" as TraitCard {
        Sources => "sources", Dissolve => "dissolve", Coagulate => "coagulate", Chance => "chance",
        Analysis => "analysis", Theory => "theory", Ai => "ai", Transmute => "transmute", Output => "output",
        RecipeCutUp => "recipe_cut_up", RecipeBraidVoices => "recipe_braid_voices",
        RecipeSummarizeContrast => "recipe_summarize_contrast", RecipeOulipoN7 => "recipe_oulipo_n7",
        RecipeTagConcordance => "recipe_tag_concordance", RecipeProppMap => "recipe_propp_map",
        Bench => "bench",
    }
}

impl AlchemyArt {
    /// The card of a family, by its key.
    pub fn of_family(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().take(9).find(|art| art.key() == key)
    }

    /// The card of a starter recipe, by the recipe's key.
    pub fn of_recipe(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|art| art.key().strip_prefix("recipe_") == Some(key))
    }
}
