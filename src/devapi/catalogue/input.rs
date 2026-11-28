//! Driving the UI: pointer, wheel and keyboard input dispatched into a window (never the real
//! pointer or keyboard), and waiting for the UI.

use super::fields::{ID, INDEX, LABEL, MODIFIERS, ROLE, TARGET, TEXT, TIMEOUT, WINDOW, X, Y};
use super::{mutation, rest};
use crate::devapi::schema::{opt, req, Field, MethodSpec, Side, Ty, Verb};

const INPUT: Ty = Ty::Obj("InputResult");
const WAITED: Ty = Ty::Obj("WaitResult");
const INPUTS: &str = "/windows/{window}/inputs";
const WAITS: &str = "/windows/{window}/waits";
const POINTER: &[Field] = &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, X, Y, MODIFIERS];

const fn pointer(name: &'static str, summary: &'static str) -> MethodSpec {
    mutation(name, summary, Side::Main, POINTER, INPUT, rest(Verb::Post, INPUTS))
}

pub(super) const METHODS: &[MethodSpec] = &[
    pointer("input.click", "Left click at the target's centre (or at x, y)."),
    pointer("input.double_click", "Double click."),
    pointer("input.right_click", "Right click (opens context menus)."),
    pointer("input.hover", "Moves the pointer over the target."),
    mutation(
        "input.scroll",
        "Turns the wheel over the target.",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, X, Y, opt("deltaX", Ty::Float, "Horizontal pixels."), opt("deltaY", Ty::Float, "Vertical pixels (positive scrolls up, as gpui reports it)."), opt("lines", Ty::Bool, "Deltas are lines, not pixels.")],
        INPUT,
        rest(Verb::Post, INPUTS),
    ),
    mutation(
        "input.drag",
        "Drags from the target (or x, y) to another target (or toX, toY).",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, X, Y, opt("to", Ty::Str, "Selector of the drop target."), opt("toX", Ty::Float, "Drop x."), opt("toY", Ty::Float, "Drop y.")],
        INPUT,
        rest(Verb::Post, INPUTS),
    ),
    mutation("input.key", "Presses a key chord (`ctrl-k`, `escape`, `enter`, `cmd-shift-p`) on the focused element.", Side::Main, &[WINDOW, req("keys", Ty::Str, "Space-separated chords, pressed in turn.")], INPUT, rest(Verb::Post, INPUTS)),
    mutation("input.type", "Types text into the focused element.", Side::Main, &[WINDOW, req("text", Ty::Str, "Text to type.")], INPUT, rest(Verb::Post, INPUTS)),
    mutation("wait.frames", "Waits for this many presented frames.", Side::Main, &[WINDOW, opt("count", Ty::Int, "Frames (default 1)."), TIMEOUT], WAITED, rest(Verb::Post, WAITS)),
    mutation(
        "wait.idle",
        "Waits until the UI tree (and the pixels) stop changing.",
        Side::Main,
        &[WINDOW, TIMEOUT, opt("quietMs", Ty::Int, "How long nothing may change (default 250)."), opt("pixels", Ty::Bool, "Also compare rendered pixels (default true).")],
        WAITED,
        rest(Verb::Post, WAITS),
    ),
    mutation(
        "wait.element",
        "Waits until an element is visible (or gone).",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, opt("state", Ty::Str, "visible (default) or gone."), TIMEOUT],
        WAITED,
        rest(Verb::Post, WAITS),
    ),
];
