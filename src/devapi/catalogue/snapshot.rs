//! PNG snapshots of windows, elements and regions, kept in a small in-memory store.

use super::fields::{ID, INDEX, INLINE, LABEL, PADDING, ROLE, TARGET, TEXT, WAIT, WINDOW};
use super::{mutation, query, rest};
use crate::devapi::schema::{opt, req, MethodSpec, Side, Ty, Verb};

const SNAPSHOT: Ty = Ty::Obj("Snapshot");
const ROUTE: &str = "/windows/{window}/snapshots";

pub(super) const METHODS: &[MethodSpec] = &[
    mutation(
        "snapshot.window",
        "Draws a fresh frame and captures the whole window as a PNG (device pixels).",
        Side::Main,
        &[WINDOW, WAIT, INLINE],
        SNAPSHOT,
        rest(Verb::Post, ROUTE),
    ),
    mutation(
        "snapshot.element",
        "Captures one element, cropped to its bounds (plus padding) times the scale factor.",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, PADDING, WAIT, INLINE],
        SNAPSHOT,
        rest(Verb::Post, ROUTE),
    ),
    mutation(
        "snapshot.region",
        "Captures a rectangle of the window given in logical pixels.",
        Side::Main,
        &[
            WINDOW,
            req("x", Ty::Float, "Left."),
            req("y", Ty::Float, "Top."),
            req("width", Ty::Float, "Width."),
            req("height", Ty::Float, "Height."),
            WAIT,
            INLINE,
        ],
        SNAPSHOT,
        rest(Verb::Post, ROUTE),
    ),
    query("snapshot.get", "One kept snapshot (metadata; `inline` adds the PNG).", Side::Server, &[req("id", Ty::Str, "Snapshot id."), INLINE], SNAPSHOT, rest(Verb::Get, "/snapshots/{id}")),
    query("snapshot.list", "Every kept snapshot, oldest first.", Side::Server, &[], Ty::List(&SNAPSHOT), rest(Verb::Get, "/snapshots")),
    mutation("snapshot.delete", "Forgets a kept snapshot.", Side::Server, &[req("id", Ty::Str, "Snapshot id.")], Ty::Obj("Ack"), rest(Verb::Delete, "/snapshots/{id}")),
    query(
        "snapshot.compare",
        "Compares two kept snapshots pixel by pixel.",
        Side::Server,
        &[req("a", Ty::Str, "First snapshot id."), req("b", Ty::Str, "Second snapshot id."), opt("tolerance", Ty::Int, "Per-channel difference ignored (0–255).")],
        Ty::Json,
        rest(Verb::Get, "/snapshots/{a}/comparisons/{b}"),
    ),
];
