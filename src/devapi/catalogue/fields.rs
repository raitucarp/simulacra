//! Parameters several methods share: the window and the element query.

use crate::devapi::schema::{opt, Field, Ty};

/// The window a method acts on.
pub const WINDOW: Field = opt("window", Ty::Str, "Window id (`main` by default).");
pub const TARGET: Field = opt(
    "target",
    Ty::Str,
    "Element selector: path segments joined by `/`, matched in order with the last one last (`post-card:post_3/overflow`).",
);
pub const ID: Field = opt("id", Ty::Str, "Exact last path segment.");
pub const LABEL: Field = opt("label", Ty::Str, "Accessibility label contains this (case-insensitive).");
pub const ROLE: Field = opt("role", Ty::Str, "Accessibility role (`button`, `check_box`…).");
pub const TEXT: Field = opt("text", Ty::Str, "Painted text contains this (case-insensitive).");
pub const INDEX: Field = opt("index", Ty::Int, "Which match, top to bottom then left to right (0-based); without it a target must be unique.");
pub const X: Field = opt("x", Ty::Float, "Window x in logical pixels (instead of a target), or an offset into the target.");
pub const Y: Field = opt("y", Ty::Float, "Window y in logical pixels (instead of a target), or an offset into the target.");
pub const INLINE: Field = opt("inline", Ty::Bool, "Also return the PNG as base64 in `data`.");
pub const PADDING: Field = opt("padding", Ty::Float, "Extra logical pixels around the element.");
pub const WAIT: Field = opt("wait", Ty::Str, "`idle` waits for the UI to settle first, `frame` for one fresh frame.");
pub const VISIBLE_ONLY: Field = opt("visibleOnly", Ty::Bool, "Only elements painted inside the window.");
pub const TIMEOUT: Field = opt("timeoutMs", Ty::Int, "Give up after this long (default 5000).");
pub const MODIFIERS: Field = opt("modifiers", Ty::List(&Ty::Str), "Held modifiers: ctrl, alt, shift, cmd (platform), fn.");

/// The fields of an element query, in the order positional parameters use.
pub const ELEMENT_QUERY: &[Field] = &[TARGET, ID, LABEL, ROLE, TEXT, INDEX];
