//! Ignition files. They live in one settings tree with Termy and Termy X:
//! `{config}/termy/ignition` (`%APPDATA%\termy\ignition` on Windows).
//! Older `%APPDATA%\Ignition` and `%APPDATA%\Termy XL` folders are copied
//! forward once. Nothing here is a credential, and nothing already in the
//! unified folder is overwritten.
//!
//! Reports are written only for a fresh OpenCLI run. History is never deleted
//! by a failed run.

use std::fs;
use std::path::{Path, PathBuf};

use super::domain::{
    DeskSettings, OutcomeKind, RunOutcome, StoredReport, Topic, default_topics, topic_id_ok,
};

pub const DIR_NAME: &str = "trends-desk";
pub const DATA_DIR_ENV: &str = "IGNITION_DATA_DIR";
/// Legacy env var, still honoured so an existing launcher keeps working.
pub const LEGACY_DATA_DIR_ENV: &str = "TERMY_XL_DATA_DIR";
pub const DATA_FOLDER: &str = "Ignition";
/// Subfolder of the Termy config directory. This is the one settings store
/// for Ignition data. It is not the Termy X file set (`x.toml`, drafts).
pub const UNIFIED_CHILD: &str = "ignition";
/// The folder this app used before the rename. Copied forward once on first
/// launch, so a rename never orphans the desk database, the pack, the drafts
/// or the reports.
pub const LEGACY_DATA_FOLDER: &str = "Termy XL";

fn env_root(names: &[&str]) -> Option<PathBuf> {
    for name in names {
        if let Some(value) = std::env::var(name)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        {
            return Some(PathBuf::from(value));
        }
    }
    None
}

/// Ignition settings root. `IGNITION_DATA_DIR` wins, then the legacy
/// `TERMY_XL_DATA_DIR`. Otherwise `{Termy config}/ignition`.
pub fn termy_xl_data_root() -> PathBuf {
    if let Some(overridden) = env_root(&[DATA_DIR_ENV, LEGACY_DATA_DIR_ENV]) {
        return overridden;
    }
    let termy = crate::config::default_config_dir();
    let root = termy.join(UNIFIED_CHILD);
    if let Some(base) = termy.parent() {
        migrate_legacy_root(base, &root);
    }
    root
}

fn copy_file_if_missing(from: &Path, to: &Path) -> bool {
    if !from.is_file() || to.exists() {
        return false;
    }
    if let Some(parent) = to.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    fs::copy(from, to).is_ok()
}

/// Copy previous `Ignition` and `Termy XL` data folders into `root`.
/// Missing files are filled in, including nested ones such as
/// `trends-desk/settings.json`. Nothing already present is overwritten,
/// and the old folders are never deleted or renamed.
pub fn migrate_legacy_root(base: &Path, root: &Path) -> bool {
    let mut copied = 0usize;
    for name in [DATA_FOLDER, LEGACY_DATA_FOLDER] {
        let legacy = base.join(name);
        if legacy == *root || !legacy.is_dir() {
            continue;
        }
        if root.starts_with(&legacy) || legacy.starts_with(root) {
            continue;
        }
        copied += copy_tree_if_missing(&legacy, root);
    }
    copied > 0
}

fn copy_tree_if_missing(from: &Path, to: &Path) -> usize {
    if from.is_file() {
        return usize::from(copy_file_if_missing(from, to));
    }
    if !from.is_dir() {
        return 0;
    }
    let Ok(entries) = fs::read_dir(from) else {
        return 0;
    };
    let mut copied = 0usize;
    for entry in entries.flatten() {
        copied += copy_tree_if_missing(&entry.path(), &to.join(entry.file_name()));
    }
    copied
}

pub fn drafts_file(data_root: &Path) -> PathBuf {
    data_root.join("drafts.json")
}

/// True when `path` is the Termy X config directory or a child of it,
/// other than the Ignition folder inside that same tree.
pub fn within_termy_x_config(path: &Path) -> bool {
    let termy = crate::config::default_config_dir();
    let ignition = termy.join(UNIFIED_CHILD);
    if path == ignition || path.starts_with(&ignition) {
        return false;
    }
    path == termy || path.starts_with(&termy)
}

#[derive(Debug, Clone)]
pub struct DeskStore {
    root: PathBuf,
}

impl DeskStore {
    pub fn new(parent: &Path) -> Self {
        Self {
            root: parent.join(DIR_NAME),
        }
    }

    /// Open a store under an Ignition data root. Refuses the Termy X file
    /// set. The `ignition` folder inside the Termy config directory is the
    /// unified store and is allowed.
    pub fn open_isolated(data_root: &Path) -> Result<Self, String> {
        if within_termy_x_config(data_root) || within_termy_x_config(&data_root.join(DIR_NAME)) {
            return Err(
                "Refusing to write Ignition data beside the Termy X files. Ignition uses the ignition folder inside the Termy config directory."
                    .into(),
            );
        }
        Ok(Self::new(data_root))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn load_settings(&self) -> DeskSettings {
        let path = self.root.join("settings.json");
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &DeskSettings) -> Result<(), String> {
        self.ensure()?;
        write_json(&self.root.join("settings.json"), settings)
    }

    pub fn load_topics(&self) -> Vec<Topic> {
        let path = self.root.join("topics.json");
        let Some(text) = fs::read_to_string(path).ok() else {
            return default_topics();
        };
        serde_json::from_str(&text).unwrap_or_else(|_| default_topics())
    }

    pub fn save_topics(&self, topics: &[Topic]) -> Result<(), String> {
        if topics.is_empty() {
            return Err("keep at least one column".into());
        }
        if topics.iter().any(|topic| !topic_id_ok(&topic.id)) {
            return Err("column id must be a short lowercase slug".into());
        }
        self.ensure()?;
        write_json(&self.root.join("topics.json"), &topics)
    }

    pub fn latest(&self, topic_id: &str) -> Option<StoredReport> {
        self.history(topic_id).into_iter().next()
    }

    pub fn history(&self, topic_id: &str) -> Vec<StoredReport> {
        if !topic_id_ok(topic_id) {
            return Vec::new();
        }
        let mut reports = self.all_reports();
        reports.retain(|report| report.topic_id == topic_id);
        reports
    }

    pub fn all_reports(&self) -> Vec<StoredReport> {
        let dir = self.root.join("reports");
        let Ok(entries) = fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut reports = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            if let Ok(report) = serde_json::from_str::<StoredReport>(&text) {
                reports.push(report);
            }
        }
        reports.sort_by_key(|report| std::cmp::Reverse(report.fetched_at_unix));
        reports
    }

    /// Persist a fresh run. Empty and error outcomes are refused.
    pub fn write_fresh(
        &self,
        outcome: &RunOutcome,
        fetched_at_unix: i64,
    ) -> Result<StoredReport, String> {
        if outcome.kind != OutcomeKind::Fresh {
            return Err("only a fresh OpenCLI run is saved".into());
        }
        if !topic_id_ok(&outcome.topic_id) {
            return Err("refusing to write a report outside the desk directory".into());
        }
        if outcome.posts.is_empty() || !outcome.markdown.contains("https://x.com/") {
            return Err("refusing to save a report without a source link".into());
        }
        self.ensure()?;
        let file = format!("{}-{fetched_at_unix}.json", outcome.topic_id);
        let report = StoredReport {
            file: file.clone(),
            topic_id: outcome.topic_id.clone(),
            fetched_at_unix,
            query: outcome.query.clone(),
            focus: outcome.focus.clone(),
            markdown: outcome.markdown.clone(),
            posts: outcome.posts.clone(),
        };
        let path = self.root.join("reports").join(&file);
        write_json(&path, &report)?;
        let markdown_path = self
            .root
            .join("reports")
            .join(format!("{}-{fetched_at_unix}.md", outcome.topic_id));
        fs::write(markdown_path, &outcome.markdown).map_err(|error| error.to_string())?;
        Ok(report)
    }

    fn ensure(&self) -> Result<(), String> {
        fs::create_dir_all(self.root.join("reports")).map_err(|error| error.to_string())
    }
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trends_desk::domain::{
        Topic, default_search_source, default_sort, outcome_error, outcome_from_posts,
    };
    use serde_json::json;

    fn sample_outcome() -> RunOutcome {
        let post = crate::trends_desk::domain::SourcePost::from_value(&json!({
            "id": "1",
            "author": "alice",
            "text": "courts and AI",
            "created_at": "Wed Nov 11 16:00:00 +0000 2026",
            "url": "https://x.com/alice/status/1"
        }))
        .unwrap();
        outcome_from_posts(&Topic::law(), "AI", vec![post])
    }

    #[test]
    fn legacy_folder_is_copied_forward_once_and_never_clobbered() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join(LEGACY_DATA_FOLDER);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("desk.db"), b"the real database").unwrap();
        std::fs::write(legacy.join("pack.json"), b"{\"receipts\":[]}").unwrap();
        let root = base.path().join("Ignition");

        assert!(
            migrate_legacy_root(base.path(), &root),
            "first run migrates"
        );
        assert_eq!(
            std::fs::read(root.join("desk.db")).unwrap(),
            b"the real database",
            "the desk database comes along"
        );
        assert!(root.join("pack.json").exists());
        assert!(
            !migrate_legacy_root(base.path(), &root),
            "second run is a no-op"
        );

        std::fs::write(root.join("desk.db"), b"newer data").unwrap();
        assert!(!migrate_legacy_root(base.path(), &root));
        assert_eq!(std::fs::read(root.join("desk.db")).unwrap(), b"newer data");
    }

    #[test]
    fn migration_without_a_legacy_folder_is_a_quiet_no_op() {
        let base = tempfile::tempdir().unwrap();
        let root = base.path().join("Ignition");
        assert!(!migrate_legacy_root(base.path(), &root));
        assert!(!root.exists(), "a fresh install creates nothing up front");
    }

    #[test]
    fn missing_optional_files_are_backfilled_without_overwriting_existing() {
        let base = tempfile::tempdir().unwrap();
        let legacy = base.path().join(LEGACY_DATA_FOLDER);
        let root = base.path().join(DATA_FOLDER);
        std::fs::create_dir_all(legacy.join(DIR_NAME)).unwrap();
        std::fs::create_dir_all(&root).unwrap();

        std::fs::write(legacy.join("desk.db"), b"stale legacy db").unwrap();
        std::fs::write(legacy.join("content_map.json"), b"{\"topics\":[]}").unwrap();
        std::fs::write(legacy.join("viral_vault.json"), b"{\"entries\":[1]}").unwrap();
        std::fs::write(legacy.join("brand_playbook.json"), b"{\"done\":[\"1:0\"]}").unwrap();
        std::fs::write(legacy.join("viral_operator.json"), b"{\"hand_run\":false}").unwrap();
        std::fs::write(
            legacy.join(DIR_NAME).join("settings.json"),
            b"{\"focus\":\"AI\"}",
        )
        .unwrap();

        std::fs::write(root.join("desk.db"), b"live ignition db").unwrap();
        std::fs::write(root.join("viral_vault.json"), b"live ignition vault").unwrap();

        assert!(
            migrate_legacy_root(base.path(), &root),
            "missing optional files should backfill even when desk.db exists"
        );
        assert_eq!(
            std::fs::read(root.join("desk.db")).unwrap(),
            b"live ignition db"
        );
        assert_eq!(
            std::fs::read(root.join("viral_vault.json")).unwrap(),
            b"live ignition vault"
        );
        assert_eq!(
            std::fs::read(root.join("content_map.json")).unwrap(),
            b"{\"topics\":[]}"
        );
        assert_eq!(
            std::fs::read(root.join("brand_playbook.json")).unwrap(),
            b"{\"done\":[\"1:0\"]}"
        );
        assert_eq!(
            std::fs::read(root.join("viral_operator.json")).unwrap(),
            b"{\"hand_run\":false}"
        );
        assert_eq!(
            std::fs::read(root.join(DIR_NAME).join("settings.json")).unwrap(),
            b"{\"focus\":\"AI\"}"
        );
        assert!(
            legacy.join("content_map.json").is_file(),
            "legacy must never be deleted"
        );
        assert!(
            !migrate_legacy_root(base.path(), &root),
            "second pass is a no-op once optional files exist"
        );
    }

    #[test]
    fn fresh_run_is_saved_and_reloads_as_history() {
        let dir = tempfile::tempdir().unwrap();
        let store = DeskStore::new(dir.path());
        let outcome = sample_outcome();
        let saved = store.write_fresh(&outcome, 1_700_000_000).unwrap();
        assert_eq!(saved.topic_id, "law");
        let loaded = store.latest("law").unwrap();
        assert_eq!(
            loaded.posts[0].created_at.as_deref(),
            Some("Wed Nov 11 16:00:00 +0000 2026")
        );
        assert_eq!(loaded.posts[0].url, "https://x.com/alice/status/1");
        assert!(loaded.markdown.contains("https://x.com/alice/status/1"));
    }

    #[test]
    fn failure_does_not_write_or_replace_history() {
        let dir = tempfile::tempdir().unwrap();
        let store = DeskStore::new(dir.path());
        let fresh = sample_outcome();
        store.write_fresh(&fresh, 10).unwrap();
        let error = outcome_error(&Topic::law(), "AI", "OpenCLI search returned no posts");
        assert!(store.write_fresh(&error, 11).is_err());
        let empty = outcome_from_posts(&Topic::law(), "AI", Vec::new());
        assert!(store.write_fresh(&empty, 12).is_err());
        let history = store.history("law");
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].fetched_at_unix, 10);
        assert!(!history[0].markdown.starts_with("# Fixture"));
    }

    #[test]
    fn isolated_store_refuses_the_termy_x_config_tree() {
        let termy = crate::config::default_config_dir();
        assert!(DeskStore::open_isolated(&termy).is_err());
        assert!(DeskStore::open_isolated(&termy.join("nested")).is_err());
        let xl = termy.parent().unwrap_or(&termy).join(super::DATA_FOLDER);
        assert!(!super::within_termy_x_config(&xl));
        let store = DeskStore::open_isolated(&xl).unwrap();
        assert!(!super::within_termy_x_config(store.root()));
        assert_ne!(store.root(), termy.join(super::DIR_NAME));
        let unified = termy.join(super::UNIFIED_CHILD);
        assert!(!super::within_termy_x_config(&unified));
        let unified_store = DeskStore::open_isolated(&unified).unwrap();
        assert_eq!(
            unified_store.root(),
            unified.join(super::DIR_NAME).as_path()
        );
    }

    #[test]
    fn preferences_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = DeskStore::new(dir.path());
        let mut settings = DeskSettings::default();
        settings.focus = "Finance".into();
        settings.reply_as = "@Jasper_Black".into();
        settings.daily_at = "06:30".into();
        store.save_settings(&settings).unwrap();
        let loaded = store.load_settings();
        assert_eq!(loaded.focus, "Finance");
        assert_eq!(loaded.reply_as, "@Jasper_Black");
        assert_eq!(loaded.daily_at, "06:30");
        let topics = vec![
            Topic::law(),
            Topic {
                id: "custom".into(),
                name: "Custom".into(),
                desc: "local column".into(),
                search_source: default_search_source(),
                sort: default_sort(),
            },
        ];
        store.save_topics(&topics).unwrap();
        assert_eq!(store.load_topics().len(), 2);
        assert!(
            store
                .save_topics(&[Topic {
                    id: "../escape".into(),
                    name: "nope".into(),
                    desc: "nope".into(),
                    search_source: default_search_source(),
                    sort: default_sort(),
                }])
                .is_err()
        );
    }
}
