use super::*;

/// CLI status lines are provider failures, never takes. The exact string
/// here is what `grok models` prints when its default model needs its own
/// key — it used to sail through as reply text and the studio stripped it
/// to blank.
#[test]
fn provider_status_lines_are_failures_not_takes() {
    assert!(is_provider_failure(
        "Model 'openai' is using its own API key."
    ));
    assert!(is_provider_failure("Rate limit exceeded. Try again later."));
    assert!(is_provider_failure("Not logged in. Run `opencli login`."));
    assert!(is_provider_failure("Session expired — sign in again."));
    // Ordinary copy must keep passing.
    assert!(!is_provider_failure(
        "No credit for that take, it was all you."
    ));
    assert!(!is_provider_failure(
        "The API of the 1970s was the postal service."
    ));
}

#[test]
fn chain_skips_failures_and_never_invents_a_template() {
    let warning = "⚠️ No reply: every provider in the fallback chain failed";
    let chosen = choose_chain(&[
        ("grok", Err("grok: not today".into())),
        ("hermes", Ok(warning.into())),
        ("treg", Err("treg: no key".into())),
        ("free", Err("http 402 payment required".into())),
    ]);
    let err = chosen.unwrap_err();
    assert!(err.starts_with(HONEST_PREFIX));
    assert!(err.contains("402"));
    assert!(!is_template_angle(&err));
    let ok = choose_chain(&[
        ("grok", Ok("same\n---\nsame".into())),
        ("hermes", Ok("should not be used".into())),
    ])
    .unwrap();
    assert_eq!(ok.0, "grok");
    assert_eq!(ok.1, vec!["same".to_string()]);
    let more = merge_attempts(
        &ok.1,
        &["A real second reply".into(), "A real third reply".into()],
    );
    assert_eq!(more.len(), 3);
    assert!(more.iter().all(|line| !is_template_angle(line)));
}

#[test]
fn grok_then_hermes_order_and_agy_credit_and_muse_trust() {
    assert_eq!(chain_order(), vec!["grok", "hermes", "treg", "free"]);
    assert_eq!(
        agy_credit_error("Gemini 402 credits depleted"),
        Some("Agy: Google credits depleted (402)".into())
    );
    assert!(agy_credit_error("a normal reply about courts").is_none());
    let dir = agent_work_dir(Path::new(r"C:\Users\j\AppData\Roaming\Ignition"));
    assert!(dir.ends_with("agent-work"));
    let line = muse_trust_line(&dir);
    assert!(line.contains("run muse once"));
    assert!(line.contains("agent-work"));
    assert!(muse_needs_trust("Workspace trust required"));
    let cmd = interactive_command("grok");
    if cfg!(windows) {
        assert_eq!(cmd[0], "cmd.exe");
        assert_eq!(cmd[1], "/k");
    }
    assert!(cmd.iter().any(|part| part == "grok"));
}

#[test]
fn background_grok_spawn_uses_create_no_window() {
    let plan = background_grok_spawn();
    assert_eq!(plan.creation_flags, 0x0800_0000);
    assert_eq!(plan.program, "grok");
    assert!(plan.piped_stdio);
    assert!(!plan.console_wrapper);
    assert!(!admit_grok(GROK_TAKE_CAP));
    assert!(admit_grok(0));
    assert_eq!(GROK_TAKE_CAP, 1);
    for event in [
        DeskEvent::Load,
        DeskEvent::Search,
        DeskEvent::Flip,
        DeskEvent::Scroll,
        DeskEvent::Refresh,
        DeskEvent::CardClick,
    ] {
        assert_eq!(take_spawns(event), 0, "{event:?}");
    }
    for event in [
        DeskEvent::DraftTake,
        DeskEvent::Reply,
        DeskEvent::Edit,
        DeskEvent::ProviderPill,
        DeskEvent::TonePill,
    ] {
        assert_eq!(take_spawns(event), 1, "{event:?}");
    }
    let visible = interactive_command("grok");
    if cfg!(windows) {
        assert_eq!(visible[0], "cmd.exe");
        assert_ne!(visible[0], plan.program);
    }
}

#[test]
fn termy_x_is_the_process_not_only_the_exact_title() {
    assert!(super::super::is_termy_x_title(
        r"C:\Windows\System32\cmd.exe - Termy"
    ));
    assert!(super::super::is_termy_x_title("Termy"));
    assert!(!super::super::is_termy_x_title("Ignition"));
    assert!(is_termy_x_image(
        r"C:\Users\j\AppData\Local\termyx-app\termy-7154b8a5.exe"
    ));
    assert!(is_termy_x_image(r"D:\apps\termy.exe"));
    assert!(!is_termy_x_image(
        r"C:\Users\j\AppData\Local\Ignition\trends_desk.exe"
    ));
}

#[test]
fn the_take_chain_keeps_its_order_and_cmcd_is_selectable() {
    assert_eq!(
        take_chain_order(),
        ["hermes", "vyce", "grok", "muse", "agy", "custom"]
    );
    assert_eq!(migrate_saved_provider("free"), "hermes");
    assert_eq!(migrate_saved_provider("cmcd"), "cmcd");
    assert!(HERMES_TAKE_TIMEOUT >= std::time::Duration::from_secs(60));
}

#[test]
fn spicy_credit_lines_stay_and_a_failed_tone_keeps_the_previous_list() {
    let spicy = "The court gets no credit for outsourcing the opinion.\n---\nThe panel still signed a model draft and called it judgment.\n---\nOutsourcing the signature does not make the opinion cheaper.";
    assert!(
        !is_provider_failure(spicy),
        "a spicy reply that says credit is not a billing error"
    );
    let lines = super::super::agents::keep_distinct(&split_rough(spicy));
    assert_eq!(lines.len(), 3);
    let previous = vec!["Funny line that was already on the card.".to_string()];
    let (kept, note) = settle_variants(&previous, &[Vec::new(), Vec::new(), Vec::new()], "Spicy");
    assert_eq!(kept, previous);
    assert!(note.contains("Spicy"));
    assert!(note.contains("3"));
    let (fresh, quiet) = settle_variants(&previous, &[Vec::new(), lines.clone()], "Spicy");
    assert_eq!(fresh, lines);
    assert!(quiet.is_empty());
    let (fallback, error) = settle_variants(&[], &[Vec::new(), Vec::new()], "Spicy");
    assert!(fallback.is_empty());
    assert!(error.contains("Spicy"));
}

#[test]
fn vyce_503_falls_through_to_hermes_and_the_key_stays_out() {
    assert_eq!(
        take_chain_order(),
        ["hermes", "vyce", "grok", "muse", "agy", "custom"]
    );
    assert_eq!(migrate_saved_provider("free"), "hermes");
    let post = super::super::domain::SourcePost::from_value(&serde_json::json!({
        "id": "9",
        "author": "ada",
        "text": "the court posted a model draft",
        "url": "https://x.com/ada/status/9"
    }))
    .unwrap();
    let config = crate::config::XConfig {
        ai_base_url: "https://vyce.test/v1".into(),
        ai_model: "glm-5.3-flash".into(),
        ai_api_key: "vyce-secret-key".into(),
        ai_explicit: true,
        hermes_base_url: "http://hermes.test/v1".into(),
        hermes_model: String::new(),
        hermes_api_key: "hermes-secret".into(),
        ..crate::config::XConfig::default()
    };
    struct RouteHttp;
    impl crate::io::Http for RouteHttp {
        fn request(&self, request: crate::io::HttpRequest) -> Result<String, String> {
            if request.url.contains("vyce.test") {
                assert_eq!(request.bearer.as_deref(), Some("vyce-secret-key"));
                let body = request.body.unwrap_or_default();
                assert!(body.contains("glm-5.3-flash"));
                assert!(!body.contains("vyce-secret-key"));
                return Err("503 Service Unavailable".into());
            }
            if request.url.contains("hermes.test") {
                return Ok(
                    r#"{"choices":[{"message":{"content":"Hermes one\n---\nHermes two\n---\nHermes three"}}]}"#
                        .into(),
                );
            }
            Err(format!("unexpected {}", request.url))
        }
    }
    let http = RouteHttp;
    let empty = TakeSources {
        env_text: "",
        yaml_text: "",
        process: &[],
        user: &[],
    };
    let draft = run_take_chain_with(
        super::super::TakeProvider::Hermes,
        &config,
        &post,
        &http,
        "Funny",
        empty,
    );
    assert_eq!(draft.source, "hermes");
    assert!(draft.text.contains("Hermes"));
    assert_eq!(draft.note, super::super::agents::HERMES_VYCE_LABEL);
    assert!(!draft.note.contains("treg"));
    assert!(!draft.note.contains("vyce-secret-key"));
    assert!(!draft.note.contains("hermes-secret"));
    struct Down;
    impl crate::io::Http for Down {
        fn request(&self, request: crate::io::HttpRequest) -> Result<String, String> {
            assert!(request.url.contains("hermes.test"));
            assert!(!request.url.contains("treg"));
            let body = request.body.unwrap_or_default();
            assert!(body.contains("hermes-agent"));
            assert!(!body.contains("glm-5.3-flash"));
            assert!(!body.contains("hermes-secret"));
            Err(
                r#"http 503: {"error":{"message":"This model is currently unavailable. Please try again later.","code":"service_unavailable"}}"#
                    .into(),
            )
        }
    }
    let down = run_take_chain_with(
        super::super::TakeProvider::Free,
        &config,
        &post,
        &Down,
        "Funny",
        TakeSources {
            env_text: "",
            yaml_text: "",
            process: &[],
            user: &[],
        },
    );
    assert!(down.text.is_empty());
    assert!(
        down.note
            .contains("Vyce glm-5.3-flash busy (503), try again or pick another provider")
    );
    assert!(
        down.note
            .contains("This model is currently unavailable. Please try again later.")
    );
    assert!(!down.note.contains("Vyce direct"));
    assert!(!down.note.contains("hermes-secret"));
    let yaml = "providers:\n  vyce:\n    api: https://vyceai.com/v1\n    key_env: VYCE_API_KEY\n";
    struct Direct;
    impl crate::io::Http for Direct {
        fn request(&self, request: crate::io::HttpRequest) -> Result<String, String> {
            assert!(
                request
                    .url
                    .starts_with("https://vyceai.com/v1/chat/completions")
            );
            assert_eq!(request.bearer.as_deref(), Some("from-user-env"));
            let body = request.body.unwrap_or_default();
            assert!(body.contains("glm-5.3-flash"));
            assert!(!body.contains("from-user-env"));
            Err("http 503".into())
        }
    }
    let direct = run_take_chain_with(
        super::super::TakeProvider::Vyce,
        &config,
        &post,
        &Direct,
        "Funny",
        TakeSources {
            env_text: "",
            yaml_text: yaml,
            process: &[("VYCE_API_KEY", "from-user-env")],
            user: &[],
        },
    );
    assert!(direct.note.contains("Vyce"));
    assert!(!direct.note.contains("from-user-env"));
    let log = super::super::agents::take_log_line("hermes", "http 503");
    assert_eq!(log, "INFO take: hermes http 503");
    assert!(!log.contains("from-user-env"));
    let missing = hidden_agent_draft("agy-not-a-real-binary", "Agy", &post, "Funny").unwrap_err();
    assert!(missing.contains("not found"));
    assert!(missing.contains("Nothing was drafted"));
    let args = agy_print_args("say hi");
    assert_eq!(args[0], "-p");
    assert_eq!(args[1], "say hi");
    assert!(args.windows(2).any(|pair| {
        pair[0] == "--output-format" && pair[1] == "json"
            || pair[0] == "--print-timeout" && pair[1] == "45s"
    }));
    assert!(
        args.iter()
            .any(|arg| arg == "--dangerously-skip-permissions")
    );
    let parsed =
        agy_print_text(r#"{"status":"SUCCESS","response":"a real headless reply"}"#).unwrap();
    assert_eq!(parsed, "a real headless reply");
    assert!(agy_print_text(r#"{"status":"ERROR","error":"authentication required"}"#).is_err());
    let menu = menu_with_models(
        &["glm-5.3-flash".into(), "hermes-agent".into()],
        &[],
        &["my-model".into()],
    );
    // The menu is the four CLI providers only: Agy, Muse, Grok, cmcd.
    assert_eq!(
        menu.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
        vec!["agy", "muse", "grok", "cmcd"]
    );
    assert!(
        !menu.iter().any(|(id, label)| id.contains(':')
            || label.contains("Vyce")
            || label.contains("Hermes"))
    );
    assert_eq!(provider_kind("free"), super::super::TakeProvider::Agy);
    assert_eq!(provider_kind("vyce"), super::super::TakeProvider::Agy);
    assert_eq!(provider_kind("cmcd"), super::super::TakeProvider::Cmcd);
    assert_eq!(provider_label("cmcd"), "cmcd");
    assert_eq!(canonical_provider("grok"), "grok");
    assert_eq!(canonical_provider("grok:grok-3"), "grok:grok-3");
    assert_eq!(provider_model("grok:grok-3").as_deref(), Some("grok-3"));
    assert_eq!(provider_label("grok:grok-3"), "Grok");
    assert_eq!(provider_model("grok"), None);
    assert_eq!(provider_kind("Grok"), super::super::TakeProvider::Grok);
    let picked = canonical_provider("grok");
    assert_eq!(picked, "grok");
    assert_eq!(provider_kind(&picked), super::super::TakeProvider::Grok);
    let refused = specific_transport_error("Network Error");
    assert_eq!(refused, "connection failed");
    assert!(!refused.to_lowercase().contains("network error"));
    assert_eq!(
        specific_transport_error("tcp connect error: Connection refused (os error 111)"),
        "connection refused"
    );
    let ok_line = verify_status("Grok", true, 40, "");
    assert_eq!(ok_line, "Grok verified · 40ms");
    let bad_line = verify_status("Grok", false, 0, "grok not found");
    assert!(bad_line.contains("not found"));
    let grok_probe = probe_cli_args("grok");
    assert_eq!(grok_probe[0], "-p");
    assert!(grok_probe.iter().any(|arg| arg == PROBE_PROMPT));
    assert!(
        grok_probe
            .windows(2)
            .any(|p| p == ["--output-format", "plain"])
    );
    assert!(grok_probe.iter().any(|arg| arg == "--always-approve"));
    assert!(grok_probe.iter().any(|arg| arg == "--no-alt-screen"));
    assert!(probe_cli_args("agy").iter().any(|arg| arg == "-p"));
    assert_eq!(probe_cli_args("muse"), muse_print_args(PROBE_PROMPT));
    assert_eq!(PROBE_TIMEOUT, std::time::Duration::from_secs(30));
    assert_eq!(
        specific_transport_error("401 Invalid gateway API key (API_SERVER_KEY)"),
        "Invalid gateway API key (API_SERVER_KEY)"
    );
    assert_eq!(
        agy_credit_error("http 402"),
        Some("Agy: Google credits depleted (402)".into())
    );
    struct ProbeHttp {
        fail_models: bool,
    }
    impl crate::io::Http for ProbeHttp {
        fn request(&self, request: crate::io::HttpRequest) -> Result<String, String> {
            assert!(
                request.bearer.as_deref().unwrap_or("").is_empty()
                    || request.url.contains("models")
                    || request.url.contains("chat")
            );
            let body = request.body.clone().unwrap_or_default();
            assert!(!body.contains("secret-key"));
            if self.fail_models {
                return Err("connection refused".into());
            }
            if request.url.ends_with("/models") {
                return Ok(r#"{"data":[{"id":"glm-5.3-flash"}]}"#.into());
            }
            assert!(body.contains("\"max_tokens\":1"));
            Ok(r#"{"choices":[{"message":{"content":"ok"}}]}"#.into())
        }
    }
    probe_openai(
        &ProbeHttp { fail_models: false },
        "http://127.0.0.1:8642/v1",
        "glm-5.3-flash",
        "secret-key",
    )
    .unwrap();
    let failed = probe_openai(
        &ProbeHttp { fail_models: true },
        "http://127.0.0.1:8642/v1",
        "glm-5.3-flash",
        "secret-key",
    )
    .unwrap_err();
    assert_eq!(failed, "connection refused");
    assert!(!failed.contains("secret-key"));
    assert_eq!(
        models_from_openai(r#"{"data":[{"id":"glm-5.3-flash"},{"id":"other"}]}"#),
        vec!["glm-5.3-flash".to_string(), "other".to_string()]
    );
}
