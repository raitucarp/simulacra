//! Typed sockets: what flows along a link, which types a link may join, and why one is
//! refused. A few types convert on the way (a text is a list of one fragment, posts read as
//! their text, a number seeds chance); every other pairing is refused with a reason.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// The type of a socket. Persisted in nothing but locale keys; never rename one.
    SocketType {
        /// One text.
        Text => "text",
        /// A list of texts.
        Fragments => "fragments",
        /// References to posts.
        PostRef => "post_ref",
        /// A number.
        Number => "number",
        /// One option out of a fixed list.
        Choice => "choice",
        /// The seed of a chance operation.
        Seed => "seed",
        /// A style profile (a writer's fingerprint).
        Style => "style",
        /// A table of measurements.
        Metrics => "metrics",
    }
}

keyed_enum! {
    /// Why a link was refused. Locale keys `alchemy.refusal.<key>`.
    Refusal {
        /// The node or socket does not exist.
        Missing => "missing",
        /// A node's output was joined to its own input.
        SameNode => "same_node",
        /// The two sockets carry types that do not convert.
        Types => "types",
        /// The link would close a loop.
        Cycle => "cycle",
    }
}

/// Whether a value of type `from` may flow into a socket of type `to`, as is or converted.
pub fn accepts(from: SocketType, to: SocketType) -> bool {
    use SocketType::*;
    from == to
        || matches!(
            (from, to),
            (Text, Fragments) | (Fragments, Text) | (PostRef, Text) | (PostRef, Fragments) | (Number, Seed) | (Seed, Number) | (Choice, Text) | (Metrics, Text) | (Number, Text)
        )
}

/// [`accepts`] as a check: `Err(Refusal::Types)` for a pairing that does not convert.
pub fn check(from: SocketType, to: SocketType) -> Result<(), Refusal> {
    if accepts(from, to) {
        Ok(())
    } else {
        Err(Refusal::Types)
    }
}
