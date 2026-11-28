//! The app, its windows and their appearance, the API's own documents and events.

use super::fields::WINDOW;
use super::{mutation, query, rest, subscription};
use crate::devapi::schema::{opt, req, MethodSpec, Side, Ty, Verb};

const OBJ_WINDOW: Ty = Ty::Obj("Window");
const OBJ_APPEARANCE: Ty = Ty::Obj("Appearance");

pub(super) const METHODS: &[MethodSpec] = &[
    query("app.info", "The running app: version, process, platform, language and windows.", Side::Main, &[], Ty::Obj("AppInfo"), rest(Verb::Get, "/app")),
    query("app.version", "Versions of the app and of this API.", Side::Server, &[], Ty::Obj("Version"), rest(Verb::Get, "/app/version")),
    query("app.capabilities", "Transports, snapshot support, methods, event kinds and limits.", Side::Server, &[], Ty::Obj("Capabilities"), rest(Verb::Get, "/app/capabilities")),
    query("app.health", "Whether the server and the UI thread answer.", Side::Main, &[], Ty::Obj("Health"), rest(Verb::Get, "/health")),
    mutation("app.quit", "Quits the app (the reply comes first).", Side::Main, &[], Ty::Obj("Ack"), rest(Verb::Post, "/app/quit")),
    query(
        "app.perf",
        "Draws frames back to back and times them (layout, prepaint and paint), with the number of registered elements.",
        Side::Main,
        &[WINDOW, opt("frames", Ty::Int, "Frames to time (default 30, at most 600).")],
        Ty::Json,
        rest(Verb::Get, "/app/perf"),
    ),
    query("rpc.discover", "The OpenRPC document of this API.", Side::Server, &[], Ty::Json, rest(Verb::Get, "/openrpc.json")),
    query("windows.list", "Every open window.", Side::Main, &[], Ty::List(&OBJ_WINDOW), rest(Verb::Get, "/windows")),
    query("windows.get", "One window: title, bounds, viewport and scale factor.", Side::Main, &[WINDOW], OBJ_WINDOW, rest(Verb::Get, "/windows/{window}")),
    mutation(
        "windows.resize",
        "Sets a window's client size in logical pixels and waits for the new layout.",
        Side::Main,
        &[WINDOW, req("width", Ty::Float, "Client width."), req("height", Ty::Float, "Client height.")],
        OBJ_WINDOW,
        rest(Verb::Patch, "/windows/{window}"),
    ),
    query("appearance.get", "Theme mode, palette, density, type scale, language and reduced motion, with the choices.", Side::Main, &[WINDOW], OBJ_APPEARANCE, rest(Verb::Get, "/windows/{window}/appearance")),
    mutation(
        "appearance.set",
        "Changes any of theme mode, palette, density, type scale, language and reduced motion (saved like a Settings change).",
        Side::Main,
        &[
            WINDOW,
            opt("mode", Ty::Str, "dark, light or system."),
            opt("palette", Ty::Str, "Palette id."),
            opt("density", Ty::Str, "compact, comfortable or cozy."),
            opt("typeScale", Ty::Str, "small, default or large."),
            opt("locale", Ty::Str, "Language code (en, id, es, zh-CN, ja, fr, de, pt, ru, ar)."),
            opt("reducedMotion", Ty::Bool, "Reduced motion."),
        ],
        OBJ_APPEARANCE,
        rest(Verb::Patch, "/windows/{window}/appearance"),
    ),
    query("events.recent", "The most recent events (newest last).", Side::Server, &[opt("limit", Ty::Int, "At most this many (default 50).")], Ty::List(&Ty::Obj("Event")), rest(Verb::Get, "/events")),
    subscription(
        "events.subscribe",
        "Streams events: navigation, command, appearance, toast, window. JSON-RPC sessions get `events.event` notifications; REST serves Server-Sent Events.",
        &[opt("kinds", Ty::List(&Ty::Str), "Only these kinds (all when empty).")],
        Ty::Obj("Event"),
        rest(Verb::Get, "/events"),
    ),
    mutation("events.unsubscribe", "Ends a subscription of this session.", Side::Server, &[req("subscription", Ty::Str, "Subscription id.")], Ty::Obj("Ack"), None),
];
