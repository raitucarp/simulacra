//! Whether a request may go to the model now. The shared daily budget and "Ask before
//! spending" are checked by the shell's one spending path; this is what comes first. Quiet
//! hours never hold it: they hold only what agents write on their own (P13).

/// What stands between the user and a generated agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// The request may go out.
    Ready,
    /// No language-model key is set: the sheet explains and offers the offline roll.
    NoKey,
}

impl Gate {
    /// Stable key (locale keys `conjure.gate.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NoKey => "no_key",
        }
    }
}

/// The gate for a request.
pub fn gate(has_key: bool) -> Gate {
    if has_key {
        Gate::Ready
    } else {
        Gate::NoKey
    }
}
