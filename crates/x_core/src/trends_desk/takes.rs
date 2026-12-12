use std::path::{Path, PathBuf};

pub const TAKE_CHAIN: [&str; 4] = ["grok", "hermes", "treg", "free"];
pub const HONEST_PREFIX: &str = "No model available";
pub const HERMES_TAKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(90);
pub const GROK_TAKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

pub fn is_template_angle(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("agree, and one thing to add")
        || lower.contains("only half true")
        || lower.contains("skips who pays the cost")
}

pub fn is_provider_failure(text: &str) -> bool {
    let lower = text.to_lowercase();
    // "credit" by itself is ordinary spicy copy ("no credit for that").
    // Only the payment phrases are a provider failure.
    lower.contains("402")
  || lower.contains("401")
  || lower.contains("payment required")
  || lower.contains("credits depleted")
  || lower.contains("insufficient credit")
  || lower.contains("no reply:")
  || lower.contains("every provider in the fallback chain")
  // CLI status lines. A take is reply text; it does not talk about keys,
  // sign-in or limits. Multi-word on purpose, so ordinary copy survives.
  || lower.contains("api key")
  || lower.contains("rate limit")
  || lower.contains("usage limit")
  || lower.contains("not logged in")
  || lower.contains("log in to")
  || lower.contains("session expired")
  || lower.contains("unauthorized")
  || lower.contains("overloaded")
  || text.contains('⚠')
  || is_template_angle(text)
}

pub fn honest_failure(reasons: &[String]) -> String {
    let reason = reasons
        .iter()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map_or("no provider answered", |line| line.trim());
    let reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
    let reason: String = reason.chars().take(180).collect();
    format!("{HONEST_PREFIX}: {reason}")
}

/// Keep distinct non-empty lines. Templates are dropped. Nothing is invented.
pub fn accept_lines(generated: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for line in generated {
        let line = line.trim();
        if line.is_empty()
            || is_provider_failure(line)
            || out.iter().any(|have: &String| have == line)
        {
            continue;
        }
        out.push(line.to_string());
        if out.len() == 3 {
            break;
        }
    }
    out
}

/// A short reply is not padded. The caller asks the provider again and merges.
pub fn merge_attempts(first: &[String], second: &[String]) -> Vec<String> {
    let mut combined = first.to_vec();
    combined.extend(second.iter().cloned());
    accept_lines(&combined)
}

pub fn chain_order() -> Vec<&'static str> {
    TAKE_CHAIN.to_vec()
}

/// Walk provider results in chain order. The first real reply wins.
/// `Err` or a failure string is skipped. An empty chain is an honest line.
pub fn choose_chain(
    attempts: &[(&str, Result<String, String>)],
) -> Result<(String, Vec<String>), String> {
    let mut reasons = Vec::new();
    for (name, body) in attempts {
        match body {
            Err(error) => reasons.push(format!("{name}: {error}")),
            Ok(text)
                if is_provider_failure(text) || accept_lines(&split_rough(text)).is_empty() =>
            {
                reasons.push(format!("{name}: {text}"));
            }
            Ok(text) => {
                let lines = accept_lines(&split_rough(text));
                return Ok(((*name).to_string(), lines));
            }
        }
    }
    Err(honest_failure(&reasons))
}

fn split_rough(text: &str) -> Vec<String> {
    if text.contains("---") {
        text.split("---")
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        crate::handoff::parse_options(text)
    }
}

pub fn agy_credit_error(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if lower.contains("402")
        || lower.contains("credit")
        || (lower.contains("gemini") && (lower.contains("deplet") || lower.contains("quota")))
    {
        Some("Agy: Google credits depleted (402)".to_string())
    } else {
        None
    }
}

pub fn agent_work_dir(data_root: &Path) -> PathBuf {
    data_root.join("agent-work")
}

pub fn muse_trust_line(dir: &Path) -> String {
    format!("run muse once in {} to trust it", dir.display())
}

pub fn muse_needs_trust(output: &str) -> bool {
    let lower = output.to_lowercase();
    lower.contains("trust") || lower.contains("workspace")
}

/// Windows flag that keeps a console subsystem child from opening a window.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const GROK_TAKE_CAP: usize = 1;
pub const CLICK_TO_DRAFT: &str = "Click to draft take";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeskEvent {
    Load,
    Search,
    Flip,
    Scroll,
    Refresh,
    CardClick,
    DraftTake,
    Reply,
    Edit,
    ProviderPill,
    TonePill,
}

/// A take starts only from Draft take, Reply, Edit, or a chip on an open box.
/// Clicking the card body only selects it.
pub fn take_spawns(event: DeskEvent) -> usize {
    match event {
        DeskEvent::Load
        | DeskEvent::Search
        | DeskEvent::Flip
        | DeskEvent::Scroll
        | DeskEvent::Refresh
        | DeskEvent::CardClick => 0,
        DeskEvent::DraftTake
        | DeskEvent::Reply
        | DeskEvent::Edit
        | DeskEvent::ProviderPill
        | DeskEvent::TonePill => 1,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackgroundSpawn {
    pub program: &'static str,
    pub creation_flags: u32,
    pub piped_stdio: bool,
    pub console_wrapper: bool,
}

/// Background takes and drafts. Not the Open Grok button.
pub fn background_grok_spawn() -> BackgroundSpawn {
    BackgroundSpawn {
        program: "grok",
        creation_flags: CREATE_NO_WINDOW,
        piped_stdio: true,
        console_wrapper: false,
    }
}

pub fn admit_grok(running: usize) -> bool {
    running < GROK_TAKE_CAP
}

pub fn apply_hidden_command(command: &mut std::process::Command) {
    let plan = background_grok_spawn();
    if plan.piped_stdio {
        command
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = command.creation_flags(plan.creation_flags);
    }
    #[cfg(not(windows))]
    {
        let _ = plan;
    }
}

/// Visible console command. Windows opens cmd so the CLI has a real session.
pub fn interactive_command(program: &str) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd.exe".into(), "/k".into(), program.to_string()]
    } else {
        vec![program.to_string()]
    }
}

pub fn is_termy_x_image(path: &str) -> bool {
    let lower = path.replace('/', "\\").to_ascii_lowercase();
    let name = lower.rsplit('\\').next().unwrap_or(&lower);
    // Anything in our own install folder is ours, under any name — the
    // legacy "termy-xl.exe" ships there too and must never read as a host.
    if lower.contains("\\ignition\\") {
        return false;
    }
    // Our own process image is never the Termy X host, under either name.
    if name.contains("trends_desk") || name.contains("ignition") {
        return false;
    }
    let stem = name.trim_end_matches(".exe");
    stem == "termy"
        || stem.starts_with("termy-")
        || stem.starts_with("termyx")
        || lower.contains("\\termyx-app\\")
        || lower.contains("\\termy x\\")
}

pub const TAKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(45);

pub fn take_chain_order() -> [&'static str; 6] {
    ["hermes", "vyce", "grok", "muse", "agy", "custom"]
}

pub fn migrate_saved_provider(saved: &str) -> &'static str {
    match saved.trim().to_ascii_lowercase().as_str() {
        "" | "free" | "treg" => "hermes",
        "vyce" | "vyce-direct" => "vyce",
        "grok" => "grok",
        "muse" => "muse",
        "agy" | "antigravity" => "agy",
        "cmcd" | "commandcode" | "command-code" => "cmcd",
        "custom" => "custom",
        "hermes" => "hermes",
        _ => "hermes",
    }
}

/// Turn a transport failure into a specific line. Never the words "network error".
pub fn specific_transport_error(error: &str) -> String {
    let lower = error.to_lowercase();
    if lower.contains("connection refused")
        || lower.contains("os error 111")
        || lower.contains("os error 10061")
        || lower.contains("actively refused")
    {
        return "connection refused".into();
    }
    if lower.contains("timed out") || lower.contains("timeout") {
        return "timed out".into();
    }
    if lower.contains("404") || lower.contains("not found") {
        return "http 404 not found".into();
    }
    if lower.contains("invalid gateway api key") {
        return "Invalid gateway API key (API_SERVER_KEY)".into();
    }
    if lower.contains("401") || lower.contains("unauthorized") {
        return "http 401 unauthorized".into();
    }
    if lower.contains("403") || lower.contains("forbidden") {
        return "http 403 forbidden".into();
    }
    if super::retry::is_retryable(error) {
        return super::retry::flatten_error(error);
    }
    if let Some(code) = lower.split("http ").nth(1).and_then(|rest| {
        let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
        if digits.len() == 3 {
            Some(digits)
        } else {
            None
        }
    }) {
        return format!("http {code}");
    }
    if lower.trim() == "network error" || lower.contains("network error") {
        return "connection failed".into();
    }
    let full = super::retry::flatten_error(error);
    if full.is_empty() {
        "connection failed".into()
    } else {
        full
    }
}

pub fn verify_status(label: &str, ok: bool, millis: u128, error: &str) -> String {
    if ok {
        format!("{label} verified · {millis}ms")
    } else {
        format!("{label} · {}", specific_transport_error(error))
    }
}

pub const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
pub const PROBE_PROMPT: &str = "Reply with exactly ok";

pub fn probe_cli_args(program: &str) -> Vec<String> {
    match program {
        "agy" => vec![
            "-p".into(),
            PROBE_PROMPT.into(),
            "--output-format".into(),
            "json".into(),
            "--print-timeout".into(),
            "30s".into(),
            "--dangerously-skip-permissions".into(),
        ],
        "muse" => muse_print_args(PROBE_PROMPT),
        _ => grok_print_args(PROBE_PROMPT),
    }
}

/// Muse Code 1.4 headless mode. `muse` with no subcommand is the TUI.
pub fn muse_print_args(prompt: &str) -> Vec<String> {
    vec![
        "exec".into(),
        "--disable-approval".into(),
        "--max-model-steps".into(),
        "1".into(),
        "--".into(),
        prompt.to_string(),
    ]
}

pub fn grok_print_args(prompt: &str) -> Vec<String> {
    vec![
        "-p".into(),
        prompt.to_string(),
        "--output-format".into(),
        "plain".into(),
        "--always-approve".into(),
        "--no-alt-screen".into(),
    ]
}

/// `/v1/models` then a 1-token chat. The key stays in the header only.
pub fn probe_openai(
    http: &dyn crate::io::Http,
    base: &str,
    model: &str,
    key: &str,
) -> Result<(), String> {
    let base = base.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("base URL is missing".into());
    }
    let bearer = {
        let key = key.trim();
        if key.is_empty() {
            None
        } else {
            Some(key.to_string())
        }
    };
    let models = crate::io::HttpRequest {
        method: "GET",
        url: format!("{base}/models"),
        body: None,
        bearer: bearer.clone(),
        content_type: None,
        headers: Vec::new(),
    };
    http.request(models)
        .map_err(|error| specific_transport_error(&redact_key(&error, key)))?;
    let body = serde_json::json!({
        "model": model,
        "max_tokens": 1,
        "messages": [{"role": "user", "content": "ping"}]
    })
    .to_string();
    let chat = crate::io::HttpRequest {
        method: "POST",
        url: format!("{base}/chat/completions"),
        body: Some(body),
        bearer,
        content_type: Some("application/json".into()),
        headers: Vec::new(),
    };
    let text = http
        .request(chat)
        .map_err(|error| specific_transport_error(&redact_key(&error, key)))?;
    if text.to_lowercase().contains("\"error\"") && !text.contains("choices") {
        return Err(specific_transport_error(&redact_key(&text, key)));
    }
    if text.contains(key) && !key.is_empty() {
        return Err("probe echoed the key".into());
    }
    Ok(())
}

fn redact_key(text: &str, key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        text.to_string()
    } else {
        text.replace(key, "[redacted]")
    }
}

pub fn canonical_provider(saved: &str) -> String {
    let saved = saved.trim();
    if let Some((kind, model)) = saved.split_once(':') {
        let model = model.trim();
        if !model.is_empty() && matches!(kind, "hermes" | "vyce" | "custom" | "grok") {
            return format!("{kind}:{model}");
        }
    }
    migrate_saved_provider(saved).to_string()
}

pub fn provider_kind(saved: &str) -> super::TakeProvider {
    let id = canonical_provider(saved);
    let kind = id.split(':').next().unwrap_or("agy");
    match kind {
        "cmcd" | "commandcode" => super::TakeProvider::Cmcd,
        "grok" => super::TakeProvider::Grok,
        "muse" => super::TakeProvider::Muse,
        "agy" => super::TakeProvider::Agy,
        // Vyce direct, Hermes and Custom are retired from the picker; saved
        // rows read as Agy so nothing silently keeps posting through them.
        "vyce" | "hermes" | "custom" => super::TakeProvider::Agy,
        _ => super::TakeProvider::Agy,
    }
}

pub fn provider_model(saved: &str) -> Option<String> {
    canonical_provider(saved)
        .split_once(':')
        .map(|(_, model)| model.to_string())
        .filter(|model| !model.is_empty())
}

pub fn provider_label(saved: &str) -> String {
    match provider_kind(saved) {
        super::TakeProvider::Cmcd => "cmcd".into(),
        super::TakeProvider::Grok => "Grok".into(),
        super::TakeProvider::Muse => "Muse".into(),
        _ => "Agy".into(),
    }
}

pub fn base_provider_menu() -> Vec<(String, String)> {
    vec![
        ("agy".into(), "Agy".into()),
        ("muse".into(), "Muse".into()),
        ("grok".into(), "Grok".into()),
        ("cmcd".into(), "cmcd".into()),
    ]
}

pub fn models_from_openai(body: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return Vec::new();
    };
    let Some(data) = value.get("data").and_then(|item| item.as_array()) else {
        return Vec::new();
    };
    let mut models = Vec::new();
    for item in data {
        let Some(id) = item.get("id").and_then(|id| id.as_str()) else {
            continue;
        };
        let id = id.trim();
        if !id.is_empty() && !models.iter().any(|have: &String| have == id) {
            models.push(id.to_string());
        }
    }
    models
}

pub fn menu_with_models(
    hermes: &[String],
    vyce: &[String],
    _custom: &[String],
) -> Vec<(String, String)> {
    // The model list is the four CLI providers only (Agy, Muse, Grok, cmcd).
    let _ = (hermes, vyce);
    base_provider_menu()
}

/// Official Antigravity headless print mode. The prompt is an argument, not stdin.
pub fn agy_print_args(prompt: &str) -> Vec<String> {
    vec![
        "-p".into(),
        prompt.to_string(),
        "--output-format".into(),
        "json".into(),
        "--print-timeout".into(),
        "45s".into(),
        "--dangerously-skip-permissions".into(),
    ]
}

pub fn agy_print_text(stdout: &str) -> Result<String, String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(stdout.trim()) else {
        let text = stdout.trim();
        return if text.is_empty() {
            Err("Agy returned no text.".into())
        } else {
            Ok(text.to_string())
        };
    };
    let status = value
        .get("status")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    if let Some(error) = value.get("error").and_then(|item| item.as_str())
        && !error.is_empty()
        && !status.eq_ignore_ascii_case("success")
    {
        return Err(error.to_string());
    }
    let response = value
        .get("response")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if response.is_empty() {
        Err("Agy returned no text.".into())
    } else {
        Ok(response)
    }
}

type EnvPair = (&'static str, String);
type OwnedEnvPair = (String, String);

pub(super) fn load_env_sources() -> (String, String, Vec<EnvPair>, Vec<OwnedEnvPair>) {
    let process = [
        "VYCE_API_KEY",
        "VYCE_BASE_URL",
        "VYCE_API_BASE",
        "OPENAI_API_KEY",
    ]
    .into_iter()
    .filter_map(|name| {
        std::env::var(name)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(|v| (name, v))
    })
    .collect();
    let user = super::agents::user_env_value("VYCE_API_KEY")
        .map_or_else(Vec::new, |v| vec![("VYCE_API_KEY".to_string(), v)]);
    (read_hermes_env(), read_hermes_yaml(), process, user)
}

pub fn run_take_chain(
    preferred: super::TakeProvider,
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
) -> super::TakeDraft {
    let (env_text, yaml_text, process, user) = load_env_sources();
    let process_ref: Vec<(&str, &str)> = process.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let user_ref: Vec<(&str, &str)> = user.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    run_take_chain_with(
        preferred,
        config,
        post,
        http,
        tone,
        TakeSources {
            env_text: &env_text,
            yaml_text: &yaml_text,
            process: &process_ref,
            user: &user_ref,
        },
    )
}

pub struct TakeSources<'a> {
    pub env_text: &'a str,
    pub yaml_text: &'a str,
    pub process: &'a [(&'a str, &'a str)],
    pub user: &'a [(&'a str, &'a str)],
}

pub fn run_take_chain_with(
    choice: super::TakeProvider,
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
    sources: TakeSources<'_>,
) -> super::TakeDraft {
    match choice {
        super::TakeProvider::Hermes | super::TakeProvider::Free | super::TakeProvider::Treg => {
            hermes_vyce_take(config, post, http, tone)
        }
        super::TakeProvider::Vyce => vyce_direct_take(config, post, http, tone, &sources),
        super::TakeProvider::Grok => cli_take("grok", "Grok", post, tone),
        super::TakeProvider::Muse => cli_take("muse", "Muse", post, tone),
        super::TakeProvider::Agy => cli_take("agy", "Agy", post, tone),
        super::TakeProvider::Cmcd => cli_take("commandcode", "cmcd", post, tone),
        super::TakeProvider::Custom => custom_take(config, post, http, tone, &sources),
    }
}

fn hermes_vyce_take(
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
) -> super::TakeDraft {
    let mut config = config.clone();
    config.hermes_model = super::agents::HERMES_MODEL.to_string();
    config.hermes_api_key = super::agents::hermes_key_resolved(&config.hermes_api_key);
    if config.hermes_base_url.trim().is_empty() {
        config.hermes_base_url = super::agents::HERMES_BASE.to_string();
    }
    match hermes_raced(&config, post, tone, http) {
        Ok(text) => labeled_take("hermes", super::agents::HERMES_VYCE_LABEL, &text, &[]),
        Err(error) => failed_take("hermes", &super::retry::hermes_failure_note(&error)),
    }
}

fn vyce_direct_take(
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
    sources: &TakeSources<'_>,
) -> super::TakeDraft {
    let mut auth = super::agents::vyce_direct_auth(
        sources.env_text,
        sources.yaml_text,
        sources.process,
        sources.user,
    );
    if config.ai_explicit && !config.ai_model.trim().is_empty() {
        auth.model = config.ai_model.trim().to_string();
    }
    let label = format!("Vyce direct · {}", auth.model);
    let model = auth.model.clone();
    openai_take("vyce", &label, "Vyce", &model, &auth, post, http, tone)
}

pub(super) fn custom_auth_from(
    config: &crate::config::XConfig,
    sources: &TakeSources<'_>,
) -> super::agents::VyceAuth {
    let base = config.ai_base_url.trim().trim_end_matches('/').to_string();
    let model = Some(config.ai_model.trim())
        .filter(|m| !m.is_empty())
        .unwrap_or(super::agents::VYCE_MODEL)
        .to_string();
    let key_name = Some(config.ai_key_env.trim())
        .filter(|k| !k.is_empty())
        .unwrap_or("OPENAI_API_KEY");
    let key = if config.ai_api_key.trim().is_empty() {
        super::agents::lookup_named_env(key_name, sources.env_text, sources.process, sources.user)
            .unwrap_or_default()
    } else {
        config.ai_api_key.trim().to_string()
    };
    super::agents::VyceAuth { base, model, key }
}

fn custom_take(
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
    sources: &TakeSources<'_>,
) -> super::TakeDraft {
    let auth = custom_auth_from(config, sources);
    let label = format!("Custom · {}", auth.model);
    let model = auth.model.clone();
    openai_take("custom", &label, "Custom", &model, &auth, post, http, tone)
}

fn openai_take(
    source: &'static str,
    label: &str,
    kind: &str,
    model: &str,
    auth: &super::agents::VyceAuth,
    post: &super::SourcePost,
    http: &dyn crate::io::Http,
    tone: &str,
) -> super::TakeDraft {
    let prompt = super::agents::reply_prompt(&post.author, &post.text, tone);
    match super::agents::vyce_complete(auth, http, &prompt) {
        Ok(text) => labeled_take(source, label, &text, &[]),
        Err(error) => failed_take(
            source,
            &super::retry::provider_failure_note(kind, model, &error),
        ),
    }
}

fn cli_take(program: &str, label: &str, post: &super::SourcePost, tone: &str) -> super::TakeDraft {
    match hidden_agent_draft(program, label, post, tone) {
        Ok(text) => labeled_take(cli_source(program), label, &text, &[]),
        Err(error) => failed_take(cli_source(program), &format!("{label} · {error}")),
    }
}

fn cli_source(program: &str) -> &'static str {
    match program {
        "grok" => "grok",
        "muse" => "muse",
        "agy" => "agy",
        _ => "none",
    }
}

fn failed_take(source: &'static str, note: &str) -> super::TakeDraft {
    super::TakeDraft {
        text: String::new(),
        source,
        note: note.to_string(),
        variants: Vec::new(),
    }
}

/// Command Code (`commandcode`) headless print mode.
pub fn cmcd_print_args(prompt: &str) -> Vec<String> {
    vec![
        "-p".into(),
        prompt.to_string(),
        "--output-format".into(),
        "text".into(),
        "--yolo".into(),
        "--max-turns".into(),
        "1".into(),
    ]
}

/// `commandcode` prints its answer on stdout; a leading banner line or a JSON
/// envelope is stripped so only the take text is returned.
pub fn cmcd_print_text(stdout: &str) -> String {
    let text = stdout.trim();
    if text.is_empty() {
        return String::new();
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        for key in ["result", "response", "text", "output"] {
            if let Some(found) = value.get(key).and_then(|item| item.as_str()) {
                let found = found.trim();
                if !found.is_empty() {
                    return found.to_string();
                }
            }
        }
    }
    text.lines()
        .filter(|line| !line.trim_start().starts_with("Update available"))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn cmcd_headless(program: &str, prompt: &str) -> Result<String, String> {
    let (stdout, err) = spawn_cli_timeout(
        program,
        cmcd_print_args(prompt),
        "cmcd CLI (commandcode) was not found. Nothing was drafted.".into(),
        GROK_TAKE_TIMEOUT,
        "cmcd did not return text within 5 minutes. Nothing was drafted.".into(),
    )?;
    let text = cmcd_print_text(&stdout);
    if !text.is_empty() {
        return Ok(text);
    }
    let err = err.trim();
    if err.is_empty() {
        Err("cmcd did not return text. Make sure `commandcode` is signed in.".into())
    } else {
        Err(err.to_string())
    }
}

fn spawn_cli_timeout(
    program: &str,
    args: Vec<String>,
    missing: String,
    timeout: std::time::Duration,
    timed_out: String,
) -> Result<(String, String), String> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    apply_hidden_command(&mut command);
    let _ = command.stdin(std::process::Stdio::null());
    let child = command.spawn().map_err(|_| missing)?;
    crate::io::adopt_helper(&child);
    let pid = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    if let Ok(Ok(output)) = rx.recv_timeout(timeout) {
        Ok((
            String::from_utf8_lossy(&output.stdout).trim().to_string(),
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ))
    } else {
        kill_pid(pid);
        Err(timed_out)
    }
}

fn agy_headless(program: &str, prompt: &str) -> Result<String, String> {
    let (stdout, err) = spawn_cli_timeout(
        program,
        agy_print_args(prompt),
        "Agy CLI was not found. Nothing was drafted.".into(),
        TAKE_TIMEOUT,
        "Agy did not return text within 45s. Nothing was drafted.".into(),
    )?;
    if stdout.is_empty() {
        Err(if err.is_empty() {
            "Agy returned no text. Headless print mode produced an empty response.".into()
        } else {
            agy_credit_error(&err).unwrap_or(err)
        })
    } else {
        agy_print_text(&stdout).map_err(|error| agy_credit_error(&error).unwrap_or(error))
    }
}

pub(super) fn run_agy_prompt(prompt: &str) -> Result<String, String> {
    agy_headless("agy", prompt)
}

pub(super) fn run_cmcd_prompt(prompt: &str) -> Result<String, String> {
    cmcd_headless("commandcode", prompt)
}

pub(super) fn run_muse_prompt(prompt: &str) -> Result<String, String> {
    run_muse_headless("muse", "Muse", prompt)
}

pub fn hidden_agent_draft(
    program: &str,
    label: &str,
    post: &super::SourcePost,
    tone: &str,
) -> Result<String, String> {
    if program == "grok" {
        return grok_cli(post, tone);
    }
    let prompt = super::grok_take::cli_take_prompt(&post.author, &post.text, tone);
    if program == "commandcode" || label == "cmcd" {
        return cmcd_headless(program, &prompt);
    }
    if label == "Agy" {
        return agy_headless(program, &prompt);
    }
    run_muse_headless(program, label, &prompt)
}

fn run_muse_headless(program: &str, label: &str, prompt: &str) -> Result<String, String> {
    let (text, err) = spawn_cli_timeout(
        program,
        muse_print_args(prompt),
        format!("{label} CLI was not found. Nothing was drafted."),
        HERMES_TAKE_TIMEOUT,
        format!("{label} did not return text within 90s. Nothing was drafted."),
    )?;
    if !text.is_empty() {
        Ok(text)
    } else if err.is_empty() {
        Err(format!(
            "{label} did not return text. Its CLI stays interactive, so this draft was not written."
        ))
    } else if label == "Agy" && agy_credit_error(&err).is_some() {
        Err(agy_credit_error(&err).unwrap_or(err))
    } else if label == "Muse" && muse_needs_trust(&err) {
        Err(muse_trust_line(std::path::Path::new("agent-work")))
    } else {
        Err(err)
    }
}

fn hermes_raced(
    config: &crate::config::XConfig,
    post: &super::SourcePost,
    tone: &str,
    http: &dyn crate::io::Http,
) -> Result<String, String> {
    let draft = super::hermes_draft::hermes_take_toned(config, http, post, tone);
    if draft.text.trim().is_empty()
        || is_provider_failure(&draft.text)
        || is_provider_failure(&draft.note)
    {
        Err(if draft.note.is_empty() {
            draft.text
        } else {
            draft.note
        })
    } else {
        Ok(draft.variants.join("\n---\n"))
    }
}

fn labeled_take(
    source: &'static str,
    label: &str,
    text: &str,
    earlier: &[String],
) -> super::TakeDraft {
    let lines = super::agents::keep_distinct(&split_rough(text));
    let note = if earlier.is_empty() {
        label.to_string()
    } else {
        format!("{}. {label}", earlier.join(". "))
    };
    super::TakeDraft {
        text: lines.first().cloned().unwrap_or_default(),
        source,
        note,
        variants: lines,
    }
}

fn read_hermes_env() -> String {
    let Some(root) = std::env::var_os("LOCALAPPDATA") else {
        return String::new();
    };
    std::fs::read_to_string(std::path::PathBuf::from(root).join("hermes").join(".env"))
        .unwrap_or_default()
}

fn read_hermes_yaml() -> String {
    let mut paths = Vec::new();
    if cfg!(windows) {
        paths.push(std::path::PathBuf::from(r"D:\hermes\config.yaml"));
    }
    if let Some(root) = std::env::var_os("LOCALAPPDATA") {
        paths.push(
            std::path::PathBuf::from(root)
                .join("hermes")
                .join("config.yaml"),
        );
    }
    for path in paths {
        if let Ok(text) = std::fs::read_to_string(path) {
            return text;
        }
    }
    String::new()
}

thread_local! {
    static GROK_STUB: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

pub fn with_grok_stub<T>(output: &str, body: impl FnOnce() -> T) -> T {
    GROK_STUB.with(|cell| *cell.borrow_mut() = Some(output.to_string()));
    let value = body();
    GROK_STUB.with(|cell| *cell.borrow_mut() = None);
    value
}

pub fn grok_stub_output() -> Option<String> {
    GROK_STUB.with(|cell| cell.borrow().clone())
}

pub fn grok_draft_from_output(post: &super::SourcePost, output: &str) -> super::TakeDraft {
    let (lines, note) = super::agents::variants_from_draft(&post.text, Ok(output.to_string()));
    if lines.is_empty() {
        super::TakeDraft {
            text: String::new(),
            source: "grok",
            note,
            variants: lines,
        }
    } else {
        super::TakeDraft {
            text: lines[0].clone(),
            source: "grok",
            note: "Grok draft. Not posted.".into(),
            variants: lines,
        }
    }
}

pub(crate) fn grok_cli(post: &super::SourcePost, tone: &str) -> Result<String, String> {
    if takes_halted() {
        return Err("takes stopped".into());
    }
    let _permit = GrokPermit::acquire()?;
    super::grok_take::run(post, tone)
}

struct GrokPermit;

impl GrokPermit {
    fn acquire() -> Result<Self, String> {
        let started = std::time::Instant::now();
        loop {
            if takes_halted() {
                return Err("takes stopped".into());
            }
            let mut running = grok_running().lock().unwrap_or_else(|err| err.into_inner());
            if admit_grok(*running) {
                *running += 1;
                return Ok(Self);
            }
            drop(running);
            if started.elapsed() > std::time::Duration::from_secs(45) {
                return Err("grok is busy".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    }
}

impl Drop for GrokPermit {
    fn drop(&mut self) {
        let mut running = grok_running().lock().unwrap_or_else(|err| err.into_inner());
        *running = running.saturating_sub(1);
    }
}

fn grok_running() -> &'static std::sync::Mutex<usize> {
    static RUNNING: std::sync::OnceLock<std::sync::Mutex<usize>> = std::sync::OnceLock::new();
    RUNNING.get_or_init(|| std::sync::Mutex::new(0))
}

fn grok_jobs() -> &'static std::sync::Mutex<Vec<(String, u32)>> {
    static JOBS: std::sync::OnceLock<std::sync::Mutex<Vec<(String, u32)>>> =
        std::sync::OnceLock::new();
    JOBS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

fn takes_flag() -> &'static std::sync::atomic::AtomicBool {
    static HALT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    &HALT
}

pub fn takes_halted() -> bool {
    takes_flag().load(std::sync::atomic::Ordering::SeqCst)
}

pub fn halt_takes() {
    takes_flag().store(true, std::sync::atomic::Ordering::SeqCst);
    kill_grok_jobs(&[]);
}

pub fn resume_takes() {
    takes_flag().store(false, std::sync::atomic::Ordering::SeqCst);
}

pub fn retain_grok_jobs(keep: &[String]) {
    kill_grok_jobs(keep);
}

pub(crate) fn register_job(id: &str, pid: u32) {
    let mut jobs = grok_jobs().lock().unwrap_or_else(|err| err.into_inner());
    jobs.retain(|(have, _)| have != id);
    jobs.push((id.to_string(), pid));
}

pub(crate) fn unregister_job(id: &str) {
    let mut jobs = grok_jobs().lock().unwrap_or_else(|err| err.into_inner());
    jobs.retain(|(have, _)| have != id);
}

fn kill_grok_jobs(keep: &[String]) {
    let mut jobs = grok_jobs().lock().unwrap_or_else(|err| err.into_inner());
    let mut left = Vec::new();
    for (id, pid) in jobs.drain(..) {
        if keep.iter().any(|item| item == &id) {
            left.push((id, pid));
        } else {
            kill_pid(pid);
        }
    }
    *jobs = left;
}

pub(crate) fn kill_pid(pid: u32) {
    if pid == 0 {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("taskkill");
        command.args(["/PID", &pid.to_string(), "/T", "/F"]);
        let _ = command.creation_flags(CREATE_NO_WINDOW);
        let _ = command.output();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .output();
    }
}

#[cfg(test)]
#[path = "takes_tests.rs"]
mod tests;

/// First try plus at most two retries. An empty result keeps the previous
/// variants. If there were none, the list is the one-line error.
pub fn settle_variants(
    previous: &[String],
    attempts: &[Vec<String>],
    tone: &str,
) -> (Vec<String>, String) {
    let mut tries = 0;
    for batch in attempts.iter().take(3) {
        tries += 1;
        let kept = super::agents::keep_distinct(batch);
        if !kept.is_empty() {
            return (kept, String::new());
        }
    }
    let error = format!("{tone} timed out or failed after {tries} tries");
    if previous.is_empty() {
        (Vec::new(), error)
    } else {
        (previous.to_vec(), error)
    }
}
