//! OpenCLI publishing paths for Trends Desk: standalone posts, threads,
//! replies, quote tweets, handle lookup, and engagement.

use std::path::PathBuf;
use std::time::Duration;

use crate::io::CommandRunner;

use super::super::domain::redact_secrets;
use super::{
    WHOAMI_TIMEOUT, desk_profile, humanize_error, parse_whoami_handle, refuse_unsafe_cli_name,
    shorten, whoami_args,
};

fn run_opencli_bg_json(
    bin: &str,
    runner: &dyn CommandRunner,
    args: &[String],
    budget: Duration,
) -> Result<String, String> {
    let profile = desk_profile();
    let output = runner.run_env(bin, args, &[("OPENCLI_PROFILE", profile.as_str())], budget)?;
    if output.status != 0 {
        let combined = format!("{}\n{}", output.stdout, output.stderr);
        return Err(shorten(&redact_secrets(&humanize_error(&combined))));
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(output.stdout.trim())
        && let Err(error) = super::super::parse::unwrap_opencli_data(value)
    {
        return Err(shorten(&redact_secrets(&error.to_string())));
    }
    Ok(output.stdout)
}

fn run_opencli_bg_with_retry(
    bin: &str,
    runner: &dyn CommandRunner,
    args: &[String],
    budget: Duration,
) -> Result<String, String> {
    match run_opencli_bg_json(bin, runner, args, budget) {
        Ok(stdout) => Ok(stdout),
        Err(error) if is_transient_selector_error(&error) => {
            std::thread::sleep(Duration::from_millis(1500));
            run_opencli_bg_json(bin, runner, args, budget)
                .map_err(|again| format!("{again} (retried once after the compose box missed)"))
        }
        Err(error) => Err(error),
    }
}

/// Normalize a status URL, `pro.x.com` link, or bare numeric status ID into
/// a canonical `https://x.com/.../status/<id>` URL for OpenCLI writes.
pub fn normalize_status_target(target: &str) -> String {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        return format!("https://x.com/i/status/{trimmed}");
    }
    super::super::pack::normalize_status_link(trimmed)
}

fn post_status_url_from_stdout(stdout: &str) -> Option<String> {
    if let Some(url) = super::super::pack::status_urls(stdout.trim())
        .into_iter()
        .next()
    {
        return Some(url);
    }
    let value = super::super::parse::parse_json_blob(stdout).ok()?;
    let data = super::super::parse::unwrap_opencli_data(value).ok()?;
    let node = data.get("data").unwrap_or(&data);
    let node = node
        .as_array()
        .and_then(|rows| rows.first())
        .unwrap_or(node);
    if let Some(url) = node.get("url").and_then(|item| item.as_str())
        && url.starts_with("http")
    {
        return Some(url.to_string());
    }
    let id = ["id", "id_str", "tweet_id"]
        .iter()
        .find_map(|key| node.get(*key).and_then(|item| item.as_str()))
        .map(str::trim)
        .filter(|id| !id.is_empty() && id.chars().all(|ch| ch.is_ascii_digit()))?;
    Some(format!("https://x.com/i/status/{id}"))
}

/// One explicit reply through OpenCLI. Callers must already have an explicit send.
/// Never uses a program named `x.exe` and never the official X API.
pub fn post_reply_opencli(
    bin: &str,
    runner: &dyn CommandRunner,
    target_url: &str,
    text: &str,
) -> Result<String, String> {
    refuse_unsafe_cli_name(bin)?;
    let normalized_text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = normalized_text.trim();
    if text.is_empty() {
        return Err("Write a reply first.".into());
    }
    let target = normalize_status_target(target_url);
    if !target.contains("/status/") {
        return Err("Reply target is not a status URL. Nothing was posted.".into());
    }
    let args = vec![
        "twitter".into(),
        "reply".into(),
        target.clone(),
        text.to_string(),
        "--window".into(),
        "background".into(),
        "-f".into(),
        "json".into(),
    ];
    let stdout = run_opencli_bg_with_retry(bin, runner, &args, Duration::from_secs(180))?;
    if let Some(url) = super::super::pack::status_urls(stdout.trim())
        .into_iter()
        .find(|url| url != &target)
    {
        return Ok(format!("reply receipt · {url}"));
    }
    Ok(format!("reply receipt · {target}"))
}

/// Explicit quote tweet via OpenCLI (`twitter quote`). Supports an optional single image.
pub fn post_quote_opencli(
    bin: &str,
    runner: &dyn CommandRunner,
    target_url: &str,
    text: &str,
    media: &[PathBuf],
) -> Result<String, String> {
    refuse_unsafe_cli_name(bin)?;
    let normalized_text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = normalized_text.trim();
    if text.is_empty() {
        return Err("Write your quote commentary before publishing. Nothing was posted.".into());
    }
    let target = normalize_status_target(target_url);
    if !target.contains("/status/") {
        return Err("Quote target is not a status URL. Nothing was posted.".into());
    }
    if media.len() > 1 {
        return Err(
            "Quote tweets support at most 1 image in OpenCLI. Remove extra image(s) before publishing."
                .into(),
        );
    }
    if !media.is_empty() {
        crate::publish::validate_media_paths(media)?;
    }
    let budget = if media.is_empty() {
        Duration::from_secs(180)
    } else {
        Duration::from_secs(210)
    };
    let mut args = vec![
        "twitter".into(),
        "quote".into(),
        target.clone(),
        text.to_string(),
    ];
    if let Some(path) = media.first() {
        args.push("--image".into());
        args.push(path.display().to_string());
    }
    args.push("--window".into());
    args.push("background".into());
    args.push("-f".into());
    args.push("json".into());
    let stdout = run_opencli_bg_with_retry(bin, runner, &args, budget)?;
    if let Some(url) = post_status_url_from_stdout(&stdout).filter(|url| url != &target) {
        return Ok(format!("quote receipt · {url}"));
    }
    Ok(format!("quote receipt · {target}"))
}

/// Explicit original post or multi-part thread via OpenCLI (`twitter post`, plus
/// `twitter reply` chaining for parts 2..N). Callers must have an explicit click.
/// Never uses `x.exe` and never calls the official X API.
pub fn post_tweet_opencli(
    bin: &str,
    runner: &dyn CommandRunner,
    parts: &[String],
    media: &[PathBuf],
) -> Result<String, String> {
    refuse_unsafe_cli_name(bin)?;
    let parts: Vec<String> = parts
        .iter()
        .map(|part| {
            part.replace("\r\n", "\n")
                .replace('\r', "\n")
                .trim()
                .to_string()
        })
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return Err("Write your post before publishing. Nothing was posted.".into());
    }
    if !media.is_empty() {
        crate::publish::validate_media_paths(media)?;
    }
    let budget = if media.is_empty() {
        Duration::from_secs(180)
    } else {
        Duration::from_secs(210)
    };
    let mut previous_url: Option<String> = None;
    let mut first_url: Option<String> = None;
    for (index, part) in parts.iter().enumerate() {
        let mut args = if let Some(target_url) = &previous_url {
            vec![
                "twitter".into(),
                "reply".into(),
                target_url.clone(),
                part.clone(),
            ]
        } else {
            vec!["twitter".into(), "post".into(), part.clone()]
        };
        if index == 0 && !media.is_empty() {
            let joined = media
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(",");
            args.push("--images".into());
            args.push(joined);
        }
        args.push("--window".into());
        args.push("background".into());
        args.push("-f".into());
        args.push("json".into());
        let stdout = run_opencli_bg_with_retry(bin, runner, &args, budget)?;
        let maybe_url = post_status_url_from_stdout(&stdout).filter(|url| {
            previous_url
                .as_deref()
                .is_none_or(|prev| prev != url.as_str())
        });
        if let Some(url) = maybe_url {
            if first_url.is_none() {
                first_url = Some(url.clone());
            }
            previous_url = Some(url);
        } else if index + 1 < parts.len() {
            return Err(chain_failure_error(&stdout, index + 1, parts.len()));
        }
    }
    if let Some(url) = first_url {
        Ok(format!("post receipt · {url}"))
    } else {
        Ok("post receipt · published".into())
    }
}

/// A compose-box miss ("selector not found") is transient: X sometimes loads
/// the composer late or hides it behind a dialog. The session itself is fine
/// when whoami answers, so one silent retry fixes the common case.
pub fn is_transient_selector_error(error: &str) -> bool {
    let lower = error.to_lowercase();
    lower.contains("selector not found") || lower.contains("tweettextarea")
}

/// Part `posted_part` went out but its link never came back, so the rest of
/// the thread was not chained. The dangerous failure: the sent part is real
/// and a blind retry duplicates it on the timeline.
pub fn chain_failure_error(stdout: &str, posted_part: usize, total: usize) -> String {
    let snippet: String = stdout.trim().chars().take(160).collect();
    format!(
        "Part {posted_part} of {total} posted, but OpenCLI's reply did not include its link, so the rest was NOT sent. Check your profile before retrying — reposting the same text may duplicate it. OpenCLI replied: {snippet}"
    )
}

/// Detect the active X @handle from OpenCLI's `whoami` command on the desk profile.
pub fn detect_opencli_handle(bin: &str, runner: &dyn CommandRunner) -> Result<String, String> {
    refuse_unsafe_cli_name(bin)?;
    let stdout = run_opencli_bg_json(bin, runner, &whoami_args(), WHOAMI_TIMEOUT)?;
    parse_whoami_handle(&stdout)
        .map(|handle| format!("@{handle}"))
        .ok_or_else(|| "OpenCLI did not return an @handle for this session.".into())
}

/// Like or repost through the same OpenCLI path. The caller shows the result in the window.
pub fn engage_opencli(
    bin: &str,
    runner: &dyn CommandRunner,
    verb: &str,
    url: &str,
) -> Result<String, String> {
    refuse_unsafe_cli_name(bin)?;
    if !matches!(verb, "like" | "retweet") {
        return Err("That action is not available in this window.".into());
    }
    let target = normalize_status_target(url);
    if !target.contains("/status/") {
        return Err("That post has no status URL.".into());
    }
    let args = vec![
        "twitter".into(),
        verb.into(),
        target,
        "--window".into(),
        "background".into(),
        "-f".into(),
        "json".into(),
    ];
    let profile = desk_profile();
    let output = runner.run_env(
        bin,
        &args,
        &[("OPENCLI_PROFILE", profile.as_str())],
        Duration::from_secs(60),
    )?;
    if output.status != 0 {
        let combined = format!("{}\n{}", output.stdout, output.stderr);
        return Err(shorten(&redact_secrets(&humanize_error(&combined))));
    }
    let name = if verb == "like" { "Liked" } else { "Reposted" };
    Ok(format!("{name} ✓"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::ScriptedRunner;

    #[test]
    fn like_and_repost_use_opencli_and_a_mock_confirms_them() {
        let runner = ScriptedRunner::new();
        runner.script(
            "opencli",
            &["twitter", "like"],
            r#"{"ok":true,"data":{"id":"1"}}"#,
        );
        let liked =
            engage_opencli("opencli", &runner, "like", "https://x.com/ada/status/9").unwrap();
        assert_eq!(liked, "Liked ✓");
        runner.script(
            "opencli",
            &["twitter", "retweet"],
            r#"{"ok":true,"data":{"id":"1"}}"#,
        );
        let reposted =
            engage_opencli("opencli", &runner, "retweet", "https://x.com/ada/status/9").unwrap();
        assert_eq!(reposted, "Reposted ✓");
        let missing = engage_opencli("opencli", &runner, "like", "not-a-status").unwrap_err();
        assert!(missing.contains("status"));
        let calls = runner.calls.lock().unwrap();
        assert!(
            calls
                .iter()
                .any(|(_, args)| args.iter().any(|arg| arg == "like"))
        );
        assert!(
            calls
                .iter()
                .any(|(_, args)| args.iter().any(|arg| arg == "retweet"))
        );
    }

    #[test]
    fn a_mocked_reply_returns_the_posted_status_link_and_normalizes_multiline() {
        let runner = ScriptedRunner::new();
        runner.script(
            "opencli",
            &["twitter", "reply"],
            "https://x.com/me/status/44\n",
        );
        let receipt = post_reply_opencli("opencli", &runner, "99", "line 1\r\n\r\nline 2").unwrap();
        assert!(receipt.contains("https://x.com/me/status/44"));
        assert!(!receipt.contains("secret"));
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls[0].1[2], "https://x.com/i/status/99");
        assert_eq!(calls[0].1[3], "line 1\n\nline 2");
    }

    #[test]
    fn mocked_post_and_thread_chain_via_opencli() {
        let runner = ScriptedRunner::new();
        runner.script(
            "opencli",
            &["twitter", "post"],
            r#"{"ok":true,"data":{"id":"501","url":"https://x.com/Jasper_Black/status/501"}}"#,
        );
        runner.script(
            "opencli",
            &["twitter", "reply"],
            r#"{"ok":true,"data":{"id":"502","url":"https://x.com/Jasper_Black/status/502"}}"#,
        );
        let receipt = post_tweet_opencli(
            "opencli",
            &runner,
            &["Hook tweet\r\nLine 2".into(), "Second tweet".into()],
            &[],
        )
        .unwrap();
        assert!(receipt.contains("https://x.com/Jasper_Black/status/501"));
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert!(calls[0].1.starts_with(&["twitter".into(), "post".into()]));
        assert_eq!(calls[0].1[2], "Hook tweet\nLine 2");
        assert!(calls[1].1.starts_with(&[
            "twitter".into(),
            "reply".into(),
            "https://x.com/Jasper_Black/status/501".into()
        ]));
    }

    #[test]
    fn mocked_quote_normalizes_pro_url_and_validates_image_limit() {
        let runner = ScriptedRunner::new();
        runner.script(
            "opencli",
            &["twitter", "quote"],
            r#"[{"status":"success","message":"Quote tweet posted successfully."}]"#,
        );
        let dir = tempfile::tempdir().unwrap();
        let img1 = dir.path().join("a.png");
        let img2 = dir.path().join("b.png");
        std::fs::write(&img1, b"png").unwrap();
        std::fs::write(&img2, b"png").unwrap();

        let receipt = post_quote_opencli(
            "opencli",
            &runner,
            "https://pro.x.com/ada/status/901/photo/1?actAsUserId=7",
            "Quote line 1\r\nQuote line 2",
            std::slice::from_ref(&img1),
        )
        .unwrap();
        assert!(receipt.contains("https://x.com/ada/status/901"));
        let calls = runner.calls.lock().unwrap();
        assert_eq!(calls[0].1[0], "twitter");
        assert_eq!(calls[0].1[1], "quote");
        assert_eq!(calls[0].1[2], "https://x.com/ada/status/901");
        assert_eq!(calls[0].1[3], "Quote line 1\nQuote line 2");
        assert_eq!(calls[0].1[4], "--image");

        let err = post_quote_opencli(
            "opencli",
            &runner,
            "https://x.com/ada/status/901",
            "hi",
            &[img1, img2],
        )
        .unwrap_err();
        assert!(err.contains("at most 1 image"));
    }

    #[test]
    fn post_tweet_refuses_x_exe_and_detects_handle() {
        let runner = ScriptedRunner::new();
        let err = post_tweet_opencli("x.exe", &runner, &["hi".into()], &[]).unwrap_err();
        assert!(err.contains("x.exe"));
        runner.script(
            "opencli",
            &["twitter", "whoami"],
            r#"{"ok":true,"data":{"username":"Jasper_Black"}}"#,
        );
        assert_eq!(
            detect_opencli_handle("opencli", &runner).unwrap(),
            "@Jasper_Black"
        );
    }
}
