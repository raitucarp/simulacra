//! The discovery file `<data dir>/dev-api.json`: where the server listens, its token and the
//! process id, so automation finds a running app. Only its owner may read it (mode 0600 on Unix,
//! a protected owner-only DACL on Windows); it is removed when the server stops.

use jiff::Timestamp;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;

/// The document.
pub fn document(http_port: u16, tcp_port: Option<u16>, token: &str) -> Value {
    let http = format!("http://127.0.0.1:{http_port}");
    json!({
        "http": http,
        "httpPort": http_port,
        "tcp": tcp_port,
        "token": token,
        "pid": std::process::id(),
        "rest": format!("{http}/api/v1"),
        "rpc": format!("{http}/rpc"),
        "ws": format!("ws://127.0.0.1:{http_port}/ws"),
        "graphql": format!("{http}/graphql"),
        "version": env!("CARGO_PKG_VERSION"),
        "apiVersion": crate::devapi::catalogue::API_VERSION,
        "startedAt": Timestamp::now().to_string(),
    })
}

/// Writes `document` to `path`, readable by its owner only.
pub fn write(path: &Path, document: &Value) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let _ = std::fs::remove_file(path);
    let mut file = create_private(path)?;
    restrict(path)?;
    file.write_all(serde_json::to_string_pretty(document).unwrap_or_default().as_bytes())?;
    file.sync_all()
}

/// Removes the file if it still names this process.
pub fn remove(path: &Path) {
    let ours = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|doc| doc.get("pid").and_then(Value::as_u64) == Some(u64::from(std::process::id())));
    if ours {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(unix)]
fn create_private(path: &Path) -> io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
}

#[cfg(not(unix))]
fn create_private(path: &Path) -> io::Result<std::fs::File> {
    std::fs::OpenOptions::new().write(true).create_new(true).open(path)
}

#[cfg(not(windows))]
fn restrict(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Replaces the (inherited) DACL with a protected one granting the owner alone full access.
#[cfg(windows)]
fn restrict(path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows::Win32::Security::{SetFileSecurityW, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};
    let sddl: Vec<u16> = "D:P(A;;FA;;;OW)".encode_utf16().chain(Some(0)).collect();
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: both strings are NUL-terminated UTF-16 that outlive the calls; the descriptor the
    // first call allocates is only read by the second and freed once, right after.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(PCWSTR(sddl.as_ptr()), SDDL_REVISION_1, &mut descriptor, None).map_err(io::Error::other)?;
        let applied = SetFileSecurityW(PCWSTR(wide.as_ptr()), DACL_SECURITY_INFORMATION, descriptor);
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        if !applied.as_bool() {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
