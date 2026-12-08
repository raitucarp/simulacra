//! Research canvases in the store. A canvas is a post of the canvas kind written by the
//! user's persona: its text is the canvas's name and its board lives in `kind_json`. Board
//! changes are saved in place (no new version per move); renaming goes through the usual
//! edit, which keeps versions. Sticky notes are ordinary posts of the user's.

use super::{require_persona, AppState};
use crate::domain::canvas::arrange::fan_out;
use crate::domain::canvas::geometry::{CARD_WIDTH, STICKY_WIDTH};
use crate::domain::canvas::{CanvasItem, CanvasSpec, Connection, Template};
use crate::domain::post::PostKind;
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};

fn not_a_canvas(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("canvas '{id}' not found"))
}

impl AppState {
    /// The active network's canvases, most recently made first.
    pub fn canvases(&self) -> Vec<&Post> {
        self.current_network_posts().filter(|post| post.kind.canvas().is_some()).collect()
    }

    /// The board of canvas `id`.
    pub fn canvas_spec(&self, id: &PostId) -> Option<&CanvasSpec> {
        self.get_post(id).and_then(|post| post.kind.canvas())
    }

    /// The canvases `post` is placed on.
    pub fn canvases_holding(&self, post: &PostId) -> Vec<PostId> {
        self.canvases().into_iter().filter(|canvas| canvas.kind.canvas().is_some_and(|spec| spec.holds(post))).map(|canvas| canvas.id.clone()).collect()
    }

    /// Makes a canvas named `name` holding `spec`, written by the current persona.
    pub fn create_canvas(&mut self, name: &str, spec: CanvasSpec) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, name, None, None, None, None, None)?;
        post.kind = PostKind::Canvas(Box::new(spec));
        self.commit_post(post)?;
        Ok(id)
    }

    /// Saves `spec` as the board of canvas `id` (tidied first).
    pub fn save_canvas(&mut self, id: &PostId, spec: CanvasSpec) -> Result<()> {
        let position = self.post_position(id).filter(|&at| self.posts[at].kind.canvas().is_some()).ok_or_else(|| not_a_canvas(id))?;
        self.posts[position].kind = PostKind::Canvas(Box::new(spec.tidied()));
        match self.db.as_ref() {
            Some(db) => db.save_post(&self.posts[position]),
            None => Ok(()),
        }
    }

    /// Places `post` on canvas `id` beside what is there; `false` when it already was.
    pub fn place_on_canvas(&mut self, id: &PostId, post: &PostId) -> Result<bool> {
        let mut spec = self.canvas_spec(id).cloned().ok_or_else(|| not_a_canvas(id))?;
        if spec.holds(post) {
            return Ok(false);
        }
        let taken: Vec<_> = spec.items.iter().map(CanvasItem::rect).collect();
        let origin = spec.bounds().unwrap_or_default();
        let (x, y) = fan_out(&origin, 1, CARD_WIDTH, &taken).first().copied().unwrap_or_default();
        spec.place(CanvasItem::at(post, x, y));
        self.save_canvas(id, spec)?;
        Ok(true)
    }

    /// Writes a sticky note reading `text` (an ordinary post of the user's) and puts it on
    /// canvas `id` at (`x`, `y`).
    pub fn add_sticky(&mut self, id: &PostId, text: &str, (x, y): (i32, i32)) -> Result<PostId> {
        let mut spec = self.canvas_spec(id).cloned().ok_or_else(|| not_a_canvas(id))?;
        let note = self.write_note(text)?;
        spec.place(CanvasItem { width: STICKY_WIDTH, sticky: true, ..CanvasItem::at(&note, x, y) });
        self.save_canvas(id, spec)?;
        Ok(note)
    }

    /// Writes `text` as an ordinary post of the user's (a sticky or a "why" note) without
    /// touching the composer's draft.
    pub fn write_note(&mut self, text: &str) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        let note = Self::new_post_id();
        let post = Post::create_with_attachments(note.clone(), self.active_network_id.clone(), author.id, text, None, None, None, None, None)?;
        self.commit_post(post)?;
        Ok(note)
    }

    /// Makes a canvas from a starter board: its groups (named by `text`, which translates a
    /// locale key), its sticky notes and the connections between them.
    pub fn create_canvas_from(&mut self, name: &str, template: Template, text: impl Fn(&str) -> String) -> Result<PostId> {
        let seeds = template.groups();
        let mut spec = CanvasSpec { template: Some(template), ..CanvasSpec::default() };
        for (index, seed) in seeds.iter().enumerate() {
            let label = text(&template.text_key(seed.part));
            spec.groups.push(crate::domain::canvas::CanvasGroup { id: index as u32 + 1, label, rect: seed.rect, tint: seed.tint, parent: seed.parent.map(|p| p as u32 + 1) });
        }
        let id = self.create_canvas(name, spec)?;
        let notes: Vec<PostId> = template.notes().into_iter().map(|note| self.add_sticky(&id, &text(&template.text_key(note.part)), note.at)).collect::<Result<_>>()?;
        let mut spec = self.canvas_spec(&id).cloned().unwrap_or_default();
        for (from, to, kind) in template.links() {
            let _ = spec.connect(Connection::new(0, &notes[from], &notes[to], kind));
        }
        self.save_canvas(&id, spec)?;
        Ok(id)
    }

    /// The replies to and quotes of `post` in the active network, oldest first (for "Expand").
    pub fn replies_and_quotes(&self, post: &PostId) -> Vec<PostId> {
        let mut found: Vec<&Post> = self.current_network_posts().filter(|p| p.reply_to_id.as_ref() == Some(post) || p.quote_id.as_ref() == Some(post)).collect();
        found.sort_by_key(|p| p.created_at);
        found.into_iter().map(|p| p.id.clone()).collect()
    }
}
