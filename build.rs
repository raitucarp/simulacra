//! Marks builds compiled without optimisation (`opt-level = 0`, which CI uses for tests because it
//! compiles several times faster) with `cfg(unoptimized)`, so timing guards in tests can widen
//! their budget instead of failing on code the compiler did not optimise. On Windows it also puts
//! the app icon into the executable, where the taskbar looks for it.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(unoptimized)");
    if std::env::var("OPT_LEVEL").as_deref() == Ok("0") {
        println!("cargo::rustc-cfg=unoptimized");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_icon();
    }
}

/// Compiles `packaging/windows/simulacra.rc` (icon resource 1 from `packaging/icons/icon.ico`)
/// into the binaries. Without it Windows shows its blank default icon in the taskbar.
fn embed_icon() {
    let icons = std::path::Path::new("packaging/icons");
    let rc_file = std::path::Path::new("packaging/windows/simulacra.rc");
    println!("cargo::rerun-if-changed={}", rc_file.display());
    println!("cargo::rerun-if-changed={}", icons.join("icon.ico").display());
    embed_resource::compile(rc_file, embed_resource::ParamsIncludeDirs([icons]))
        .manifest_required()
        .unwrap_or_else(|err| panic!("the app icon could not be embedded: {err}"));
}
