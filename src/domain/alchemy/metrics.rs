//! What the Analysis family measures: a table of labelled numbers, and a style profile (the
//! fingerprint of a writer's sentences and words).

/// The label of a measurement: a fixed statistic (locale key `alchemy.metric.<key>`) or a
/// term found in the text (a word, a pair, a function).
#[derive(Debug, Clone, PartialEq)]
pub enum Label {
    Stat(&'static str),
    Term(String),
}

impl Label {
    /// The label as plain text (a statistic's key).
    pub fn plain(&self) -> &str {
        match self {
            Self::Stat(key) => key,
            Self::Term(term) => term,
        }
    }
}

/// A table of measurements, in order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Metrics {
    pub rows: Vec<(Label, f64)>,
}

impl Metrics {
    pub fn stat(mut self, key: &'static str, value: f64) -> Self {
        self.rows.push((Label::Stat(key), value));
        self
    }

    pub fn term(mut self, term: impl Into<String>, value: f64) -> Self {
        self.rows.push((Label::Term(term.into()), value));
        self
    }

    /// The value of the statistic `key`.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.rows.iter().find(|(label, _)| matches!(label, Label::Stat(stat) if *stat == key)).map(|(_, value)| *value)
    }

    /// One `label: value` line per row.
    pub fn to_text(&self) -> String {
        self.rows.iter().map(|(label, value)| format!("{}: {}", label.plain(), round(*value))).collect::<Vec<_>>().join("\n")
    }
}

/// `value` with at most two decimals, trailing zeros dropped.
pub fn round(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A writer's fingerprint: how long their sentences and words run, how varied the words are,
/// how they punctuate, and which function words they lean on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleProfile {
    pub words_per_sentence: f64,
    pub letters_per_word: f64,
    /// Distinct words over all words (type–token ratio).
    pub variety: f64,
    /// Commas, semicolons and dashes per sentence.
    pub pauses_per_sentence: f64,
    /// Share of sentences that ask.
    pub questions: f64,
    /// The most used function words, most used first.
    pub function_words: Vec<String>,
}

impl StyleProfile {
    /// The profile as a table.
    pub fn metrics(&self) -> Metrics {
        let base = Metrics::default()
            .stat("words_per_sentence", self.words_per_sentence)
            .stat("letters_per_word", self.letters_per_word)
            .stat("variety", self.variety)
            .stat("pauses_per_sentence", self.pauses_per_sentence)
            .stat("questions", self.questions);
        self.function_words.iter().enumerate().fold(base, |metrics, (rank, word)| metrics.term(word.clone(), (rank + 1) as f64))
    }
}
