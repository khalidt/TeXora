//! The assistant's conversations, kept per presentation, and the changes it proposes.
//!
//! The assistant never changes a file by itself. When the speaker asks for notes or for a change to a
//! slide, it answers with a marked block (see `ai::edit_rules`); TeXora shows that block as a card,
//! apart from the rest of the answer, and only the speaker's click applies it.
use crate::app::App;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const NOTES_TAG: &str = "texora-notes";
pub const SLIDE_TAG: &str = "texora-slide";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind {
    /// The complete new speaker notes for one slide.
    Notes,
    /// The complete new LaTeX of one frame, from \begin{frame} to \end{frame}.
    Slide,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub kind: PropKind,
    /// The slide it is for, counted from 1, when the block names one.
    pub slide: Option<usize>,
    pub body: String,
    /// False while the answer is still coming in and the block has not ended yet.
    pub complete: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    Prop(Proposal),
}

/// Splits an answer into its text and the change blocks in it, in order.
pub fn split_reply(text: &str) -> Vec<Piece> {
    let mut out = vec![];
    let mut rest = text;
    loop {
        let next = [(NOTES_TAG, PropKind::Notes), (SLIDE_TAG, PropKind::Slide)]
            .iter()
            .filter_map(|(tag, kind)| rest.find(&format!("<{tag}")).map(|at| (at, *tag, *kind)))
            .min_by_key(|x| x.0);
        let Some((at, tag, kind)) = next else {
            // A tag still arriving ("<texora-no") is not shown as text.
            let mut t = rest;
            if let Some(lt) = t.rfind('<') {
                let tail = &t[lt + 1..];
                if !tail.is_empty() && !tail.contains('>') && (NOTES_TAG.starts_with(tail) || SLIDE_TAG.starts_with(tail) || tail.starts_with("texora")) {
                    t = &t[..lt];
                }
            }
            push_text(&mut out, t);
            break;
        };
        push_text(&mut out, &rest[..at]);
        let after_open = &rest[at..];
        let Some(gt) = after_open.find('>') else {
            // The opening tag is not complete yet.
            out.push(Piece::Prop(Proposal { kind, slide: None, body: String::new(), complete: false }));
            break;
        };
        let attrs = &after_open[1 + tag.len()..gt];
        let slide = slide_attr(attrs);
        let body_start = &after_open[gt + 1..];
        let close = format!("</{tag}>");
        match body_start.find(&close) {
            Some(end) => {
                out.push(Piece::Prop(Proposal { kind, slide, body: clean_body(&body_start[..end], kind), complete: true }));
                rest = &body_start[end + close.len()..];
            }
            None => {
                // Still being written: a closing tag arriving piece by piece is left out.
                let mut b = body_start;
                if let Some(lt) = b.rfind("</") {
                    if close.starts_with(&b[lt..]) {
                        b = &b[..lt];
                    }
                }
                out.push(Piece::Prop(Proposal { kind, slide, body: clean_body(b, kind), complete: false }));
                break;
            }
        }
    }
    out
}

fn push_text(out: &mut Vec<Piece>, t: &str) {
    if !t.trim().is_empty() {
        out.push(Piece::Text(t.trim_matches('\n').to_string()));
    }
}

fn slide_attr(attrs: &str) -> Option<usize> {
    let at = attrs.find("slide")?;
    let digits: String = attrs[at + 5..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// The block's text without the blank lines around it, and a slide without a ``` fence around it.
fn clean_body(b: &str, kind: PropKind) -> String {
    let mut t = b.trim_matches(|c: char| c == '\n' || c == '\r').to_string();
    if kind == PropKind::Slide {
        let trimmed = t.trim();
        if trimmed.starts_with("```") {
            let inner = trimmed.trim_start_matches('`');
            let inner = inner.split_once('\n').map(|x| x.1).unwrap_or("");
            t = inner.trim_end().trim_end_matches('`').trim_end().to_string();
        }
    }
    let lines: Vec<&str> = t.lines().collect();
    // The common indentation goes, so notes are not read as code.
    let indent = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    lines.iter().map(|l| if l.len() >= indent { &l[indent..] } else { l.trim_start() }).collect::<Vec<_>>().join("\n").trim_end().to_string()
}

/// An answer as plain text, each change block replaced by a short mention (for copying, and for the
/// "edit into notes" fallback).
pub fn reply_text_only(text: &str) -> String {
    split_reply(text)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Text(t) => Some(t),
            Piece::Prop(_) => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Lines removed and added between a frame's source and the proposal: (kind, line), where kind is
/// ' ' (kept), '-' (removed) or '+' (added). A plain longest-common-subsequence diff; frames are short.
pub fn line_diff(old: &str, new: &str) -> Vec<(char, String)> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    if a.len() * b.len() > 400_000 {
        return a.iter().map(|l| ('-', l.to_string())).chain(b.iter().map(|l| ('+', l.to_string()))).collect();
    }
    let mut lcs = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i].trim_end() == b[j].trim_end() { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i].trim_end() == b[j].trim_end() {
            out.push((' ', b[j].to_string()));
            i += 1;
            j += 1;
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            // A removed line comes before the line that replaces it.
            out.push(('-', a[i].to_string()));
            i += 1;
        } else {
            out.push(('+', b[j].to_string()));
            j += 1;
        }
    }
    out
}

// ---------- conversations kept on disk ----------

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SavedTurn {
    pub user: bool,
    pub text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Chat {
    pub id: u64,
    pub title: String,
    /// Seconds since 1970, when it last changed.
    pub updated: u64,
    pub turns: Vec<SavedTurn>,
    /// What the speaker did with each change card: (answer's turn, block in it, "applied", "added",
    /// "edited" or "dismissed").
    pub done: Vec<(usize, usize, String)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatFile {
    /// The presentation these chats belong to.
    pub deck: String,
    pub chats: Vec<Chat>,
}

/// Where conversations are kept: one file per presentation, in TeXora's own data folder (never beside
/// the presentation, so they are not shared with it by accident).
pub fn chats_dir() -> PathBuf {
    std::env::var_os("TEXORA_CHATS").map(PathBuf::from).unwrap_or_else(|| crate::settings::data_dir().join("assistant-chats"))
}

/// FNV-1a: the same number for the same path on every run and every version.
fn path_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn chat_file(deck: &Path) -> PathBuf {
    let full = std::fs::canonicalize(deck).unwrap_or_else(|_| deck.to_path_buf());
    let key = full.to_string_lossy().to_string();
    let stem: String = deck.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).take(40).collect();
    chats_dir().join(format!("{stem}-{:016x}.json", path_hash(&key)))
}

/// A folder or file as a file:// address, to open it in Finder, Explorer or the file manager.
pub fn folder_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn load_chats(deck: &Path) -> ChatFile {
    std::fs::read_to_string(chat_file(deck)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_chats(deck: &Path, file: &ChatFile) -> std::io::Result<()> {
    let p = chat_file(deck);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    if file.chats.is_empty() {
        let _ = std::fs::remove_file(&p);
        return Ok(());
    }
    let text = serde_json::to_string_pretty(file).map_err(std::io::Error::other)?;
    std::fs::write(&p, text)?;
    // The chats can hold the talk's text, so only this user may read them.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// "Today 14:05", "Yesterday 09:30" or "3 Dec 14:05", for times already in the wanted time zone.
pub fn when(secs: u64, now: u64) -> String {
    let day = |s: u64| s / 86_400;
    let (h, m) = ((secs % 86_400) / 3600, (secs % 3600) / 60);
    match day(now).saturating_sub(day(secs)) {
        0 => format!("Today {h:02}:{m:02}"),
        1 => format!("Yesterday {h:02}:{m:02}"),
        _ => {
            // Days since 1970 to a calendar date (Howard Hinnant's algorithm).
            let z = day(secs) as i64 + 719_468;
            let era = z.div_euclid(146_097);
            let doe = z - era * 146_097;
            let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let mo = if mp < 10 { mp + 3 } else { mp - 9 };
            const NAMES: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
            format!("{d} {} {h:02}:{m:02}", NAMES[(mo - 1) as usize])
        }
    }
}

/// `when`, in this computer's time zone.
pub fn local_when(secs: u64) -> String {
    let off = crate::ui_present::utc_offset();
    let f = |s: u64| (s as i64 + off).max(0) as u64;
    when(f(secs), f(now_secs()))
}

/// A chat's title: the start of its first question.
pub fn title_for(first: &str) -> String {
    let t = first.split("<source>").next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 48 {
        format!("{}…", t.chars().take(47).collect::<String>())
    } else {
        t
    }
}

// ---------- the app's side ----------

impl App {
    /// The file the assistant's chats are kept for: the .tex source when there is one, else the PDF.
    pub fn chat_deck(&self) -> Option<PathBuf> {
        if self.doc.is_none() {
            return None;
        }
        self.src.as_ref().map(|s| s.path.clone()).or_else(|| self.deck_path.clone())
    }

    /// Loads this presentation's chats once it is open, and brings back the latest one.
    pub fn sync_chats(&mut self) {
        let deck = self.chat_deck();
        if self.ai.chats_for == deck {
            return;
        }
        // Another presentation: what was on screen belongs to the one before, and was saved there.
        self.ai.chats_for = deck.clone();
        self.ai.chats = ChatFile::default();
        self.ai.chat_id = None;
        self.ai.done.clear();
        if self.ai.busy {
            return;
        }
        self.ai.turns.clear();
        let Some(deck) = deck else { return };
        if !self.st.ai_keep_chats {
            return;
        }
        self.ai.chats = load_chats(&deck);
        if let Some(latest) = self.ai.chats.chats.iter().max_by_key(|c| c.updated).cloned() {
            self.show_chat(&latest);
        }
    }

    fn show_chat(&mut self, c: &Chat) {
        self.ai.chat_id = Some(c.id);
        self.ai.turns = c.turns.iter().map(|t| crate::ai::Turn { user: t.user, text: t.text.clone(), image_png_b64: None }).collect();
        self.ai.done = c.done.iter().map(|(a, b, s)| ((*a, *b), s.clone())).collect();
        self.ai.scroll_to_end = true;
        self.ai.status.clear();
    }

    /// Opens a chat kept for this presentation.
    pub fn open_chat(&mut self, id: u64) {
        if self.ai.busy {
            return;
        }
        if let Some(c) = self.ai.chats.chats.iter().find(|c| c.id == id).cloned() {
            self.show_chat(&c);
        }
    }

    /// Starts an empty chat; the one before stays in the list.
    pub fn new_chat(&mut self) {
        if self.ai.busy {
            return;
        }
        self.ai.turns.clear();
        self.ai.done.clear();
        self.ai.chat_id = None;
        self.ai.status.clear();
        self.ai.input.clear();
    }

    pub fn delete_chat(&mut self, id: u64) {
        self.ai.chats.chats.retain(|c| c.id != id);
        if self.ai.chat_id == Some(id) {
            self.new_chat();
        }
        self.write_chats();
    }

    /// Keeps the chat on screen in this presentation's chat file.
    pub fn save_chat(&mut self) {
        if !self.st.ai_keep_chats || self.ai.turns.is_empty() {
            return;
        }
        let Some(deck) = self.ai.chats_for.clone().or_else(|| self.chat_deck()) else { return };
        let id = *self.ai.chat_id.get_or_insert_with(|| {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
            t | 1
        });
        let first = self.ai.turns.iter().find(|t| t.user).map(|t| t.text.clone()).unwrap_or_default();
        let mut done: Vec<(usize, usize, String)> = self.ai.done.iter().map(|((a, b), s)| (*a, *b, s.clone())).collect();
        done.sort();
        let chat = Chat {
            id,
            title: title_for(&first),
            updated: now_secs(),
            turns: self.ai.turns.iter().map(|t| SavedTurn { user: t.user, text: t.text.clone() }).collect(),
            done,
        };
        self.ai.chats.deck = deck.to_string_lossy().to_string();
        match self.ai.chats.chats.iter_mut().find(|c| c.id == id) {
            Some(c) => *c = chat,
            None => self.ai.chats.chats.push(chat),
        }
        self.write_chats();
    }

    fn write_chats(&mut self) {
        let Some(deck) = self.ai.chats_for.clone() else { return };
        if let Err(e) = save_chats(&deck, &self.ai.chats) {
            self.ai.status = format!("Could not keep this chat: {e}");
        }
    }

    /// The LaTeX of one slide's frame, with its first and last line (from 1), when the source's frames
    /// match the slides.
    pub fn frame_source(&self, frame: usize) -> Option<(String, usize, usize)> {
        let src = self.src.as_ref()?;
        if !self.source_lines_up() {
            return None;
        }
        let f = src.frames.get(frame)?;
        let lines: Vec<&str> = src.text.split('\n').collect();
        let (a, b) = (f.line.max(1), f.end_line.max(f.line).min(lines.len()));
        if a > lines.len() {
            return None;
        }
        Some((lines[a - 1..b].join("\n"), a, b))
    }

    /// Where the notes of a slide are kept, in words, for the assistant and the change cards.
    pub fn notes_home(&self) -> String {
        if self.src.is_some() && self.st.notes_in_tex && self.source_lines_up() {
            let name = self.src.as_ref().and_then(|s| s.path.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            format!("in {name}, as the frame's \\note{{}}")
        } else {
            let name = self.deck_path.as_ref().and_then(|p| crate::notes::notes_file(p).file_name().map(|n| n.to_string_lossy().to_string())).unwrap_or_default();
            format!("in {name}, beside the presentation")
        }
    }

    /// Records what the speaker did with a change card, and keeps it with the chat.
    fn mark(&mut self, turn: usize, idx: usize, what: &str) {
        self.ai.done.insert((turn, idx), what.to_string());
        self.save_chat();
    }

    /// Replaces a slide's notes with the proposal (`add` puts it below the notes there are). Saved the
    /// same way as notes written by hand: into the .tex file's \note{} or the .note.md file.
    pub fn apply_notes(&mut self, turn: usize, idx: usize, frame: usize, text: &str, add: bool) {
        let old = self.note_for(frame).unwrap_or_default();
        let new = if add && !old.trim().is_empty() { format!("{}\n\n{}", old.trim_end(), text.trim()) } else { text.trim().to_string() };
        // A draft being written for another slide is saved first, as leaving it would.
        if self.note_draft.as_ref().is_some_and(|(f, _)| *f != frame) {
            self.save_note_draft();
        }
        self.note_draft = Some((frame, new));
        self.save_note_draft();
        self.mark(turn, idx, if add { "added" } else { "applied" });
    }

    /// Opens the note editor with the proposal, to change it before saving.
    pub fn edit_proposed_notes(&mut self, turn: usize, idx: usize, frame: usize, text: &str) {
        if self.note_draft.as_ref().is_some_and(|(f, _)| *f != frame) {
            self.save_note_draft();
        }
        self.jump_to_frame(frame);
        if !matches!(self.view, crate::app::View::Presenter | crate::app::View::Split) {
            self.view = crate::app::View::Presenter;
        }
        self.start_note_draft(frame, text.trim().to_string());
        self.mark(turn, idx, "edited");
    }

    /// Opens the note editor for a slide with this text, remembering the notes it had, so leaving the
    /// editor can ask whether to keep a change.
    pub fn start_note_draft(&mut self, frame: usize, text: String) {
        self.note_orig = Some(self.note_for(frame).unwrap_or_default());
        self.note_draft = Some((frame, text));
        self.note_focus = true;
        self.note_confirm = false;
    }

    /// Whether the note being written differs from the notes the slide had when editing began.
    pub fn note_draft_changed(&self) -> bool {
        match (&self.note_draft, &self.note_orig) {
            (Some((_, d)), Some(o)) => d.trim_end() != o.trim_end(),
            (Some((_, d)), None) => !d.trim().is_empty(),
            _ => false,
        }
    }

    /// Puts a proposed frame into the LaTeX studio's editor without saving it, at its line, to change
    /// it first. Saving (Cmd/Ctrl+S) rebuilds the slides; Cmd/Ctrl+Z takes it back.
    pub fn edit_proposed_slide(&mut self, turn: usize, idx: usize, frame: usize, latex: &str) -> Result<(), String> {
        let Some((_, a, b)) = self.frame_source(frame) else {
            return Err("The source's frames no longer line up with the slides, so this change was not made.".to_string());
        };
        let Some(s) = self.src.as_mut() else { return Err("No LaTeX source is open.".to_string()) };
        let mut lines: Vec<String> = s.text.split('\n').map(str::to_string).collect();
        let new: Vec<String> = latex.trim_end().split('\n').map(str::to_string).collect();
        lines.splice(a - 1..b, new);
        s.text = lines.join("\n");
        s.dirty = true;
        s.last_edit = std::time::Instant::now();
        s.goto_line = Some(a);
        self.view = crate::app::View::Studio;
        self.status = format!("The change to slide {} is in the editor, not saved yet. Change what you like, then save (Cmd/Ctrl+S) to rebuild the slides.", frame + 1);
        self.mark(turn, idx, "edited");
        Ok(())
    }

    /// Replaces a frame's LaTeX with the proposal, saves the file and rebuilds the slides. The change
    /// goes through the editor's undo, so Cmd/Ctrl+Z in the studio takes it back.
    pub fn apply_slide(&mut self, turn: usize, idx: usize, frame: usize, latex: &str) -> Result<(), String> {
        let Some((_, a, b)) = self.frame_source(frame) else {
            return Err("The source's frames no longer line up with the slides, so this change was not made.".to_string());
        };
        let new = latex.trim_end();
        if !(new.contains("\\begin{") || new.contains("\\frame")) || !(new.contains("\\end{") || new.contains("\\frame")) {
            return Err("The proposal is not a whole frame, so it was not applied.".to_string());
        }
        let Some(s) = self.src.as_mut() else { return Err("No LaTeX source is open.".to_string()) };
        let mut lines: Vec<String> = s.text.split('\n').map(str::to_string).collect();
        lines.splice(a - 1..b, new.split('\n').map(str::to_string));
        s.text = lines.join("\n");
        s.dirty = true;
        s.last_edit = std::time::Instant::now();
        let file = s.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        self.save_source();
        if !self.status.starts_with("Could not") {
            self.status = format!("Slide {} changed in {file} (lines {a}–{}). The slides rebuild now.", frame + 1, a + new.lines().count().saturating_sub(1));
            self.start_compile();
        }
        self.mark(turn, idx, "applied");
        Ok(())
    }

    pub fn dismiss_proposal(&mut self, turn: usize, idx: usize) {
        self.mark(turn, idx, "dismissed");
    }

    /// Goes to the first step of a slide (counted from 0).
    pub fn jump_to_frame(&mut self, frame: usize) {
        if let Some(first) = self.deck.frames.get(frame).map(|f| f.first) {
            if self.frame() != frame {
                self.jump(first);
            }
        }
    }

    /// Everything the next question would send, exactly as sent, for "See what is sent".
    pub fn ai_preview(&self) -> String {
        let system = self.ai_system();
        let mut s = String::new();
        let who = crate::brains::brain(&self.st.ai_provider).map(|b| format!("{} ({})", b.name, b.maker)).unwrap_or_else(|| "no AI chosen yet".to_string());
        s += &format!("Sent to: {who}\nAI: {}\n", self.brain_name());
        let picture = self.st.ai_provider == "api" && self.st.ai_send_image;
        s += &format!("A picture of the current slide: {}\n", if picture { "yes, with typed questions and the slide buttons" } else { "no" });
        s += &format!("Characters in the instructions: {}\n\n", system.chars().count());
        s += "══ 1. Instructions (the same for every question; rebuilt each time) ══\n\n";
        s += &system;
        s += "\n\n══ 2. The conversation so far, then your new question ══\n\n";
        if self.ai.turns.is_empty() {
            s += "(nothing yet: only your question is sent)\n";
        }
        for t in &self.ai.turns {
            s += &format!("{}: {}\n\n", if t.user { "Speaker" } else { "Assistant" }, t.text);
        }
        s += "Speaker: <your question>\n";
        s
    }

    /// The instructions sent with every question: the talk, the screen, and how to propose changes.
    pub fn ai_system(&self) -> String {
        let title = self.doc.as_ref().map(|d| d.title.clone()).unwrap_or_default();
        let latex = self.frame_source(self.frame()).is_some();
        let rules = crate::ai::edit_rules(self.st.ai_edit_notes, self.st.ai_edit_slides && latex, latex, &self.notes_home());
        format!("{}\n\n{rules}", crate::ai::system_prompt(&title, &self.deck_text(), &self.screen_context()))
    }

    /// A reply typed into a test script, as if an AI had sent it (⏎ for a new line, since \n would
/// break LaTeX such as \note).
    pub fn ai_fake_reply(&mut self, text: &str) {
        self.sync_chats();
        if self.ai.turns.last().map(|t| !t.user).unwrap_or(true) {
            self.ai.turns.push(crate::ai::Turn { user: true, text: "(test question)".to_string(), image_png_b64: None });
        }
        self.ai.turns.push(crate::ai::Turn { user: false, text: text.replace('⏎', "\n"), image_png_b64: None });
        self.ai.scroll_to_end = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_splits_into_text_and_change_cards() {
        let r = "Here is a draft.\n\n<texora-notes slide=\"4\">\n  Hello everyone.\n  - point one\n</texora-notes>\n\nWant it shorter?";
        let p = split_reply(r);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], Piece::Text("Here is a draft.".into()));
        assert_eq!(p[1], Piece::Prop(Proposal { kind: PropKind::Notes, slide: Some(4), body: "Hello everyone.\n- point one".into(), complete: true }));
        assert_eq!(p[2], Piece::Text("Want it shorter?".into()));
        assert_eq!(reply_text_only(r), "Here is a draft.\n\nWant it shorter?");
    }

    #[test]
    fn a_slide_block_loses_its_fence_and_a_block_still_arriving_is_marked() {
        let r = "<texora-slide slide='2'>\n```latex\n\\begin{frame}{A}\nx\n\\end{frame}\n```\n</texora-slide>";
        match &split_reply(r)[0] {
            Piece::Prop(p) => {
                assert_eq!(p.kind, PropKind::Slide);
                assert_eq!(p.slide, Some(2));
                assert_eq!(p.body, "\\begin{frame}{A}\nx\n\\end{frame}");
            }
            x => panic!("{x:?}"),
        }
        let partial = split_reply("Sure.\n<texora-notes slide=\"3\">Hi there</texora-no");
        assert_eq!(partial[1], Piece::Prop(Proposal { kind: PropKind::Notes, slide: Some(3), body: "Hi there".into(), complete: false }));
        // A tag that has only begun to arrive is not shown as text.
        assert_eq!(split_reply("Sure. <texora-n"), vec![Piece::Text("Sure. ".into())]);
        assert_eq!(split_reply("a < b"), vec![Piece::Text("a < b".into())]);
    }

    #[test]
    fn diff_marks_changed_lines() {
        let d = line_diff("a\nb\nc", "a\nB\nc\nd");
        assert_eq!(d, vec![(' ', "a".into()), ('-', "b".into()), ('+', "B".into()), (' ', "c".into()), ('+', "d".into())]);
    }

    #[test]
    fn chats_are_kept_per_presentation() {
        let dir = std::env::temp_dir().join(format!("txp-chats-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::env::set_var("TEXORA_CHATS", &dir);
        let a = Path::new("/tmp/talk A.tex");
        let b = Path::new("/tmp/talk-b.tex");
        assert_ne!(chat_file(a), chat_file(b));
        let file = ChatFile { deck: a.display().to_string(), chats: vec![Chat { id: 7, title: "Hi".into(), updated: 1, turns: vec![SavedTurn { user: true, text: "Hi".into() }], done: vec![(1, 0, "applied".into())] }] };
        save_chats(a, &file).unwrap();
        assert_eq!(load_chats(a).chats, file.chats);
        assert!(load_chats(b).chats.is_empty());
        save_chats(a, &ChatFile::default()).unwrap();
        assert!(!chat_file(a).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dates_read_naturally() {
        let now = 1_765_400_000; // 10 Dec 2025, 20:53 UTC
        assert_eq!(when(now - 60, now), "Today 20:52");
        assert_eq!(when(now - 86_400, now), "Yesterday 20:53");
        assert_eq!(when(now - 7 * 86_400, now), "3 Dec 20:53");
        assert_eq!(title_for("Draft notes   for slide 4"), "Draft notes for slide 4");
    }
}
