//! The registered UI tree: reading it, finding elements, dumping it for golden files and
//! comparing it with an expected dump.

use super::fields::{ID, INDEX, LABEL, ROLE, TARGET, TEXT, VISIBLE_ONLY, WINDOW};
use super::{query, rest};
use crate::devapi::schema::{opt, req, MethodSpec, Side, Ty, Verb};

const ELEMENTS: Ty = Ty::List(&Ty::Obj("Element"));
const ROOT: crate::devapi::schema::Field = opt("root", Ty::Str, "Only this element and what is inside it (a selector).");

pub(super) const METHODS: &[MethodSpec] = &[
    query(
        "ui.tree",
        "Every registered element of the last frame, top to bottom, with role, label, value, text and bounds.",
        Side::Main,
        &[WINDOW, ROOT, VISIBLE_ONLY, opt("withText", Ty::Bool, "Include painted text (default true).")],
        ELEMENTS,
        rest(Verb::Get, "/windows/{window}/elements"),
    ),
    query(
        "ui.find",
        "Elements matching a query (all criteria must hold).",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, VISIBLE_ONLY],
        ELEMENTS,
        rest(Verb::Get, "/windows/{window}/elements"),
    ),
    query("ui.get", "One element by its exact path.", Side::Main, &[WINDOW, req("path", Ty::Str, "Element path.")], Ty::Obj("Element"), rest(Verb::Get, "/windows/{window}/elements/{path}")),
    query(
        "ui.dump",
        "A deterministic semantic dump for golden files: stable paths (no view ids), sorted keys, rounded bounds.",
        Side::Main,
        &[WINDOW, ROOT, opt("bounds", Ty::Bool, "Include bounds (default true).")],
        Ty::Json,
        rest(Verb::Get, "/windows/{window}/dump"),
    ),
    query(
        "ui.diff",
        "Compares an expected dump with the actual one and lists the differences.",
        Side::Main,
        &[
            WINDOW,
            ROOT,
            req("expected", Ty::Json, "A dump from `ui.dump`."),
            opt("ignore", Ty::List(&Ty::Str), "Fields left out of the comparison (`bounds`, `text`…)."),
            opt("tolerance", Ty::Float, "Bounds differences up to this many logical pixels are equal."),
        ],
        Ty::Obj("Diff"),
        rest(Verb::Post, "/windows/{window}/diffs"),
    ),
];
