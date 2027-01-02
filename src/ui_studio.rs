//! LaTeX studio: source editor, live slide preview, build log, and jumps between source and slide.
use crate::app::*;
use crate::icons::{self, labelled_button, sized_button, Icon};
use crate::settings::Action;
use crate::ui_present::{engine_combo, fit, sid, to_screen, to_slide};
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::*;

const COMMAND: Color32 = Color32::from_rgb(30, 90, 170);
const COMMENT: Color32 = Color32::from_rgb(120, 130, 120);
const MATH: Color32 = Color32::from_rgb(130, 50, 150);
const BRACE: Color32 = Color32::from_rgb(170, 90, 20);
const TEXT: Color32 = Color32::from_rgb(40, 40, 40);

/// Colours LaTeX source by simple rules; it never changes the text.
pub fn highlight(src: &str, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = FontId::monospace(size);
    let fmt = |c: Color32| TextFormat { font_id: font.clone(), color: c, ..Default::default() };
    let mut in_math = false;
    for line in src.split_inclusive('\n') {
        let b = line.as_bytes();
        let mut i = 0;
        let mut start = 0;
        macro_rules! flush {
            ($to:expr) => {
                if $to > start {
                    job.append(&line[start..$to], 0.0, fmt(if in_math { MATH } else { TEXT }));
                }
            };
        }
        while i < b.len() {
            match b[i] {
                b'%' => {
                    flush!(i);
                    job.append(&line[i..], 0.0, fmt(COMMENT));
                    start = line.len();
                    i = line.len();
                }
                b'\\' => {
                    flush!(i);
                    let mut e = i + 1;
                    while e < b.len() && b[e].is_ascii_alphabetic() {
                        e += 1;
                    }
                    if e == i + 1 && e < b.len() {
                        e += 1;
                        while !line.is_char_boundary(e) {
                            e += 1;
                        }
                    }
                    job.append(&line[i..e], 0.0, fmt(COMMAND));
                    start = e;
                    i = e;
                }
                b'{' | b'}' | b'[' | b']' => {
                    flush!(i);
                    job.append(&line[i..i + 1], 0.0, fmt(BRACE));
                    start = i + 1;
                    i += 1;
                }
                b'$' => {
                    flush!(i);
                    job.append("$", 0.0, fmt(MATH));
                    in_math = !in_math;
                    start = i + 1;
                    i += 1;
                }
                _ => i += 1,
            }
        }
        if start < line.len() {
            job.append(&line[start..], 0.0, fmt(if in_math { MATH } else { TEXT }));
        }
    }
    job
}

fn char_of_line(text: &str, line: usize) -> usize {
    let mut chars = 0;
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if i + 1 == line {
            break;
        }
        chars += l.chars().count();
    }
    chars
}

/// The Problems tab's name, with errors and warnings counted apart.
pub fn problems_tab(errors: usize, warnings: usize) -> String {
    let n = |k: usize, one: &str| format!("{k} {one}{}", if k == 1 { "" } else { "s" });
    match (errors, warnings) {
        (0, 0) => "Problems (0)".to_string(),
        (0, w) => format!("Problems: {}", n(w, "warning")),
        (e, 0) => format!("Problems: {}", n(e, "error")),
        (e, w) => format!("Problems: {}, {}", n(e, "error"), n(w, "warning")),
    }
}

/// Opens every folded block that hides `line`.
fn open_folds_at(regions: &[crate::fold::Region], folded: &mut std::collections::BTreeSet<usize>, line: usize) {
    for r in regions.iter().filter(|r| r.start < line && line <= r.end) {
        folded.remove(&r.start);
    }
}

/// What a fold arrow's tip names: "\begin{frame}", "\section", "the preamble", "this group".
fn fold_label(r: &crate::fold::Region) -> String {
    match r.kind {
        crate::fold::Kind::Environment => format!("\\begin{{{}}} … \\end{{{}}}", r.name, r.name),
        crate::fold::Kind::Section => format!("this \\{}", r.name),
        crate::fold::Kind::Preamble => "the preamble".to_string(),
        crate::fold::Kind::Group => "this {…} group".to_string(),
    }
}

fn line_of_char(text: &str, ch: usize) -> usize {
    text.chars().take(ch).filter(|c| *c == '\n').count() + 1
}

impl App {
    pub fn studio_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        // A file not checked yet (just opened, or another tab) gets the accessibility check once.
        if let Some(p) = self.src.as_ref().map(|s| s.path.clone()) {
            if self.access_for.as_ref() != Some(&p) {
                self.access = crate::access::check(&p);
                self.access_for = Some(p);
            }
        }
        let frame = Frame::new().fill(SURFACE).inner_margin(Margin::symmetric(8, 4));
        Panel::top("studio-top").exact_size(44.0).frame(frame).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if labelled_button(ui, Icon::Refresh, "Compile", true).clicked() {
                    self.run(Action::Compile, &ctx);
                }
                if labelled_button(ui, Icon::Save, "Save", false).clicked() {
                    self.run(Action::Save, &ctx);
                }
                engine_combo(ui, &mut self.st.engine);
                if labelled_button(ui, Icon::Check, "Check packages", false).clicked() {
                    self.run(Action::CheckPackages, &ctx);
                }
                ui.checkbox(&mut self.st.auto_compile, "Rebuild on save");
                ui.checkbox(&mut self.follow_cursor, "Follow cursor").on_hover_text("Show the slide for the line you are on");
                if ui.checkbox(&mut self.st.editor_wrap, "Wrap text").on_hover_text("Wrap long lines at the editor's width instead of scrolling sideways").changed() {
                    self.save_layout();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if labelled_button(ui, Icon::Presenter, "Present", false).clicked() {
                        self.view = View::Presenter;
                    }
                });
            });
        });
        // Every compile message lives in this one panel. Drag its top edge to resize it.
        let max = (ui.available_height() - 160.0).max(120.0);
        let log = Panel::bottom("studio-log").resizable(self.log_open).frame(Frame::new().fill(SURFACE).inner_margin(Margin::symmetric(10, 4)));
        let log = if self.log_open { log.default_size(170.0).size_range(90.0..=max) } else { log.exact_size(38.0) };
        log.show(ui, |ui| self.log_panel(ui));
        // The preview's width is kept by TeXora, not by the panel itself: the panel's own resizing put
        // it back where it was as soon as the mouse button was let go.
        let avail = ui.available_width();
        let max_w = (avail - 240.0).max(260.0);
        let w = (self.st.layout.studio_col.unwrap_or(0.5) * avail).clamp(240.0, max_w);
        let edge = Panel::right("studio-preview").resizable(false).exact_size(w).show(ui, |ui| self.preview_panel(ui)).response.rect;
        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(8, 4))).show(ui, |ui| self.editor_panel(ui));
        // Drag the edge between the editor and the preview; double-click it for half and half again.
        let grip = Rect::from_min_max(pos2(edge.left() - 4.0, edge.top()), pos2(edge.left() + 4.0, edge.bottom()));
        let resp = ui.interact(grip, sid("studio-divider"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
        if resp.hovered() || resp.dragged() {
            ui.painter().vline(edge.left(), edge.y_range(), Stroke::new(2.0, LEAF));
        }
        if resp.dragged() {
            let to = (w - resp.drag_delta().x).clamp(240.0, max_w);
            self.st.layout.studio_col = Some(to / avail.max(1.0));
        }
        if resp.double_clicked() {
            self.st.layout.studio_col = None;
        }
        if resp.drag_stopped() || resp.double_clicked() {
            self.save_layout();
        }
    }

    fn log_panel(&mut self, ui: &mut Ui) {
        let errs = self.problems.iter().filter(|p| p.is_error).count();
        let warns = self.problems.len() - errs;
        let missing = self.reqs.iter().filter(|r| !r.found).count();
        let (icon, color, text) = if self.compiling {
            (Icon::Refresh, WARN, "Compiling…".to_string())
        } else if self.compile_ok == Some(false) {
            (Icon::Warn, BAD, self.compile_note.clone())
        } else if self.compile_ok == Some(true) {
            (Icon::Check, LEAF, self.compile_note.clone())
        } else {
            (Icon::Code, MUTED, "Ready to compile".to_string())
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint(ui.painter(), r, icon, color);
            ui.add(Label::new(RichText::new(text).color(color).size(13.5)).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let chevron = if self.log_open { "Hide" } else { "Show" };
                if ui.small_button(chevron).clicked() {
                    self.log_open = !self.log_open;
                }
                if sized_button(ui, Icon::Copy, false, "Copy this text", 28.0, 15.0).clicked() {
                    let t = self.log_text();
                    ui.ctx().copy_text(t);
                }
                if sized_button(ui, Icon::Wrap, self.log_wrap, "Wrap long lines", 28.0, 16.0).clicked() {
                    self.log_wrap = !self.log_wrap;
                }
                ui.add_space(8.0);
                let access = self.access.iter().filter(|f| f.severity >= crate::access::Severity::Warning).count();
                for (tab, label) in [(LogTab::Log, "Full log".to_string()), (LogTab::Access, format!("Accessibility ({access})")), (LogTab::Packages, format!("Packages ({missing} missing)")), (LogTab::Problems, problems_tab(errs, warns))] {
                    if ui.add(Button::selectable(self.log_tab == tab, RichText::new(label).size(13.0))).clicked() {
                        self.log_tab = tab;
                        self.log_open = true;
                    }
                }
            });
        });
        if !self.log_open {
            return;
        }
        ui.separator();
        let wrap = self.log_wrap;
        let area = if wrap { ScrollArea::vertical() } else { ScrollArea::both() };
        area.id_salt(("log", self.log_tab == LogTab::Log)).auto_shrink([false, false]).show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(if wrap { TextWrapMode::Wrap } else { TextWrapMode::Extend });
            match self.log_tab {
                LogTab::Problems => self.problems_list(ui),
                LogTab::Packages => self.packages_list(ui),
                LogTab::Access => self.access_list(ui),
                LogTab::Log => {
                    let t = if self.full_log.is_empty() { "Compile to see the full log here." } else { self.full_log.as_str() };
                    ui.add(Label::new(RichText::new(t).monospace().size(12.5)).selectable(true));
                }
            }
        });
    }

    fn log_text(&self) -> String {
        match self.log_tab {
            LogTab::Log => self.full_log.clone(),
            LogTab::Problems => self.problems.iter().map(|p| format!("{}{}", p.line.map(|l| format!("line {l}: ")).unwrap_or_default(), p.message)).collect::<Vec<_>>().join("\n"),
            LogTab::Packages => self.reqs.iter().filter(|r| !r.found).map(|r| format!("{} {}: {}", r.kind.label(), r.name, r.hint)).collect::<Vec<_>>().join("\n"),
            LogTab::Access => {
                let dir = self.src.as_ref().and_then(|s| s.path.parent().map(|d| d.to_path_buf())).unwrap_or_default();
                self.access.iter().map(|f| f.line_text(&dir)).collect::<Vec<_>>().join("\n")
            }
        }
    }

    /// Tools > Check accessibility: the check, in the studio's message panel.
    pub fn open_accessibility(&mut self) {
        if let Some(s) = &self.src {
            self.access = crate::access::check(&s.path);
        }
        self.view = View::Studio;
        self.log_tab = LogTab::Access;
        self.log_open = true;
    }

    /// Tools > Build tagged copy: a tagged copy (`<name>.acc.pdf`) made in the background, through a
    /// wrapper file, so the document and its own PDF stay as they are.
    pub fn start_access_build(&mut self, ctx: &Context) {
        self.open_accessibility();
        let Some(path) = self.src.as_ref().map(|s| s.path.clone()) else {
            self.status = "Open a .tex file to build an accessible PDF.".into();
            return;
        };
        if self.access_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.access_rx = Some(rx);
        let wake = ctx.clone();
        let still = self.access_still;
        let handout = self.access_handout;
        std::thread::spawn(move || {
            let _ = tx.send(crate::access::build_with(&path, &crate::access::BuildOptions { still, handout, ..Default::default() }));
            wake.request_repaint();
        });
    }

    fn access_poll(&mut self) {
        if let Some(rx) = &self.access_rx {
            if let Ok(b) = rx.try_recv() {
                self.access = b.findings.clone();
                self.status = b.note.clone();
                self.access_build = Some(b);
                self.access_rx = None;
            }
        }
    }

    fn access_list(&mut self, ui: &mut Ui) {
        self.access_poll();
        ui.horizontal_wrapped(|ui| {
            if ui.button("Check again").clicked() {
                if let Some(s) = &self.src {
                    self.access = crate::access::check(&s.path);
                }
            }
            let busy = self.access_rx.is_some();
            if ui.add_enabled(!busy, Button::new("Build tagged copy")).on_hover_text("A tagged copy, <name>.acc.pdf, for screen readers; the document and its PDF are not changed. Not validated: check it with veraPDF (PDF/UA-2)").clicked() {
                let c = ui.ctx().clone();
                self.start_access_build(&c);
            }
            ui.checkbox(&mut self.access_still, "Still pictures").on_hover_text("Every \\AccMotion shows its still picture instead of the animation (accessgate's still option)");
            ui.checkbox(&mut self.access_handout, "One page per slide").on_hover_text("Beamer slides: each frame on one page, its steps together, so a screen reader does not hear text that stays on screen once per step");
            if busy {
                ui.spinner();
                ui.label(RichText::new("Building the tagged copy…").color(MUTED).size(12.5));
            }
            if let Some(pdf) = self.access_build.as_ref().and_then(|b| b.pdf.clone()) {
                if ui.button("Open the tagged copy").clicked() {
                    self.open_path(&pdf);
                }
            }
        });
        if let Some(b) = &self.access_build {
            ui.label(RichText::new(&b.note).color(if b.ok { LEAF_DARK } else { WARN }).size(13.0));
        }
        ui.add_space(4.0);
        if self.access.is_empty() {
            ui.label(RichText::new("Nothing to fix for screen readers.").color(MUTED));
            return;
        }
        let dir = self.src.as_ref().and_then(|s| s.path.parent().map(|d| d.to_path_buf())).unwrap_or_default();
        let here = self.src.as_ref().map(|s| s.path.clone());
        use crate::access::Severity;
        for (sev, title, color, word) in [(Severity::Error, "Errors", BAD, "Error"), (Severity::Warning, "To fix", WARN, "Fix"), (Severity::Info, "Notes", MUTED, "Note")] {
            let list: Vec<_> = self.access.iter().filter(|f| f.severity == sev).cloned().collect();
            if list.is_empty() {
                continue;
            }
            ui.label(RichText::new(format!("{title} ({})", list.len())).color(color).strong().size(13.5));
            for (n, f) in list.into_iter().enumerate() {
                let same_file = here.as_ref() == Some(&f.file);
                // The source line, from the editor for this file, else from disk.
                let line_text = if same_file {
                    self.src.as_ref().and_then(|s| s.text.split('\n').nth(f.line.saturating_sub(1)).map(str::to_string))
                } else {
                    std::fs::read_to_string(&f.file).ok().and_then(|t| t.lines().nth(f.line.saturating_sub(1)).map(str::to_string))
                };
                let card = Frame::new().fill(color.gamma_multiply(0.05)).stroke(Stroke::new(1.0, color.gamma_multiply(0.25))).corner_radius(6).inner_margin(Margin::symmetric(10, 7)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 3.0;
                    // Where, and what.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (chip, _) = ui.allocate_exact_size(vec2(52.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(chip, 4.0, color.gamma_multiply(0.16));
                        ui.painter().text(chip.center(), Align2::CENTER_CENTER, word, FontId::proportional(11.5), color);
                        let file = f.file.strip_prefix(&dir).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                        let place = if f.col > 0 { format!("Line {}, column {}", f.line, f.col) } else { format!("Line {}", f.line) };
                        ui.label(RichText::new(place).strong().size(13.0).color(INK));
                        if !same_file {
                            ui.label(RichText::new(format!("in {file}")).size(12.5).color(MUTED));
                        }
                        if !f.target.is_empty() {
                            ui.label(RichText::new(&f.target).monospace().size(12.5).color(color));
                        } else if f.subject != "(document)" {
                            ui.label(RichText::new(&f.subject).monospace().size(12.5).color(color));
                        }
                        ui.label(RichText::new(format!("[{}]", f.code)).size(12.0).color(MUTED));
                        if !f.wcag.is_empty() {
                            ui.label(RichText::new(format!("WCAG {}", f.wcag)).size(12.0).color(MUTED));
                        }
                    });
                    // The line itself, the part the finding is about marked.
                    if let Some(text) = line_text.filter(|t| !t.trim().is_empty()) {
                        let chars: Vec<char> = text.chars().collect();
                        let (from, len) = if f.col > 0 && !f.target.is_empty() { (f.col - 1, f.target.chars().count()) } else { (0, 0) };
                        // A long line shows the part around the mark.
                        let start = from.saturating_sub(40).min(chars.len());
                        let end = (from + len + 60).min(chars.len()).max(start);
                        let mono = FontId::monospace(12.5);
                        let plain = TextFormat { font_id: mono.clone(), color: INK, ..Default::default() };
                        let mut job = LayoutJob::default();
                        job.append(&format!("{:>4} │ {}", f.line, if start > 0 { "…" } else { "" }), 0.0, TextFormat { font_id: mono.clone(), color: MUTED, ..Default::default() });
                        let piece = |a: usize, b: usize| chars[a.min(chars.len())..b.min(chars.len())].iter().collect::<String>();
                        if len > 0 && from >= start && from < end {
                            job.append(&piece(start, from), 0.0, plain.clone());
                            job.append(&piece(from, from + len), 0.0, TextFormat { font_id: mono.clone(), color: INK, background: color.gamma_multiply(0.28), underline: Stroke::new(1.5, color), ..Default::default() });
                            job.append(&piece(from + len, end), 0.0, plain.clone());
                        } else {
                            job.append(&piece(start, end), 0.0, plain.clone());
                        }
                        if end < chars.len() {
                            job.append("…", 0.0, plain);
                        }
                        ui.label(job);
                    }
                    // What is wrong, and what to do.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new("Problem:").strong().size(13.0).color(INK));
                        ui.label(RichText::new(&f.message).size(13.0).color(INK));
                    });
                    if !f.fix.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(RichText::new("How to fix:").strong().size(13.0).color(LEAF_DARK));
                            ui.label(RichText::new(&f.fix).size(13.0).color(INK));
                        });
                    }
                });
                let hint = if same_file { format!("Go to line {}", f.line) } else { "This line is in another file".to_string() };
                let r = ui.interact(card.response.rect, Id::NULL.with(("access-finding", title, n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(hint);
                if r.clicked() && same_file {
                    if let Some(s) = &mut self.src {
                        s.goto_line = Some(f.line);
                        s.goto_select = (f.col > 0 && !f.target.is_empty()).then(|| (f.col, f.target.chars().count()));
                    }
                }
                ui.add_space(4.0);
            }
            ui.add_space(6.0);
        }
    }

    fn problems_list(&mut self, ui: &mut Ui) {
        if self.problems.is_empty() {
            ui.label(RichText::new("No problems.").color(MUTED));
        }
        // Errors first, then warnings, each under its own heading: a warning does not stop the build.
        for (errors, title, color, word) in [(true, "Errors", BAD, "Error"), (false, "Warnings", WARN, "Warning")] {
            let list: Vec<_> = self.problems.iter().filter(|p| p.is_error == errors).cloned().collect();
            if list.is_empty() {
                continue;
            }
            let note = if errors { "these stop the slides from being built" } else { "these do not stop the build, but are worth a look" };
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{title} ({})", list.len())).color(color).strong().size(13.5));
                ui.label(RichText::new(note).color(MUTED).size(12.5));
            });
            for p in list {
                let r = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (chip, _) = ui.allocate_exact_size(vec2(62.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(chip, 4.0, color.gamma_multiply(0.14));
                        ui.painter().text(chip.center(), Align2::CENTER_CENTER, word, FontId::proportional(11.5), color);
                        let where_ = p.line.map(|l| format!("line {l}: ")).unwrap_or_default();
                        let text = if errors { color } else { Color32::from_rgb(120, 80, 20) };
                        ui.add(Label::new(RichText::new(format!("{where_}{}", p.message)).color(text).size(13.5)).sense(Sense::click()))
                    })
                    .inner
                    .on_hover_text("Click to go to this line");
                if r.clicked() {
                    if let (Some(l), Some(s)) = (p.line, &mut self.src) {
                        s.goto_line = Some(l);
                    }
                }
            }
            ui.add_space(6.0);
        }
    }

    fn packages_list(&mut self, ui: &mut Ui) {
        if self.src.is_none() {
            ui.label(RichText::new("Open a .tex file to check what it needs.").color(MUTED));
            return;
        }
        if self.req_rx.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Checking packages…");
            });
        }
        if let Some(w) = &self.req_warning {
            ui.label(RichText::new(w).color(BAD).size(13.5));
        }
        let missing: Vec<_> = self.reqs.iter().filter(|r| !r.found).cloned().collect();
        if missing.is_empty() && self.req_rx.is_none() && !self.reqs.is_empty() {
            ui.label(RichText::new(format!("All {} requirements found.", self.reqs.len())).color(LEAF_DARK).size(13.5));
        }
        for r in missing {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Missing {}: {}", r.kind.label().to_lowercase(), r.name)).color(BAD).size(13.5));
                ui.label(RichText::new(r.hint).monospace().size(12.5).color(MUTED));
            });
        }
        CollapsingHeader::new(format!("Everything checked ({})", self.reqs.len())).show(ui, |ui| {
            for r in &self.reqs {
                let c = if r.found { MUTED } else { BAD };
                ui.label(RichText::new(format!("{} {}: {}", if r.found { "Found" } else { "Missing" }, r.kind.label().to_lowercase(), r.name)).color(c).size(12.5));
            }
        });
    }

    fn editor_panel(&mut self, ui: &mut Ui) {
        let Some(mut src) = self.src.take() else {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.label(RichText::new("No LaTeX source is open").size(18.0));
                ui.label("Open a .tex file to edit it here and watch the slides update.");
                if ui.button("Open LaTeX file…").clicked() {
                    let c = ui.ctx().clone();
                    self.run(Action::Open, &c);
                }
            });
            return;
        };
        ui.label(RichText::new(src.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).size(12.0).color(MUTED));
        let size = self.st.editor_size;
        let row_h = ui.fonts_mut(|f| f.row_height(&FontId::monospace(size)));
        // Blocks that fold: environments, sections, the preamble and long {…} groups (see fold.rs).
        let regions = crate::fold::regions(&src.text);
        src.folded.retain(|l| regions.iter().any(|r| r.start == *l));
        let id = sid("tex-editor");
        let goto = src.goto_line.take();
        // The selected word, to scroll to it also sideways when it is past the right edge.
        let mut goto_word: Option<(usize, usize)> = None;
        if let Some(l) = goto {
            // A jump into a folded block opens it.
            open_folds_at(&regions, &mut src.folded, l);
            let mut st = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            let start = char_of_line(&src.text, l);
            // With a column and a length (an accessibility finding), the word itself is selected.
            let range = match src.goto_select.take() {
                Some((col, len)) if col > 0 => {
                    goto_word = Some((start + col - 1, start + col - 1 + len));
                    CCursorRange::two(CCursor::new(start + col - 1), CCursor::new(start + col - 1 + len))
                }
                _ => CCursorRange::one(CCursor::new(start)),
            };
            st.cursor.set_char_range(Some(range));
            TextEdit::store_state(ui.ctx(), id, st);
        }
        let hidden = crate::fold::hidden_lines(&regions, &src.folded);
        let lines = src.text.split('\n').count().max(1);
        let shown = (lines - hidden.iter().map(|(a, b)| b + 1 - a).sum::<usize>()).max(1);
        // Room on the left of the numbers for the fold arrows, and on the right for the block guide.
        let gutter = size * 4.4;
        let errors: Vec<usize> = self.problems.iter().filter(|p| p.is_error).filter_map(|p| p.line).collect();
        let warnings: Vec<usize> = self.problems.iter().filter(|p| !p.is_error).filter_map(|p| p.line).collect();
        let wrap = self.st.editor_wrap;
        let folded_now = src.folded.clone();
        let lines_before = lines;
        let edit_line = src.cursor_line;
        let mut toggle: Option<usize> = None;
        let area = if wrap { ScrollArea::vertical() } else { ScrollArea::both() };
        // Each mode keeps its own scroll position, so switching does not leave the view off to the side.
        area.id_salt(("editor-scroll", wrap)).auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (g, _) = ui.allocate_exact_size(vec2(gutter, row_h * shown as f32 + 8.0), Sense::hover());
                let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, w: f32| {
                    let text = buf.as_str();
                    let mut job = highlight(text, size);
                    // Worked out from the text being laid out, so the hidden bytes always fall on whole lines.
                    let hidden = crate::fold::hidden_lines(&crate::fold::regions(text), &folded_now);
                    crate::fold::hide(&mut job, &crate::fold::byte_ranges(text, &hidden));
                    job.wrap.max_width = if wrap { w.max(size * 4.0) } else { f32::INFINITY };
                    // Arabic and other right-to-left words in their reading order, the cursor with them.
                    crate::rtl::order(ui.fonts_mut(|f| f.layout_job(job)))
                };
                let out = TextEdit::multiline(&mut src.text)
                    .id(id)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(shown.max(30))
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .layouter(&mut layouter)
                    .show(ui);
                // Numbers follow the rows actually drawn, so they stay level with the text. A wrapped
                // line takes several rows but gets one number, on its first row; a folded line none.
                let clip = ui.clip_rect();
                let mut line_y = Vec::with_capacity(lines);
                let mut line_right = Vec::with_capacity(lines);
                let mut starts_line = true;
                for row in out.galley.rows.iter() {
                    let y = out.galley_pos.y + row.pos.y;
                    if starts_line {
                        line_y.push(y);
                        line_right.push(out.galley_pos.x + row.pos.x + row.size.x);
                        let n = line_y.len();
                        if y + row_h >= clip.top() && y <= clip.bottom() && !crate::fold::is_hidden(&hidden, n) {
                            let c = if errors.contains(&n) {
                                BAD
                            } else if warnings.contains(&n) {
                                WARN
                            } else if n == src.cursor_line {
                                INK
                            } else {
                                Color32::from_gray(165)
                            };
                            ui.painter().text(pos2(g.right() - 12.0, y), Align2::RIGHT_TOP, n.to_string(), FontId::monospace(size - 1.0), c);
                        }
                    } else if let Some(r) = line_right.last_mut() {
                        *r = r.max(out.galley_pos.x + row.pos.x + row.size.x);
                    }
                    starts_line = row.ends_with_newline;
                }
                let y_of = |l: usize| line_y.get(l.saturating_sub(1)).copied();
                // The block guide: a bar beside the numbers from the start to the end of the block the
                // cursor is in, and a light band on its first and last lines.
                if let Some(b) = crate::fold::innermost(&regions, src.cursor_line).filter(|b| !src.folded.contains(&b.start)) {
                    if let (Some(top), Some(bottom)) = (y_of(b.start), y_of(b.end)) {
                        let x = g.right() - 5.0;
                        ui.painter().line_segment([pos2(x, top + 2.0), pos2(x, bottom + row_h - 2.0)], Stroke::new(2.0, LEAF));
                        let band = Color32::from_rgba_unmultiplied(74, 132, 58, 24);
                        for y in [top, bottom] {
                            ui.painter().rect_filled(Rect::from_min_max(pos2(g.right(), y), pos2(clip.right(), y + row_h)), 0.0, band);
                        }
                    }
                }
                // Fold arrows: pointing down on an open block, right on a folded one. A folded block
                // shows how many lines it holds after its first line.
                for r in &regions {
                    if crate::fold::is_hidden(&hidden, r.start) {
                        continue;
                    }
                    let Some(y) = y_of(r.start) else { continue };
                    if y + row_h < clip.top() || y > clip.bottom() {
                        continue;
                    }
                    let folded = src.folded.contains(&r.start);
                    let hit = Rect::from_min_size(pos2(g.left(), y), vec2(size * 1.3, row_h));
                    let resp = ui.interact(hit, sid("tex-fold").with(r.start), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let tip = if folded { "Unfold" } else { "Fold" };
                    let resp = resp.on_hover_text(format!("{tip} {}", fold_label(r)));
                    let c = if resp.hovered() { INK } else if folded { MUTED } else { Color32::from_gray(190) };
                    let m = hit.center();
                    let k = size * 0.28;
                    let pts = if folded { vec![pos2(m.x - k * 0.6, m.y - k), pos2(m.x + k * 0.8, m.y), pos2(m.x - k * 0.6, m.y + k)] } else { vec![pos2(m.x - k, m.y - k * 0.6), pos2(m.x + k, m.y - k * 0.6), pos2(m.x, m.y + k * 0.8)] };
                    ui.painter().add(Shape::convex_polygon(pts, c, Stroke::NONE));
                    if resp.clicked() {
                        toggle = Some(r.start);
                    }
                    if folded {
                        let x = line_right.get(r.start - 1).copied().unwrap_or(g.right()) + size * 0.6;
                        let label = format!("⋯ {} lines", r.end - r.start);
                        let font = FontId::proportional(size * 0.85);
                        let galley = ui.painter().layout_no_wrap(label, font, MUTED);
                        let chip = Rect::from_min_size(pos2(x, y + (row_h - galley.size().y) / 2.0 - 1.0), galley.size() + vec2(10.0, 2.0));
                        let chip_resp = ui.interact(chip, sid("tex-fold-chip").with(r.start), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Unfold");
                        ui.painter().rect_filled(chip, 4.0, if chip_resp.hovered() { LEAF_SOFT } else { Color32::from_gray(232) });
                        ui.painter().galley(chip.min + vec2(5.0, 1.0), galley, MUTED);
                        if chip_resp.clicked() {
                            toggle = Some(r.start);
                        }
                    }
                }
                if out.response.changed() {
                    src.dirty = true;
                    src.last_edit = std::time::Instant::now();
                    // Folds below the edit move with their lines.
                    let after = src.text.split('\n').count();
                    crate::fold::shift(&mut src.folded, edit_line, after as isize - lines_before as isize);
                }
                if let Some(r) = out.cursor_range {
                    let line = line_of_char(&src.text, r.primary.index.0);
                    if line != src.cursor_line {
                        src.cursor_line = line;
                        src.line_changed = std::time::Instant::now();
                    }
                    // The cursor never stays inside folded lines: the block opens.
                    if crate::fold::is_hidden(&hidden, line) {
                        open_folds_at(&regions, &mut src.folded, line);
                    }
                }
                if let Some(l) = goto {
                    out.response.request_focus();
                    let y = line_y.get(l.saturating_sub(1)).copied().unwrap_or(g.top() + (l.saturating_sub(1)) as f32 * row_h);
                    ui.scroll_to_rect(Rect::from_min_size(pos2(g.left(), y), vec2(10.0, row_h)), Some(Align::Center));
                    if let Some((a, b)) = goto_word {
                        // The whole word in view, with some of the text before it.
                        let from = out.galley.pos_from_cursor(CCursor::new(a.saturating_sub(12))).translate(out.galley_pos.to_vec2());
                        let to = out.galley.pos_from_cursor(CCursor::new(b)).translate(out.galley_pos.to_vec2());
                        ui.scroll_to_rect(from.union(to), None);
                    }
                }
                // The word a finding is about stays marked for a few seconds after the jump, fading,
                // so the eye finds it on the line (the selection alone is easy to miss).
                let mark_id = Id::NULL.with("tex-finding-mark");
                let now = ui.input(|i| i.time);
                if let Some((a, b)) = goto_word {
                    ui.ctx().data_mut(|d| d.insert_temp(mark_id, (a, b, now)));
                }
                if let Some((a, b, t0)) = ui.ctx().data(|d| d.get_temp::<(usize, usize, f64)>(mark_id)) {
                    let age = now - t0;
                    if age < 4.0 && b <= out.galley.text().chars().count() {
                        let r = out.galley.pos_from_cursor(CCursor::new(a)).union(out.galley.pos_from_cursor(CCursor::new(b))).translate(out.galley_pos.to_vec2());
                        let alpha = ((1.0 - age / 4.0) * 120.0) as u8;
                        ui.painter().rect_filled(r.expand2(vec2(2.0, 1.0)), 3.0, Color32::from_rgba_unmultiplied(232, 160, 40, alpha));
                        ui.painter().line_segment([r.left_bottom() + vec2(0.0, 1.0), r.right_bottom() + vec2(0.0, 1.0)], Stroke::new(2.0, Color32::from_rgba_unmultiplied(200, 120, 20, alpha.saturating_mul(2))));
                        ui.ctx().request_repaint();
                    } else {
                        ui.ctx().data_mut(|d| d.remove::<(usize, usize, f64)>(mark_id));
                    }
                }
            });
        });
        if let Some(l) = toggle {
            if !src.folded.remove(&l) {
                src.folded.insert(l);
            }
            ui.ctx().request_repaint();
        }
        let wait = src.line_changed.elapsed().as_secs_f32();
        // Not while a rebuild is running: LaTeX is rewriting the map between source and slides then, and
        // a look-up in the half-written map lands on the first page.
        let want_sync = self.follow_cursor && src.cursor_line != src.synced_line && wait > 0.25 && !src.dirty && !self.compiling;
        self.src = Some(src);
        if want_sync {
            self.sync_from_cursor();
        }
        self.keep_editor_focus(ui.ctx(), id);
    }

    /// In the studio the keyboard stays with the editor. A click on a button, a checkbox or the slide
    /// used to leave it with nothing, so the next letters ran presenter shortcuts instead of typing:
    /// B blacked out the slide and the arrows changed slides. Another text box keeps the keyboard while
    /// it has it, and nothing is taken while a menu or list is open or the mouse button is held.
    fn keep_editor_focus(&self, ctx: &egui::Context, id: egui::Id) {
        if self.capture.is_some() || ctx.input(|i| i.pointer.any_down()) || egui::Popup::is_any_open(ctx) {
            return;
        }
        match ctx.memory(|m| m.focused()) {
            Some(f) if f == id || TextEdit::load_state(ctx, f).is_some() => {}
            _ => ctx.memory_mut(|m| m.request_focus(id)),
        }
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        // The panel's own edges, taken before anything is drawn: a header wider than the panel would
        // otherwise stretch the space and push the slide past the window's edge.
        let panel = ui.max_rect();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let c = ui.ctx().clone();
            if ui.button("<").clicked() {
                self.run(Action::Prev, &c);
            }
            if ui.button(">").clicked() {
                self.run(Action::Next, &c);
            }
            let n = self.deck.slides.len();
            if n == 0 {
                ui.label(RichText::new("No slides yet. Compile to see them here.").color(MUTED).size(13.0));
            } else {
                ui.label(RichText::new(format!("Slide {} (page {} of {n})", self.frame() + 1, self.cur + 1)).color(MUTED).size(13.0));
                ui.label(RichText::new("Double-click for source. Wheel to zoom.").color(MUTED).size(12.5));
            }
        });
        // The slide on top, as wide as the panel allows at its own shape, and its notes below in whatever
        // height is left. The notes keep at least a quarter of the height, so a wide panel cannot push them out.
        let top = ui.cursor().top();
        let area = Rect::from_min_max(pos2(panel.left(), top), pos2(panel.right(), panel.bottom().max(top + 200.0))).shrink(4.0);
        let (r, notes) = preview_layout(area, self.deck.aspect.max(0.1), self.notes_page_aspect());
        let idx = self.cur;
        let Some(sl) = self.deck.slides.get(idx).cloned() else { return };
        let caption = CAPTION;
        ui.painter().text(pos2(notes.left(), notes.top() - caption / 2.0), Align2::LEFT_CENTER, "Notes", FontId::proportional(13.0), MUTED);
        ui.painter().rect_filled(notes, 0.0, Color32::from_rgb(228, 228, 228));
        ui.painter().rect_stroke(notes, 0.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
        self.notes_panel(ui, notes, (notes.width() / 1000.0).clamp(0.5, 1.1));
        // With the notes below it, an enlarged slide has the panel's whole width.
        let r = if notes.top() >= r.bottom() { crate::ui_present::grown(Rect::from_x_y_ranges(area.x_range(), r.y_range()), r, self.zoom) } else { r };
        let full = self.live_uv(r);
        self.paint_page(ui, r, sl.page, sl.region, full);
        ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, LINE), StrokeKind::Outside);
        if let Some((i, pos, at)) = self.sync_mark {
            let age = at.elapsed().as_secs_f32();
            if i == idx && age < 1.6 {
                let a = ((1.0 - age / 1.6) * 150.0) as u8;
                let c = to_screen(r, full, pos);
                let band = Rect::from_center_size(pos2(r.center().x, c.y), vec2(r.width(), r.height() * 0.05));
                ui.painter().rect_filled(band, 2.0, Color32::from_rgba_unmultiplied(240, 200, 40, a));
                ui.ctx().request_repaint();
            }
        }
        let resp = ui.interact(r, sid("studio-slide"), Sense::click_and_drag());
        if let Some(p) = resp.hover_pos() {
            self.zoom_input(ui, to_slide(r, full, p), full);
        }
        if self.zoom.is_some() && resp.dragged() {
            let d = resp.drag_delta();
            self.centre_zoom(full);
            self.zoom_pan([-d.x / r.width() * full.width(), -d.y / r.height() * full.height()]);
        }
        if resp.double_clicked() || (resp.clicked() && ui.input(|i| i.modifiers.command)) {
            if let Some(p) = resp.interact_pointer_pos() {
                self.sync_from_slide(idx, to_slide(r, full, p));
            }
        }
    }
}

/// Height of the "Notes" caption between the slide and its notes.
const CAPTION: f32 = 22.0;

/// Where the studio preview draws the slide inside `area`: the full width of the panel at the slide's
/// own shape, unless that would leave the notes below less than a quarter of the height (and at least
/// 110 points); then the slide is shrunk, still at its own shape, and centred.
pub fn slide_box(area: Rect, aspect: f32) -> Rect {
    let notes_min = (area.height() * 0.25).max(110.0);
    let max_h = (area.height() - CAPTION - notes_min).max(60.0);
    fit(Rect::from_min_size(area.min, vec2(area.width(), max_h)), aspect, true)
}

/// The slide and notes boxes of the studio preview. Notes go below the slide, or beside it when the
/// panel is wide enough that this makes the slide clearly bigger; either way the slide keeps its shape
/// and stays inside `area`. With a PDF notes page (`notes_aspect`, its width over height) the notes box
/// takes that page's shape, as large as the space left allows, so the page fills it with no empty
/// margin; written notes take all of the space left.
pub fn preview_layout(area: Rect, aspect: f32, notes_aspect: Option<f32>) -> (Rect, Rect) {
    let below = slide_box(area, aspect);
    let gap = 12.0;
    let notes_w = (area.width() * 0.28).max(220.0);
    let side = fit(Rect::from_min_size(area.min, vec2((area.width() - notes_w - gap).max(60.0), area.height())), aspect, true);
    let (slide, space) = if side.width() > below.width() * 1.08 {
        let space = Rect::from_min_max(pos2(side.right() + gap, area.top() + CAPTION), pos2(area.right(), side.bottom().max(area.top() + CAPTION + 120.0)));
        let space = match notes_aspect {
            Some(_) => Rect::from_min_max(space.min, pos2(space.right(), area.bottom().max(space.top() + 120.0))),
            None => space,
        };
        (side, space)
    } else {
        // A notes page under the slide shares the height with it: as wide as the slide when both fit,
        // otherwise the slide gives up to a quarter of its width so the page stays readable.
        let below = match notes_aspect {
            Some(na) => {
                let shared = (area.height() - CAPTION) / (1.0 / aspect + 1.0 / na.max(0.1));
                let w = shared.max(below.width() * 0.75).min(below.width());
                Rect::from_min_size(pos2(area.center().x - w / 2.0, area.top()), vec2(w, w / aspect))
            }
            None => below,
        };
        (below, Rect::from_min_max(pos2(below.left(), below.bottom() + CAPTION), pos2(below.right(), area.bottom().max(below.bottom() + CAPTION + 40.0))))
    };
    let notes = match notes_aspect {
        Some(a) => {
            let r = fit(space, a.max(0.1), true);
            r.translate(vec2(space.left() - r.left(), 0.0))
        }
        None => space,
    };
    (slide, notes)
}

/// What the comment shortcuts do to the lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CommentMode {
    /// Comment them out, or back in when every one of them already is.
    Toggle,
    Comment,
    Uncomment,
}

/// Comments out (with `% `) or back in the lines that the selection `sel` (character positions, either
/// order) touches; with no selection, the cursor's line. Returns the new text and the new selection,
/// which covers the same lines. A selection ending at the very start of a line leaves that line out, and
/// blank lines are left as they are. Comments go at the lines' shared indentation, so the code keeps
/// its shape.
pub fn comment_lines(text: &str, sel: (usize, usize), mode: CommentMode) -> (String, (usize, usize)) {
    let chars: Vec<char> = text.chars().collect();
    let (a, b) = (sel.0.min(sel.1).min(chars.len()), sel.0.max(sel.1).min(chars.len()));
    let line_start = |i: usize| chars[..i].iter().rposition(|c| *c == '\n').map(|p| p + 1).unwrap_or(0);
    let first = line_start(a);
    // A selection that ends at the start of a line does not take that line.
    let b = if b > a && b > 0 && chars[b - 1] == '\n' { b - 1 } else { b };
    let last_end = chars[b..].iter().position(|c| *c == '\n').map(|p| b + p).unwrap_or(chars.len());
    let block: String = chars[first..last_end].iter().collect();
    let lines: Vec<&str> = block.split('\n').collect();
    let filled: Vec<&&str> = lines.iter().filter(|l| !l.trim().is_empty()).collect();
    if filled.is_empty() {
        return (text.to_string(), sel);
    }
    let commented = |l: &str| l.trim_start().starts_with('%');
    let uncomment = match mode {
        CommentMode::Toggle => filled.iter().all(|l| commented(l)),
        CommentMode::Comment => false,
        CommentMode::Uncomment => true,
    };
    let indent = filled.iter().map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count()).min().unwrap_or(0);
    let new_lines: Vec<String> = lines
        .iter()
        .map(|l| {
            if l.trim().is_empty() {
                return l.to_string();
            }
            if uncomment {
                let lead = l.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                let rest: String = l.chars().skip(lead).collect();
                match rest.strip_prefix('%') {
                    Some(r) => {
                        let r = r.strip_prefix(' ').unwrap_or(r);
                        format!("{}{}", l.chars().take(lead).collect::<String>(), r)
                    }
                    None => l.to_string(),
                }
            } else {
                let (head, tail): (String, String) = (l.chars().take(indent).collect(), l.chars().skip(indent).collect());
                format!("{head}% {tail}")
            }
        })
        .collect();
    let new_block = new_lines.join("\n");
    let mut out: String = chars[..first].iter().collect();
    out.push_str(&new_block);
    out.extend(chars[last_end..].iter());
    let block_len = new_block.chars().count();
    // With a selection, the changed lines stay selected; otherwise the cursor keeps its place.
    let new_sel = if sel.0 != sel.1 {
        (first, first + block_len)
    } else {
        let shift = block_len as isize - (last_end - first) as isize;
        let c = (sel.0 as isize + shift).clamp(first as isize, (first + block_len) as isize) as usize;
        (c, c)
    };
    (out, new_sel)
}

#[cfg(test)]
mod tests {

    #[test]
    fn one_line_comments_and_uncomments() {
        let t = "\\begin{frame}\n  \\item One\n\\end{frame}";
        let cursor = t.find("One").unwrap();
        let (c, s) = comment_lines(t, (cursor, cursor), CommentMode::Toggle);
        assert_eq!(c, "\\begin{frame}\n  % \\item One\n\\end{frame}");
        assert_eq!(s.0, s.1);
        let (u, _) = comment_lines(&c, s, CommentMode::Toggle);
        assert_eq!(u, t);
    }

    #[test]
    fn selected_lines_keep_their_shape() {
        let t = "a\n  b\n    c\nd";
        let (start, end) = (t.find('b').unwrap(), t.find('c').unwrap());
        let (c, s) = comment_lines(t, (start, end), CommentMode::Toggle);
        assert_eq!(c, "a\n  % b\n  %   c\nd");
        assert_eq!(&c.chars().collect::<Vec<_>>()[s.0..s.1].iter().collect::<String>(), "  % b\n  %   c");
        // Pressed again on the same lines: all commented, so they come back.
        assert_eq!(comment_lines(&c, s, CommentMode::Toggle).0, t);
    }

    #[test]
    fn mixed_lines_are_commented_and_blank_lines_left_alone() {
        let t = "% done\n\nnot yet";
        let (c, _) = comment_lines(t, (0, t.chars().count()), CommentMode::Toggle);
        assert_eq!(c, "% % done\n\n% not yet");
        let (u, _) = comment_lines(t, (0, t.chars().count()), CommentMode::Uncomment);
        assert_eq!(u, "done\n\nnot yet");
        // Comment never takes comments away, and uncomment leaves plain lines as they are.
        assert_eq!(comment_lines("x", (0, 0), CommentMode::Comment).0, "% x");
        assert_eq!(comment_lines("x", (0, 0), CommentMode::Uncomment).0, "x");
    }

    #[test]
    fn a_selection_ending_at_a_line_start_leaves_that_line() {
        let t = "one\ntwo\nthree";
        let (c, _) = comment_lines(t, (0, t.find("three").unwrap()), CommentMode::Toggle);
        assert_eq!(c, "% one\n% two\nthree");
    }

    use super::*;

    #[test]
    fn the_problems_tab_counts_errors_and_warnings_apart() {
        assert_eq!(problems_tab(0, 0), "Problems (0)");
        assert_eq!(problems_tab(0, 8), "Problems: 8 warnings");
        assert_eq!(problems_tab(1, 0), "Problems: 1 error");
        assert_eq!(problems_tab(2, 1), "Problems: 2 errors, 1 warning");
    }

    #[test]
    fn highlighting_keeps_every_character() {
        let src = "% c\n\\begin{frame}{é}\nmath $x^2$ and 100\\% done é\n\\\\ end\n";
        let j = highlight(src, 12.0);
        assert_eq!(j.text, src);
    }

    #[test]
    fn preview_grows_with_the_panel_and_keeps_the_slide_shape() {
        let aspect = 4.0 / 3.0;
        let mut last = 0.0;
        for w in [300.0, 500.0, 700.0, 900.0] {
            let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(w, 900.0));
            let r = slide_box(area, aspect);
            assert!((r.width() / r.height() - aspect).abs() < 0.01, "shape kept at width {w}");
            assert!(area.contains_rect(r), "slide not cropped at width {w}");
            assert!(r.width() > last, "slide grows when the panel widens to {w}");
            assert!(area.bottom() - r.bottom() - CAPTION >= 900.0 * 0.25 - 0.5, "notes keep a quarter");
            last = r.width();
        }
        // Narrow panel: the slide uses all of the width.
        let r = slide_box(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 900.0)), aspect);
        assert!((r.width() - 400.0).abs() < 0.5);
        // Very wide panel: limited by height, centred, still at its shape.
        let area = Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 600.0));
        let r = slide_box(area, 16.0 / 9.0);
        assert!((r.center().x - area.center().x).abs() < 0.5);
        assert!((r.width() / r.height() - 16.0 / 9.0).abs() < 0.01);
    }

    #[test]
    fn wide_preview_puts_notes_beside_a_bigger_slide() {
        let aspect = 4.0 / 3.0;
        // Tall, narrow panel: notes below, slide as wide as the panel.
        let tall = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 900.0));
        let (s, n) = preview_layout(tall, aspect, None);
        assert!(n.top() > s.bottom() && (s.width() - 400.0).abs() < 0.5);
        // Wide, short panel: notes beside, and the slide is bigger than it would be with notes below.
        let wide = Rect::from_min_size(Pos2::ZERO, vec2(1100.0, 560.0));
        let (s, n) = preview_layout(wide, aspect, None);
        assert!(n.left() > s.right(), "notes beside");
        assert!(s.width() > slide_box(wide, aspect).width());
        for r in [s, n] {
            assert!(wide.contains_rect(r));
        }
        assert!((s.width() / s.height() - aspect).abs() < 0.01);
        // Widening the panel never makes the slide smaller.
        let mut last = 0.0;
        for w in (300..1600).step_by(50) {
            let (s, _) = preview_layout(Rect::from_min_size(Pos2::ZERO, vec2(w as f32, 560.0)), aspect, None);
            assert!(s.width() + 0.5 >= last, "slide shrank at width {w}");
            last = s.width();
        }
    }

    #[test]
    fn a_notes_page_gets_a_box_of_its_own_shape() {
        // The case from the report: a 16:9 slide and notes page in a tall panel, where the space left
        // under the slide is wider than the page needs.
        let wide_slide = 16.0 / 9.0;
        for (w, h) in [(560.0, 600.0), (560.0, 900.0), (400.0, 900.0), (1100.0, 560.0), (300.0, 1200.0)] {
            let area = Rect::from_min_size(pos2(5.0, 40.0), vec2(w, h));
            let (s, n) = preview_layout(area, wide_slide, Some(wide_slide));
            assert!((n.width() / n.height() - wide_slide).abs() < 0.01, "notes box keeps the page shape at {w}x{h}");
            assert!(area.contains_rect(n) && area.contains_rect(s), "both inside at {w}x{h}");
            assert!(!n.intersects(s.shrink(0.5)), "no overlap at {w}x{h}");
            assert!(n.width() > 60.0);
            // Notes below start at the slide's left edge and are never wider than it.
            if n.top() > s.bottom() {
                assert!((n.left() - s.left()).abs() < 0.5 && n.width() <= s.width() + 0.5);
            }
        }
        // Short of height: the slide gives a little width so the notes page is not tiny.
        let area = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 560.0));
        let (s, n) = preview_layout(area, 4.0 / 3.0, Some(4.0 / 3.0));
        assert!(n.width() > s.width() * 0.6, "notes {} vs slide {}", n.width(), s.width());
        assert!(s.width() >= slide_box(area, 4.0 / 3.0).width() * 0.75 - 0.5);
        // A 4:3 notes page under a 16:9 slide in a roomy panel: as wide as the slide.
        let area = Rect::from_min_size(Pos2::ZERO, vec2(500.0, 1200.0));
        let (s, n) = preview_layout(area, wide_slide, Some(4.0 / 3.0));
        assert!((n.width() - s.width()).abs() < 0.5);
    }

    #[test]
    fn line_and_char_positions_agree() {
        let t = "aé\nbb\ncc";
        assert_eq!(char_of_line(t, 2), 3);
        assert_eq!(line_of_char(t, 3), 2);
        assert_eq!(line_of_char(t, char_of_line(t, 3)), 3);
    }
}
