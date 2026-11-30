//! The loaded store: a summary, posts, networks and demo fixtures.

use super::{mutation, query, rest};
use crate::devapi::schema::{opt, req, MethodSpec, Side, Ty, Verb};

const NETWORK: Ty = Ty::Obj("Network");

pub(super) const METHODS: &[MethodSpec] = &[
    query("state.summary", "Counts of networks, posts, profiles and documents, and what is active.", Side::Main, &[], Ty::Obj("StateSummary"), rest(Verb::Get, "/state")),
    query(
        "posts.list",
        "Posts of a network, newest first (the active network by default).",
        Side::Main,
        &[opt("network", Ty::Str, "Network id."), opt("offset", Ty::Int, "Skip this many."), opt("limit", Ty::Int, "At most this many (default 50, at most 500).")],
        Ty::List(&Ty::Obj("Post")),
        rest(Verb::Get, "/posts"),
    ),
    query("posts.get", "One post.", Side::Main, &[req("id", Ty::Str, "Post id.")], Ty::Obj("Post"), rest(Verb::Get, "/posts/{id}")),
    query("networks.list", "Every network.", Side::Main, &[], Ty::List(&NETWORK), rest(Verb::Get, "/networks")),
    mutation("networks.select", "Makes a network the active one.", Side::Main, &[req("id", Ty::Str, "Network id.")], NETWORK, rest(Verb::Put, "/networks/active")),
    mutation(
        "fixtures.load",
        "Replaces the whole vault with a demo data set and shows it: demo, busy or empty. Only in an app started with SIMULACRA_DEV_API=1 and SIMULACRA_DB_PATH (what the vault held before is kept beside it).",
        Side::Main,
        &[req("name", Ty::Str, "Fixture name."), opt("now", Ty::Str, "RFC 3339 moment the data is dated from; the app's clock stops there (by default the dates count from now and the clock runs).")],
        Ty::Obj("Ack"),
        rest(Verb::Put, "/fixtures/{name}"),
    ),
    mutation(
        "files.import",
        "Imports files as if they were dropped on the window: into the open composer as attachments, otherwise through the import sheet. Only in an app started with SIMULACRA_DEV_API=1 and SIMULACRA_DB_PATH.",
        Side::Main,
        &[req("paths", Ty::List(&Ty::Str), "Absolute paths of the files.")],
        Ty::Obj("Ack"),
        rest(Verb::Post, "/files/imports"),
    ),
];
