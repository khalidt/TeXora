//! Every AI "brain" TeXora can talk to, in one list: what it is, how to get it, which models it offers,
//! and how to ask it something. Claude and Ollama calls live in ai.rs; OpenAI, Gemini and the Codex and
//! Gemini command-line tools live here.
use crate::ai::{agent_prompt, Event, Turn};
use crate::cli::Os;
use serde_json::{json, Value};
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A program on this computer that signs in with its own account.
    Local,
    /// A service reached with an API key.
    Key,
}

#[derive(Clone, Copy, Debug)]
pub struct Brain {
    pub id: &'static str,
    pub name: &'static str,
    pub maker: &'static str,
    pub kind: Kind,
    /// One line on what it needs and what it is good for.
    pub about: &'static str,
}

pub const BRAINS: [Brain; 7] = [
    Brain { id: "claude-code", name: "Claude Code", maker: "Anthropic", kind: Kind::Local, about: "Signs in with your Claude account. No key needed." },
    Brain { id: "codex", name: "Codex CLI", maker: "OpenAI · GPT", kind: Kind::Local, about: "Signs in with your ChatGPT account or an OpenAI key." },
    Brain { id: "gemini", name: "Gemini CLI", maker: "Google · Gemini", kind: Kind::Local, about: "Signs in with your Google account or a Gemini key." },
    Brain { id: "ollama", name: "Ollama", maker: "Offline · open models", kind: Kind::Local, about: "Free and private: runs on this computer, without internet." },
    Brain { id: "api", name: "Claude API", maker: "Anthropic", kind: Kind::Key, about: "Claude models. The only brain that can also see a picture of the slide." },
    Brain { id: "openai", name: "OpenAI API", maker: "OpenAI · GPT", kind: Kind::Key, about: "GPT models, with an OpenAI API key." },
    Brain { id: "google", name: "Gemini API", maker: "Google · Gemini", kind: Kind::Key, about: "Gemini models, with a Gemini API key." },
];

pub fn brain(id: &str) -> Option<&'static Brain> {
    BRAINS.iter().find(|b| b.id == id)
}

/// Gemini CLI's own short model names. Empty keeps its default.
pub const GEMINI_CLI_MODELS: [(&str, &str); 4] = [("", "default (auto)"), ("pro", "Pro"), ("flash", "Flash"), ("flash-lite", "Flash-Lite")];

/// The environment variable each key brain also reads its key from.
pub fn key_env(id: &str) -> &'static [&'static str] {
    match id {
        "api" => &["ANTHROPIC_API_KEY"],
        "openai" => &["OPENAI_API_KEY"],
        "google" => &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
        _ => &[],
    }
}

/// The key to use: the one typed in, otherwise one set on the system.
pub fn resolve_key(id: &str, typed: &str) -> String {
    if !typed.trim().is_empty() {
        return typed.trim().to_string();
    }
    key_env(id).iter().filter_map(|v| std::env::var(v).ok()).find(|k| !k.trim().is_empty()).unwrap_or_default()
}

/// How to get each brain on this kind of computer: a page to open, and a command to paste (if any).
pub fn get_it(id: &str, os: Os) -> Option<(&'static str, &'static str)> {
    let r = match (id, os) {
        ("claude-code", Os::Windows) => ("https://code.claude.com/docs/en/setup", "irm https://claude.ai/install.ps1 | iex"),
        ("claude-code", _) => ("https://code.claude.com/docs/en/setup", "curl -fsSL https://claude.ai/install.sh | bash"),
        ("codex", Os::Windows) => ("https://github.com/openai/codex", "powershell -ExecutionPolicy ByPass -c \"irm https://chatgpt.com/codex/install.ps1 | iex\""),
        ("codex", _) => ("https://github.com/openai/codex", "curl -fsSL https://chatgpt.com/codex/install.sh | sh"),
        ("gemini", _) => ("https://github.com/google-gemini/gemini-cli", "npm install -g @google/gemini-cli"),
        ("ollama", Os::Windows) => ("https://ollama.com/download", "irm https://ollama.com/install.ps1 | iex"),
        ("ollama", _) => ("https://ollama.com/download", "curl -fsSL https://ollama.com/install.sh | sh"),
        ("api", _) => ("https://platform.claude.com/settings/keys", ""),
        ("openai", _) => ("https://platform.openai.com/api-keys", ""),
        ("google", _) => ("https://aistudio.google.com/apikey", ""),
        _ => return None,
    };
    Some(r)
}

// ---------- command-line brains ----------

/// Codex runs read-only, outside any project, and writes only its final answer to `out`.
pub fn codex_args(out: &Path) -> Vec<String> {
    ["exec", "-", "--sandbox", "read-only", "--skip-git-repo-check", "--output-last-message"].iter().map(|s| s.to_string()).chain([out.display().to_string()]).collect()
}

/// Gemini CLI answers once and exits: the request comes on its input, and -p asks it to answer.
pub fn gemini_cli_args(model: &str) -> Vec<String> {
    let mut a: Vec<String> = ["-p", "Answer the request above.", "--output-format", "text"].iter().map(|s| s.to_string()).collect();
    if !model.is_empty() {
        a.push("-m".to_string());
        a.push(model.to_string());
    }
    a
}

/// Runs a program with `input` on its standard input, from a neutral folder, for at most `limit`.
fn run_with_input(path: &Path, args: &[String], input: &str, limit: Duration) -> Result<(bool, String, String), String> {
    let mut child = std::process::Command::new(path)
        .args(args)
        .current_dir(crate::ai::quiet_dir())
        .env("PATH", crate::ai::agent_path_env(path))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not start it: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let text = input.to_string();
        std::thread::spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    }
    let read = |r: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut r) = r {
                let _ = r.read_to_string(&mut s);
            }
            s
        })
    };
    let out = read(child.stdout.take().map(|o| Box::new(o) as Box<dyn std::io::Read + Send>));
    let err = read(child.stderr.take().map(|e| Box::new(e) as Box<dyn std::io::Read + Send>));
    let start = Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.success(),
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                return Err("It took too long to answer.".to_string());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(e.to_string()),
        }
    };
    Ok((ok, out.join().unwrap_or_default(), err.join().unwrap_or_default()))
}

fn first_line(s: &str) -> Option<String> {
    s.lines().map(str::trim).find(|l| !l.is_empty()).map(|l| l.chars().take(200).collect())
}

/// Why Codex failed. Its error output begins with its version, its settings and the request; the reason
/// is the last line marked as an error, sometimes as JSON.
fn codex_failure(err: &str) -> String {
    let marked = err.lines().rev().find_map(|l| l.strip_prefix("ERROR: ").or_else(|| l.strip_prefix("Error: ")));
    let Some(reason) = marked else {
        let first = first_line(err).filter(|l| !l.starts_with("OpenAI Codex"));
        return first.unwrap_or_else(|| "Codex gave no answer. Is it signed in? Run codex once in a terminal.".to_string());
    };
    let said = serde_json::from_str::<Value>(reason).ok().and_then(|v| v["error"]["message"].as_str().map(str::to_string));
    let reason = said.unwrap_or_else(|| reason.split(", url: ").next().unwrap_or(reason).to_string());
    if reason.contains("401 Unauthorized") {
        return "Codex is not signed in, or its sign-in has expired. To sign in again, run \"codex login\" in a terminal.".to_string();
    }
    reason.trim().chars().take(200).collect()
}

/// One answer from Codex CLI. Its progress goes elsewhere; the answer is read from the file it writes.
pub fn ask_codex(path: &Path, system: &str, turns: &[Turn], limit: Duration, mut emit: impl FnMut(Event)) {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let out = std::env::temp_dir().join(format!("texora-codex-{}-{nanos}.txt", std::process::id()));
    let result = run_with_input(path, &codex_args(&out), &agent_prompt(system, turns), limit);
    let answer = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_file(&out);
    match result {
        Ok((true, _, _)) if !answer.trim().is_empty() => {
            emit(Event::Text(answer.trim().to_string()));
            emit(Event::Done { stop_reason: "end_turn".to_string(), input_tokens: 0, output_tokens: 0 });
        }
        Ok((_, _, err)) => emit(Event::Error(codex_failure(&err))),
        Err(e) => emit(Event::Error(format!("Codex: {e}"))),
    }
}

// ---------- OpenAI ----------

fn openai_url() -> String {
    std::env::var("TEXORA_OPENAI_URL").unwrap_or_else(|_| "https://api.openai.com/v1".to_string())
}

/// Models that hold a conversation, newest first. Embeddings, speech, images and the like are left out.
pub fn parse_openai_models(body: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let skip = ["embedding", "tts", "whisper", "dall-e", "image", "audio", "realtime", "moderation", "transcribe", "search", "instruct", "codex", "computer-use"];
    let mut list: Vec<(i64, String)> = v["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|m| Some((m["created"].as_i64().unwrap_or(0), m["id"].as_str()?.to_string())))
                .filter(|(_, id)| {
                    let chat = id.starts_with("gpt-") || (id.starts_with('o') && id.chars().nth(1).is_some_and(|c| c.is_ascii_digit()));
                    chat && !skip.iter().any(|s| id.contains(s))
                })
                .collect()
        })
        .unwrap_or_default();
    list.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    list.into_iter().map(|(_, id)| id).collect()
}

pub fn openai_body(model: &str, system: &str, turns: &[Turn]) -> Value {
    let mut messages = vec![json!({"role": "developer", "content": system})];
    for t in turns {
        messages.push(json!({"role": if t.user { "user" } else { "assistant" }, "content": t.text}));
    }
    json!({"model": model, "messages": messages})
}

pub fn parse_openai_reply(body: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| "OpenAI's answer could not be read.".to_string())?;
    if let Some(e) = v["error"]["message"].as_str() {
        return Err(format!("OpenAI: {e}"));
    }
    v["choices"][0]["message"]["content"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).ok_or_else(|| "OpenAI gave no answer.".to_string())
}

// ---------- Gemini API ----------

fn gemini_url() -> String {
    std::env::var("TEXORA_GEMINI_URL").unwrap_or_else(|_| "https://generativelanguage.googleapis.com/v1beta".to_string())
}

/// Gemini models that answer text, in the order Google lists them.
pub fn parse_gemini_models(body: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let skip = ["embedding", "tts", "image", "audio", "live", "aqa", "veo", "imagen"];
    v["models"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|m| m["supportedGenerationMethods"].as_array().is_some_and(|g| g.iter().any(|x| x == "generateContent")))
                .filter_map(|m| m["name"].as_str().map(|n| n.trim_start_matches("models/").to_string()))
                .filter(|n| n.contains("gemini") && !skip.iter().any(|s| n.contains(s)))
                .collect()
        })
        .unwrap_or_default()
}

pub fn gemini_body(system: &str, turns: &[Turn]) -> Value {
    let contents: Vec<Value> = turns.iter().map(|t| json!({"role": if t.user { "user" } else { "model" }, "parts": [{"text": t.text}]})).collect();
    json!({"systemInstruction": {"parts": [{"text": system}]}, "contents": contents})
}

pub fn parse_gemini_reply(body: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| "Gemini's answer could not be read.".to_string())?;
    if let Some(e) = v["error"]["message"].as_str() {
        return Err(format!("Gemini: {e}"));
    }
    let text: String = v["candidates"][0]["content"]["parts"].as_array().map(|p| p.iter().filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join("")).unwrap_or_default();
    if text.trim().is_empty() {
        Err("Gemini gave no answer.".to_string())
    } else {
        Ok(text.trim().to_string())
    }
}

// ---------- shared for key brains ----------

fn http() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).http_status_as_error(false).build().into()
}

fn status_problem(service: &str, status: u16, body: &str) -> String {
    let said = serde_json::from_str::<Value>(body).ok().and_then(|v| v["error"]["message"].as_str().map(str::to_string));
    match (status, said) {
        (401 | 403, _) => format!("{service} did not accept this key. Check it, then press Test again."),
        (429, _) => format!("{service} says the key is out of credit or busy. Try again later, or check its billing page."),
        (_, Some(m)) => format!("{service}: {m}"),
        _ => format!("{service} answered with an error ({status})."),
    }
}

/// The models a key can use, for OpenAI ("openai") or Gemini ("google").
pub fn list_models(id: &str, key: &str) -> Result<Vec<String>, String> {
    let (service, sent) = match id {
        "openai" => ("OpenAI", http().get(format!("{}/models", openai_url())).header("authorization", format!("Bearer {key}")).call()),
        "google" => ("Gemini", http().get(format!("{}/models?pageSize=1000", gemini_url())).header("x-goog-api-key", key).call()),
        _ => return Err("Not a key brain.".to_string()),
    };
    let mut resp = sent.map_err(|_| format!("Could not reach {service}. Check your internet connection."))?;
    let status = resp.status().as_u16();
    let body = resp.body_mut().read_to_string().unwrap_or_default();
    if status != 200 {
        return Err(status_problem(service, status, &body));
    }
    let list = if id == "openai" { parse_openai_models(&body) } else { parse_gemini_models(&body) };
    if list.is_empty() {
        Err(format!("{service} lists no chat models for this key."))
    } else {
        Ok(list)
    }
}

/// A sensible first choice from a model list, before the person picks one.
pub fn pick_default(id: &str, models: &[String]) -> Option<String> {
    let plain = |m: &&String| !["mini", "nano", "lite", "preview", "exp"].iter().any(|s| m.contains(s));
    let preferred = match id {
        "openai" => models.iter().find(|m| m.starts_with("gpt-") && plain(m)),
        "google" => models.iter().find(|m| m.contains("flash") && plain(m)),
        _ => None,
    };
    preferred.or(models.first()).cloned()
}

/// One answer from OpenAI or Gemini. With no model chosen, the key's models are listed and one picked.
pub fn ask_key_brain(id: &str, key: &str, model: &str, system: &str, turns: &[Turn], mut emit: impl FnMut(Event)) {
    let model = if model.trim().is_empty() {
        match list_models(id, key).map(|m| pick_default(id, &m)) {
            Ok(Some(m)) => m,
            Ok(None) => return emit(Event::Error("No model to use.".to_string())),
            Err(e) => return emit(Event::Error(e)),
        }
    } else {
        model.trim().to_string()
    };
    let (service, sent) = match id {
        "openai" => ("OpenAI", http().post(format!("{}/chat/completions", openai_url())).header("authorization", format!("Bearer {key}")).send_json(openai_body(&model, system, turns))),
        "google" => ("Gemini", http().post(format!("{}/models/{model}:generateContent", gemini_url())).header("x-goog-api-key", key).send_json(gemini_body(system, turns))),
        _ => return emit(Event::Error("Not a key brain.".to_string())),
    };
    match sent {
        Ok(mut resp) => {
            let status = resp.status().as_u16();
            let body = resp.body_mut().read_to_string().unwrap_or_default();
            let reply = if status != 200 { Err(status_problem(service, status, &body)) } else if id == "openai" { parse_openai_reply(&body) } else { parse_gemini_reply(&body) };
            match reply {
                Ok(t) => {
                    emit(Event::Text(t));
                    emit(Event::Done { stop_reason: "end_turn".to_string(), input_tokens: 0, output_tokens: 0 });
                }
                Err(e) => emit(Event::Error(e)),
            }
        }
        Err(_) => emit(Event::Error(format!("Could not reach {service}. Check your internet connection."))),
    }
}

/// Collects one answer from any of the ask functions, for tests of a connection.
pub fn collect(run: impl FnOnce(&mut dyn FnMut(Event))) -> Result<String, String> {
    let mut text = String::new();
    let mut result: Option<Result<String, String>> = None;
    run(&mut |e| match e {
        Event::Text(t) => text.push_str(&t),
        Event::Done { .. } => result = Some(Ok(String::new())),
        Event::Error(m) => result = Some(Err(m)),
    });
    match result {
        Some(Ok(_)) => Ok(text.trim().chars().take(80).collect()),
        Some(Err(e)) => Err(e),
        None => Err("No reply.".to_string()),
    }
}

pub const TEST_QUESTION: &str = "Reply with exactly: TeXora AI ready";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_gives_the_real_reason() {
        let start = "2026-12-28T14:28:56Z ERROR codex_models_manager::cache: failed to load\nOpenAI Codex v0.144.6\n--------\nuser\nWhy?\n";
        let signed_out = format!("{start}ERROR: Reconnecting... 5/5\nERROR: unexpected status 401 Unauthorized: Missing bearer, url: https://api.openai.com/v1/responses\n");
        assert!(codex_failure(&signed_out).contains("codex login"));
        let model = format!("{start}ERROR: {{\"type\":\"error\",\"status\":400,\"error\":{{\"message\":\"The 'x' model is not supported.\"}}}}\n");
        assert_eq!(codex_failure(&model), "The 'x' model is not supported.");
        assert_eq!(codex_failure("Please log in\n"), "Please log in");
        assert!(codex_failure("OpenAI Codex v0.144.6\n").contains("Is it signed in?"));
    }

    #[test]
    fn every_brain_says_how_to_get_it_on_every_system() {
        for b in BRAINS {
            for os in [Os::Mac, Os::Linux, Os::Windows] {
                let (page, cmd) = get_it(b.id, os).unwrap_or_else(|| panic!("{} has no way to get it", b.id));
                assert!(page.starts_with("https://"), "{}", b.id);
                assert_eq!(cmd.is_empty(), b.kind == Kind::Key, "{}: local brains install, key brains get a key", b.id);
            }
        }
        assert!(get_it("codex", Os::Windows).unwrap().1.contains("install.ps1"));
        assert_eq!(BRAINS.iter().filter(|b| b.kind == Kind::Local).count(), 4);
    }

    #[test]
    fn command_line_brains_cannot_change_files() {
        let a = codex_args(Path::new("/tmp/out.txt"));
        assert!(a.windows(2).any(|w| w[0] == "--sandbox" && w[1] == "read-only"));
        assert!(a.contains(&"--skip-git-repo-check".to_string()) && a.last().unwrap() == "/tmp/out.txt");
        let g = gemini_cli_args("flash");
        assert_eq!(&g[g.len() - 2..], &["-m".to_string(), "flash".to_string()]);
        assert!(!gemini_cli_args("").contains(&"-m".to_string()));
    }

    #[test]
    fn openai_models_are_chat_models_newest_first() {
        let body = r#"{"object":"list","data":[
            {"id":"gpt-5","created":100},{"id":"text-embedding-3-large","created":300},
            {"id":"gpt-6-astra","created":200},{"id":"o3","created":150},{"id":"gpt-image-1","created":250},
            {"id":"tts-1","created":50},{"id":"gpt-6-mini","created":210}]}"#;
        let m = parse_openai_models(body);
        assert_eq!(m, vec!["gpt-6-mini", "gpt-6-astra", "o3", "gpt-5"]);
        assert_eq!(pick_default("openai", &m).as_deref(), Some("gpt-6-astra"));
    }

    #[test]
    fn gemini_models_answer_text() {
        let body = r#"{"models":[
            {"name":"models/gemini-3.8-flash","supportedGenerationMethods":["generateContent","countTokens"]},
            {"name":"models/gemini-embedding-001","supportedGenerationMethods":["embedContent"]},
            {"name":"models/gemini-3.8-pro","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-3.8-flash-lite","supportedGenerationMethods":["generateContent"]}]}"#;
        let m = parse_gemini_models(body);
        assert_eq!(m, vec!["gemini-3.8-flash", "gemini-3.8-pro", "gemini-3.8-flash-lite"]);
        assert_eq!(pick_default("google", &m).as_deref(), Some("gemini-3.8-flash"));
    }

    #[test]
    fn requests_and_answers_read_correctly() {
        let turns = vec![Turn { user: true, text: "Hi".into(), image_png_b64: None }, Turn { user: false, text: "Hello".into(), image_png_b64: None }];
        let o = openai_body("gpt-6-astra", "Be brief.", &turns);
        assert_eq!(o["messages"][0]["role"], "developer");
        assert_eq!(o["messages"][2]["role"], "assistant");
        let g = gemini_body("Be brief.", &turns);
        assert_eq!(g["systemInstruction"]["parts"][0]["text"], "Be brief.");
        assert_eq!(g["contents"][1]["role"], "model");
        assert_eq!(parse_openai_reply(r#"{"choices":[{"message":{"role":"assistant","content":" Sure. "}}]}"#), Ok("Sure.".into()));
        assert!(parse_openai_reply(r#"{"error":{"message":"Incorrect API key"}}"#).unwrap_err().contains("Incorrect"));
        assert_eq!(parse_gemini_reply(r#"{"candidates":[{"content":{"parts":[{"text":"Hel"},{"text":"lo"}],"role":"model"}}]}"#), Ok("Hello".into()));
        assert!(parse_gemini_reply(r#"{"error":{"code":400,"message":"API key not valid"}}"#).unwrap_err().contains("not valid"));
        assert!(status_problem("OpenAI", 401, "").contains("did not accept this key"));
    }

    #[test]
    fn typed_keys_come_before_system_keys() {
        assert_eq!(resolve_key("openai", "  sk-typed "), "sk-typed");
        assert!(key_env("google").contains(&"GEMINI_API_KEY"));
    }
}
