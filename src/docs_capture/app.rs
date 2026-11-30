//! The app under capture: started in the background mode on a throw-away profile, with its
//! developer API on a free port behind a random token, and quit through the API.

use crate::devapi::client::{DevApi, Error, Result};
use crate::devapi::config::{DISCOVERY_FILE, ENV_ENABLE, ENV_HTTP_PORT, ENV_TCP_PORT, ENV_TOKEN};
use crate::devapi::token;
use serde_json::Value;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

const FOLDER: &str = "simulacra-capture";
/// Where the vault sits in the throw-away folder (Settings shows the end of this path).
const VAULT: &str = "Arya Wiratama/Documents/Simulacra";
const DATABASE: &str = "simulacra.db";
const LOG: &str = "app.log";
/// The port Settings › Advanced shows in pictures, when it is free.
const PORT: u16 = 47713;
/// How long the app may take to start, and to quit.
const START_TIMEOUT: Duration = Duration::from_secs(120);
const QUIT_TIMEOUT: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(100);

/// A running app.
pub struct App {
    child: Child,
    pub api: DevApi,
    /// The throw-away folder.
    root: PathBuf,
    keep: bool,
}

/// The app binary beside this one.
pub fn default_binary() -> PathBuf {
    let name = format!("simulacra{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join(&name))).unwrap_or_else(|| PathBuf::from(name))
}

/// Starts `binary` on a fresh profile with a main window of `size`; `keep` leaves the profile.
pub async fn start(binary: &Path, size: (f64, f64), keep: bool) -> Result<App> {
    let root = throw_away_folder();
    let profile: PathBuf = root.join(VAULT).components().collect();
    std::fs::create_dir_all(&profile)?;
    let mut child = command(binary, size, &profile)?.spawn().map_err(|err| format!("{}: {err}", binary.display()))?;
    match DevApi::discover(&profile.join(DISCOVERY_FILE), START_TIMEOUT).await {
        Ok(api) => Ok(App { child, api, root, keep }),
        Err(err) => {
            let _ = child.kill();
            let log = std::fs::read_to_string(profile.join(LOG)).unwrap_or_default();
            Err(Error::from(format!("the app did not start: {err}\n{log}")))
        }
    }
}

/// A new folder: always the same one when it is free (its path shows in Settings).
fn throw_away_folder() -> PathBuf {
    let folder = std::env::temp_dir().join(FOLDER);
    match std::fs::create_dir(&folder) {
        Ok(()) => folder,
        Err(_) => folder.with_file_name(format!("{FOLDER}-{}", uuid::Uuid::new_v4().simple())),
    }
}

fn command(binary: &Path, (width, height): (f64, f64), profile: &Path) -> Result<Command> {
    let log = File::create(profile.join(LOG))?;
    let mut command = Command::new(binary);
    command
        .current_dir(profile) // relative attachment paths of the demo data
        .env("SIMULACRA_DB_PATH", profile.join(DATABASE))
        .env("SIMULACRA_WINDOW", "background")
        .env("SIMULACRA_WINDOW_SIZE", format!("{width}x{height}"))
        .env(ENV_ENABLE, "1")
        .env(ENV_TOKEN, token::generate())
        .env(ENV_HTTP_PORT, port().to_string())
        .env(ENV_TCP_PORT, "off")
        .env("TZ", "UTC")
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    without_console(&mut command);
    Ok(command)
}

/// [`PORT`], or any free port when something else has it.
fn port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", PORT)).map_or(0, |_| PORT)
}

/// A debug build is a console program: no console window may open.
#[cfg(windows)]
fn without_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn without_console(_: &mut Command) {}

impl App {
    /// Whether the app still runs.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Quits through the API and waits until the process is gone.
    pub async fn quit(mut self) {
        let _ = self.api.rpc("app.quit", Value::Null).await;
        let until = Instant::now() + QUIT_TIMEOUT;
        while self.is_running() && Instant::now() < until {
            tokio::time::sleep(POLL).await;
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if self.is_running() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if !self.keep {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}
