//! `kit/<pack>.html`: a checklist of every generation of a pack in catalog order, pending jobs
//! first with everything Flow needs, done jobs (already in the inbox) collapsed at the end.

use super::html::{escape, FOOT, HEAD};
use super::jobs::{anchor_asset, reference_asset, KitJob};
use std::path::{Component, Path};

/// What the page shows besides the jobs.
pub struct PageContext<'a> {
    pub pack: &'a str,
    /// The folder the page is written to (references are linked relative to it).
    pub page_dir: &'a Path,
    /// The repository root (local files are named relative to it).
    pub repo: &'a Path,
    /// The pack's anchor image (`anchors/<pack>-1.jpg`).
    pub anchor: &'a Path,
}

/// `target` as a URL relative to `from` (`../sheets/flat/empty-01.png`), or a `file:` URL
/// when the two share no root.
pub fn relative_url(from: &Path, target: &Path) -> String {
    let (from, target): (Vec<Component>, Vec<Component>) = (from.components().collect(), target.components().collect());
    let common = from.iter().zip(&target).take_while(|(a, b)| a == b).count();
    if common == 0 {
        return format!("file:///{}", target.iter().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/").trim_start_matches('/'));
    }
    let ups = std::iter::repeat_n("..".to_string(), from.len() - common);
    ups.chain(target[common..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned())).collect::<Vec<_>>().join("/")
}

/// `path` relative to the repository (with `/`), or as it is.
fn local_name(repo: &Path, path: &Path) -> String {
    path.strip_prefix(repo).map_or_else(|_| path.display().to_string(), |rel| rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// The card of one pending job (`number` counts from 1).
fn card(ctx: &PageContext, job: &KitJob, number: usize) -> String {
    let thumb = if job.reference.is_file() {
        format!(r#"<img src="{}" alt="reference of {}" loading="lazy">"#, escape(&relative_url(ctx.page_dir, &job.reference)), escape(&job.id))
    } else {
        format!(r#"<p class="missing">No reference image yet: run <code>illustration-{}</code>.</p>"#, if job.sheet { "sheets" } else { "refs" })
    };
    let upload = |file: &Path| format!("<small>Not in the picker? Upload <code>{}</code> (it then shows under its own file name).</small>", escape(&local_name(ctx.repo, file)));
    let (anchor, reference) = (anchor_asset(ctx.pack), reference_asset(&job.id));
    let save_as = format!("tools/illustrations/inbox/{}/{}.jpg", ctx.pack, job.id);
    format!(
        r#"<section class="job" id="job-{number}">
<h2><span class="n">{number}</span><code>{id}</code><span class="kind">{kind}</span></h2>
<div class="row">{thumb}<div>
<ol class="steps">
<li>Add ingredients, in this order: <code>{anchor}</code> {anchor_upload}, then <code>{reference}</code> {ref_upload}</li>
<li>Aspect <b>{aspect}</b>, <b>x2 outputs</b>.</li>
<li>Paste the prompt and generate; pick the better one, <b>Download → 2K Upscaled</b>.</li>
<li>Save as <code>{save_as}</code>, or leave it in Downloads for <code>illustration-kit file {pack}</code>.</li>
</ol>
<textarea id="p-{number}" readonly>{prompt}</textarea>
<button type="button" data-copy="p-{number}">Copy prompt</button>
</div></div>
</section>
"#,
        id = escape(&job.id),
        kind = if job.sheet { "sheet" } else { "single" },
        anchor = escape(&anchor),
        anchor_upload = upload(ctx.anchor),
        reference = escape(&reference),
        ref_upload = upload(&job.reference),
        aspect = escape(&job.aspect),
        save_as = escape(&save_as),
        pack = escape(ctx.pack),
        prompt = escape(&job.prompt),
    )
}

/// The whole page.
pub fn render_page(ctx: &PageContext, jobs: &[KitJob]) -> String {
    let (pending, done): (Vec<&KitJob>, Vec<&KitJob>) = jobs.iter().partition(|job| !job.done);
    let mut html = HEAD.replace("{title}", &escape(&format!("{} generation kit", ctx.pack)));
    html += &format!("<h1>{} generation kit</h1>\n", escape(ctx.pack));
    html += &format!(
        "<p class=\"intro\">{} to do, {} done. In Flow, use a Nano Banana model whose run costs 0 credits. Download in this order: <code>illustration-kit file {}</code> gives your downloads to the open jobs from the top (a skipped job: <code>--as ID</code>).</p>\n",
        pending.len(),
        done.len(),
        escape(ctx.pack)
    );
    for (index, job) in pending.iter().enumerate() {
        html += &card(ctx, job, index + 1);
    }
    if !done.is_empty() {
        html += &format!("<details class=\"done\"><summary>{} done (in the inbox)</summary><ol>\n", done.len());
        done.iter().for_each(|job| html += &format!("<li><code>{}</code></li>\n", escape(&job.id)));
        html += "</ol></details>\n";
    }
    html + FOOT
}
