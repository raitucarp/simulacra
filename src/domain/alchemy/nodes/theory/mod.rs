//! Theory: lenses from literary theory that annotate a text sentence by sentence: Propp's
//! functions of the folktale, Greimas's actants, Genette's order, duration and focalization,
//! Bakhtin's voices, Barthes's five codes, and Kristeva's intertext (phrases shared with your
//! other posts). Each sentence is marked with the first category whose cue words it holds;
//! the counts come out as metrics. The cues are a reader's rules of thumb, not a parser.

pub mod cues;
mod kristeva;

pub use kristeva::intertext;

use super::super::kind::NodeKind;
use super::super::metrics::Metrics;
use super::super::text::{has_cue, sentences};
use super::super::value::Value;
use super::Args;

/// A category of a lens and the cue words that signal it.
pub struct Category {
    /// Metric key (`alchemy.metric.<key>`) and the tag written into the annotation.
    pub key: &'static str,
    pub cues: &'static [&'static str],
}

pub(super) fn run(args: &Args) -> Vec<Value> {
    let text = args.text(0);
    let lens: &[Category] = match args.node.kind {
        NodeKind::Propp => cues::PROPP,
        NodeKind::Greimas => cues::GREIMAS,
        NodeKind::Genette => cues::GENETTE,
        NodeKind::Bakhtin => cues::BAKHTIN,
        NodeKind::Barthes => cues::BARTHES,
        _ => return kristeva_values(args, &text),
    };
    let (annotated, metrics) = annotate(&text, lens);
    vec![Value::Fragments(annotated), Value::Metrics(metrics)]
}

/// Every sentence of `text` that some category of `lens` claims, as `[key] sentence`, and
/// how many sentences each category claimed (categories in the lens's order).
pub fn annotate(text: &str, lens: &[Category]) -> (Vec<String>, Metrics) {
    let mut counts = vec![0usize; lens.len()];
    let mut annotated = Vec::new();
    for sentence in sentences(text) {
        let lower = sentence.to_lowercase();
        if let Some(index) = lens.iter().position(|category| has_cue(&lower, category.cues)) {
            counts[index] += 1;
            annotated.push(format!("[{}] {sentence}", lens[index].key));
        }
    }
    let metrics = lens.iter().zip(counts).filter(|(_, count)| *count > 0).fold(Metrics::default(), |metrics, (category, count)| metrics.stat(category.key, count as f64));
    (annotated, metrics)
}

fn kristeva_values(args: &Args, text: &str) -> Vec<Value> {
    let found = intertext(text, args.library, args.node.count("phrase"));
    let metrics = Metrics::default().stat("echoes", found.lines.len() as f64).stat("echoed_posts", found.posts.len() as f64);
    vec![Value::Fragments(found.lines), Value::Posts(found.posts), Value::Metrics(metrics)]
}
