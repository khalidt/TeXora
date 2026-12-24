//! Saved preferences and the configurable keyboard map.
use crate::latex::Engine;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Action {
    Next,
    Prev,
    NextFrame,
    PrevFrame,
    First,
    Last,
    Back,
    Jump,
    ToggleTimer,
    ResetTimer,
    Present,
    Fullscreen,
    Blackout,
    Whiteboard,
    Freeze,
    Overview,
    Studio,
    SwapNotes,
    Outline,
    Search,
    Assistant,
    Analytics,
    Settings,
    Pointer,
    Pen,
    Highlighter,
    Eraser,
    Laser,
    ZoomTool,
    Undo,
    ClearInk,
    MarkQuestion,
    Open,
    Compile,
    Cancel,
    SplitView,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    StartPage,
    SetDuration,
    CheckPackages,
    Save,
    ToggleComment,
    Comment,
    Uncomment,
    EditNotes,
    AddBookmark,
    CloseTab,
    NoteLineNext,
    NoteLinePrev,
    PrompterPlay,
    PrompterFaster,
    PrompterSlower,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::Next => "Next step",
            Action::Prev => "Previous step",
            Action::NextFrame => "Next slide (skip overlays)",
            Action::PrevFrame => "Previous slide (skip overlays)",
            Action::First => "First slide",
            Action::Last => "Last slide",
            Action::Back => "Back to where I was",
            Action::Jump => "Go to slide number",
            Action::ToggleTimer => "Start or pause timer",
            Action::ResetTimer => "Stop and reset timer",
            Action::Present => "Open audience window",
            Action::Fullscreen => "Fullscreen",
            Action::Blackout => "Black screen",
            Action::Whiteboard => "Whiteboard",
            Action::Freeze => "Freeze audience screen",
            Action::Overview => "Slide overview",
            Action::Studio => "LaTeX studio",
            Action::SwapNotes => "Large slide view",
            Action::Outline => "Contents and bookmarks",
            Action::Search => "Search",
            Action::Assistant => "AI assistant",
            Action::Analytics => "Analytics",
            Action::Settings => "Settings",
            Action::Pointer => "Pointer",
            Action::Pen => "Pen",
            Action::Highlighter => "Highlighter",
            Action::Eraser => "Eraser",
            Action::Laser => "Laser pointer",
            Action::ZoomTool => "Zoom to area",
            Action::Undo => "Undo ink",
            Action::ClearInk => "Clear ink on slide",
            Action::MarkQuestion => "Mark a question on this slide",
            Action::Open => "Open file",
            Action::Compile => "Compile LaTeX",
            Action::Cancel => "Cancel or close",
            Action::SplitView => "Slide and notes split",
            Action::ZoomIn => "Zoom in",
            Action::ZoomOut => "Zoom out",
            Action::ZoomFit => "Fit to page",
            Action::StartPage => "Home",
            Action::SetDuration => "Set talk duration",
            Action::CheckPackages => "Check required packages",
            Action::Save => "Save source",
            Action::ToggleComment => "Comment or uncomment lines (LaTeX studio)",
            Action::Comment => "Comment out lines (LaTeX studio)",
            Action::Uncomment => "Uncomment lines (LaTeX studio)",
            Action::EditNotes => "Edit notes for this slide",
            Action::AddBookmark => "Bookmark this slide",
            Action::CloseTab => "Close this tab",
            Action::NoteLineNext => "Next line of the notes (reading guide)",
            Action::NoteLinePrev => "Previous line of the notes (reading guide)",
            Action::PrompterPlay => "Teleprompter: play or pause",
            Action::PrompterFaster => "Teleprompter: faster",
            Action::PrompterSlower => "Teleprompter: slower",
        }
    }
    /// Keys that keep working while typing, because they hold a modifier or close things.
    pub fn works_while_typing(self) -> bool {
        matches!(self, Action::Save | Action::ToggleComment | Action::Comment | Action::Uncomment | Action::Compile | Action::Search | Action::Open | Action::Cancel | Action::Studio | Action::CheckPackages | Action::StartPage | Action::CloseTab)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct KeyBind {
    pub key: String,
    #[serde(default)]
    pub cmd: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
}

impl KeyBind {
    pub fn new(key: &str) -> Self {
        KeyBind { key: key.into(), cmd: false, shift: false, alt: false }
    }
    pub fn cmd(key: &str) -> Self {
        KeyBind { cmd: true, ..Self::new(key) }
    }
    pub fn shift(key: &str) -> Self {
        KeyBind { shift: true, ..Self::new(key) }
    }
    pub fn modifiers(&self) -> egui::Modifiers {
        let mut m = egui::Modifiers::NONE;
        if self.cmd {
            m = m | egui::Modifiers::COMMAND;
        }
        if self.shift {
            m = m | egui::Modifiers::SHIFT;
        }
        if self.alt {
            m = m | egui::Modifiers::ALT;
        }
        m
    }
    pub fn text(&self) -> String {
        let cmd = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let mut s = String::new();
        if self.cmd {
            s += cmd;
            s += "+";
        }
        if self.shift {
            s += "Shift+";
        }
        if self.alt {
            s += "Alt+";
        }
        s + &self.key
    }
}

pub fn default_keys() -> Vec<(Action, Vec<KeyBind>)> {
    use Action::*;
    let k = KeyBind::new;
    vec![
        (Next, vec![k("ArrowRight"), k("PageDown"), k("Space")]),
        (Prev, vec![k("ArrowLeft"), k("PageUp")]),
        (NextFrame, vec![KeyBind::shift("ArrowRight"), KeyBind::shift("ArrowDown")]),
        (PrevFrame, vec![KeyBind::shift("ArrowLeft"), KeyBind::shift("ArrowUp")]),
        (First, vec![k("Home")]),
        (Last, vec![k("End")]),
        (Back, vec![k("Backspace")]),
        (Jump, vec![k("G")]),
        (ToggleTimer, vec![k("P")]),
        (ResetTimer, vec![k("R")]),
        (Present, vec![k("F5")]),
        (Fullscreen, vec![k("F11")]),
        (Blackout, vec![k("B")]),
        (Whiteboard, vec![k("W")]),
        (Freeze, vec![k("F")]),
        (Overview, vec![k("O")]),
        (SwapNotes, vec![k("N")]),
        (Outline, vec![k("T")]),
        (Search, vec![KeyBind::cmd("F")]),
        (Assistant, vec![k("A")]),
        (Analytics, vec![k("Y")]),
        (Settings, vec![KeyBind::cmd("Comma")]),
        (Pointer, vec![k("V")]),
        (Pen, vec![k("D")]),
        (Highlighter, vec![k("H")]),
        (Eraser, vec![k("X")]),
        (Laser, vec![k("L")]),
        (ZoomTool, vec![k("Z")]),
        (Undo, vec![KeyBind::cmd("Z")]),
        (ClearInk, vec![k("C")]),
        (MarkQuestion, vec![k("Q")]),
        (Open, vec![KeyBind::cmd("O")]),
        (Compile, vec![KeyBind::cmd("B")]),
        (Cancel, vec![k("Escape")]),
        (SplitView, vec![k("S")]),
        (ZoomIn, vec![k("Plus"), k("Equals")]),
        (ZoomOut, vec![k("Minus")]),
        (ZoomFit, vec![k("0")]),
        (StartPage, vec![KeyBind::cmd("L")]),
        (SetDuration, vec![k("U")]),
        (CheckPackages, vec![KeyBind::cmd("K")]),
        (Studio, vec![KeyBind::cmd("E")]),
        (Save, vec![KeyBind::cmd("S")]),
        (ToggleComment, vec![KeyBind::cmd("/")]),
        (Comment, vec![KeyBind::cmd("]")]),
        (Uncomment, vec![KeyBind::cmd("[")]),
        (EditNotes, vec![k("E")]),
        (AddBookmark, vec![k("M")]),
        (CloseTab, vec![KeyBind::cmd("W")]),
        (NoteLineNext, vec![k("ArrowDown")]),
        (NoteLinePrev, vec![k("ArrowUp")]),
        (PrompterPlay, vec![k("K")]),
        (PrompterFaster, vec![k("]")]),
        (PrompterSlower, vec![k("[")]),
    ]
}

/// Shortcuts saved by an older version get the actions added since, with their default keys. Down and
/// Up moved from the previous and next step to the notes' reading guide when it came: a saved list
/// without the guide still gives them to the steps, so they move over once. A default key the person
/// gave to something else stays theirs, and the new action starts without it.
pub fn add_new_actions(keys: &mut Vec<(Action, Vec<KeyBind>)>) {
    let had_guide = keys.iter().any(|(a, _)| *a == Action::NoteLineNext);
    if !had_guide {
        for (a, ks) in keys.iter_mut() {
            match a {
                Action::Next => ks.retain(|k| *k != KeyBind::new("ArrowDown")),
                Action::Prev => ks.retain(|k| *k != KeyBind::new("ArrowUp")),
                _ => {}
            }
        }
    }
    for (a, defaults) in default_keys() {
        if keys.iter().any(|(x, _)| *x == a) {
            continue;
        }
        let free: Vec<KeyBind> = defaults.into_iter().filter(|k| !keys.iter().any(|(_, ks)| ks.contains(k))).collect();
        keys.push((a, free));
    }
}

/// How a slide takes the audience screen when their shapes differ (a 4:3 slide on a 16:9 TV, a
/// wide slide on a tall screen).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum AudienceFit {
    /// The whole slide, as large as fits; bands fill the rest of the screen.
    #[default]
    Fit,
    /// The screen filled, keeping the slide's shape; the slide's edges are cut off.
    Fill,
    /// The screen filled by stretching the slide to its shape.
    Stretch,
}

impl AudienceFit {
    pub const ALL: [AudienceFit; 3] = [AudienceFit::Fit, AudienceFit::Fill, AudienceFit::Stretch];
    pub fn label(self) -> &'static str {
        match self {
            AudienceFit::Fit => "Fit: the whole slide, bands at the sides",
            AudienceFit::Fill => "Fill: the whole screen, slide edges trimmed",
            AudienceFit::Stretch => "Stretch: the whole screen, slide stretched",
        }
    }
}

/// The teleprompter's two looks, as (background, text): dark text on light, and light text on dark.
pub const PROMPTER_LIGHT: ([u8; 3], [u8; 3]) = ([252, 251, 249], [20, 20, 20]);
pub const PROMPTER_DARK: ([u8; 3], [u8; 3]) = ([18, 18, 20], [236, 235, 230]);

/// Where the dividers sit in each view, as a share of the space. Empty means fit automatically.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub presenter_col: Option<f32>,
    pub presenter_row: Option<f32>,
    pub large_col: Option<f32>,
    pub large_row: Option<f32>,
    pub split_col: Option<f32>,
    pub split_row: Option<f32>,
    /// The LaTeX studio's slide and notes preview, as a share of the width beside the editor.
    pub studio_col: Option<f32>,
    /// The teleprompter's share of the width beside the current and next slide.
    pub prompter_col: Option<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub keys: Vec<(Action, Vec<KeyBind>)>,
    pub api_key: String,
    pub ai_model: String,
    pub ai_send_image: bool,
    /// The assistant may propose new notes for a slide, as a card the speaker applies or not.
    pub ai_edit_notes: bool,
    /// The assistant may propose changes to a slide's LaTeX, as a card the speaker applies or not.
    pub ai_edit_slides: bool,
    /// Keep the assistant's chats, per presentation, in TeXora's data folder.
    pub ai_keep_chats: bool,
    /// Which of the assistant's defaults the settings already follow (1: slide changes proposed as
    /// cards, like notes, on at first).
    pub ai_rules_rev: u32,
    pub engine: Engine,
    pub auto_compile: bool,
    pub recent: Vec<PathBuf>,
    pub ink_color: [u8; 3],
    pub laser_color: [u8; 3],
    /// "api" for a Claude API key, or the id of a local agent.
    pub ai_provider: String,
    /// Multiplies the size of the whole interface.
    pub ui_scale: f32,
    pub notes_size: f32,
    /// How fast the teleprompter scrolls, from 1 (slow) to 10 (fast).
    pub prompter_speed: f32,
    /// When the teleprompter's script reaches the next slide's notes, that slide comes on show.
    pub prompter_follow: bool,
    /// The teleprompter's band sits on the line being read and glides from line to line, instead of
    /// staying at the reading line.
    pub prompter_band_lines: bool,
    /// The teleprompter's background and text colours (light by default; Dark swaps them).
    pub prompter_bg: [u8; 3],
    pub prompter_fg: [u8; 3],
    /// For a .tex presentation, notes written in the presenter also go into the source as \note{...}
    /// (and the slides rebuild). Off: they go into the .note.md file beside the presentation.
    pub notes_in_tex: bool,
    pub editor_size: f32,
    /// The LaTeX studio's editor wraps long lines at its width instead of scrolling sideways.
    pub editor_wrap: bool,
    /// What plays videos that are not GIFs: "auto", "ffmpeg", "vlc" or "off". Only tools the person
    /// installed are used; TeXora contains none.
    pub video_player: String,
    /// Where ffmpeg and VLC are, when not found by themselves; empty means "find it".
    pub ffmpeg_path: String,
    pub vlc_path: String,
    /// Videos play their sound (through ffplay, which comes with ffmpeg).
    pub video_sound: bool,
    /// Look for displays plugged in or out while the app is open, every `display_check_secs`.
    pub detect_displays: bool,
    pub display_check_secs: f32,
    /// How the slide takes the audience screen, and whether it is drawn at the screen's full
    /// resolution (up to 4K).
    pub audience_fit: AudienceFit,
    pub audience_hires: bool,
    /// Look for a newer version when TeXora starts.
    pub check_updates: bool,
    /// The model Claude Code uses: "", "opus", "sonnet" or "haiku".
    pub agent_model: String,
    /// The Ollama model chosen, by name.
    pub ollama_model: String,
    /// OpenAI (GPT) and Gemini API keys and models. An empty model means a sensible first choice.
    pub openai_key: String,
    pub openai_model: String,
    pub google_key: String,
    pub google_model: String,
    /// Gemini CLI's model: "", "pro", "flash" or "flash-lite".
    pub gemini_cli_model: String,
    /// A newer version the speaker chose to skip: its update notice is not shown again.
    pub skipped_update: String,
    /// The template chosen last for a new presentation.
    pub last_template: String,
    pub layout: Layout,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            keys: default_keys(),
            api_key: String::new(),
            ai_model: crate::ai::DEFAULT_MODEL.to_string(),
            ai_send_image: true,
            ai_edit_notes: true,
            ai_edit_slides: true,
            ai_keep_chats: true,
            ai_rules_rev: 0,
            engine: Engine::Auto,
            auto_compile: true,
            recent: vec![],
            ink_color: [214, 40, 40],
            laser_color: [235, 30, 30],
            ai_provider: "api".to_string(),
            ui_scale: 1.0,
            notes_size: 26.0,
            prompter_speed: 4.0,
            prompter_follow: true,
            prompter_band_lines: false,
            prompter_bg: PROMPTER_LIGHT.0,
            prompter_fg: PROMPTER_LIGHT.1,
            notes_in_tex: true,
            editor_size: 14.0,
            editor_wrap: false,
            video_player: "auto".to_string(),
            ffmpeg_path: String::new(),
            vlc_path: String::new(),
            video_sound: true,
            detect_displays: true,
            display_check_secs: 2.0,
            audience_fit: AudienceFit::Fit,
            audience_hires: true,
            check_updates: true,
            agent_model: String::new(),
            ollama_model: String::new(),
            openai_key: String::new(),
            openai_model: String::new(),
            google_key: String::new(),
            google_model: String::new(),
            gemini_cli_model: String::new(),
            skipped_update: String::new(),
            last_template: String::new(),
            layout: Layout::default(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("TeXora")
}

pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("TeXora")
}

impl Settings {
    fn path() -> PathBuf {
        std::env::var_os("TEXORA_CONFIG").map(PathBuf::from).unwrap_or_else(|| config_dir().join("settings.json"))
    }
    pub fn load() -> Self {
        let text = std::fs::read_to_string(Self::path()).ok();
        let parsed = text.as_deref().map(serde_json::from_str::<Settings>);
        // A settings file TeXora cannot read (for example one left by another program) is set aside,
        // never overwritten.
        if let Some(Err(_)) = &parsed {
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let _ = std::fs::rename(Self::path(), Self::path().with_file_name(format!("settings.unreadable-{stamp}.json")));
        }
        let mut s: Settings = parsed.and_then(Result::ok).unwrap_or_default();
        // Actions added by later versions get their default keys.
        add_new_actions(&mut s.keys);
        // Slide changes became cards to approve, like notes, and are on at first. Settings saved before
        // that had them off without anyone choosing it, so they come on once.
        if s.ai_rules_rev < 1 {
            s.ai_edit_slides = true;
            s.ai_rules_rev = 1;
        }
        s
    }
    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }
    fn save_to(&self, p: &Path) -> Result<(), String> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // In one step, so a crash or a full disk never leaves half a file (which would be set aside,
        // and every setting would start over).
        crate::safe_file::write(p, text.as_bytes()).map_err(|e| e.to_string())?;
        // The file can hold an API key, so only this user may read it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }
    /// Which action is already using this key, if any.
    pub fn conflict(&self, b: &KeyBind, except: Action) -> Option<Action> {
        self.keys.iter().find(|(a, ks)| *a != except && ks.contains(b)).map(|(a, _)| *a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_saved_whole_and_private() {
        let d = std::env::temp_dir().join(format!("txp-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let p = d.join("TeXora/settings.json");
        let s = Settings { api_key: "secret".into(), ..Settings::default() };
        s.save_to(&p).unwrap();
        s.save_to(&p).unwrap();
        let back: Settings = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(back.api_key, "secret");
        // Nothing half-written is left beside it.
        assert_eq!(std::fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(p.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn default_keys_do_not_clash_and_all_exist() {
        let d = default_keys();
        assert_eq!(d.len(), 54);
        let mut seen = std::collections::HashSet::new();
        for (a, ks) in &d {
            assert!(!ks.is_empty(), "{a:?}");
            for k in ks {
                assert!(seen.insert(format!("{k:?}")), "{a:?} {k:?}");
                assert!(egui::Key::from_name(&k.key).is_some(), "unknown key {}", k.key);
            }
        }
    }

    #[test]
    fn conflict_finds_the_other_action() {
        let s = Settings::default();
        assert_eq!(s.conflict(&KeyBind::new("B"), Action::Pen), Some(Action::Blackout));
        assert_eq!(s.conflict(&KeyBind::new("B"), Action::Blackout), None);
    }

    #[test]
    fn down_and_up_move_to_the_reading_guide_once() {
        let keys_of = |keys: &[(Action, Vec<KeyBind>)], a: Action| keys.iter().find(|(x, _)| *x == a).map(|(_, k)| k.clone()).unwrap();
        // Saved by a version before the reading guide: Down and Up were next and previous step.
        let mut old: Vec<(Action, Vec<KeyBind>)> = default_keys().into_iter().filter(|(a, _)| !matches!(a, Action::NoteLineNext | Action::NoteLinePrev)).collect();
        for (a, ks) in old.iter_mut() {
            match a {
                Action::Next => ks.insert(1, KeyBind::new("ArrowDown")),
                Action::Prev => ks.insert(1, KeyBind::new("ArrowUp")),
                _ => {}
            }
        }
        add_new_actions(&mut old);
        assert_eq!(keys_of(&old, Action::NoteLineNext), vec![KeyBind::new("ArrowDown")]);
        assert_eq!(keys_of(&old, Action::NoteLinePrev), vec![KeyBind::new("ArrowUp")]);
        assert!(!keys_of(&old, Action::Next).contains(&KeyBind::new("ArrowDown")));
        assert!(keys_of(&old, Action::Next).contains(&KeyBind::new("ArrowRight")), "the other keys stay");

        // Once there, a key the person chose stays theirs: Down given back to "next step" is kept.
        let mut mine = default_keys();
        for (a, ks) in mine.iter_mut() {
            match a {
                Action::NoteLineNext => ks.clear(),
                Action::Next => ks.push(KeyBind::new("ArrowDown")),
                _ => {}
            }
        }
        add_new_actions(&mut mine);
        assert!(keys_of(&mine, Action::Next).contains(&KeyBind::new("ArrowDown")));
        assert!(keys_of(&mine, Action::NoteLineNext).is_empty());

        // A default key used for something else is not given to a new action as well.
        let mut taken: Vec<(Action, Vec<KeyBind>)> = default_keys().into_iter().filter(|(a, _)| *a != Action::NoteLinePrev).collect();
        for (a, ks) in taken.iter_mut() {
            if *a == Action::Pen {
                ks.push(KeyBind::new("ArrowUp"));
            }
        }
        add_new_actions(&mut taken);
        assert!(keys_of(&taken, Action::NoteLinePrev).is_empty());
    }
}
