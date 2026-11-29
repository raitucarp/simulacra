//! The comparison report: one self-contained HTML page beside the pictures it shows.

/// What became of a picture.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Same,
    /// Nothing was published under its id.
    New,
    Changed { same_size: bool, ratio: f64 },
}

/// One picture compared.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub id: String,
    pub theme: String,
    pub outcome: Outcome,
    /// What changed in the interface since the golden dump.
    pub differences: Vec<String>,
}

impl Comparison {
    fn is_quiet(&self) -> bool {
        self.outcome == Outcome::Same && self.differences.is_empty()
    }
}

const STYLE: &str = "body{font:14px/1.5 system-ui,sans-serif;margin:24px;color:#222;background:#fafafa}h2{margin:32px 0 4px;font-size:16px}\
.row{display:flex;gap:12px;align-items:flex-start}figure{margin:0;flex:1;min-width:0}figcaption{color:#666}img{max-width:100%;border:1px solid #ccc}ul{color:#444}";

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The report of `comparisons`.
pub fn page(comparisons: &[Comparison]) -> String {
    let quiet = comparisons.iter().filter(|comparison| comparison.is_quiet()).count();
    let body: String = comparisons.iter().filter(|comparison| !comparison.is_quiet()).map(section).collect();
    format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Screenshot comparison</title><style>{STYLE}</style><h1>Screenshot comparison</h1>\
         <p>{} pictures, {quiet} unchanged, {} to look at.</p>{body}\n",
        comparisons.len(),
        comparisons.len() - quiet
    )
}

fn section(comparison: &Comparison) -> String {
    let (id, theme) = (escaped(&comparison.id), escaped(&comparison.theme));
    let picture = |what: &str| format!("<figure><img src=\"{id}-{theme}-{what}.png\"><figcaption>{what}</figcaption></figure>");
    let (summary, pictures) = match &comparison.outcome {
        Outcome::Same => ("pixels unchanged".to_string(), picture("after")),
        Outcome::New => ("new".to_string(), picture("after")),
        Outcome::Changed { same_size: true, ratio } => (format!("{:.2} % of the pixels changed", ratio * 100.0), ["before", "after", "difference"].map(picture).concat()),
        Outcome::Changed { same_size: false, .. } => ("the size changed".to_string(), ["before", "after"].map(picture).concat()),
    };
    let list: String = comparison.differences.iter().map(|line| format!("<li>{}</li>", escaped(line))).collect();
    let list = if list.is_empty() { list } else { format!("<ul>{list}</ul>") };
    format!("<h2>{id} ({theme})</h2><p>{summary}</p><div class=\"row\">{pictures}</div>{list}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_pictures_are_counted_and_the_others_shown() {
        let one = |id: &str, outcome: Outcome, differences: &[&str]| Comparison { id: id.into(), theme: "dark".into(), outcome, differences: differences.iter().map(|d| d.to_string()).collect() };
        let html = page(&[one("same", Outcome::Same, &[]), one("moved", Outcome::Changed { same_size: true, ratio: 0.125 }, &["a: text was \"<x>\""]), one("fresh", Outcome::New, &[])]);
        assert!(html.contains("3 pictures, 1 unchanged, 2 to look at"));
        assert!(html.contains("12.50 %") && html.contains("moved-dark-difference.png") && html.contains("&lt;x&gt;"));
        assert!(!html.contains("same-dark"));
    }
}
