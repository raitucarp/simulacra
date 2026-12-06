//! Publications at the edge: writing a writer's files to disk, and the user's own git
//! committing and pushing them (a repository's folder, or a `gh-pages` branch for GitHub
//! Pages). Git runs with the user's configuration and credential helper; nothing here asks
//! for or stores a token.

use crate::domain::publish::target::{git_steps, pages_steps, GitStep};
use crate::domain::publish::{PubBody, PubFile};
use std::path::Path;
use std::process::Command;

/// Writes `files` under `dir` (folders made as needed); a picture whose source is gone is
/// skipped. How many were written.
pub fn write_files(dir: &Path, files: &[PubFile]) -> Result<usize, String> {
    let mut written = 0;
    for file in files {
        let path = dir.join(file.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        match &file.body {
            PubBody::Bytes(bytes) => std::fs::write(&path, bytes).map_err(|err| err.to_string())?,
            PubBody::Copy(source) if source.is_file() => drop(std::fs::copy(source, &path).map_err(|err| err.to_string())?),
            PubBody::Copy(_) => continue,
        }
        written += 1;
    }
    Ok(written)
}

/// Writes the one file of a single-file format to `path`.
pub fn write_single(path: &Path, files: &[PubFile]) -> Result<(), String> {
    match files.first().map(|file| &file.body) {
        Some(PubBody::Bytes(bytes)) => std::fs::write(path, bytes).map_err(|err| err.to_string()),
        _ => Err("nothing was written".to_string()),
    }
}

fn git(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// `CREATE_NO_WINDOW` (winbase.h).
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// Runs each step in `dir`, stopping at the first that fails (a commit with nothing to commit
/// is not a failure).
pub fn run_git(dir: &Path, steps: &[GitStep]) -> Result<(), String> {
    for GitStep(args) in steps {
        let out = git(dir).args(args).output().map_err(|err| format!("git: {err}"))?;
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let nothing = args.first().is_some_and(|a| a == "commit") && said.contains("nothing to commit");
        if !out.status.success() && !nothing {
            return Err(format!("git {}: {}", args.first().map_or("", String::as_str), said.trim()));
        }
    }
    Ok(())
}

/// The `origin` URL of the repository at `repo`.
pub fn origin_url(repo: &Path) -> Result<String, String> {
    let out = git(repo).args(["remote", "get-url", "origin"]).output().map_err(|err| format!("git: {err}"))?;
    let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && !url.is_empty() { Ok(url) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// Writes `files` into `subfolder` of the repository at `repo`, commits them as `message` and
/// pushes.
pub fn to_git(repo: &Path, subfolder: &str, files: &[PubFile], message: &str) -> Result<(), String> {
    write_files(&repo.join(subfolder), files)?;
    run_git(repo, &git_steps(subfolder, message))
}

/// Writes the site `files` to the staging folder `staging` (emptied first, its `.git` kept),
/// commits them as the only commit of `gh-pages` and force-pushes that branch to the `origin`
/// of `repo`. Returns the remote pushed to.
pub fn to_pages(repo: &Path, staging: &Path, files: &[PubFile], message: &str) -> Result<String, String> {
    let remote = origin_url(repo)?;
    std::fs::create_dir_all(staging).map_err(|err| err.to_string())?;
    for entry in std::fs::read_dir(staging).map_err(|err| err.to_string())?.flatten() {
        if entry.file_name() == ".git" {
            continue;
        }
        let path = entry.path();
        let gone = if path.is_dir() { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        gone.map_err(|err| err.to_string())?;
    }
    write_files(staging, files)?;
    std::fs::write(staging.join(".nojekyll"), "").map_err(|err| err.to_string())?;
    run_git(staging, &pages_steps(&remote, message))?;
    Ok(remote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_written_under_their_folders() {
        let dir = std::env::temp_dir().join(format!("simulacra-publish-{}", std::process::id()));
        let files = vec![PubFile::text("index.html", "<p>hi</p>".into()), PubFile::text("entries/01-a.html", "a".into()), PubFile { path: "media/gone.png".into(), body: PubBody::Copy("no/such/file.png".into()) }];
        assert_eq!(write_files(&dir, &files), Ok(2));
        assert_eq!(std::fs::read_to_string(dir.join("entries").join("01-a.html")).ok().as_deref(), Some("a"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
