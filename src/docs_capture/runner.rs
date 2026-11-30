//! Running shots in one or both themes, starting the app again if a shot took it down, and
//! what happens to each picture ([`Output`]).

use super::ai::StandIn;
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

/// The app of a run, and the stand-in AI while the shot being run needs it.
struct Session {
    binary: PathBuf,
    keep: bool,
    app: Option<App>,
    ai: Option<StandIn>,
}

impl Session {
    /// The app for `shot`: the running one, or a fresh one when it ended, was dropped after a
    /// failure, or when the shot needs the stand-in AI and the last did not (or the reverse), so
    /// nothing leaks from one kind to the other.
    async fn app_for(&mut self, shot: &Shot) -> Result<&App> {
        let alive = self.app.as_mut().is_some_and(App::is_running);
        if !alive || self.ai.is_some() != shot.ai {
            self.app = None;
            // The stand-in keeps running through a restart; it changes only when the need does.
            if self.ai.is_some() != shot.ai {
                self.ai = None;
                if shot.ai {
                    self.ai = Some(StandIn::start().await?);
                }
            }
            self.app = Some(start(&self.binary, shot.window(), self.keep).await?);
        }
        Ok(self.app.as_ref().ok_or("the app is not running")?)
    }
}

/// Runs `shots`.
pub async fn run(mut run: Run, shots: &[Shot]) -> Result<Summary> {
    let mut session = Session { binary: run.binary.clone(), keep: run.keep_profile, app: None, ai: None };
    let mut summary = Summary::default();
    for theme in run.themes.clone() {
        let mut sheets = SheetWriter::new(&run.sheets, theme);
        for shot in shots {
            // What earlier shots left behind can fail one: it gets a second try in a fresh app.
            for again in [true, false] {
                let app = session.app_for(shot).await?;
                let Err(err) = one(app, shot, theme, &mut run.output, &mut sheets, &mut summary).await else { break };
                println!("{theme:5} {} FAILED: {err}", shot.id);
                session.app = None;
                if !again {
                    summary.failures.push(format!("{} ({theme}): {err}", shot.id));
                }
            }
        }
        sheets.flush()?;
        summary.written.append(&mut sheets.written);
    }
    if let Some(app) = session.app.take() {
        app.quit().await;
    }
    summary.written.extend(run.output.finish()?);
    Ok(summary)
}

/// Runs one shot in one theme.
async fn one(app: &App, shot: &Shot, theme: &str, output: &mut Output, sheets: &mut SheetWriter, summary: &mut Summary) -> Result<()> {
    let started = Instant::now();
    let mut keep = |taken: Taken| -> Result<()> {
        sheets.add(&taken.id, &taken.image)?;
        output.keep(&taken, theme)?;
        summary.pictures += 1;
        Ok(())
    };
    take(&app.api, shot, theme, &mut keep).await?;
    println!("{theme:5} {} ({:.1} s)", shot.id, started.elapsed().as_secs_f32());
    Ok(())
}
