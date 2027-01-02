//! TeXora: a LaTeX-native presenter for Beamer and PDF slides.
#![allow(non_snake_case)] // The program file is named TeXora; see Cargo.toml.
// No black console window behind the app on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod access;
mod ai;
mod ai_chat;
mod brains;
mod pdfcheck;
mod ui_access;
mod analytics;
mod app;
mod bidi;
mod rtl_edit;
mod safe_file;
mod cli;
mod deck;
mod image_prep;
mod fold;
mod latex;
#[cfg(target_os = "macos")]
mod letters;
mod media;
mod rtl;
mod notes;
mod pdf;
mod selftest;
mod settings;
mod syscheck;
mod icons;
mod tabs;
mod templates;
mod ui_chrome;
mod ui_panels;
mod ui_present;
mod ui_start;
mod ui_studio;
mod update;
mod video;
mod video_prep;
mod ui_video;

use app::{App, Args};
use std::path::PathBuf;

struct Root {
    app: App,
    audience_shot: bool,
}

impl eframe::App for Root {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let a = &mut self.app;
        a.pump(&ctx);
        a.keys(&ctx);
        if self.audience_shot {
            a.audience_ui(ui);
        } else {
            a.tab_bar(ui);
            a.top_bar(ui);
            if a.left.is_some() {
                egui::Panel::left("left-sidebar")
                    .resizable(true)
                    .default_size(340.0)
                    .size_range(260.0..=640.0)
                    .frame(egui::Frame::new().fill(app::SURFACE).inner_margin(egui::Margin::symmetric(10, 0)))
                    .show(ui, |ui| a.left_sidebar(ui));
            }
            if !a.ai_open {
                a.ai_panel_seen = None;
            }
            if a.ai_open {
                egui::Panel::right("ai-sidebar")
                    .resizable(true)
                    .default_size(390.0)
                    .size_range(300.0..=680.0)
                    .frame(egui::Frame::new().fill(app::SURFACE).inner_margin(egui::Margin::symmetric(10, 0)))
                    .show(ui, |ui| a.ai_sidebar(ui));
            }
            egui::CentralPanel::default().frame(egui::Frame::new().fill(app::BG)).show(ui, |ui| match a.view {
                app::View::Start => a.start_ui(ui),
                app::View::Presenter => a.presenter_ui(ui),
                app::View::Split => a.split_ui(ui),
                app::View::Teleprompter => a.teleprompter_ui(ui),
                app::View::Overview => a.overview_ui(ui),
                app::View::Studio => a.studio_ui(ui),
            });
        }
        a.duration_popup(&ctx);
        a.help_windows(&ctx);
        a.template_picker(&ctx);
        a.audience_window(&ctx);
        a.screenshot_tick(&ctx);
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.script_input(raw);
    }

    #[cfg(target_os = "macos")]
    fn on_exit(&mut self) {
        self.app.on_exit();
    }

    #[cfg(not(target_os = "macos"))]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.on_exit();
    }
}

/// A picture that cannot be taken must end in an error, never in a program that runs forever.
fn start_screenshot_limit() {
    let seconds = std::env::var("TEXORA_SHOT_LIMIT").ok().and_then(|s| s.parse().ok()).unwrap_or(180);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
        eprintln!("No picture after {seconds} seconds, so stopping.");
        std::process::exit(3);
    });
}

const HELP: &str = "TeXora {version}: present PDF and LaTeX Beamer slides

Usage: TeXora [file.pdf | file.tex] [options]

  file.pdf | file.tex      open this presentation
  --version                show the version and exit
  --help, -h               show this list and exit
  --self-test[=file.png]   check this copy works, with no window, and exit (0 means it passed)
  --ai-test                check the AI connection and exit
  --check-accessibility <file.tex> [--strict]
                           check the source for screen readers (alt text, transcripts, titles,
                           language...), one finding per line, and exit (1: something to fix, with --strict)
  --build-accessible <file.tex> [--strict] [--still] [--handout]
                           make a tagged copy, <file>.acc.pdf (not validated; --still: animations
                           as still pictures; --handout: one page per Beamer frame),
                           then check its tags, and exit

For testing and screenshots:
  --screenshot <file.png>  draw about 120 frames, save a picture of the window and exit
  --view <name>            start on: presenter, teleprompter, split, swap, overview, studio, assistant,
                           analytics, settings, outline, search, accessibility,
                           audience, textnotes
  --goto <n>               start on page position n
  --window <W>x<H>         start at this window size
  --script \"<steps>\"       feed in test input, for example \"w:500;k:ArrowRight\"
  --demo                   fill the analytics with invented numbers
  --new <file.tex>         create a presentation from a Beamer template and open it
  --template <name>        with --new: classic, midnight, minimal, conference, sunrise,
                           motion, flipbook, media, access-lecture, access-media,
                           access-motion, access-talk, access-article or access-handout

Full details: README.md, or ? > Documentation in the app.";

/// --ai-test: lists the AI brains found here and asks the chosen one a short question.
fn ai_test() -> i32 {
    let st = settings::Settings::load();
    for a in ai::detect_agents() {
        match &a.path {
            Some(p) => println!("Agent: {} found at {} {}", a.name, p.display(), a.version),
            None => println!("Agent: {} not installed", a.name),
        }
    }
    if st.ai_provider != "api" || std::env::var_os("TEXORA_TEST_AGENT").is_some() {
        let agent = ai::detect_agents().into_iter().find(|a| a.id == "claude-code" && a.path.is_some());
        match agent.and_then(|a| a.path) {
            Some(p) => match ai::test_agent(&p, &ai::CLAUDE_CODE_ARGS) {
                Ok(t) => println!("Agent connection works. Reply: {t}"),
                Err(e) => {
                    println!("Agent connection failed: {e}");
                    return 1;
                }
            },
            None => println!("No agent to test."),
        }
        return 0;
    }
    let cfg = ai::Config::new(&st.api_key, &st.ai_model);
    println!("Model: {}\nKey: {}", cfg.model, if cfg.api_key.is_empty() { "none found" } else { "found" });
    match ai::test_connection(&cfg) {
        Ok(t) => println!("AI connection works. Reply: {t}"),
        Err(e) => {
            println!("AI connection failed: {e}");
            return 1;
        }
    }
    0
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args { file: None, screenshot: None, view: None, goto: None, demo: false, new_deck: None, template: None, script: vec![], window: None };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        if x == "--version" {
            println!("TeXora {}", update::VERSION);
            std::process::exit(0);
        }
        if x == "--check-accessibility" || x == "--build-accessible" {
            let rest: Vec<String> = it.by_ref().collect();
            std::process::exit(access::cli(x == "--build-accessible", &rest));
        }
        if x == "--ai-test" {
            std::process::exit(ai_test());
        }
        if x == "--self-test" || x.starts_with("--self-test=") {
            let out = x.strip_prefix("--self-test=").map(PathBuf::from);
            std::process::exit(if selftest::run(out) { 0 } else { 1 });
        }
        match x.as_str() {
            "--screenshot" => a.screenshot = Some(PathBuf::from(it.next().ok_or("--screenshot needs a file name")?)),
            "--view" => a.view = Some(it.next().ok_or("--view needs a name")?),
            "--goto" => a.goto = it.next().and_then(|n| n.parse().ok()),
            "--demo" => a.demo = true,
            "--new" => a.new_deck = it.next().map(PathBuf::from),
            "--template" => a.template = it.next(),
            "--window" => {
                a.window = it.next().and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some([w.parse().ok()?, h.parse().ok()?])
                })
            }
            "--script" => a.script = it.next().unwrap_or_default().split(';').map(str::to_string).collect(),
            "--help" | "-h" => {
                println!("{}", HELP.replace("{version}", update::VERSION));
                std::process::exit(0);
            }
            f => a.file = Some(PathBuf::from(f)),
        }
    }
    Ok(a)
}

/// The Windows package has no console of its own, so text from --help, --version and the tests would
/// vanish. When started from a terminal, borrow that terminal's console instead.
#[cfg(windows)]
fn use_parent_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    const PARENT: u32 = u32::MAX;
    // SAFETY: AttachConsole takes a plain process id and fails harmlessly when there is no terminal.
    unsafe {
        AttachConsole(PARENT);
    }
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    if std::env::args().len() > 1 {
        use_parent_console();
    }
    let args = match parse_args() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if args.screenshot.is_some() {
        start_screenshot_limit();
    }
    let audience_shot = App::audience_only_shot(&args.view);
    let size = args.window.unwrap_or(if audience_shot { [1100.0, 825.0] } else { [1388.0, 900.0] });
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(if audience_shot { "TeXora Audience View".to_string() } else { format!("TeXora {}", update::VERSION) })
        .with_app_id("texora")
        .with_inner_size(size)
        .with_min_inner_size([820.0, 560.0]);
    if let Some(icon) = icons::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "TeXora",
        options,
        Box::new(move |cc| Ok(Box::new(Root { app: App::new(cc, args), audience_shot }))),
    )
}
