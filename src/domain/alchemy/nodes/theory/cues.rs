//! The cue words of each lens (English). A sentence goes to the first category it matches,
//! so the more telling categories come first.

use super::Category;

const fn cat(key: &'static str, cues: &'static [&'static str]) -> Category {
    Category { key, cues }
}

/// Propp's functions of the folktale (a selection of the thirty-one).
pub const PROPP: &[Category] = &[
    cat("villainy", &["stole", "stolen", "kidnapped", "seized", "cursed", "destroyed", "killed", "betrayed", "harmed"]),
    cat("interdiction", &["must not", "must never", "forbade", "forbidden", "do not", "never go"]),
    cat("violation", &["disobeyed", "broke the", "ignored the warning", "despite the"]),
    cat("lack", &["lacked", "needed", "missing", "longed for", "wished for", "without a"]),
    cat("departure", &["set out", "left home", "departed", "journey", "set off", "went away"]),
    cat("donor", &["old woman", "old man", "stranger", "tested", "asked for help", "a riddle"]),
    cat("magical_agent", &["gift", "gave him", "gave her", "received", "magic", "enchanted"]),
    cat("struggle", &["fought", "battle", "struggle", "wrestled", "duel", "clash"]),
    cat("victory", &["won", "defeated", "victory", "overcame", "triumph"]),
    cat("return", &["returned", "came home", "came back", "went back"]),
    cat("recognition", &["recognized", "recognised", "revealed", "unmasked", "knew him", "knew her"]),
    cat("wedding", &["married", "wedding", "crowned", "throne", "ever after"]),
];

/// Greimas's actantial roles.
pub const GREIMAS: &[Category] = &[
    cat("sender", &["sent", "ordered", "commanded", "asked him to", "asked her to", "called upon"]),
    cat("opponent", &["against", "blocked", "stopped", "enemy", "rival", "refused", "prevented"]),
    cat("helper", &["helped", "with the help", "together", "guided", "friend", "ally", "supported"]),
    cat("receiver", &["for the sake", "for them", "for her", "for him", "gave to", "benefit"]),
    cat("object", &["the prize", "the goal", "treasure", "the truth", "the answer"]),
    cat("subject", &["wanted", "sought", "searched", "tried to", "longed", "wished", "hoped to"]),
];

/// Genette's narrative discourse: order, duration and focalization.
pub const GENETTE: &[Category] = &[
    cat("analepsis", &["had been", "remembered", "years ago", "back then", "once", "used to", "earlier"]),
    cat("prolepsis", &["would later", "will", "one day", "years later", "would come to", "soon"]),
    cat("ellipsis", &["later", "the next day", "after that", "weeks passed", "years passed"]),
    cat("summary", &["for years", "every day", "always", "often", "each morning", "all that"]),
    cat("internal_focalization", &["i felt", "i thought", "i knew", "she felt", "he felt", "she thought", "he thought", "wondered"]),
    cat("zero_focalization", &["everyone knew", "none of them", "neither knew", "all of them", "unknown to"]),
    cat("scene", &["said", "asked", "replied", "\"", "“"]),
];

/// Bakhtin's heteroglossia: whose voice a sentence speaks in.
pub const BAKHTIN: &[Category] = &[
    cat("direct_speech", &["\"", "“", "”"]),
    cat("reported_speech", &["said that", "told", "claimed", "according to", "they say", "people say"]),
    cat("addressed_voice", &["you", "your", "we", "us", "our"]),
    cat("first_person", &["i", "me", "my", "mine"]),
    cat("authorial_voice", &["he", "she", "they", "it", "the"]),
];

/// Barthes's five codes (S/Z).
pub const BARTHES: &[Category] = &[
    cat("hermeneutic", &["why", "who", "mystery", "secret", "riddle", "what if", "unknown", "?"]),
    cat("symbolic", &["light", "dark", "life", "death", "day", "night", "black", "white", "inside", "outside"]),
    cat("cultural", &["as everyone knows", "of course", "it is said", "tradition", "always been", "they say"]),
    cat("proairetic", &["ran", "took", "opened", "closed", "walked", "turned", "began", "grabbed", "left"]),
    cat("semic", &["beautiful", "strange", "gentle", "cold", "warm", "soft", "bright", "old", "quiet"]),
];
