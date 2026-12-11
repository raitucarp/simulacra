//! The usage meter's data (P12, U-20): today's and this month's spend from the usage ledger,
//! today's share of the tighter daily cap, and each source's spend this month by name.

use super::super::handlers::budget_day;
use super::super::view::AppView;
use crate::domain::embedding::BudgetLimits;
use crate::domain::spend::{UsageSource, UsageTotal};
use crate::ui::features::settings::UsageView;
use crate::ui::format::count;
use rust_i18n::t;

/// Sources listed by name at most; the rest are left to the month's total.
const MAX_SOURCES: usize = 8;

/// "12 requests · about 14,016 tokens".
fn spend_line(total: UsageTotal) -> String {
    let requests = crate::i18n::t_count("spend.usage.requests", total.requests as usize);
    format!("{requests} · {}", t!("spend.usage.tokens", tokens = count(total.tokens)))
}

/// How full `used` makes `cap` (0 when there is no cap).
fn share(used: u32, cap: u32) -> f32 {
    if cap == 0 { 0.0 } else { (used as f32 / cap as f32).min(1.0) }
}

impl AppView {
    fn source_name(&self, source: &UsageSource) -> String {
        match source {
            UsageSource::Agent(id) => self.name_of(id),
            UsageSource::Tools => t!("spend.usage.source.tools").to_string(),
            UsageSource::Search => t!("spend.usage.source.search").to_string(),
            UsageSource::Earlier => t!("spend.usage.source.earlier").to_string(),
        }
    }

    /// What the usage meter shows.
    pub(super) fn usage_view(&self) -> UsageView {
        let (ledger, today) = (&self.spend.ledger, budget_day());
        let (spent, limits) = (ledger.on(&today), BudgetLimits::from_prefs(&self.state.preferences().ai));
        let capped = limits.daily_requests > 0 || limits.daily_tokens > 0;
        let today_share = capped.then(|| share(spent.requests, limits.daily_requests).max(share(spent.tokens, limits.daily_tokens)));
        let sources = ledger.by_source(&today).into_iter().take(MAX_SOURCES).map(|source| (self.source_name(&source.source), spend_line(source.month))).collect();
        UsageView { today: spend_line(spent), month: spend_line(ledger.month(&today)), today_share, sources }
    }
}
