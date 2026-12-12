//! The dedicated desk Chrome.
//!
//! Ignition reads run in their own Chrome profile
//! (`%LOCALAPPDATA%\Termy\desk-chrome`), launched minimized and parked
//! off-screen, so they never open, close, or focus anything in your
//! everyday Chrome. A profile already in `%LOCALAPPDATA%\Ignition` or
//! `%LOCALAPPDATA%\Termy XL` is copied forward. On exit we kill only the
//! instance we started.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PLACEHOLDER_MAX_BYTES: u64 = 64;
const REAL_STORE_MIN_BYTES: u64 = 512;
const SAME_PASS_WINDOW: Duration = Duration::from_secs(2);

/// `%LOCALAPPDATA%\Termy\desk-chrome` — the desk profile's user-data-dir.
pub fn desk_chrome_dir() -> Option<PathBuf> {
    let base = dirs::data_local_dir()?;
    let dir = base.join("Termy").join("desk-chrome");
    migrate_legacy_profile(&base.join("Ignition").join("desk-chrome"), &dir);
    migrate_legacy_profile(&base.join("Termy XL").join("desk-chrome"), &dir);
    Some(dir)
}

/// Copy a signed-in desk Chrome profile forward into Ignition without moving,
/// renaming, or deleting the legacy `Termy XL` folder.
///
/// The profile holds the X sign-in the whole desk depends on, so this is a
/// safe copy merge rather than a move: every file missing from the new
/// location is copied from the old one. Chrome often holds `Cookies`,
/// `Local State` and `Preferences` open, so a first pass can legitimately be
/// partial, and the next launch fills remaining gaps. Newer Ignition files and
/// cookies are never overwritten by older Termy XL data.
fn migrate_legacy_profile(legacy: &Path, dir: &Path) -> bool {
    if legacy == dir || !legacy.is_dir() {
        return false;
    }
    if let Some(parent) = dir.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    let filled = copy_dir(legacy, dir).unwrap_or(0);
    filled > 0
}

fn should_copy_profile_file(source: &Path, target: &Path) -> bool {
    let Ok(src_meta) = std::fs::metadata(source) else {
        return false;
    };
    let src_len = src_meta.len();
    let Ok(dst_meta) = std::fs::metadata(target) else {
        return true;
    };
    let dst_len = dst_meta.len();
    if dst_len == 0 && src_len > 0 {
        return true;
    }
    if dst_len >= src_len {
        return false;
    }
    if let (Ok(src_mtime), Ok(dst_mtime)) = (src_meta.modified(), dst_meta.modified())
        && let Ok(newer_by) = dst_mtime.duration_since(src_mtime)
    {
        return newer_by <= SAME_PASS_WINDOW
            && dst_len < PLACEHOLDER_MAX_BYTES
            && src_len >= REAL_STORE_MIN_BYTES;
    }
    true
}

/// Copy files that are missing or safe-to-heal placeholders at the destination.
/// Returns how many were written. Locked files are skipped, not fatal: the next
/// launch retries them once Chrome has let go.
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<usize> {
    let mut copied = 0usize;
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)?.flatten() {
        if entry.file_type().is_ok_and(|ft| ft.is_symlink()) {
            continue;
        }
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copied += copy_dir(&source, &target).unwrap_or(0);
            continue;
        }
        if !source.is_file() || !should_copy_profile_file(&source, &target) {
            continue;
        }
        if std::fs::copy(&source, &target).is_ok() {
            copied += 1;
        }
    }
    Ok(copied)
}

/// True when the new profile holds the artefacts that carry the X sign-in.
/// Used by the tests, and as the honest completion check.
pub fn profile_has_signin(dir: &Path) -> bool {
    dir.join("Local State").is_file() && dir.join("Default").is_dir()
}

/// Chrome flags: our own profile dir, no first-run, started minimized and
/// parked off-screen. Pure so it can be unit-tested.
pub fn chrome_args(profile_dir: &Path) -> Vec<String> {
    vec![
        format!("--user-data-dir={}", profile_dir.display()),
        "--no-first-run".to_string(),
        "--start-minimized".to_string(),
        "--window-position=-32000,-32000".to_string(),
    ]
}

pub fn find_chrome() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for key in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
        if let Ok(base) = std::env::var(key) {
            candidates.push(PathBuf::from(base).join("Google/Chrome/Application/chrome.exe"));
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Launch the desk Chrome hidden, minimized and off-screen. Returns the
/// child so the caller can kill exactly this instance on exit. Best-effort:
/// a missing Chrome returns `None` and Ignition shows the setup prompt.
pub fn launch_desk_chrome() -> Option<Child> {
    let dir = desk_chrome_dir()?;
    let exe = find_chrome()?;
    let mut command = Command::new(exe);
    command
        .args(chrome_args(&dir))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let child = command.spawn().ok()?;
    termy_x::io::adopt_helper(&child);
    Some(child)
}

/// Kill only the Chrome instance we launched (and its child processes).
pub fn kill_desk_chrome(child: &mut Child) {
    #[cfg(windows)]
    {
        let pid = child.id().to_string();
        let mut command = Command::new("taskkill");
        command
            .args(["/PID", &pid, "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let _ = command.creation_flags(CREATE_NO_WINDOW);
        let _ = command.status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_in_profile_moves_once_and_is_never_overwritten() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join("Termy XL").join("desk-chrome");
        let dir = base.path().join("Ignition").join("desk-chrome");
        std::fs::create_dir_all(legacy.join("Default")).unwrap();
        std::fs::write(legacy.join("Default").join("Cookies"), b"x login").unwrap();
        std::fs::write(legacy.join("Local State"), b"{}").unwrap();

        assert!(
            migrate_legacy_profile(&legacy, &dir),
            "first launch copies it"
        );
        assert_eq!(
            std::fs::read(dir.join("Default").join("Cookies")).unwrap(),
            b"x login",
            "the X sign-in comes along"
        );
        assert!(
            legacy.join("Default").join("Cookies").is_file(),
            "legacy profile must be copied, never moved or deleted"
        );
        assert!(
            profile_has_signin(&dir),
            "Local State and Default/ are what carry the sign-in"
        );
        assert!(
            !migrate_legacy_profile(&legacy, &dir),
            "second launch is a no-op"
        );
    }

    /// The real failure: Chrome holds `Cookies` open, so the first pass copies
    /// only some of the profile. The next launch must finish the job rather
    /// than leaving a half-profile that silently reads as signed out.
    #[test]
    fn a_partial_copy_heals_itself_on_the_next_launch() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join("Termy XL").join("desk-chrome");
        let dir = base.path().join("Ignition").join("desk-chrome");
        std::fs::create_dir_all(legacy.join("Default")).unwrap();
        std::fs::write(legacy.join("Local State"), b"the signin").unwrap();
        std::fs::write(legacy.join("Default").join("Preferences"), b"prefs").unwrap();

        // Simulate the interrupted first pass: folder exists, files do not.
        std::fs::create_dir_all(dir.join("Default")).unwrap();
        assert!(!profile_has_signin(&dir));

        assert!(
            migrate_legacy_profile(&legacy, &dir),
            "the merge fills the gaps"
        );
        assert!(profile_has_signin(&dir), "the sign-in is complete now");
        assert_eq!(
            std::fs::read(dir.join("Local State")).unwrap(),
            b"the signin"
        );
        assert_eq!(
            std::fs::read(dir.join("Default").join("Preferences")).unwrap(),
            b"prefs"
        );
    }

    #[test]
    fn an_existing_file_is_never_overwritten_by_the_merge() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join("Termy XL").join("desk-chrome");
        let dir = base.path().join("Ignition").join("desk-chrome");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(legacy.join("Local State"), b"stale").unwrap();
        std::fs::write(dir.join("Local State"), b"current").unwrap();

        migrate_legacy_profile(&legacy, &dir);
        assert_eq!(
            std::fs::read(dir.join("Local State")).unwrap(),
            b"current",
            "the live profile wins"
        );
    }

    /// The exact failure seen in production: the first pass created a small,
    /// empty cookie store at the new location, so "the file exists" was true
    /// while the X sign-in was gone. A smaller destination must be replaced.
    #[test]
    fn a_placeholder_cookie_store_is_replaced_by_the_real_one() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join("Termy XL").join("desk-chrome");
        let dir = base.path().join("Ignition").join("desk-chrome");
        std::fs::create_dir_all(legacy.join("Default").join("Network")).unwrap();
        std::fs::create_dir_all(dir.join("Default").join("Network")).unwrap();
        let real = vec![7u8; 4096];
        std::fs::write(
            legacy.join("Default").join("Network").join("Cookies"),
            &real,
        )
        .unwrap();
        std::fs::write(
            dir.join("Default").join("Network").join("Cookies"),
            b"empty",
        )
        .unwrap();

        migrate_legacy_profile(&legacy, &dir);

        assert_eq!(
            std::fs::read(dir.join("Default").join("Network").join("Cookies")).unwrap(),
            real,
            "the real cookie store wins over a placeholder"
        );
    }

    #[test]
    fn newer_ignition_cookies_are_never_overwritten_by_older_legacy_cookies() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join("Termy XL").join("desk-chrome");
        let dir = base.path().join("Ignition").join("desk-chrome");
        std::fs::create_dir_all(legacy.join("Default").join("Network")).unwrap();
        std::fs::create_dir_all(dir.join("Default").join("Network")).unwrap();

        let legacy_cookies = legacy.join("Default").join("Network").join("Cookies");
        let dir_cookies = dir.join("Default").join("Network").join("Cookies");
        let older_bloated = vec![3u8; 8192];
        let newer_clean = vec![9u8; 1024];

        std::fs::write(&legacy_cookies, &older_bloated).unwrap();
        let older_time = std::time::SystemTime::now() - Duration::from_secs(120);
        std::fs::File::options()
            .write(true)
            .open(&legacy_cookies)
            .unwrap()
            .set_modified(older_time)
            .unwrap();

        std::fs::write(&dir_cookies, &newer_clean).unwrap();

        assert!(
            !migrate_legacy_profile(&legacy, &dir),
            "newer Ignition cookies must not be overwritten"
        );
        assert_eq!(std::fs::read(&dir_cookies).unwrap(), newer_clean);
    }

    #[test]
    fn desk_chrome_args_are_our_own_offscreen_profile() {
        let dir = Path::new(r"C:\Users\jpana\AppData\Local\Ignition\desk-chrome");
        let args = chrome_args(dir);
        assert!(
            args.iter()
                .any(|arg| arg.starts_with("--user-data-dir=") && arg.contains("desk-chrome"))
        );
        assert!(args.iter().any(|arg| arg == "--no-first-run"));
        assert!(args.iter().any(|arg| arg == "--start-minimized"));
        assert!(
            args.iter()
                .any(|arg| arg == "--window-position=-32000,-32000")
        );
        assert!(!args.iter().any(|arg| arg == "--new-window"));
    }
}
