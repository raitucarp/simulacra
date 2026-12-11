//! What was spent on AI, by local day and by who spent it: each agent, the tools (post
//! actions, the Arena judge, the thinking tools…), the search index, and what was counted
//! before spending was itemised. The daily budget is checked elsewhere (`DailyUsage`); this
//! ledger is what the usage meter in Settings › AI & Models reads.

use crate::domain::ProfileId;

/// Stored key prefix of an agent's spend.
const AGENT_PREFIX: &str = "agent:";
const TOOLS_KEY: &str = "tools";
const SEARCH_KEY: &str = "search";
const EARLIER_KEY: &str = "earlier";
/// Characters of `YYYY-MM`, the month a `YYYY-MM-DD` day falls in.
const MONTH_LEN: usize = 7;

/// Who a request is counted for.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UsageSource {
    /// An agent's post, reply or Arena turn.
    Agent(ProfileId),
    /// A request a tool sent through the default model.
    Tools,
    /// Embedding requests of the search index.
    Search,
    /// Spent before this ledger existed (one total for that day).
    Earlier,
}

impl UsageSource {
    /// The stored key.
    pub fn key(&self) -> String {
        match self {
            Self::Agent(id) => format!("{AGENT_PREFIX}{id}"),
            Self::Tools => TOOLS_KEY.to_string(),
            Self::Search => SEARCH_KEY.to_string(),
            Self::Earlier => EARLIER_KEY.to_string(),
        }
    }

    /// The source a stored key names (an unknown key counts as the tools').
    pub fn from_key(key: &str) -> Self {
        match key {
            SEARCH_KEY => Self::Search,
            EARLIER_KEY => Self::Earlier,
            _ => key.strip_prefix(AGENT_PREFIX).map_or(Self::Tools, |id| Self::Agent(ProfileId::new(id))),
        }
    }
}

/// Requests and estimated tokens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsageTotal {
    pub requests: u32,
    pub tokens: u32,
}

impl UsageTotal {
    fn plus(self, requests: u32, tokens: u32) -> Self {
        Self { requests: self.requests.saturating_add(requests), tokens: self.tokens.saturating_add(tokens) }
    }
}

/// One day's spend of one source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRow {
    /// `YYYY-MM-DD`, local.
    pub day: String,
    pub source: UsageSource,
    pub total: UsageTotal,
}

/// One source's spend this month, and today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceUsage {
    pub source: UsageSource,
    pub month: UsageTotal,
    pub today: UsageTotal,
}

/// Every day's spend, by source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsageLedger {
    rows: Vec<UsageRow>,
}

/// The `YYYY-MM` month of `day`.
pub fn month_of(day: &str) -> &str {
    day.get(..MONTH_LEN).unwrap_or(day)
}

impl UsageLedger {
    pub fn from_rows(rows: Vec<UsageRow>) -> Self {
        Self { rows }
    }

    pub fn rows(&self) -> &[UsageRow] {
        &self.rows
    }

    /// Counts `requests` and `tokens` for `source` on `day`.
    pub fn record(&mut self, day: &str, source: UsageSource, requests: u32, tokens: u32) {
        match self.rows.iter_mut().find(|row| row.day == day && row.source == source) {
            Some(row) => row.total = row.total.plus(requests, tokens),
            None => self.rows.push(UsageRow { day: day.to_string(), source, total: UsageTotal::default().plus(requests, tokens) }),
        }
    }

    fn sum(&self, keep: impl Fn(&UsageRow) -> bool) -> UsageTotal {
        self.rows.iter().filter(|row| keep(row)).fold(UsageTotal::default(), |sum, row| sum.plus(row.total.requests, row.total.tokens))
    }

    /// Everything spent on `day`.
    pub fn on(&self, day: &str) -> UsageTotal {
        self.sum(|row| row.day == day)
    }

    /// Everything spent in the month `today` falls in.
    pub fn month(&self, today: &str) -> UsageTotal {
        self.sum(|row| month_of(&row.day) == month_of(today))
    }

    /// Each source's spend this month (and today), the biggest first.
    pub fn by_source(&self, today: &str) -> Vec<SourceUsage> {
        let mut sources: Vec<UsageSource> = self.rows.iter().filter(|row| month_of(&row.day) == month_of(today)).map(|row| row.source.clone()).collect();
        sources.sort();
        sources.dedup();
        let mut out: Vec<SourceUsage> = sources
            .into_iter()
            .map(|source| SourceUsage { month: self.sum(|row| row.source == source && month_of(&row.day) == month_of(today)), today: self.sum(|row| row.source == source && row.day == today), source })
            .collect();
        out.sort_by(|a, b| b.month.tokens.cmp(&a.month.tokens).then(b.month.requests.cmp(&a.month.requests)));
        out
    }
}
