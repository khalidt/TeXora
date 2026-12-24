//! Sidebars: contents and bookmarks, search, analytics, settings and the short guide on the left, the AI
//! assistant on the right.
use crate::ai;
use crate::brains;
use crate::analytics::{fmt_time, Session};
use crate::app::*;
use crate::icons::{self, labelled_button, sized_button, Icon};
use crate::settings::{default_keys, Action};
use crate::tabs::{section_slot_color, SECTION_COLORS};
use crate::ui_present::{engine_combo, markdown};
use egui::*;

const GUIDE: &str = include_str!("../assets/guide.md");

fn strong(s: &str, size: f32) -> RichText {
    RichText::new(s).size(size).family(FontFamily::Name("medium".into())).color(INK)
}

/// A named group with the same spacing everywhere.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.label(strong(title, 14.5));
}

/// Under a bookmark or question in the Contents list: its note, or a box to write it in when it is
/// being edited (`draft`). Folded, the note shows its first sentence (or line) and "…"; a click shows
/// it all (kept in `open`) and folds it again; a double-click edits it. Enter or ✓ puts it in `keep`;
/// Esc or ✕ stops editing.
#[allow(clippy::too_many_arguments)]
fn mark_note_line(
    ui: &mut Ui,
    question: bool,
    f: usize,
    note: Option<&str>,
    draft: &mut Option<(bool, usize, String)>,
    keep: &mut Option<(bool, usize, String)>,
    open: &mut std::collections::HashSet<(bool, usize)>,
    pending: &mut Option<((bool, usize), f64, bool)>,
) {
    let editing = matches!(draft, Some((q, g, _)) if *q == question && *g == f);
    if editing {
        let Some((_, _, text)) = draft.as_mut() else { return };
        let mut done = None;
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            // From the right: ✕ and ✓ first (at the top), then the box takes exactly what is left, so
            // the row never needs more room than the sidebar has (which would make the sidebar grow).
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if sized_button(ui, Icon::Close, false, "Cancel (Esc)", 24.0, 11.0).clicked() {
                    done = Some(false);
                }
                if sized_button(ui, Icon::Check, false, "Save (Enter). Shift+Enter starts a new line.", 24.0, 13.0).clicked() {
                    done = Some(true);
                }
                let id = crate::ui_present::sid("mark-note-edit").with((question, f));
                let hint = if question { "What was asked?" } else { "Note for this bookmark" };
                if crate::ui_present::plain_enter(ui, id) {
                    done = Some(true);
                }
                // Four lines high at first, taller by its corner; a longer note scrolls inside the box.
                let width = ui.available_width().max(60.0);
                let edit = crate::ui_present::note_box(ui, text, id, hint, width, 4, false);
                if !edit.has_focus() && !edit.lost_focus() && ui.memory(|m| m.focused().is_none()) {
                    ui.memory_mut(|m| m.request_focus(id));
                }
            });
        });
        match done {
            Some(true) => *keep = Some((question, f, text.clone())),
            Some(false) => *draft = None,
            None => {}
        }
    } else if let Some(n) = note {
        let key = (question, f);
        let shown_all = open.contains(&key);
        let (first, more) = crate::ui_present::note_start(n);
        let text = if shown_all || !more { n.trim().to_string() } else { format!("{first} …") };
        // Close under its slide's name.
        ui.add_space(-6.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            let label = Label::new(RichText::new(text).size(12.5).color(MUTED)).sense(Sense::click());
            let label = if shown_all { label.wrap() } else { label.truncate() };
            let tip = if more { "Click to show or hide the whole note. Double-click to change it." } else { "Double-click to change this note." };
            let r = ui.add(label).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip);
            // A click folds or unfolds the note at once, and is remembered for a moment: if a second
            // click follows soon enough, wherever it lands (the note may have changed size under the
            // pointer), it makes a double-click on this note (see `bookmarks_tab`).
            if r.clicked() {
                let toggled = more || shown_all;
                if toggled && !open.remove(&key) {
                    open.insert(key);
                }
                *pending = Some((key, ui.input(|i| i.time), toggled));
            }
        });
    }
}

impl App {
    pub fn left_sidebar(&mut self, ui: &mut Ui) {
        let Some(tab) = self.left else { return };
        // Whatever is inside must fit the sidebar; the sidebar never widens to suit its contents.
        let width = ui.available_width();
        ui.set_max_width(width);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (t, icon, tip) in [
                (LeftTab::Bookmarks, Icon::List, "Contents and bookmarks"),
                (LeftTab::Search, Icon::Search, "Search"),
                (LeftTab::Analytics, Icon::Chart, "Analytics"),
                (LeftTab::Accessibility, Icon::Access, "Accessibility checker"),
                (LeftTab::Settings, Icon::Gear, "Settings"),
                (LeftTab::Docs, Icon::Help, "Documentation"),
            ] {
                if sized_button(ui, icon, tab == t, tip, 32.0, 17.0).clicked() {
                    self.left = Some(t);
                }
            }
            ui.add_space(6.0);
            let title = match tab {
                LeftTab::Bookmarks => "Contents",
                LeftTab::Search => "Search",
                LeftTab::Analytics => "Analytics",
                LeftTab::Accessibility => "WCAG",
                LeftTab::Settings => "Settings",
                LeftTab::Docs => "Documentation",
            };
            ui.label(strong(title, 15.5));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if sized_button(ui, Icon::Close, false, "Close sidebar", 28.0, 14.0).clicked() {
                    self.left = None;
                    let _ = self.st.save();
                }
            });
        });
        ui.separator();
        match tab {
            LeftTab::Bookmarks => self.bookmarks_tab(ui),
            LeftTab::Search => self.search_tab(ui),
            LeftTab::Analytics => self.analytics_tab(ui),
            LeftTab::Accessibility => self.accessibility_tab(ui),
            LeftTab::Settings => self.settings_tab(ui),
            LeftTab::Docs => {
                ScrollArea::vertical().id_salt("guide").auto_shrink([false, false]).show(ui, |ui| markdown(ui, GUIDE, 14.0));
            }
        }
    }

    fn bookmarks_tab(&mut self, ui: &mut Ui) {
        let mut go = None;
        let mut back = false;
        let mut drop_mark = None;
        let mut drop_ask = None;
        let mut recolor = None;
        ui.add_enabled_ui(!self.history.is_empty(), |ui| {
            back = labelled_button(ui, Icon::Undo, "Back to where I was", false).clicked();
        });
        ui.add_space(4.0);
        let outline = self.doc.as_ref().map(|d| d.outline.clone()).unwrap_or_default();
        let cur_page = self.deck.slides.get(self.cur).map(|s| s.page).unwrap_or(0);
        let titles: Vec<String> = self.deck.frames.iter().map(|f| f.title.clone()).collect();
        // PDFs without LaTeX source only have "Slide N" as a title, so it is not repeated.
        let name = |f: usize| match titles.get(f).filter(|t| !t.starts_with("Slide ")) {
            Some(t) => format!("{}  {t}", f + 1),
            None => format!("Slide {}", f + 1),
        };
        let first_of = |f: usize| self.deck.frames.get(f).map(|x| x.first);
        // A note being edited here, and one to keep once the list is drawn.
        let mut draft = self.mark_edit.clone();
        let mut open = std::mem::take(&mut self.mark_open);
        // A click on a note is remembered for the double-click time. A second click in that time is
        // the other half of a double-click on that note, wherever it lands: the note may have changed
        // size under the pointer after the first click, so it could fall on another mark.
        let now = ui.input(|i| i.time);
        let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        let mut pending = None;
        let mut second = None;
        if let Some((key, at, toggled)) = self.mark_click.take().filter(|p| now - p.1 <= delay) {
            if ui.input(|i| i.pointer.any_click()) {
                second = Some((key, toggled));
            } else {
                pending = Some((key, at, toggled));
            }
        }
        if let Some((key, toggled)) = second {
            // The first click's fold or unfold is undone, and the note opens for editing.
            if toggled && !open.remove(&key) {
                open.insert(key);
            }
        }
        // Kept, so a second click that lands on another note does not fold or unfold that one.
        let open_before = second.is_some().then(|| open.clone());
        let mut keep: Option<(bool, usize, String)> = None;
        let marks: Vec<usize> = self.side.bookmarks.iter().copied().collect();
        let asks: Vec<usize> = self.side.questions.iter().copied().collect();
        ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
            section(ui, "Bookmarks");
            if marks.is_empty() {
                ui.label(RichText::new("Press the bookmark button to mark the current slide.").size(13.0).color(MUTED));
            }
            for f in marks.iter().copied() {
                let note = self.side.bookmark_notes.get(&f).cloned();
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 20.0), Sense::hover());
                    let [red, green, blue] = self.section_color(f);
                    icons::ribbon(ui.painter(), Rect::from_center_size(r.center(), vec2(10.0, 15.0)), Color32::from_rgb(red, green, blue));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if sized_button(ui, Icon::Close, false, "Remove bookmark", 24.0, 11.0).clicked() {
                            drop_mark = Some(f);
                        }
                        let tip = if note.is_some() { "Edit this bookmark's note" } else { "Add a note to this bookmark" };
                        if sized_button(ui, Icon::Note, false, tip, 24.0, 12.0).clicked() {
                            draft = Some((false, f, note.clone().unwrap_or_default()));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            if ui.add(Button::new(RichText::new(name(f)).size(13.5)).frame(false).truncate()).clicked() {
                                go = first_of(f);
                            }
                        });
                    });
                });
                mark_note_line(ui, false, f, note.as_deref(), &mut draft, &mut keep, &mut open, &mut pending);
            }
            ui.add_space(4.0);
            section(ui, "Questions");
            if asks.is_empty() {
                ui.label(RichText::new("Press the question button when someone asks about a slide.").size(13.0).color(MUTED));
            }
            for f in asks.iter().copied() {
                let note = self.side.question_notes.get(&f).cloned();
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 20.0), Sense::hover());
                    icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(14.0, 14.0)), Icon::Ask, WARN);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if sized_button(ui, Icon::Close, false, "Remove question mark", 24.0, 11.0).clicked() {
                            drop_ask = Some(f);
                        }
                        let tip = if note.is_some() { "Edit this question's note" } else { "Add a note: what was asked" };
                        if sized_button(ui, Icon::Note, false, tip, 24.0, 12.0).clicked() {
                            draft = Some((true, f, note.clone().unwrap_or_default()));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            if ui.add(Button::new(RichText::new(name(f)).size(13.5)).frame(false).truncate()).clicked() {
                                go = first_of(f);
                            }
                        });
                    });
                });
                mark_note_line(ui, true, f, note.as_deref(), &mut draft, &mut keep, &mut open, &mut pending);
            }
            ui.add_space(4.0);
            ui.separator();
            section(ui, "Contents");
            if outline.is_empty() {
                ui.label(RichText::new("This PDF has no contents list.").size(13.0).color(MUTED));
            }
            for (i, o) in outline.iter().enumerate() {
                let here = cur_page >= o.page && outline.get(i + 1).map(|n| cur_page < n.page).unwrap_or(true);
                ui.horizontal(|ui| {
                    ui.add_space(o.depth as f32 * 16.0);
                    // Each section's colour dot chooses the colour of its bookmarks.
                    if let Some(at) = self.deck.sections.iter().position(|s| s.title == o.title) {
                        let color = self.side.section_colors.get(&o.title).copied().unwrap_or_else(|| section_slot_color(Some(at)));
                        let (r, resp) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::click());
                        ui.painter().circle_filled(r.center(), 5.5, Color32::from_rgb(color[0], color[1], color[2]));
                        let resp = resp.on_hover_text("Colour for this section's bookmarks");
                        Popup::menu(&resp).show(|ui| {
                            ui.horizontal(|ui| {
                                for c in SECTION_COLORS {
                                    let (rr, b) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                                    ui.painter().circle_filled(rr.center(), 9.0, Color32::from_rgb(c[0], c[1], c[2]));
                                    if c == color {
                                        ui.painter().circle_stroke(rr.center(), 11.0, Stroke::new(1.5, INK));
                                    }
                                    if b.clicked() {
                                        recolor = Some((o.title.clone(), c));
                                        ui.close();
                                    }
                                }
                            });
                        });
                    }
                    let t = RichText::new(&o.title).color(if here { LEAF_DARK } else { INK });
                    if ui.add(Button::selectable(here, t)).clicked() {
                        go = self.deck.slide_for_page(o.page);
                    }
                });
            }
            if let Some(b) = self.deck.backup_start {
                ui.add_space(6.0);
                ui.separator();
                if ui.button(format!("Backup slides (from slide {})", b + 1)).clicked() {
                    go = self.deck.frames.get(b).map(|f| f.first);
                }
            }
        });
        if let Some(((question, f), _)) = second {
            // Whatever the second click reached does nothing: it belongs to the double-click.
            (go, back, drop_mark, drop_ask, recolor, pending) = (None, false, None, None, None, None);
            if let Some(o) = open_before {
                open = o;
            }
            let notes = if question { &self.side.question_notes } else { &self.side.bookmark_notes };
            if let Some(n) = notes.get(&f) {
                draft = Some((question, f, n.clone()));
            }
        }
        if back {
            let c = ui.ctx().clone();
            self.run(Action::Back, &c);
        }
        self.mark_edit = draft;
        self.mark_click = pending;
        self.mark_open = open;
        if let Some((question, f, text)) = keep {
            self.mark_edit = None;
            self.set_mark_note(question, f, &text);
        }
        let changed = drop_mark.is_some() || drop_ask.is_some() || recolor.is_some();
        if let Some(f) = drop_mark {
            self.side.bookmarks.remove(&f);
            self.side.bookmark_notes.remove(&f);
        }
        if let Some(f) = drop_ask {
            self.side.questions.remove(&f);
            self.side.question_notes.remove(&f);
            self.session.questions.retain(|q| *q != f);
        }
        if let Some((title, c)) = recolor {
            self.side.section_colors.insert(title, c);
        }
        if changed {
            self.save_side();
        }
        if let Some(s) = go {
            self.jump(s);
        }
    }

    fn search_tab(&mut self, ui: &mut Ui) {
        let mut go = None;
        let r = ui.add(TextEdit::singleline(&mut self.search_q).hint_text("Word or phrase").desired_width(f32::INFINITY));
        if self.focus_search {
            self.focus_search = false;
            r.request_focus();
        }
        if r.changed() {
            self.run_search();
        }
        let groups = group_hits(&self.deck, self.doc.as_ref(), &self.hits, &self.search_q);
        ui.label(RichText::new(format!("{} place(s) in slides and notes", groups.len())).size(12.5).color(MUTED));
        ui.separator();
        let cur = self.frame();
        ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
            for g in &groups {
                let t = RichText::new(&g.text).size(13.5).color(if g.frame == cur { LEAF_DARK } else { INK });
                if ui.add(Button::new(t).frame(false).wrap()).clicked() {
                    go = Some(g.slide);
                }
            }
        });
        if let Some(s) = go {
            self.jump(s);
        }
    }

    fn analytics_tab(&mut self, ui: &mut Ui) {
        let cur = self.session.clone();
        let previous = self.side.sessions.last().cloned();
        let (session, prev, live) = if cur.total_secs > 0.0 { (cur, previous, true) } else { (previous.clone().unwrap_or_default(), None, false) };
        let titles: Vec<String> = self.deck.frames.iter().map(|f| f.title.clone()).collect();
        let talk = self.deck.talk_frames();
        if session.total_secs <= 0.0 {
            ui.label("Nothing recorded yet. Start the timer and go through your slides; TeXora notes the time on each one.");
            if !self.side.questions.is_empty() {
                let list: Vec<String> = self.side.questions.iter().map(|f| (f + 1).to_string()).collect();
                ui.label(format!("Questions marked on slide(s) {}.", list.join(", ")));
            }
            return;
        }
        ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                stat(ui, "Total time", &fmt_time(session.total_secs));
                let shown = session.per_frame.iter().filter(|t| **t >= 1.0).count();
                stat(ui, "Slides shown", &format!("{shown} of {talk}"));
                stat(ui, "Average", &fmt_time(session.total_secs / shown.max(1) as f32));
                stat(ui, "Questions", &self.side.questions.len().to_string());
            });
            ui.label(RichText::new(if live { "This run" } else { "Last saved run" }).size(12.5).color(MUTED));
            section(ui, "Seconds on each slide");
            time_chart(ui, &session, prev.as_ref(), &titles, talk);
            section(ui, "What stands out");
            for i in session.insights(talk, self.side.target_minutes) {
                ui.label(RichText::new(i).size(13.5));
            }
            ui.add_space(6.0);
            CollapsingHeader::new("Table").show(ui, |ui| {
                Grid::new("analytics-table").striped(true).show(ui, |ui| {
                    ui.strong("Slide");
                    ui.strong("Time");
                    ui.strong("Visits");
                    ui.end_row();
                    for (i, t) in session.per_frame.iter().enumerate() {
                        ui.label((i + 1).to_string()).on_hover_text(titles.get(i).cloned().unwrap_or_default());
                        ui.label(fmt_time(*t));
                        ui.label(session.visits.get(i).copied().unwrap_or(0).to_string());
                        ui.end_row();
                    }
                });
            });
            if labelled_button(ui, Icon::Save, "Save as CSV", false).clicked() {
                if let Some(p) = rfd::FileDialog::new().set_file_name("talk-analytics.csv").save_file() {
                    if let Err(e) = std::fs::write(p, session.csv(&titles)) {
                        self.status = format!("Could not save: {e}");
                    }
                }
            }
        });
    }

    /// Settings > Audience screen: finding displays, and how the slide takes the screen.
    pub fn audience_settings(&mut self, ui: &mut Ui) {
        let mut changed = false;
        changed |= ui.checkbox(&mut self.st.detect_displays, "Detect displays automatically").on_hover_text("Finds a projector or TV plugged in, or out, while the app is open").changed();
        ui.add_enabled_ui(self.st.detect_displays, |ui| {
            ui.horizontal(|ui| {
                ui.label("Look every");
                changed |= ui.add(Slider::new(&mut self.st.display_check_secs, 1.0..=30.0).step_by(1.0).suffix(" s")).changed();
            });
        });
        if ui.button("Look for displays now").clicked() {
            self.look_for_displays();
            if self.status.is_empty() {
                self.status = format!("{} display{} found.", self.displays.len(), if self.displays.len() == 1 { "" } else { "s" });
            }
        }
        ui.add_space(6.0);
        ui.label(RichText::new("When the slide's shape differs from the screen's (a 4:3 slide on a 16:9 TV):").size(12.5).color(MUTED));
        for f in crate::settings::AudienceFit::ALL {
            changed |= ui.radio_value(&mut self.st.audience_fit, f, f.label()).changed();
        }
        changed |= ui
            .checkbox(&mut self.st.audience_hires, "High resolution (the screen's own pixels, up to 4K)")
            .on_hover_text("Sharper text on large displays; uses more memory")
            .changed();
        if changed {
            self.save_layout();
        }
    }

    fn settings_tab(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
            ui.label(RichText::new("Click a heading to open or close its section.").size(12.0).color(MUTED));
            // Each section remembers whether it is open while TeXora runs.
            let group = |ui: &mut Ui, title: &str, open: bool, body: &mut dyn FnMut(&mut Ui)| {
                ui.add_space(4.0);
                CollapsingHeader::new(strong(title, 14.5)).id_salt(("settings", title)).default_open(open).show(ui, |ui| body(ui));
            };
            group(ui, "Text size", true, &mut |ui| {
                Grid::new("sizes").num_columns(2).show(ui, |ui| {
                    ui.label("Interface");
                    if ui.add(Slider::new(&mut self.st.ui_scale, 0.8..=1.6).step_by(0.05).fixed_decimals(2)).changed() {
                        ui.ctx().set_zoom_factor(self.st.ui_scale);
                    }
                    ui.end_row();
                    ui.label("Speaker notes");
                    ui.add(Slider::new(&mut self.st.notes_size, 14.0..=48.0).step_by(1.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("LaTeX editor");
                    ui.add(Slider::new(&mut self.st.editor_size, 11.0..=22.0).step_by(1.0).suffix(" pt"));
                    ui.end_row();
                });
            });
            group(ui, "LaTeX", true, &mut |ui| {
                ui.horizontal(|ui| {
                    ui.label("Engine");
                    engine_combo(ui, &mut self.st.engine);
                });
                ui.checkbox(&mut self.st.auto_compile, "Rebuild when the source changes");
            });
            // Tools > Check required packages opens this section.
            let force = std::mem::take(&mut self.show_packages).then_some(true);
            ui.add_space(4.0);
            CollapsingHeader::new(strong("Required LaTeX packages", 14.5)).id_salt(("settings", "Required LaTeX packages")).default_open(false).open(force).show(ui, |ui| self.required_packages(ui));
            group(ui, "Audience screen", false, &mut |ui| self.audience_settings(ui));
            group(ui, "Video", false, &mut |ui| self.video_settings(ui));
            group(ui, "Speaker notes", false, &mut |ui| {
                // A LaTeX presentation keeps its notes in the source, as \note{} in each slide.
                let place = match (&self.src, self.st.notes_in_tex) {
                    (Some(s), true) => Some(s.path.clone()),
                    _ => self.deck_path.as_ref().map(|p| crate::notes::notes_file(p)),
                };
                ui.label(RichText::new("TeXora shows notes from the PDF's notes pages, from \\note{} in the LaTeX source, or from a Markdown file beside the presentation with one ## Slide N section per slide. Write that file in any text editor; TeXora reads it when the presentation opens.").size(12.5));
                if self.src.is_some() {
                    if ui.checkbox(&mut self.st.notes_in_tex, "Save notes in the .tex file, as \\note{...}").changed() {
                        self.save_layout();
                    }
                    let where_to = if self.st.notes_in_tex {
                        "This presentation's notes are saved in its LaTeX source, as \\note{...} in each slide, so the presenter and the LaTeX studio always show the same notes. A new note shows at once; the slides rebuild in the background:"
                    } else {
                        "This presentation's notes are saved in the Markdown file beside it; the .tex source is not changed. A note there shows instead of the slide's \\note:"
                    };
                    ui.label(RichText::new(where_to).size(12.5).color(LEAF_DARK));
                }
                match place {
                    Some(p) => {
                        ui.add(Label::new(RichText::new(p.display().to_string()).monospace().size(11.5).color(INK)).wrap().selectable(true));
                        ui.horizontal(|ui| {
                            if ui.small_button("Copy path").clicked() {
                                ui.ctx().copy_text(p.display().to_string());
                                self.status = "Copied.".to_string();
                            }
                            if ui.small_button("Show in folder").clicked() {
                                if let Some(dir) = p.parent() {
                                    let _ = crate::app::open_folder(dir);
                                }
                            }
                        });
                    }
                    None => {
                        ui.label(RichText::new("Open a presentation to see where its notes are saved.").size(12.5).color(MUTED));
                    }
                }
            });
            group(ui, "Updates", false, &mut |ui| {
                ui.checkbox(&mut self.st.check_updates, "Look for updates by itself (at start and every few hours)");
            });
            group(ui, "Keyboard shortcuts", false, &mut |ui| {
                ui.label(RichText::new("Click a key, then press the new one. Esc cancels.").size(12.5).color(MUTED));
                let keys = self.st.keys.clone();
                let column = ((ui.available_width() - 20.0) / 2.0).max(80.0);
                Grid::new("keys").striped(true).num_columns(2).max_col_width(column).show(ui, |ui| {
                    for (a, ks) in keys {
                        ui.label(a.label());
                        let txt = if self.capture == Some(a) {
                            "Press a key…".to_string()
                        } else {
                            ks.iter().map(|k| k.text().replace("Arrow", "")).collect::<Vec<_>>().join(", ")
                        };
                        if ui.add(Button::new(txt).wrap()).clicked() {
                            self.capture = Some(a);
                        }
                        ui.end_row();
                    }
                });
                if ui.button("Restore default keys").clicked() {
                    self.st.keys = default_keys();
                    let _ = self.st.save();
                }
            });
        });
    }

    /// Every package, class, theme and program the open LaTeX source needs, and whether it is here.
    fn required_packages(&mut self, ui: &mut Ui) {
        if self.src.is_none() {
            ui.label(RichText::new("Open a LaTeX presentation to see the packages it needs.").size(13.0).color(MUTED));
            return;
        }
        let checking = self.req_rx.is_some();
        ui.horizontal(|ui| {
            if ui.add_enabled(!checking, Button::new(if self.reqs.is_empty() { "Check now" } else { "Check again" })).clicked() {
                self.check_packages();
            }
            if ui.button("Open in LaTeX studio").clicked() {
                let c = ui.ctx().clone();
                self.run(Action::CheckPackages, &c);
            }
        });
        if checking {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Checking what is installed…").size(13.0).color(MUTED));
            });
        }
        if let Some(w) = &self.req_warning {
            ui.label(RichText::new(w).size(13.0).color(BAD));
        }
        if self.reqs.is_empty() {
            if !checking {
                ui.label(RichText::new("Not checked yet.").size(13.0).color(MUTED));
            }
            return;
        }
        let missing = self.reqs.iter().filter(|r| !r.found).count();
        let summary = if missing == 0 {
            RichText::new(format!("All {} are installed.", self.reqs.len())).color(LEAF_DARK)
        } else {
            RichText::new(format!("{missing} of {} need downloading.", self.reqs.len())).color(BAD)
        };
        ui.label(summary.size(13.5));
        let mut list = self.reqs.clone();
        list.sort_by_key(|r| r.found);
        // One row per requirement across the whole width: name and kind on the left, status on the right.
        for (i, r) in list.iter().enumerate() {
            let fill = if i % 2 == 0 { Color32::from_rgb(244, 243, 240) } else { Color32::TRANSPARENT };
            Frame::new().fill(fill).corner_radius(4.0).inner_margin(Margin::symmetric(6, 4)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (text, color) = if r.found { ("Installed", LEAF_DARK) } else { ("Needs download", BAD) };
                    let status = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(13.0), color);
                    let room = (ui.available_width() - status.size().x - 12.0).max(60.0);
                    ui.vertical(|ui| {
                        ui.set_max_width(room);
                        ui.add(Label::new(RichText::new(&r.name).size(13.5).color(INK)).wrap());
                        ui.label(RichText::new(r.kind.label()).size(11.5).color(MUTED));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(text).size(13.0).color(color));
                    });
                });
                if !r.found && !r.hint.is_empty() {
                    ui.add(Label::new(RichText::new(&r.hint).monospace().size(11.5).color(MUTED)).wrap());
                }
            });
        }
    }


    // ---------- AI assistant ----------

    pub fn ai_sidebar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let width = ui.available_width();
        ui.set_max_width(width);
        if self.ai.tips.is_empty() && self.doc.is_some() {
            self.refresh_coach();
        }
        if self.ai.agents.is_none() && self.ai.agents_rx.is_none() {
            self.detect_agents(&ctx);
        }
        ui.add_space(8.0);
        let busy = self.ai.busy;
        let mut act: Option<ChatAct> = None;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
            icons::paint(ui.painter(), r, Icon::Ai, LEAF);
            ui.label(strong("AI assistant", 15.5));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if sized_button(ui, Icon::Close, false, "Close", 28.0, 14.0).clicked() {
                    self.ai_open = false;
                    let _ = self.st.save();
                }
                // Chats kept for this presentation: open one, or delete it.
                let mut list = self.ai.chats.chats.clone();
                list.sort_by_key(|c| std::cmp::Reverse(c.updated));
                let label = if list.is_empty() { "Chats".to_string() } else { format!("Chats ({})", list.len()) };
                ui.add_enabled_ui(self.doc.is_some() && !busy, |ui| {
                    ui.menu_button(RichText::new(label).size(12.5), |ui| {
                        ui.set_min_width(280.0);
                        if !self.st.ai_keep_chats {
                            ui.label(RichText::new("Chats are not kept (see What the assistant may do).").size(12.0).color(MUTED));
                        } else if list.is_empty() {
                            ui.label(RichText::new("No chats kept for this presentation yet.").size(12.0).color(MUTED));
                        }
                        for c in &list {
                            ui.horizontal(|ui| {
                                if sized_button(ui, Icon::Trash, false, "Delete this chat", 24.0, 12.0).clicked() {
                                    act = Some(ChatAct::Delete(c.id));
                                }
                                let on = self.ai.chat_id == Some(c.id);
                                let text = format!("{}\n{} · {} messages", if c.title.is_empty() { "Chat" } else { &c.title }, crate::ai_chat::local_when(c.updated), c.turns.len());
                                if ui.selectable_label(on, RichText::new(text).size(12.5)).clicked() {
                                    act = Some(ChatAct::Open(c.id));
                                    ui.close();
                                }
                            });
                        }
                        ui.separator();
                        if ui.button(RichText::new("Show the folder").size(12.0)).clicked() {
                            let dir = crate::ai_chat::chats_dir();
                            let _ = std::fs::create_dir_all(&dir);
                            ui.ctx().open_url(egui::OpenUrl::new_tab(crate::ai_chat::folder_url(&dir)));
                            ui.close();
                        }
                    });
                    if sized_button(ui, Icon::Plus, false, "New chat (this one stays under Chats)", 28.0, 14.0).clicked() {
                        act = Some(ChatAct::New);
                    }
                });
            });
        });
        // What the assistant is looking at, so "this slide" is never in doubt.
        if self.doc.is_some() {
            let f = self.frame();
            let title = self.deck.frames.get(f).map(|x| x.title.trim().to_string()).filter(|t| !t.is_empty()).map(|t| format!(" “{t}”")).unwrap_or_default();
            let chat = self.ai.chat_id.and_then(|id| self.ai.chats.chats.iter().find(|c| c.id == id)).map(|c| c.title.clone()).unwrap_or_else(|| "New chat".to_string());
            ui.label(RichText::new(format!("Sees slide {} of {}{title} · {chat}", f + 1, self.deck.frames.len())).size(12.0).color(MUTED));
        }
        ui.separator();

        let ready = self.ai_ready();
        let slide_no = self.frame() + 1;
        let mut send: Option<(String, bool)> = None;

        // Both sections start folded each time the sidebar opens. Connection unfolds by itself only
        // when no AI can be used, and folds again once one can. Otherwise the person decides. While
        // agents are being looked for again (Check again), nothing is known, so nothing changes.
        let known = self.st.ai_provider == "api" || self.ai.agents.is_some();
        let status = match (known, ready) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        };
        let opening = self.ai_panel_seen.is_none();
        let connection = match (self.ai_panel_seen, status) {
            (None, 0) => Some(false),
            (_, 0) => None,
            (Some(seen), s) if seen == s => None,
            (Some(seen), s) if seen != 0 && (seen == 2) == (s == 2) => None,
            (_, s) => Some(s == 1),
        };
        if status != 0 || opening {
            self.ai_panel_seen = Some(status);
        }
        let title = if ready { format!("AI brain: {}", self.brain_name()) } else { "AI brain: none chosen yet".to_string() };
        CollapsingHeader::new(strong(&title, 14.0)).id_salt("ai-connection").open(connection).show(ui, |ui| self.connection_ui(ui));
        if self.doc.is_some() {
            // Worked out again each time, so it follows edits to notes, slides and the talk length.
            self.refresh_coach();
            CollapsingHeader::new(strong("Offline coach", 14.0)).id_salt("ai-coach").open(opening.then_some(false)).show(ui, |ui| {
                ui.label(RichText::new("Checks timing, notes and crowded slides. No AI or internet needed.").size(12.0).color(MUTED));
                for t in self.ai.tips.clone() {
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        match t.kind {
                            ai::TipKind::Good => icons::paint(ui.painter(), r, Icon::Check, LEAF),
                            ai::TipKind::Check => icons::paint(ui.painter(), r, Icon::Warn, WARN),
                            ai::TipKind::Info => {
                                ui.painter().circle_filled(r.center(), 2.5, MUTED);
                            }
                        }
                        let label = Label::new(RichText::new(&t.text).size(13.0)).wrap();
                        match t.slide {
                            Some(n) => {
                                if ui.add(label.sense(Sense::click())).on_hover_text(format!("Go to slide {n}")).clicked() {
                                    if let Some(f) = self.deck.frames.get(n - 1) {
                                        let first = f.first;
                                        self.jump(first);
                                    }
                                }
                            }
                            None => {
                                ui.add(label);
                            }
                        }
                    });
                }
            });
        }
        let latex = self.frame_source(self.frame()).is_some();
        CollapsingHeader::new(strong("What the assistant may do", 14.0)).id_salt("ai-allow").open(opening.then_some(false)).show(ui, |ui| {
            ui.label(RichText::new("It only proposes. Each change shows as a card, and nothing changes until you press Apply.").size(12.0).color(MUTED));
            let mut changed = ui.checkbox(&mut self.st.ai_edit_notes, RichText::new("Propose speaker notes for a slide").size(13.0)).changed();
            let r = ui.add_enabled(true, egui::Checkbox::new(&mut self.st.ai_edit_slides, RichText::new("Propose changes to a slide's LaTeX").size(13.0)));
            changed |= r.on_hover_text("For .tex presentations whose frames match the slides. The change goes into the source, which is saved and rebuilt.").changed();
            if self.st.ai_edit_slides && self.doc.is_some() && !latex {
                ui.label(RichText::new(if self.src.is_some() { "This slide's frame cannot be found in the source, so it cannot be changed here." } else { "This presentation is a PDF: open its .tex file to change slides." }).size(11.5).color(WARN));
            }
            changed |= ui.checkbox(&mut self.st.ai_keep_chats, RichText::new("Keep chats for each presentation").size(13.0)).changed();
            if changed {
                let _ = self.st.save();
            }
            if ui.button(RichText::new("See what is sent").size(12.5)).on_hover_text("The instructions and the conversation, exactly as the next question sends them").clicked() {
                self.ai.show_sent = true;
            }
        });
        ui.separator();
        ui.add_enabled_ui(ready && !busy && self.doc.is_some(), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                for (k, l, img) in [
                    ("explain", "Explain slide", true),
                    ("notes", "Draft notes", true),
                    ("simplify", "Simplify", true),
                    ("questions", "Likely questions", false),
                    ("gaps", "Weak spots", false),
                    ("abstract", "Abstract", false),
                ] {
                    if ui.button(RichText::new(l).size(13.0)).clicked() {
                        send = Some((ai::quick_prompt(k, slide_no), img));
                    }
                }
                if self.st.ai_edit_slides && latex && ui.button(RichText::new("Improve slide").size(13.0)).on_hover_text("Proposes a clearer version of this slide's LaTeX, for you to apply or not").clicked() {
                    send = Some((ai::quick_prompt("improve", slide_no), true));
                }
                if let Some(e) = self.problems.iter().find(|p| p.is_error).cloned() {
                    if ui.button(RichText::new("Fix LaTeX error").size(13.0)).clicked() {
                        let src = self.src.as_ref().map(|s| s.text.clone()).unwrap_or_default();
                        send = Some((format!("My LaTeX failed with: {} (line {:?}). Give the exact fix.\n\n<source>\n{src}\n</source>", e.message, e.line), false));
                    }
                }
            });
        });
        ui.add_space(8.0);

        // Room below the chat for the question box, the status line and the privacy line.
        // The question box grows with what is typed, up to about seven lines.
        let typed_rows = self.ai.input.split('\n').map(|l| l.chars().count() / 42 + 1).sum::<usize>().clamp(1, 7) as f32;
        let reserve = 134.0 + (typed_rows - 1.0) * 19.0 + if self.ai.status.is_empty() { 0.0 } else { 24.0 };
        let mut chat = ScrollArea::vertical().id_salt("ai-chat").stick_to_bottom(true);
        if std::mem::take(&mut self.ai.scroll_to_end) {
            // The offset is clamped to the end of the chat, which then keeps following new text.
            chat = chat.vertical_scroll_offset(1.0e9);
        }
        let turns = self.ai.turns.clone();
        // In a short window the chat gives way first, so the question box and the line under it stay visible.
        let chat_height = (ui.available_height() - reserve).max(36.0);
        // The chat sits in a panel of its own, white with a border, so it stands apart from the quick
        // buttons above and the question box below.
        Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, Color32::from_rgb(214, 212, 206))).corner_radius(10).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            chat.max_height(chat_height).auto_shrink([false, false]).show(ui, |ui| {
                if turns.is_empty() && self.doc.is_some() {
                    ui.label(RichText::new("Ask about this slide or the whole talk. Answers that propose notes or slide changes show them as cards to apply.").size(12.5).color(MUTED));
                }
                let last = turns.len().saturating_sub(1);
                for (i, t) in turns.iter().enumerate() {
                    if t.user {
                        let shown = t.text.split("<source>").next().unwrap_or("");
                        Frame::new().fill(LEAF_SOFT).corner_radius(8).inner_margin(8).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(shown).color(LEAF_DARK).size(13.5));
                        });
                    } else {
                        let pieces = crate::ai_chat::split_reply(&t.text);
                        let mut k = 0;
                        let mut any = false;
                        for p in &pieces {
                            match p {
                                crate::ai_chat::Piece::Text(x) => markdown(ui, x, 14.0),
                                crate::ai_chat::Piece::Prop(p) => {
                                    any = true;
                                    if let Some(a) = self.proposal_card(ui, i, k, p, busy && i == last) {
                                        act = Some(a);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        // An answer with no card: copy it, or take it into the note editor to trim first.
                        if !any && !(busy && i == last) && !t.text.trim().is_empty() {
                            ui.horizontal(|ui| {
                                if ui.small_button("Copy").clicked() {
                                    act = Some(ChatAct::Copy(t.text.clone()));
                                }
                                if self.doc.is_some() && ui.small_button(format!("Edit into notes for slide {slide_no}…")).on_hover_text("Opens the note editor with this slide's notes and this answer below them, to keep only what you want").clicked() {
                                    act = Some(ChatAct::EditInto(t.text.clone()));
                                }
                            });
                        }
                    }
                    ui.add_space(8.0);
                }
                if busy {
                    ui.spinner();
                }
            });
        });
        ui.add_space(8.0);
        let enabled = ready && !busy && self.doc.is_some();
        let input_id = crate::ui_present::sid("ai-question");
        let focused = ui.memory(|m| m.has_focus(input_id));
        // Enter sends; Shift+Enter makes a new line. The Enter is taken before the box sees it.
        let enter = enabled
            && focused
            && ui.input_mut(|i| {
                let plain = i.events.iter().position(|e| matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. } if !modifiers.shift && !modifiers.alt && !modifiers.command));
                plain.map(|k| i.events.remove(k)).is_some()
            });
        ui.horizontal(|ui| {
            let border = if focused { Stroke::new(1.5, LEAF) } else { Stroke::new(1.0, Color32::from_rgb(196, 194, 188)) };
            let width = ui.available_width() - 42.0;
            Frame::new().fill(if enabled { Color32::WHITE } else { Color32::from_rgb(246, 245, 242) }).stroke(border).corner_radius(8).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
                ui.set_width(width - 18.0);
                let long = typed_rows > 6.0;
                let mut field = |ui: &mut Ui| {
                    let edit = TextEdit::multiline(&mut self.ai.input)
                        .id(input_id)
                        .hint_text("Ask about your talk…")
                        .desired_rows(1)
                        .desired_width(f32::INFINITY)
                        .frame(Frame::NONE);
                    ui.add_enabled(enabled, edit).on_hover_text("Enter sends. Shift+Enter starts a new line.");
                };
                if long {
                    ScrollArea::vertical().id_salt("ai-question-scroll").max_height(140.0).stick_to_bottom(true).show(ui, field);
                } else {
                    field(ui);
                }
            });
            let go = ui.add_enabled_ui(enabled, |ui| sized_button(ui, Icon::Play, false, "Send (Enter)", 32.0, 15.0).clicked()).inner;
            if (go || enter) && !self.ai.input.trim().is_empty() {
                send = Some((std::mem::take(&mut self.ai.input).trim_end().to_string(), true));
                ui.memory_mut(|m| m.request_focus(input_id));
                // Lay out again at once, so the box goes back to one line straight after sending.
                ui.ctx().request_repaint();
            }
        });
        if !self.ai.status.is_empty() {
            ui.label(RichText::new(&self.ai.status).size(12.5).color(MUTED));
        }
        let privacy = match self.st.ai_provider.as_str() {
            "ollama" => "Ollama runs on this computer: your slides stay here.".to_string(),
            id => {
                let who = match id {
                    "api" | "claude-code" => "Anthropic",
                    "openai" | "codex" => "OpenAI",
                    "google" | "gemini" => "Google",
                    _ => "the AI service",
                };
                format!("Asking shares your slide text and notes with {who}.")
            }
        };
        ui.label(RichText::new(privacy).size(11.5).color(MUTED));
        self.ai_sent_window(&ctx);

        match act {
            Some(ChatAct::New) => self.new_chat(),
            Some(ChatAct::Open(id)) => self.open_chat(id),
            Some(ChatAct::Delete(id)) => self.delete_chat(id),
            Some(ChatAct::Notes { turn, idx, frame, text, add }) => self.apply_notes(turn, idx, frame, &text, add),
            Some(ChatAct::EditNotes { turn, idx, frame, text }) => self.edit_proposed_notes(turn, idx, frame, &text),
            Some(ChatAct::Slide { turn, idx, frame, latex }) => {
                if let Err(e) = self.apply_slide(turn, idx, frame, &latex) {
                    self.ai.status = e;
                }
            }
            Some(ChatAct::EditSlide { turn, idx, frame, latex }) => {
                if let Err(e) = self.edit_proposed_slide(turn, idx, frame, &latex) {
                    self.ai.status = e;
                }
            }
            Some(ChatAct::Dismiss { turn, idx }) => self.dismiss_proposal(turn, idx),
            Some(ChatAct::Go(frame)) => self.jump_to_frame(frame),
            Some(ChatAct::Copy(t)) => {
                ctx.copy_text(crate::ai_chat::reply_text_only(&t));
                self.ai.status = "Copied.".to_string();
            }
            Some(ChatAct::EditInto(t)) => {
                let f = self.frame();
                let old = self.note_for(f).unwrap_or_default();
                let text = crate::ai_chat::reply_text_only(&t);
                let joined = if old.trim().is_empty() { text } else { format!("{}\n\n{}", old.trim_end(), text.trim()) };
                if self.note_draft.as_ref().is_some_and(|(d, _)| *d != f) {
                    self.save_note_draft();
                }
                if !matches!(self.view, View::Presenter | View::Split) {
                    self.view = View::Presenter;
                }
                self.start_note_draft(f, joined);
                self.ai.status = "The answer is in the note editor below the slide's notes: keep what you want, then press the tick to save.".to_string();
            }
            None => {}
        }
        if let Some((t, img)) = send {
            self.ai_send(t, img, &ctx);
        }
    }

    /// One change the assistant proposes, as a card: what it would become, and the buttons to apply it.
    fn proposal_card(&mut self, ui: &mut Ui, turn: usize, idx: usize, p: &crate::ai_chat::Proposal, arriving: bool) -> Option<ChatAct> {
        use crate::ai_chat::PropKind;
        let frame = p.slide.map(|n| n - 1).unwrap_or_else(|| self.frame()).min(self.deck.frames.len().saturating_sub(1));
        let done = self.ai.done.get(&(turn, idx)).cloned();
        let mut act = None;
        let fill = if done.is_some() { Color32::from_rgb(246, 245, 242) } else { Color32::from_rgb(240, 247, 237) };
        Frame::new().fill(fill).stroke(Stroke::new(1.0, if done.is_some() { LINE } else { LEAF })).corner_radius(8).inner_margin(Margin::same(9)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                icons::paint(ui.painter(), r, if p.kind == PropKind::Notes { Icon::Note } else { Icon::Code }, LEAF_DARK);
                let what = if p.kind == PropKind::Notes { "Proposed notes" } else { "Proposed change" };
                ui.label(RichText::new(format!("{what} · slide {}", frame + 1)).size(13.5).family(FontFamily::Name("medium".into())).color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if frame != self.frame() && ui.small_button("Go to slide").clicked() {
                        act = Some(ChatAct::Go(frame));
                    }
                });
            });
            match p.kind {
                PropKind::Notes => {
                    Frame::new().fill(Color32::WHITE).corner_radius(5).inner_margin(Margin::same(7)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        markdown(ui, &p.body, 13.5);
                    });
                }
                PropKind::Slide => {
                    let old = self.frame_source(frame).map(|x| x.0);
                    Frame::new().fill(Color32::WHITE).corner_radius(5).inner_margin(Margin::same(6)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let rows = match &old {
                            Some(o) => crate::ai_chat::line_diff(o, &p.body),
                            None => p.body.lines().map(|l| (' ', l.to_string())).collect(),
                        };
                        // Long runs of unchanged lines fold to one line, so the change is easy to see.
                        let near = |i: usize| rows[i.saturating_sub(2)..(i + 3).min(rows.len())].iter().any(|r| r.0 != ' ');
                        let mut skipped = 0;
                        for (i, (k, l)) in rows.iter().enumerate() {
                            if old.is_some() && *k == ' ' && rows.len() > 14 && !near(i) {
                                skipped += 1;
                                continue;
                            }
                            if skipped > 0 {
                                ui.label(RichText::new(format!("  … {skipped} unchanged line{}", if skipped == 1 { "" } else { "s" })).size(11.0).color(MUTED));
                                skipped = 0;
                            }
                            let (bg, fg, mark) = match k {
                                '+' => (Color32::from_rgb(222, 242, 215), Color32::from_rgb(30, 90, 30), "+ "),
                                '-' => (Color32::from_rgb(250, 224, 222), Color32::from_rgb(150, 40, 35), "− "),
                                _ => (Color32::TRANSPARENT, MUTED, "  "),
                            };
                            Frame::new().fill(bg).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(Label::new(RichText::new(format!("{mark}{l}")).monospace().size(11.5).color(fg)).wrap());
                            });
                        }
                        if skipped > 0 {
                            ui.label(RichText::new(format!("  … {skipped} unchanged line{}", if skipped == 1 { "" } else { "s" })).size(11.0).color(MUTED));
                        }
                    });
                    if old.is_none() {
                        ui.label(RichText::new("This slide's frame cannot be found in the open source, so it cannot be applied here.").size(11.5).color(WARN));
                    }
                }
            }
            ui.add_space(2.0);
            if !p.complete {
                ui.horizontal(|ui| {
                    if arriving {
                        ui.spinner();
                    }
                    ui.label(RichText::new(if arriving { "Writing…" } else { "This block was cut off, so it cannot be applied." }).size(12.0).color(MUTED));
                });
                return;
            }
            if let Some(d) = &done {
                let said = match d.as_str() {
                    "applied" if p.kind == PropKind::Notes => format!("Applied: these are now the notes of slide {}.", frame + 1),
                    "applied" => format!("Applied to slide {} in the source.", frame + 1),
                    "added" => format!("Added below the notes of slide {}.", frame + 1),
                    "edited" if p.kind == PropKind::Notes => "Opened in the note editor.".to_string(),
                    "edited" => "Put into the LaTeX studio, to change and save there.".to_string(),
                    _ => "Dismissed.".to_string(),
                };
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    icons::paint(ui.painter(), r, if d == "dismissed" { Icon::Minus } else { Icon::Check }, if d == "dismissed" { MUTED } else { LEAF });
                    ui.label(RichText::new(said).size(12.0).color(MUTED));
                });
                return;
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                let primary = |t: &str| Button::new(RichText::new(t).size(12.5).color(Color32::WHITE)).fill(LEAF);
                match p.kind {
                    PropKind::Notes => {
                        let has = self.note_for(frame).is_some_and(|n| !n.trim().is_empty());
                        let tip = format!("Saved {}", self.notes_home());
                        if ui.add(primary(if has { "Replace notes" } else { "Use as notes" })).on_hover_text(&tip).clicked() {
                            act = Some(ChatAct::Notes { turn, idx, frame, text: p.body.clone(), add: false });
                        }
                        if has && ui.button(RichText::new("Add below").size(12.5)).on_hover_text("Keeps the notes there are and adds these after them").clicked() {
                            act = Some(ChatAct::Notes { turn, idx, frame, text: p.body.clone(), add: true });
                        }
                        if ui.button(RichText::new("Edit first").size(12.5)).on_hover_text("Opens it in the note editor; the tick saves it").clicked() {
                            act = Some(ChatAct::EditNotes { turn, idx, frame, text: p.body.clone() });
                        }
                    }
                    PropKind::Slide => {
                        let can = self.frame_source(frame).is_some();
                        if ui.add_enabled(can, primary("Apply to slide")).on_hover_text("Changes the frame in the .tex file, saves it and rebuilds the slides. Cmd/Ctrl+Z in the LaTeX studio undoes it.").clicked() {
                            act = Some(ChatAct::Slide { turn, idx, frame, latex: p.body.clone() });
                        }
                        if ui.add_enabled(can, Button::new(RichText::new("Edit first").size(12.5))).on_hover_text("Puts it into the LaTeX studio without saving, to change it first; saving rebuilds the slides").clicked() {
                            act = Some(ChatAct::EditSlide { turn, idx, frame, latex: p.body.clone() });
                        }
                    }
                }
                if ui.button(RichText::new("Dismiss").size(12.5)).clicked() {
                    act = Some(ChatAct::Dismiss { turn, idx });
                }
            });
        });
        ui.add_space(4.0);
        act
    }

    /// Exactly what the next question sends, in a window that can be read and copied.
    fn ai_sent_window(&mut self, ctx: &Context) {
        if !self.ai.show_sent {
            return;
        }
        let text = self.ai_preview();
        let mut open = true;
        let mut copy = false;
        egui::Window::new("What the assistant is sent").id(crate::ui_present::sid("ai-sent")).open(&mut open).default_size([680.0, 600.0]).collapsible(false).show(ctx, |ui| {
            ui.label(RichText::new("Every question sends these instructions, rebuilt from the presentation and the screen at that moment, then the conversation so far. Nothing else from this computer is sent.").size(12.5).color(MUTED));
            if ui.button("Copy all").clicked() {
                copy = true;
            }
            ui.separator();
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.add(Label::new(RichText::new(&text).monospace().size(11.5)).wrap().selectable(true));
            });
        });
        if copy {
            ctx.copy_text(text);
        }
        self.ai.show_sent = open;
    }
}

/// What the speaker asked for in the assistant's sidebar, done once it has been drawn.
enum ChatAct {
    New,
    Open(u64),
    Delete(u64),
    Notes { turn: usize, idx: usize, frame: usize, text: String, add: bool },
    EditNotes { turn: usize, idx: usize, frame: usize, text: String },
    Slide { turn: usize, idx: usize, frame: usize, latex: String },
    EditSlide { turn: usize, idx: usize, frame: usize, latex: String },
    Dismiss { turn: usize, idx: usize },
    Go(usize),
    Copy(String),
    EditInto(String),
}

impl App {

    /// Every AI brain in one list. Each has Test and Use; exactly one is In use.
    fn connection_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut copied: Option<String> = None;
        // Leaves room below for the coach, the quick buttons, the chat and the question box.
        let max = (ui.available_height() * 0.36).clamp(140.0, 420.0);
        ScrollArea::vertical().id_salt("brains").max_height(max).auto_shrink([false, true]).show(ui, |ui| {
            ui.label(RichText::new("Test any brain, then press Use to switch to it. One brain is in use at a time.").size(12.0).color(MUTED));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(strong("On this computer", 13.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let looking = self.ai.agents.is_none();
                    let label = if looking { "Looking…" } else { "Check again" };
                    if ui.add_enabled(!looking, Button::new(RichText::new(label).size(12.0))).on_hover_text("Look again, for example after installing one").clicked() {
                        self.ai.agents = None;
                        self.detect_agents(&ctx);
                    }
                });
            });
            for b in brains::BRAINS.iter().filter(|b| b.kind == brains::Kind::Local) {
                self.brain_row(ui, b, &mut copied);
            }
            ui.add_space(6.0);
            ui.label(strong("With an API key", 13.0));
            for b in brains::BRAINS.iter().filter(|b| b.kind == brains::Kind::Key) {
                self.brain_row(ui, b, &mut copied);
            }
        });
        if let Some(t) = copied {
            ctx.copy_text(t);
            self.status = "Copied.".to_string();
        }
    }

    /// One brain: what it is, whether it is ready, its model, and Test and Use (or In use).
    fn brain_row(&mut self, ui: &mut Ui, b: &brains::Brain, copied: &mut Option<String>) {
        let ctx = ui.ctx().clone();
        let id = b.id;
        let os = crate::cli::Os::current();
        let state = self.brain_state(id);
        let using = self.st.ai_provider == id;
        let testing = self.ai.testing.as_deref() == Some(id);
        let test = self.ai.tests.get(id).cloned();
        let usable = self.brain_usable(id);
        let installed = self.ai.agents.as_ref().and_then(|a| a.iter().find(|x| x.id == id)).filter(|a| a.path.is_some()).cloned();
        let (fill, stroke) = if using { (Color32::from_rgb(236, 245, 232), Stroke::new(1.2, LEAF)) } else { (Color32::from_rgb(246, 245, 242), Stroke::new(1.0, Color32::from_rgb(232, 231, 227))) };
        Frame::new().fill(fill).stroke(stroke).corner_radius(7).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                match (&state, &test) {
                    (Ok(()), Some(Err(_))) => icons::paint(ui.painter(), r, Icon::Warn, BAD),
                    (Ok(()), _) => icons::paint(ui.painter(), r, Icon::Check, LEAF),
                    _ => icons::paint(ui.painter(), r, Icon::Minus, Color32::from_gray(170)),
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(b.name).size(13.5).color(INK));
                    ui.label(RichText::new(b.maker).size(11.0).color(MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if using {
                        Frame::new().fill(LEAF).corner_radius(5).inner_margin(Margin::symmetric(8, 3)).show(ui, |ui| {
                            ui.label(RichText::new("In use").size(12.5).color(Color32::WHITE));
                        });
                    } else {
                        let why = match (&state, &test) {
                            (Err(e), _) => format!("Not available: {}", e.to_lowercase()),
                            (_, Some(Err(_))) => "Its last test failed. Fix it, then press Test again.".to_string(),
                            _ => format!("Use {} for the assistant", b.name),
                        };
                        // Each button has its own name, so a click on one never counts for another.
                        let clicked = ui.push_id(("brain-use", id), |ui| ui.add_enabled(usable, Button::new(RichText::new("Use").size(12.5))).on_hover_text(&why).on_disabled_hover_text(&why).clicked()).inner;
                        if clicked {
                            self.st.ai_provider = id.to_string();
                            let _ = self.st.save();
                        }
                    }
                    let can_test = state.is_ok() && self.ai.testing.is_none();
                    let tip = if state.is_ok() { "Ask it one short question to check it works" } else { "Set it up first" };
                    let clicked = ui.push_id(("brain-test", id), |ui| ui.add_enabled(can_test, Button::new(RichText::new("Test").size(12.5))).on_hover_text(tip).on_disabled_hover_text(tip).clicked()).inner;
                    if clicked {
                        self.test_provider(id, &ctx);
                    }
                });
            });

            // What it is and whether it is ready.
            let line = match (&state, b.kind) {
                (Ok(()), brains::Kind::Local) => {
                    let v = installed.as_ref().map(|a| a.version.split_whitespace().next().unwrap_or("").to_string()).unwrap_or_default();
                    if v.is_empty() { format!("Ready. {}", b.about) } else { format!("Installed {v}. {}", b.about) }
                }
                (Ok(()), brains::Kind::Key) => {
                    let typed = match id {
                        "api" => &self.st.api_key,
                        "openai" => &self.st.openai_key,
                        _ => &self.st.google_key,
                    };
                    if typed.trim().is_empty() { format!("{} Using the key set on this computer.", b.about) } else { b.about.to_string() }
                }
                (Err(e), _) if installed.is_some() => format!("{e}."),
                (Err(_), brains::Kind::Local) => format!("Not installed. {}", b.about),
                (Err(_), brains::Kind::Key) => format!("Paste a key to use it. {}", b.about),
            };
            let warn = state.is_err() && installed.is_some();
            ui.add(Label::new(RichText::new(line).size(11.5).color(if warn { WARN } else { MUTED })).wrap());

            // The key, for key brains.
            if b.kind == brains::Kind::Key {
                let key = match id {
                    "api" => &mut self.st.api_key,
                    "openai" => &mut self.st.openai_key,
                    _ => &mut self.st.google_key,
                };
                let hint = match id {
                    "api" => "sk-ant-…",
                    "openai" => "sk-…",
                    _ => "Gemini API key",
                };
                if ui.add(TextEdit::singleline(key).password(true).hint_text(hint).desired_width(f32::INFINITY)).changed() {
                    self.ai.tests.remove(id);
                    self.ai.remote_models.remove(id);
                    let _ = self.st.save();
                }
                if state.is_err() {
                    if let Some((page, _)) = brains::get_it(id, os) {
                        ui.hyperlink_to(RichText::new("Get a key").size(12.0), page);
                    }
                }
            }

            // The model, once it can answer.
            if state.is_ok() {
                let options: Vec<(String, String)> = match id {
                    "api" => ai::MODELS.iter().map(|(v, l)| (v.to_string(), l.to_string())).collect(),
                    "claude-code" => ai::AGENT_MODELS.iter().map(|(v, l)| (v.to_string(), l.to_string())).collect(),
                    "gemini" => brains::GEMINI_CLI_MODELS.iter().map(|(v, l)| (v.to_string(), l.to_string())).collect(),
                    "ollama" => installed.as_ref().map(|a| a.models.iter().map(|m| (m.clone(), m.clone())).collect()).unwrap_or_default(),
                    "openai" | "google" => self.ai.remote_models.get(id).map(|l| l.iter().map(|m| (m.clone(), m.clone())).collect()).unwrap_or_default(),
                    _ => vec![],
                };
                let current = self.brain_model(id);
                if !options.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Model").size(12.0).color(MUTED));
                        let shown = options.iter().find(|o| o.0 == current).map(|o| o.1.clone()).unwrap_or_else(|| if current.is_empty() { options[0].1.clone() } else { current.clone() });
                        let mut pick: Option<String> = None;
                        ComboBox::from_id_salt(("brain-model", id)).selected_text(RichText::new(shown).size(12.5)).width(ui.available_width() - 4.0).show_ui(ui, |ui| {
                            for (v, l) in &options {
                                if ui.selectable_label(*v == current, l).clicked() {
                                    pick = Some(v.clone());
                                }
                            }
                        });
                        if let Some(v) = pick {
                            self.set_brain_model(id, v);
                        }
                    });
                } else if id == "codex" {
                    ui.label(RichText::new("Uses the model set in Codex.").size(11.5).color(MUTED));
                } else if id == "openai" || id == "google" {
                    ui.label(RichText::new("Press Test to load the models this key can use.").size(11.5).color(MUTED));
                }
                if id == "api" {
                    ui.checkbox(&mut self.st.ai_send_image, RichText::new("Include a picture of the current slide").size(12.0));
                }
            }

            // How to get it, for brains not installed; how to finish setting up Ollama.
            if b.kind == brains::Kind::Local && installed.is_none() && self.ai.agents.is_some() {
                CollapsingHeader::new(RichText::new("How to get it").size(12.0)).id_salt(("get-brain", id)).show(ui, |ui| {
                    if let Some((page, cmd)) = brains::get_it(id, os) {
                        ui.hyperlink_to(RichText::new("Download page").size(12.0), page);
                        if !cmd.is_empty() {
                            ui.label(RichText::new("or paste this into a terminal:").size(11.5).color(MUTED));
                            ui.horizontal(|ui| {
                                ui.add(Label::new(RichText::new(cmd).monospace().size(11.0).color(INK)).wrap().selectable(true));
                                if ui.small_button("Copy").clicked() {
                                    *copied = Some(cmd.to_string());
                                }
                            });
                        }
                        ui.label(RichText::new("Then sign in once in a terminal, and press Check again.").size(11.5).color(MUTED));
                    }
                });
            }
            if id == "ollama" && installed.as_ref().is_some_and(|a| a.models.is_empty() && a.note.starts_with("No model")) {
                ui.horizontal(|ui| {
                    let cmd = "ollama pull llama3.2";
                    ui.label(RichText::new(format!("Download a model: {cmd}")).monospace().size(11.0));
                    if ui.small_button("Copy").clicked() {
                        *copied = Some(cmd.to_string());
                    }
                });
            }

            // The last test.
            if testing {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Testing…").size(12.0).color(MUTED));
                });
            } else if let Some(t) = &test {
                match t {
                    Ok(reply) => ui.add(Label::new(RichText::new(format!("Works. It replied: {reply}")).size(12.0).color(LEAF_DARK)).wrap()),
                    Err(e) => ui.add(Label::new(RichText::new(format!("Test failed: {e}")).size(12.0).color(BAD)).wrap()),
                };
            }
        });
        ui.add_space(4.0);
    }
}

fn stat(ui: &mut Ui, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(RichText::new(label).size(12.0).color(MUTED));
        ui.label(RichText::new(value).size(20.0).color(INK));
    });
    ui.add_space(8.0);
}

pub struct HitGroup {
    pub slide: usize,
    pub frame: usize,
    pub in_notes: bool,
    pub text: String,
}

/// One result per slide, rather than one per overlay step or repeated footer.
pub fn group_hits(deck: &crate::deck::Deck, doc: Option<&crate::pdf::DocInfo>, hits: &[crate::pdf::SearchHit], q: &str) -> Vec<HitGroup> {
    let split = deck.slides.first().map(|s| s.region != crate::pdf::Region::Full).unwrap_or(false);
    let needle = q.trim().to_lowercase();
    let mut out: Vec<HitGroup> = vec![];
    for h in hits {
        let Some(si) = deck.slide_for_page(h.page) else { continue };
        let s = &deck.slides[si];
        let in_notes = split && h.rects.first().map(|r| r[0] >= 0.5).unwrap_or(false);
        if out.iter().any(|g| g.frame == s.frame && g.in_notes == in_notes) {
            continue;
        }
        let page = doc.and_then(|d| d.pages.get(h.page));
        let text = page.map(|p| {
            if !split {
                &p.text_full
            } else if in_notes {
                &p.text_right
            } else {
                &p.text_left
            }
        });
        let line = text.and_then(|t| t.lines().find(|l| l.to_lowercase().contains(&needle))).unwrap_or(h.snippet.as_str());
        let short: String = line.trim().chars().take(70).collect();
        let place = if in_notes { "notes" } else { "slide" };
        out.push(HitGroup { slide: si, frame: s.frame, in_notes, text: format!("Slide {} {place}: {short}", s.frame + 1) });
    }
    out
}

/// One bar per slide, with a tick for the previous run when there is one. Hover shows the numbers.
fn time_chart(ui: &mut Ui, s: &Session, prev: Option<&Session>, titles: &[String], talk: usize) {
    let width = ui.available_width().max(220.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 170.0), Sense::hover());
    let p = ui.painter_at(rect);
    let n = s.per_frame.len().max(talk).max(1);
    let plot = Rect::from_min_max(rect.min + vec2(32.0, 18.0), rect.max - vec2(4.0, 18.0));
    let prev_max = prev.map(|x| x.per_frame.iter().copied().fold(0.0, f32::max)).unwrap_or(0.0);
    let max = s.per_frame.iter().copied().fold(1.0, f32::max).max(prev_max);
    let step = [10.0, 30.0, 60.0, 120.0, 300.0, 600.0].into_iter().find(|v| max / v <= 4.0).unwrap_or(1200.0);
    let y_of = |v: f32| plot.bottom() - v / (max * 1.05) * plot.height();
    let mut v = 0.0;
    while v <= max {
        let y = y_of(v);
        p.hline(plot.x_range(), y, Stroke::new(1.0, Color32::from_gray(232)));
        p.text(pos2(plot.left() - 6.0, y), Align2::RIGHT_CENTER, format!("{v:.0}"), FontId::proportional(11.0), MUTED);
        v += step;
    }
    let slot = plot.width() / n as f32;
    let bar = (slot - 2.0).clamp(2.0, 22.0);
    let hover = resp.hover_pos();
    let mut tip = None;
    let every = ((26.0 / slot).ceil() as usize).max(1);
    for i in 0..n {
        let t = s.per_frame.get(i).copied().unwrap_or(0.0);
        let cx = plot.left() + slot * (i as f32 + 0.5);
        let r = Rect::from_min_max(pos2(cx - bar / 2.0, y_of(t)), pos2(cx + bar / 2.0, plot.bottom()));
        let hot = hover.map(|h| (h.x - cx).abs() <= slot / 2.0).unwrap_or(false);
        let fill = if i >= talk { Color32::from_gray(170) } else { LEAF };
        let fill = if hot { LEAF_DARK } else { fill };
        p.rect_filled(r, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, fill);
        if let Some(pv) = prev.and_then(|x| x.per_frame.get(i)) {
            p.hline(r.x_range(), y_of(*pv), Stroke::new(2.0, INK));
        }
        if (i + 1) % every == 0 || every == 1 {
            p.text(pos2(cx, plot.bottom() + 3.0), Align2::CENTER_TOP, (i + 1).to_string(), FontId::proportional(11.0), MUTED);
        }
        if hot {
            let title = titles.get(i).cloned().unwrap_or_default();
            let mut text = format!("Slide {}: {title}\n{}", i + 1, fmt_time(t));
            if let Some(pv) = prev.and_then(|x| x.per_frame.get(i)) {
                text += &format!(" (previous run {})", fmt_time(*pv));
            }
            tip = Some(text);
        }
    }
    if prev.is_some() {
        let x = plot.right() - 136.0;
        p.rect_filled(Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(10.0, 10.0)), 2.0, LEAF);
        p.text(pos2(x + 14.0, rect.top() + 7.0), Align2::LEFT_CENTER, "This run", FontId::proportional(11.5), MUTED);
        p.hline((x + 70.0)..=(x + 82.0), rect.top() + 7.0, Stroke::new(2.0, INK));
        p.text(pos2(x + 86.0, rect.top() + 7.0), Align2::LEFT_CENTER, "Previous", FontId::proportional(11.5), MUTED);
    }
    if let Some(t) = tip {
        resp.on_hover_text(t);
    }
}
