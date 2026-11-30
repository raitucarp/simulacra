//! Going places in the app: navigation, settings, commands, posts, the composer, the palette,
//! menus and gpui actions.

use super::fields::{ID, INDEX, LABEL, ROLE, TARGET, TEXT, WINDOW};
use super::{mutation, query, rest};
use crate::devapi::schema::{opt, req, MethodSpec, Side, Ty, Verb};

const ROUTE: Ty = Ty::Obj("Route");
const ACK: Ty = Ty::Obj("Ack");
const ROUTE_PATH: &str = "/windows/{window}/route";

pub(super) const METHODS: &[MethodSpec] = &[
    query("nav.current", "Where the main window is: tab, open overlays and the open post.", Side::Main, &[WINDOW], ROUTE, rest(Verb::Get, ROUTE_PATH)),
    mutation(
        "nav.go",
        "Opens a navigation tab: timeline, knowledge, agents, personas, mind_graph, review, insights, journal, journey, arena, tasks, search, docs (appearance opens Settings).",
        Side::Main,
        &[WINDOW, req("tab", Ty::Str, "Tab id."), opt("page", Ty::Str, "With docs: the page to open, and its section (`guides/shell/keyboard#read-the-sheet`).")],
        ROUTE,
        rest(Verb::Put, ROUTE_PATH),
    ),
    mutation("settings.open", "Opens Settings on a category (general, appearance, advanced…).", Side::Main, &[WINDOW, opt("tab", Ty::Str, "Category id (general by default).")], ROUTE, rest(Verb::Put, ROUTE_PATH)),
    mutation("settings.close", "Closes Settings (unsaved provider picks are reverted).", Side::Main, &[WINDOW], ROUTE, rest(Verb::Put, ROUTE_PATH)),
    query("settings.get", "Every preference, as stored.", Side::Main, &[], Ty::Json, rest(Verb::Get, "/settings")),
    mutation("settings.set", "Merges a JSON merge patch (RFC 7396) into the preferences, validates and saves them.", Side::Main, &[req("patch", Ty::Json, "Merge patch over `settings.get`.")], Ty::Json, rest(Verb::Patch, "/settings")),
    query("commands.list", "Every palette command with its wire key and localized title.", Side::Main, &[], Ty::List(&Ty::Obj("Command")), rest(Verb::Get, "/commands")),
    mutation("commands.run", "Runs a command by wire key (`go_review`, `new_thread`…), as the palette would.", Side::Main, &[WINDOW, req("key", Ty::Str, "Wire key.")], ACK, rest(Verb::Post, "/commands/{key}/runs")),
    mutation("post.reveal", "Opens a post: the Timeline, scrolled to it, with the post in the inspector.", Side::Main, &[WINDOW, req("id", Ty::Str, "Post id.")], ROUTE, rest(Verb::Put, ROUTE_PATH)),
    mutation(
        "composer.open",
        "Opens the composer: new_thread, or reply / quote / edit with a post.",
        Side::Main,
        &[WINDOW, opt("mode", Ty::Str, "new_thread (default), reply, quote or edit."), opt("post", Ty::Str, "The post replied to, quoted or edited.")],
        ROUTE,
        rest(Verb::Post, "/windows/{window}/composer"),
    ),
    mutation("palette.open", "Opens the command palette: everything (default), commands or semantic.", Side::Main, &[WINDOW, opt("mode", Ty::Str, "Palette mode.")], ROUTE, rest(Verb::Post, "/windows/{window}/palette")),
    mutation(
        "menu.open",
        "Opens a menu by clicking its trigger element (right click for a context menu).",
        Side::Main,
        &[WINDOW, TARGET, ID, LABEL, ROLE, TEXT, INDEX, opt("context", Ty::Bool, "Right click (a context menu).")],
        Ty::Obj("InputResult"),
        rest(Verb::Post, "/windows/{window}/menus"),
    ),
    query("actions.list", "Every registered gpui action name.", Side::Main, &[], Ty::List(&Ty::Obj("Action")), rest(Verb::Get, "/actions")),
    mutation(
        "actions.dispatch",
        "Builds a gpui action by name (with JSON data) and dispatches it to the focused element.",
        Side::Main,
        &[WINDOW, req("name", Ty::Str, "Action name."), opt("data", Ty::Json, "Action data.")],
        ACK,
        rest(Verb::Post, "/actions/{name}/dispatches"),
    ),
];
