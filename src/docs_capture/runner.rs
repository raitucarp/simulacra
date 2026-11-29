//! Running shots in one or both themes, starting the app again if a shot took it down, and
//! what happens to each picture ([`Output`]).

use super::app::{start, App};
use super::compare::Comparer;
use super::imaging::SheetWriter;
use super::publish::Publisher;
use super::shot::Shot;
use super::take::{take, Taken};
use crate::devapi::client::Result;
use std::path::PathBuf;
use std::time::Instant;

/// Where the pictures go.
pub enum Output {
    Publish(Publisher),
    Compare(Comparer),
}

impl Output {
    fn keep(&mut self, taken: &Taken, theme: &str) -> Result<()> {
        match self {
            Self::Publish(publisher) => publisher.add(taken, theme)?,
            Self::Compare(comparer) => comparer.add(taken, theme)?,
        }
        Ok(())
    }

    fn finish(self) -> Result<Vec<PathBuf>> {
        Ok(match self {
            Self::Publish(publisher) => publisher.finish()?,
            Self::Compare(comparer) => comparer.finish()?,
        })
    }
}

/// One run.
pub struct Run {
    pub binary: PathBuf,
    pub themes: Vec<&'static str>,
    pub output: Output,
    /// Where the contact sheets go.
    pub sheets: PathBuf,
    pub keep_profile: bool,
}

/// What came of it.
#[derive(Default)]
pub struct Summary {
    pub pictures: usize,
    pub failures: Vec<String>,
    /// Contact sheets, the manifest or the report.
    pub written: Vec<PathBuf>,
}

/// Runs `shots`.
pub async fn run(mut run: Run, shots: &[Shot]) -> Result<Summary> {
    let first = shots.first().map(Shot::window).unwrap_or(super::shot::WINDOW);
    let mut app = start(&run.binary, first, run.keep_profile).await?;
    let mut summary = Summary::default();
    for theme in run.themes.clone() {
        let mut sheets = SheetWriter::new(&run.sheets, theme);
        for shot in shots {
            if !app.is_running() {
                app = start(&run.binary, shot.window(), run.keep_profile).await?;
            }
            let failed = summary.failures.len();
            one(&app, shot, theme, &mut run.output, &mut sheets, &mut summary).await;
            // An app that does not answer any more (a native dialog holds it) is started again.
            if summary.failures.len() > failed && !answers(&app).await {
                println!("the app does not answer any more: starting it again");
                drop(app);
                app = start(&run.binary, shot.window(), run.keep_profile).await?;
            }
        }
        sheets.flush()?;
        summary.written.append(&mut sheets.written);
    }
    app.quit().await;
    summary.written.extend(run.output.finish()?);
    Ok(summary)
}

/// Whether the app's window still answers.
async fn answers(app: &App) -> bool {
    app.api.rpc("windows.list", serde_json::json!({})).await.is_ok()
}

/// Runs one shot in one theme, noting its failure.
async fn one(app: &App, shot: &Shot, theme: &str, output: &mut Output, sheets: &mut SheetWriter, summary: &mut Summary) {
    let started = Instant::now();
    let mut keep = |taken: Taken| -> Result<()> {
        sheets.add(&taken.id, &taken.image)?;
        output.keep(&taken, theme)?;
        summary.pictures += 1;
        Ok(())
    };
    let outcome = take(&app.api, shot, theme, &mut keep).await;
    let spent = started.elapsed().as_secs_f32();
    match outcome {
        Ok(()) => println!("{theme:5} {} ({spent:.1} s)", shot.id),
        Err(err) => {
            println!("{theme:5} {} FAILED: {err}", shot.id);
            summary.failures.push(format!("{} ({theme}): {err}", shot.id));
        }
    }
}
