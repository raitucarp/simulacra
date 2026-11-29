//! The named object types results are made of. JSON keys are lower camel case on every façade.

use super::{opt, Field, Ty, TypeDef};

const S: Ty = Ty::Str;
const I: Ty = Ty::Int;
const F: Ty = Ty::Float;
const B: Ty = Ty::Bool;
const J: Ty = Ty::Json;
const STRS: Ty = Ty::List(&Ty::Str);

const fn ty(name: &'static str, doc: &'static str, fields: &'static [Field]) -> TypeDef {
    TypeDef { name, doc, fields }
}

/// Every object type, by name.
pub const TYPES: &[TypeDef] = &[
    ty("Ack", "Acknowledges a command.", &[opt("ok", B, "Whether it was done."), opt("message", S, "What happened.")]),
    ty("AppInfo", "The running app.", &[
        opt("name", S, "Product name."), opt("version", S, "App version."), opt("pid", I, "Process id."),
        opt("os", S, "windows, macos or linux."), opt("debug", B, "A debug build."), opt("locale", S, "Interface language code."),
        opt("activeNetwork", S, "Id of the active network."), opt("windowCount", I, "Open windows."), opt("startedAt", S, "RFC 3339 start time."),
    ]),
    ty("Version", "Versions of the app and of this API.", &[opt("version", S, "App version."), opt("apiVersion", S, "API version (major.minor).")]),
    ty("Capabilities", "What this build and platform can do.", &[
        opt("apiVersion", S, "API version."), opt("transports", J, "Endpoint URLs and ports."), opt("snapshots", J, "Snapshot support and formats."),
        opt("methods", STRS, "Every method name."), opt("events", STRS, "Event kinds."), opt("limits", J, "Request limits."),
    ]),
    ty("Health", "Liveness of the server and the UI thread.", &[opt("ok", B, "Healthy."), opt("uptimeMs", I, "Server uptime."), opt("mainThreadMs", I, "UI thread round trip.")]),
    ty("Bounds", "A rectangle in logical pixels (window coordinates).", &[opt("x", F, "Left."), opt("y", F, "Top."), opt("width", F, "Width."), opt("height", F, "Height.")]),
    ty("Window", "An open window.", &[
        opt("id", S, "`main`, `splash` or `window-<n>`."), opt("kind", S, "main, splash or other."), opt("title", S, "Window title."),
        opt("active", B, "Has keyboard focus."), opt("bounds", Ty::Obj("Bounds"), "Outer bounds on the desktop."),
        opt("viewport", Ty::Obj("Bounds"), "Drawable area."), opt("scaleFactor", F, "Device pixels per logical pixel."), opt("appearance", S, "light or dark (the system's)."),
    ]),
    ty("Appearance", "Theme, density, language and motion.", &[
        opt("mode", S, "dark, light or system."), opt("palette", S, "Active palette id."), opt("density", S, "compact, comfortable or cozy."),
        opt("typeScale", S, "small, default or large."), opt("locale", S, "Interface language code."), opt("reducedMotion", B, "Reduced motion."),
        opt("palettes", STRS, "Palette ids."), opt("modes", STRS, "Mode ids."), opt("densities", STRS, "Density ids."), opt("locales", STRS, "Language codes."),
    ]),
    ty("Snapshot", "A PNG capture kept by the server.", &[
        opt("id", S, "Snapshot id."), opt("window", S, "Window id."), opt("target", S, "window, element:<path> or region."),
        opt("width", I, "Width in device pixels."), opt("height", I, "Height in device pixels."), opt("sha256", S, "SHA-256 of the PNG (the ETag)."),
        opt("bytes", I, "PNG size."), opt("scaleFactor", F, "Device pixels per logical pixel."), opt("bounds", Ty::Obj("Bounds"), "Captured area (logical)."),
        opt("createdAt", S, "RFC 3339 time."), opt("url", S, "REST location of the PNG."), opt("data", S, "Base64 PNG (when `inline`)."),
    ]),
    ty("Element", "A registered UI element from the last frame.", &[
        opt("path", S, "Element path (segments joined by `/`)."), opt("id", S, "Last path segment."), opt("role", S, "Accessibility role."),
        opt("label", S, "Accessibility label."), opt("value", S, "Accessibility value."), opt("description", S, "Accessibility description."),
        opt("placeholder", S, "Placeholder."), opt("text", S, "Text painted inside."), opt("checked", B, "Checked."), opt("selected", B, "Selected."),
        opt("expanded", B, "Expanded."), opt("disabled", B, "Disabled."), opt("visible", B, "Painted inside the window."),
        opt("focused", B, "Holds (or contains) keyboard focus."), opt("bounds", Ty::Obj("Bounds"), "Bounds (logical)."), opt("depth", I, "Path length."),
    ]),
    ty("Difference", "One difference between an expected and the actual UI dump.", &[
        opt("path", S, "Stable element path."), opt("kind", S, "missing, unexpected or changed."), opt("field", S, "Changed field."),
        opt("expected", J, "Expected value."), opt("actual", J, "Actual value."),
    ]),
    ty("Diff", "Expected versus actual UI.", &[opt("equal", B, "No differences."), opt("differences", Ty::List(&Ty::Obj("Difference")), "Differences, by path."), opt("summary", J, "Counts per kind.")]),
    ty("InputResult", "A dispatched input.", &[opt("action", S, "Input kind."), opt("x", F, "Pointer x (logical)."), opt("y", F, "Pointer y (logical)."), opt("target", S, "Path of the targeted element.")]),
    ty("WaitResult", "The end of a wait.", &[
        opt("ok", B, "The condition held."), opt("settled", B, "The UI stopped changing (idle)."), opt("waitedMs", I, "Time waited."),
        opt("frames", I, "Frames drawn."), opt("element", Ty::Obj("Element"), "The awaited element."),
    ]),
    ty("Route", "Where the main window is.", &[
        opt("tab", S, "Navigation tab."), opt("settingsOpen", B, "Settings open."), opt("settingsTab", S, "Settings category."),
        opt("composerOpen", B, "Composer open."), opt("paletteOpen", B, "Command palette open."), opt("shortcutsOpen", B, "Shortcut sheet open."),
        opt("forgeOpen", B, "Agent Forge open."), opt("onboardingOpen", B, "Welcome open."), opt("selectedPost", S, "Post open in the inspector."),
        opt("docsPage", S, "Page open in the docs (the home page is empty)."),
    ]),
    ty("Command", "A palette command.", &[opt("key", S, "Wire key."), opt("title", S, "Localized title."), opt("kind", S, "screen or action."), opt("runnable", B, "Does something."), opt("listed", B, "Offered by the palette.")]),
    ty("Action", "A gpui action.", &[opt("name", S, "Action name (`namespace::Name`).")]),
    ty("StateSummary", "Counts of the loaded store.", &[
        opt("activeNetwork", S, "Active network id."), opt("activeProfile", S, "Active persona id."), opt("activeTab", S, "Navigation tab."),
        opt("networks", I, "Networks."), opt("posts", I, "Posts."), opt("profiles", I, "Profiles."), opt("documents", I, "Documents."),
    ]),
    ty("Post", "A post.", &[
        opt("id", S, "Post id."), opt("networkId", S, "Network id."), opt("authorId", S, "Author profile id."), opt("authorName", S, "Author name."),
        opt("content", S, "Text."), opt("createdAt", S, "RFC 3339 time."), opt("replyToId", S, "Parent post."), opt("quoteId", S, "Quoted post."),
        opt("likes", I, "Likes."), opt("repliesCount", I, "Replies."),
    ]),
    ty("Network", "A network.", &[
        opt("id", S, "Network id."), opt("name", S, "Name."), opt("slug", S, "Slug."), opt("description", S, "Description."),
        opt("active", B, "The active network."), opt("docCount", I, "Documents."), opt("agentCount", I, "Agents."),
    ]),
    ty("Event", "Something that happened in the app.", &[opt("seq", I, "Sequence number."), opt("kind", S, "navigation, command, appearance, toast…"), opt("at", S, "RFC 3339 time."), opt("data", J, "Details.")]),
    ty("EventSubscription", "An event subscription of a streaming session.", &[opt("subscription", S, "Subscription id."), opt("kinds", STRS, "Kinds delivered (all when empty).")]),
];

/// The object type called `name`.
pub fn type_def(name: &str) -> Option<&'static TypeDef> {
    TYPES.iter().find(|def| def.name == name)
}
