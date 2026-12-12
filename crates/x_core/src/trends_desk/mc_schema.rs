//! TermyMC schema: the Metricool-style tables Ignition was missing.
//!
//! This is the single source of truth for the extra tables `desk.db` carries on
//! the `termymc` branch. They are created with `CREATE TABLE IF NOT EXISTS`, so
//! an existing `desk.db` gains them on the next open without losing anything.
//!
//! What each table is for:
//! - `accounts`          the X accounts this desk can act as (multi-account).
//! - `scheduled_posts`   the publishing queue: a post text plus a due time.
//! - `media`             reusable media assets (path, alt text, dimensions).
//! - `post_metrics` one row per post per snapshot: the time series Metricool
//!   charts, so growth is measurable, not just the last read.
//! - `best_times`        cached best-hour-of-week slots per account.
//! - `hashtag_stats`     hashtag performance bank (uses, avg engagement).
//! - `link_clicks`       clicks on a tracked link (UTM / link-in-bio).
//! - `inbox`             mentions and replies pulled from X, with read state.
//! - `competitors`       tracked handles and their follower snapshots.
//! - `activity`          an append-only audit log of everything the desk did.

use std::path::Path;

use rusqlite::{Connection, params};

/// Bumped when a column or table is added, so migrations can be applied in order.
pub const SCHEMA_VERSION: i64 = 1;

/// Create every TermyMC table. Safe to run on each open.
pub fn ensure_schema(root: &Path) -> rusqlite::Result<()> {
    let _ = std::fs::create_dir_all(root);
    let conn = Connection::open(root.join("desk.db"))?;
    conn.execute_batch(SCHEMA_SQL)?;
    conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

pub const SCHEMA_SQL: &str = "
-- Multi-account. `account_id` is the X handle (whoami username).
CREATE TABLE IF NOT EXISTS accounts (
    account_id      TEXT PRIMARY KEY,
    display_name    TEXT NOT NULL DEFAULT '',
    is_default      INTEGER NOT NULL DEFAULT 0,
    follower_count  INTEGER NOT NULL DEFAULT 0,
    following_count INTEGER NOT NULL DEFAULT 0,
    post_count      INTEGER NOT NULL DEFAULT 0,
    last_synced_unix INTEGER NOT NULL DEFAULT 0
);

-- Publishing queue. Status: queued | publishing | published | failed | canceled.
CREATE TABLE IF NOT EXISTS scheduled_posts (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  TEXT NOT NULL DEFAULT '',
    text        TEXT NOT NULL,
    media_id    INTEGER,
    thread_id   TEXT NOT NULL DEFAULT '',
    due_unix    INTEGER NOT NULL,
    status      TEXT NOT NULL DEFAULT 'queued',
    created_unix INTEGER NOT NULL DEFAULT 0,
    published_unix INTEGER,
    receipt_url TEXT NOT NULL DEFAULT '',
    error       TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_scheduled_due ON scheduled_posts(status, due_unix);

-- Reusable media assets.
CREATE TABLE IF NOT EXISTS media (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  TEXT NOT NULL DEFAULT '',
    path        TEXT NOT NULL,
    alt_text    TEXT NOT NULL DEFAULT '',
    width       INTEGER NOT NULL DEFAULT 0,
    height      INTEGER NOT NULL DEFAULT 0,
    bytes       INTEGER NOT NULL DEFAULT 0,
    created_unix INTEGER NOT NULL DEFAULT 0
);

-- Per-post engagement snapshots: the time series behind every chart.
CREATE TABLE IF NOT EXISTS post_metrics (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    card_id     TEXT NOT NULL,
    account_id  TEXT NOT NULL DEFAULT '',
    captured_unix INTEGER NOT NULL,
    likes       INTEGER NOT NULL DEFAULT 0,
    reposts     INTEGER NOT NULL DEFAULT 0,
    replies     INTEGER NOT NULL DEFAULT 0,
    views       INTEGER NOT NULL DEFAULT 0,
    bookmarks   INTEGER NOT NULL DEFAULT 0,
    clicks      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_metrics_card ON post_metrics(card_id, captured_unix);
CREATE INDEX IF NOT EXISTS idx_metrics_time ON post_metrics(captured_unix);

-- Cached best-time-to-post: weekday 0=Sunday, hour 0-23 local.
CREATE TABLE IF NOT EXISTS best_times (
    account_id  TEXT NOT NULL DEFAULT '',
    weekday     INTEGER NOT NULL,
    hour        INTEGER NOT NULL,
    score       INTEGER NOT NULL DEFAULT 0,
    samples     INTEGER NOT NULL DEFAULT 0,
    updated_unix INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, weekday, hour)
);

-- Hashtag performance bank.
CREATE TABLE IF NOT EXISTS hashtag_stats (
    tag         TEXT PRIMARY KEY,
    uses        INTEGER NOT NULL DEFAULT 0,
    total_likes INTEGER NOT NULL DEFAULT 0,
    total_views INTEGER NOT NULL DEFAULT 0,
    last_used_unix INTEGER NOT NULL DEFAULT 0
);

-- Tracked-link clicks (UTM links and link-in-bio).
CREATE TABLE IF NOT EXISTS link_clicks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    url         TEXT NOT NULL,
    utm_source  TEXT NOT NULL DEFAULT '',
    utm_campaign TEXT NOT NULL DEFAULT '',
    clicked_unix INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_clicks_url ON link_clicks(url);

-- Mentions and replies pulled from X. Status: unread | read | replied | archived.
CREATE TABLE IF NOT EXISTS inbox (
    thread_id   TEXT PRIMARY KEY,
    account_id  TEXT NOT NULL DEFAULT '',
    author      TEXT NOT NULL DEFAULT '',
    text        TEXT NOT NULL DEFAULT '',
    url         TEXT NOT NULL DEFAULT '',
    kind        TEXT NOT NULL DEFAULT 'mention',
    status      TEXT NOT NULL DEFAULT 'unread',
    received_unix INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_inbox_status ON inbox(status, received_unix);

-- Tracked competitor handles and their follower snapshots.
CREATE TABLE IF NOT EXISTS competitors (
    handle      TEXT PRIMARY KEY,
    display_name TEXT NOT NULL DEFAULT '',
    added_unix  INTEGER NOT NULL DEFAULT 0,
    last_synced_unix INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS competitor_metrics (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    handle      TEXT NOT NULL,
    captured_unix INTEGER NOT NULL,
    followers   INTEGER NOT NULL DEFAULT 0,
    posts       INTEGER NOT NULL DEFAULT 0,
    avg_likes   INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_comp_time ON competitor_metrics(handle, captured_unix);

-- Append-only audit log.
CREATE TABLE IF NOT EXISTS activity (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    kind        TEXT NOT NULL,
    detail      TEXT NOT NULL DEFAULT '',
    at_unix     INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_activity_time ON activity(at_unix);

-- Posts Jeremy actually published. The source of truth for the streak and for
-- growth: keyed on card_id so a double receipt cannot duplicate it.
CREATE TABLE IF NOT EXISTS published (
    card_id     TEXT PRIMARY KEY,
    account_id  TEXT NOT NULL DEFAULT '',
    text        TEXT NOT NULL DEFAULT '',
    url         TEXT NOT NULL DEFAULT '',
    source      TEXT NOT NULL DEFAULT '',
    published_unix INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_published_time ON published(published_unix);
";

fn open(root: &Path) -> rusqlite::Result<Connection> {
    let _ = std::fs::create_dir_all(root);
    let conn = Connection::open(root.join("desk.db"))?;
    conn.execute_batch(SCHEMA_SQL)?;
    Ok(conn)
}

// â”€â”€â”€ accounts â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn upsert_account(
    root: &Path,
    account_id: &str,
    display_name: &str,
    followers: i64,
    following: i64,
    posts: i64,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO accounts(account_id, display_name, follower_count, following_count, post_count, last_synced_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(account_id) DO UPDATE SET
                display_name = excluded.display_name,
                follower_count = excluded.follower_count,
                following_count = excluded.following_count,
                post_count = excluded.post_count,
                last_synced_unix = excluded.last_synced_unix",
            params![account_id, display_name, followers, following, posts, now],
        );
        if accounts_count(&conn) == 1 {
            let _ = conn.execute(
                "UPDATE accounts SET is_default = 1 WHERE account_id = ?1",
                params![account_id],
            );
        }
    }
}

fn accounts_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))
        .unwrap_or(0)
}

pub fn set_default_account(root: &Path, account_id: &str) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute("UPDATE accounts SET is_default = 0", []);
        let _ = conn.execute(
            "UPDATE accounts SET is_default = 1 WHERE account_id = ?1",
            params![account_id],
        );
    }
}

/// (account_id, display_name, followers, following, posts, is_default)
pub fn accounts(root: &Path) -> Vec<(String, String, i64, i64, i64, bool)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT account_id, display_name, follower_count, following_count, post_count, is_default
         FROM accounts ORDER BY is_default DESC, account_id",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)? != 0,
        ))
    }) {
        out.extend(rows.flatten());
    }
    out
}

pub fn default_account(root: &Path) -> Option<String> {
    let conn = open(root).ok()?;
    conn.query_row(
        "SELECT account_id FROM accounts WHERE is_default = 1 LIMIT 1",
        [],
        |row| row.get(0),
    )
    .ok()
}

// â”€â”€â”€ scheduled_posts â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledPost {
    pub id: i64,
    pub account_id: String,
    pub text: String,
    pub due_unix: i64,
    pub status: String,
    pub receipt_url: String,
    pub error: String,
}

pub fn queue_post(root: &Path, account_id: &str, text: &str, due_unix: i64, now: i64) -> i64 {
    let Ok(conn) = open(root) else {
        return 0;
    };
    conn.execute(
        "INSERT INTO scheduled_posts(account_id, text, due_unix, status, created_unix)
         VALUES (?1, ?2, ?3, 'queued', ?4)",
        params![account_id, text, due_unix, now],
    )
    .map_or(0, |_| conn.last_insert_rowid())
}

pub fn queue_len(root: &Path) -> i64 {
    open(root)
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM scheduled_posts WHERE status = 'queued'",
                [],
                |row| row.get(0),
            )
            .ok()
        })
        .unwrap_or(0)
}

/// Queued posts whose due time has passed, oldest first.
pub fn due_posts(root: &Path, now: i64) -> Vec<ScheduledPost> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, account_id, text, due_unix, status, receipt_url, error
         FROM scheduled_posts WHERE status = 'queued' AND due_unix <= ?1
         ORDER BY due_unix LIMIT 20",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![now], |row| {
        Ok(ScheduledPost {
            id: row.get(0)?,
            account_id: row.get(1)?,
            text: row.get(2)?,
            due_unix: row.get(3)?,
            status: row.get(4)?,
            receipt_url: row.get(5)?,
            error: row.get(6)?,
        })
    }) {
        out.extend(rows.flatten());
    }
    out
}

/// Upcoming queue for the calendar view, newest due last.
pub fn upcoming(root: &Path, from_unix: i64, limit: i64) -> Vec<ScheduledPost> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, account_id, text, due_unix, status, receipt_url, error
         FROM scheduled_posts WHERE status = 'queued' AND due_unix >= ?1
         ORDER BY due_unix LIMIT ?2",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![from_unix, limit], |row| {
        Ok(ScheduledPost {
            id: row.get(0)?,
            account_id: row.get(1)?,
            text: row.get(2)?,
            due_unix: row.get(3)?,
            status: row.get(4)?,
            receipt_url: row.get(5)?,
            error: row.get(6)?,
        })
    }) {
        out.extend(rows.flatten());
    }
    out
}

pub fn mark_scheduled(
    root: &Path,
    id: i64,
    status: &str,
    receipt_url: &str,
    error: &str,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let published = (status == "published").then_some(now);
        let _ = conn.execute(
            "UPDATE scheduled_posts SET status = ?2, receipt_url = ?3, error = ?4,
                published_unix = COALESCE(?5, published_unix) WHERE id = ?1",
            params![id, status, receipt_url, error, published],
        );
    }
}

/// Move a queued post to a new due time (drag on the calendar).
pub fn reschedule(root: &Path, id: i64, due_unix: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "UPDATE scheduled_posts SET due_unix = ?2 WHERE id = ?1 AND status = 'queued'",
            params![id, due_unix],
        );
    }
}

pub fn cancel_scheduled(root: &Path, id: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "UPDATE scheduled_posts SET status = 'canceled' WHERE id = ?1",
            params![id],
        );
    }
}

// â”€â”€â”€ post_metrics â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Record one engagement snapshot for a post. Every call appends a row, so the
/// table is the growth time series, not just the latest numbers.
#[allow(clippy::too_many_arguments)]
pub fn snapshot_metrics(
    root: &Path,
    card_id: &str,
    account_id: &str,
    likes: i64,
    reposts: i64,
    replies: i64,
    views: i64,
    bookmarks: i64,
    clicks: i64,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO post_metrics(card_id, account_id, captured_unix, likes, reposts, replies, views, bookmarks, clicks)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![card_id, account_id, now, likes, reposts, replies, views, bookmarks, clicks],
        );
    }
}

/// First and latest snapshot for a post: (first_views, latest_views, samples).
pub fn metric_growth(root: &Path, card_id: &str) -> Option<(i64, i64, i64)> {
    let conn = open(root).ok()?;
    conn.query_row(
        "SELECT (SELECT views FROM post_metrics WHERE card_id = ?1 ORDER BY captured_unix LIMIT 1),
                (SELECT views FROM post_metrics WHERE card_id = ?1 ORDER BY captured_unix DESC LIMIT 1),
                (SELECT COUNT(*) FROM post_metrics WHERE card_id = ?1)",
        params![card_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .ok()
}

/// Daily rollup: (day, posts, likes, reposts, replies, views) for charts.
pub fn daily_metrics(root: &Path, since_unix: i64) -> Vec<(String, i64, i64, i64, i64, i64)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT date(captured_unix, 'unixepoch', 'localtime') AS day,
                COUNT(DISTINCT card_id), SUM(likes), SUM(reposts), SUM(replies), SUM(views)
         FROM post_metrics WHERE captured_unix >= ?1
         GROUP BY day ORDER BY day",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![since_unix], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)?,
        ))
    }) {
        out.extend(rows.flatten());
    }
    out
}

// â”€â”€â”€ best_times â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn replace_best_times(root: &Path, account_id: &str, slots: &[(i64, i64, i64)], now: i64) {
    let Ok(conn) = open(root) else {
        return;
    };
    let _ = conn.execute(
        "DELETE FROM best_times WHERE account_id = ?1",
        params![account_id],
    );
    for (weekday, hour, score) in slots {
        let _ = conn.execute(
            "INSERT INTO best_times(account_id, weekday, hour, score, samples, updated_unix)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)
             ON CONFLICT(account_id, weekday, hour) DO UPDATE SET
                score = excluded.score, samples = samples + 1, updated_unix = excluded.updated_unix",
            params![account_id, weekday, hour, score, now],
        );
    }
}

/// (weekday, hour, score), strongest first.
pub fn best_times(root: &Path, account_id: &str, limit: i64) -> Vec<(i64, i64, i64)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT weekday, hour, score FROM best_times WHERE account_id = ?1
         ORDER BY score DESC LIMIT ?2",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![account_id, limit], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }) {
        out.extend(rows.flatten());
    }
    out
}

// â”€â”€â”€ hashtag_stats â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn record_hashtags(root: &Path, tags: &[String], likes: i64, views: i64, now: i64) {
    let Ok(conn) = open(root) else {
        return;
    };
    for tag in tags {
        let _ = conn.execute(
            "INSERT INTO hashtag_stats(tag, uses, total_likes, total_views, last_used_unix)
             VALUES (?1, 1, ?2, ?3, ?4)
             ON CONFLICT(tag) DO UPDATE SET
                uses = uses + 1, total_likes = total_likes + ?2,
                total_views = total_views + ?3, last_used_unix = excluded.last_used_unix",
            params![tag, likes, views, now],
        );
    }
}

/// (tag, uses, avg_likes) strongest first.
pub fn top_hashtags(root: &Path, limit: i64) -> Vec<(String, i64, i64)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT tag, uses, CASE WHEN uses > 0 THEN total_likes / uses ELSE 0 END AS avg_likes
         FROM hashtag_stats ORDER BY avg_likes DESC, uses DESC LIMIT ?1",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![limit], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }) {
        out.extend(rows.flatten());
    }
    out
}

/// Extract `#tags` from post text, lowercased and de-duplicated.
pub fn hashtags_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let Some(tag) = word.strip_prefix('#') else {
            continue;
        };
        let tag: String = tag
            .chars()
            .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
            .collect();
        if tag.is_empty() {
            continue;
        }
        let tag = format!("#{}", tag.to_lowercase());
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    out
}

// â”€â”€â”€ link_clicks â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn record_click(root: &Path, url: &str, source: &str, campaign: &str, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO link_clicks(url, utm_source, utm_campaign, clicked_unix) VALUES (?1, ?2, ?3, ?4)",
            params![url, source, campaign, now],
        );
    }
}

pub fn clicks_for(root: &Path, url: &str) -> i64 {
    open(root)
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM link_clicks WHERE url = ?1",
                params![url],
                |row| row.get(0),
            )
            .ok()
        })
        .unwrap_or(0)
}

// â”€â”€â”€ inbox â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn upsert_inbox(
    root: &Path,
    thread_id: &str,
    account_id: &str,
    author: &str,
    text: &str,
    url: &str,
    kind: &str,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO inbox(thread_id, account_id, author, text, url, kind, status, received_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'unread', ?7)
             ON CONFLICT(thread_id) DO UPDATE SET
                author = excluded.author, text = excluded.text, url = excluded.url",
            params![thread_id, account_id, author, text, url, kind, now],
        );
    }
}

pub fn set_inbox_status(root: &Path, thread_id: &str, status: &str) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "UPDATE inbox SET status = ?2 WHERE thread_id = ?1",
            params![thread_id, status],
        );
    }
}

pub fn unread_count(root: &Path) -> i64 {
    open(root)
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM inbox WHERE status = 'unread'",
                [],
                |row| row.get(0),
            )
            .ok()
        })
        .unwrap_or(0)
}

/// (thread_id, author, text, url, kind, status) newest first.
pub fn inbox(root: &Path, limit: i64) -> Vec<(String, String, String, String, String, String)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT thread_id, author, text, url, kind, status FROM inbox
         ORDER BY received_unix DESC LIMIT ?1",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![limit], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
            row.get(5)?,
        ))
    }) {
        out.extend(rows.flatten());
    }
    out
}

// â”€â”€â”€ competitors â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn add_competitor(root: &Path, handle: &str, display_name: &str, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO competitors(handle, display_name, added_unix) VALUES (?1, ?2, ?3)
             ON CONFLICT(handle) DO UPDATE SET display_name = excluded.display_name",
            params![handle, display_name, now],
        );
    }
}

pub fn remove_competitor(root: &Path, handle: &str) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute("DELETE FROM competitors WHERE handle = ?1", params![handle]);
        let _ = conn.execute(
            "DELETE FROM competitor_metrics WHERE handle = ?1",
            params![handle],
        );
    }
}

pub fn competitors(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare("SELECT handle FROM competitors ORDER BY handle") else {
        return out;
    };
    if let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) {
        out.extend(rows.flatten());
    }
    out
}

pub fn snapshot_competitor(
    root: &Path,
    handle: &str,
    followers: i64,
    posts: i64,
    avg_likes: i64,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO competitor_metrics(handle, captured_unix, followers, posts, avg_likes)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![handle, now, followers, posts, avg_likes],
        );
        let _ = conn.execute(
            "UPDATE competitors SET last_synced_unix = ?2 WHERE handle = ?1",
            params![handle, now],
        );
    }
}

/// Follower change for a handle: (first, latest, samples).
pub fn competitor_growth(root: &Path, handle: &str) -> Option<(i64, i64, i64)> {
    let conn = open(root).ok()?;
    conn.query_row(
        "SELECT (SELECT followers FROM competitor_metrics WHERE handle = ?1 ORDER BY captured_unix LIMIT 1),
                (SELECT followers FROM competitor_metrics WHERE handle = ?1 ORDER BY captured_unix DESC LIMIT 1),
                (SELECT COUNT(*) FROM competitor_metrics WHERE handle = ?1)",
        params![handle],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
    .ok()
}

// â”€â”€â”€ published â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Record a post Jeremy published. One row per card, so a double receipt is
/// harmless.
pub fn record_published(
    root: &Path,
    card_id: &str,
    account_id: &str,
    text: &str,
    url: &str,
    source: &str,
    now: i64,
) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO published(card_id, account_id, text, url, source, published_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(card_id) DO UPDATE SET
                url = excluded.url, published_unix = excluded.published_unix",
            params![card_id, account_id, text, url, source, now],
        );
    }
}

/// (card_id, url, text, account_id) for everything published since `since_unix`.
pub fn published_since(root: &Path, since_unix: i64) -> Vec<(String, String, String, String)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT card_id, url, text, account_id FROM published
         WHERE published_unix >= ?1 ORDER BY published_unix DESC",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![since_unix], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    }) {
        out.extend(rows.flatten());
    }
    out
}

/// A tracked post's snapshot series: (unix, views, likes, reposts, replies),
/// oldest first.
pub fn metrics_for_card(
    root: &Path,
    card_id: &str,
) -> Vec<(i64, i64, i64, i64, i64)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT captured_unix, views, likes, reposts, replies FROM post_metrics
         WHERE card_id = ?1 ORDER BY captured_unix",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![card_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
        ))
    }) {
        out.extend(rows.flatten());
    }
    out
}

/// The newest tracked post's CSV text (tracker export shape), or `None`
/// when nothing has snapshots yet.
pub fn newest_tracker_csv(root: &Path) -> Option<(String, String)> {
    let conn = open(root).ok()?;
    let card_id: String = conn
        .query_row(
            "SELECT card_id FROM post_metrics ORDER BY captured_unix DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .ok()?;
    let Ok(mut stmt) = conn.prepare(
        "SELECT captured_unix, views, likes, reposts, replies FROM post_metrics
         WHERE card_id = ?1 ORDER BY captured_unix",
    ) else {
        return None;
    };
    let rows = stmt
        .query_map(params![card_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })
        .ok()?
        .flatten()
        .collect::<Vec<_>>();
    if rows.is_empty() {
        return None;
    }
    let lines: Vec<String> = rows
        .iter()
        .map(|(unix, views, likes, reposts, replies)| {
            format!("{unix},{views},{likes},0,{reposts},0,{replies}")
        })
        .collect();
    Some((
        card_id,
        format!(
            "timestamp,views,likes,bookmarks,reposts,quotes,replies\n{}\n",
            lines.join("\n")
        ),
    ))
}

/// Distinct local days with published activity, newest first.
pub fn published_days(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT DISTINCT date(published_unix, 'unixepoch', 'localtime') AS day
         FROM published ORDER BY day DESC",
    ) else {
        return out;
    };
    if let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) {
        out.extend(rows.flatten());
    }
    out
}

/// Posts still worth replying to: seen since `since_unix`, from the `posts`
/// table, as full `SourcePost`s so the existing ranking can score them.
pub fn recent_posts(
    root: &Path,
    since_unix: i64,
) -> Option<Vec<crate::trends_desk::domain::SourcePost>> {
    let conn = open(root).ok()?;
    let mut stmt = conn
        .prepare(
            "SELECT card_id, author, author_name, text, url, likes, reposts, replies, views, created_at
             FROM posts WHERE last_seen_unix >= ?1 ORDER BY last_seen_unix DESC LIMIT 200",
        )
        .ok()?;
    let rows = stmt
        .query_map(params![since_unix], |row| {
            let created: String = row.get(9)?;
            Ok(crate::trends_desk::domain::SourcePost {
                id: row.get(0)?,
                author: row.get(1)?,
                author_name: row.get(2)?,
                text: row.get(3)?,
                url: row.get(4)?,
                source_url: row.get::<_, String>(4)?,
                likes: row.get::<_, i64>(5)? as u64,
                reposts: row.get::<_, i64>(6)? as u64,
                replies: row.get::<_, i64>(7)? as u64,
                views: row.get::<_, i64>(8)? as u64,
                created_at: Some(created).filter(|value| !value.is_empty()),
                ..crate::trends_desk::domain::SourcePost::default()
            })
        })
        .ok()?;
    let mut out = Vec::new();
    for row in rows.flatten() {
        out.push(row);
    }
    Some(out)
}

/// (card_id, likes, reposts, replies, views) from the `posts` row for a card.
pub fn latest_counts(root: &Path, card_id: &str) -> Option<(String, i64, i64, i64, i64)> {
    let conn = open(root).ok()?;
    conn.query_row(
        "SELECT card_id, likes, reposts, replies, views FROM posts WHERE card_id = ?1",
        params![card_id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
            ))
        },
    )
    .ok()
}

// â”€â”€â”€ activity â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub fn log_activity(root: &Path, kind: &str, detail: &str, now: i64) {
    if let Ok(conn) = open(root) {
        let _ = conn.execute(
            "INSERT INTO activity(kind, detail, at_unix) VALUES (?1, ?2, ?3)",
            params![kind, detail, now],
        );
    }
}

/// (kind, detail, at_unix) newest first.
pub fn recent_activity(root: &Path, limit: i64) -> Vec<(String, String, i64)> {
    let mut out = Vec::new();
    let Ok(conn) = open(root) else {
        return out;
    };
    let Ok(mut stmt) =
        conn.prepare("SELECT kind, detail, at_unix FROM activity ORDER BY at_unix DESC LIMIT ?1")
    else {
        return out;
    };
    if let Ok(rows) = stmt.query_map(params![limit], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }) {
        out.extend(rows.flatten());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_exists(root: &Path, name: &str) -> bool {
        let conn = Connection::open(root.join("desk.db")).unwrap();
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![name],
            |row| row.get::<_, i64>(0),
        )
        .unwrap_or(0)
            == 1
    }

    #[test]
    fn schema_creates_every_termymc_table_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        ensure_schema(dir.path()).unwrap();
        ensure_schema(dir.path()).unwrap();
        for table in [
            "accounts",
            "scheduled_posts",
            "media",
            "post_metrics",
            "best_times",
            "hashtag_stats",
            "link_clicks",
            "inbox",
            "competitors",
            "competitor_metrics",
            "activity",
        ] {
            assert!(table_exists(dir.path(), table), "missing table {table}");
        }
        let conn = Connection::open(dir.path().join("desk.db")).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn published_round_trips_and_dedupes_by_card() {
        let dir = tempfile::tempdir().unwrap();
        record_published(
            dir.path(),
            "1",
            "me",
            "hello",
            "https://x.com/i/status/1",
            "studio",
            1_000,
        );
        record_published(
            dir.path(),
            "1",
            "me",
            "hello",
            "https://x.com/i/status/1",
            "studio",
            1_001,
        );
        let rows = published_since(dir.path(), 0);
        assert_eq!(rows.len(), 1, "one row per card, not per click");
        assert_eq!(rows[0].0, "1");
        assert_eq!(rows[0].1, "https://x.com/i/status/1");
    }

    /// A reply sent from a card is a real post: once recorded it must count
    /// toward the streak, and once its counts are read back (the fetch-back
    /// saves it into `posts`) the capture turns that into views and likes.
    /// This is the brief() path with a real database — it had no coverage.
    #[test]
    fn a_recorded_reply_counts_toward_the_brief() {
        use crate::trends_desk::db;
        use crate::trends_desk::domain::SourcePost;

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let now = 1_796_020_800; // 2026-11-30 local Chicago, per day_key test.
        let today = crate::trends_desk::ignition::day_key(now);
        let yesterday = crate::trends_desk::ignition::previous_day(&today);

        // The send path records with OUR status id, extracted from the link
        // OpenCLI returned.
        let yesterday_unix = now - 86_400;
        record_published(
            root,
            "1110000000000000001",
            "@me",
            "great point",
            "https://x.com/me/status/1110000000000000001",
            "reply",
            yesterday_unix,
        );
        record_published(
            root,
            "2220000000000000002",
            "@me",
            "same",
            "https://x.com/me/status/2220000000000000002",
            "reply",
            now,
        );

        // Recording alone is already enough for the streak.
        let brief = crate::trends_desk::ignition::brief(root, now);
        assert_eq!(
            brief.streak_days, 2,
            "yesterday + today, from replies: got {}",
            brief.streak_days
        );
        assert!(
            brief.did_it_work.yesterday.is_none(),
            "no counts read back yet"
        );

        // The fetch-back saves our replies into posts with real counts, the
        // way the thread read does.
        let own = SourcePost {
            id: "1110000000000000001".into(),
            author: "me".into(),
            text: "great point".into(),
            url: "https://x.com/me/status/1110000000000000001".into(),
            likes: 12,
            views: 340,
            replies: 1,
            ..SourcePost::default()
        };
        db::save_posts(root, &[own], yesterday_unix);

        let captured = crate::trends_desk::ignition::capture(root, now);
        assert_eq!(
            captured, 1,
            "only the reply with read-back counts snapshots"
        );

        let brief = crate::trends_desk::ignition::brief(root, now);
        // Metrics count on the day they were captured: the fetch-back ran
        // today, so yesterday's reply shows on today's bar.
        let today_bar = &brief.did_it_work.series[13];
        assert_eq!(today_bar.day, today);
        assert_eq!(today_bar.views, 340);
        assert_eq!(today_bar.likes, 12);
        assert_eq!(today_bar.posts, 1);
        assert!(
            brief.did_it_work.yesterday.is_none(),
            "no capture ran yesterday"
        );
        assert_eq!(brief.did_it_work.series[12].day, yesterday);
        assert_eq!(brief.did_it_work.series[12].views, 0);
    }

    /// An empty desk must still hand back a usable brief: 14 zero bars, no
    /// streak, and no invented history.
    #[test]
    fn an_empty_desk_still_produces_a_valid_brief() {
        let dir = tempfile::tempdir().unwrap();
        let now = 1_796_020_800;
        let brief = crate::trends_desk::ignition::brief(dir.path(), now);
        assert_eq!(brief.streak_days, 0);
        assert!(brief.did_it_work.yesterday.is_none());
        assert_eq!(brief.did_it_work.series.len(), 14);
        assert!(brief.did_it_work.series.iter().all(|day| day.views == 0));
        assert_eq!(
            brief.did_it_work.window_7, None,
            "no fake trend without history"
        );
    }

    #[test]
    fn published_days_are_distinct_local_dates() {
        let dir = tempfile::tempdir().unwrap();
        record_published(dir.path(), "1", "me", "a", "u1", "studio", 1_700_000_000);
        record_published(dir.path(), "2", "me", "b", "u2", "studio", 1_700_000_100);
        record_published(dir.path(), "3", "me", "c", "u3", "studio", 1_699_900_000);
        let days = published_days(dir.path());
        assert_eq!(days.len(), 2, "two local days: {days:?}");
        assert!(days[0] > days[1], "newest first");
    }

    #[test]
    fn latest_counts_reads_the_posts_row() {
        let dir = tempfile::tempdir().unwrap();
        crate::trends_desk::db::save_posts(
            dir.path(),
            &[crate::trends_desk::domain::SourcePost {
                id: "42".into(),
                author: "ada".into(),
                text: "hi".into(),
                url: "https://x.com/ada/status/42".into(),
                likes: 7,
                reposts: 2,
                replies: 3,
                views: 900,
                ..crate::trends_desk::domain::SourcePost::default()
            }],
            5,
        );
        let got = latest_counts(dir.path(), "42").expect("counts");
        assert_eq!((got.1, got.2, got.3, got.4), (7, 2, 3, 900));
        assert!(latest_counts(dir.path(), "missing").is_none());
    }

    #[test]
    fn accounts_default_and_switch() {
        let dir = tempfile::tempdir().unwrap();
        let now = 1_000;
        upsert_account(dir.path(), "jasper_black", "Jasper", 120, 40, 9, now);
        upsert_account(dir.path(), "second", "Second", 5, 1, 2, now);
        assert_eq!(default_account(dir.path()).as_deref(), Some("jasper_black"));
        set_default_account(dir.path(), "second");
        assert_eq!(default_account(dir.path()).as_deref(), Some("second"));
        assert_eq!(accounts(dir.path()).len(), 2);
        // Upserting again keeps two rows, not three.
        upsert_account(dir.path(), "jasper_black", "Jasper", 140, 41, 10, now + 5);
        let rows = accounts(dir.path());
        assert_eq!(rows.len(), 2);
        let jasper = rows
            .iter()
            .find(|row| row.0 == "jasper_black")
            .expect("jasper row");
        assert_eq!(jasper.2, 140);
    }

    #[test]
    fn scheduling_queue_fires_only_when_due() {
        let dir = tempfile::tempdir().unwrap();
        let now = 10_000;
        let soon = queue_post(dir.path(), "me", "first", now + 60, now);
        let later = queue_post(dir.path(), "me", "second", now + 600, now);
        assert!(soon > 0 && later > 0);
        assert_eq!(queue_len(dir.path()), 2);
        assert!(due_posts(dir.path(), now).is_empty());
        let due = due_posts(dir.path(), now + 120);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].text, "first");
        mark_scheduled(
            dir.path(),
            soon,
            "published",
            "https://x.com/i/status/1",
            "",
            now + 120,
        );
        assert_eq!(queue_len(dir.path()), 1);
        assert!(due_posts(dir.path(), now + 120).is_empty());
        let up = upcoming(dir.path(), now, 10);
        assert_eq!(up.len(), 1);
        assert_eq!(up[0].text, "second");
        reschedule(dir.path(), later, now + 60);
        assert_eq!(due_posts(dir.path(), now + 120).len(), 1);
        cancel_scheduled(dir.path(), later);
        assert_eq!(queue_len(dir.path()), 0);
    }

    #[test]
    fn metrics_append_and_report_growth() {
        let dir = tempfile::tempdir().unwrap();
        snapshot_metrics(dir.path(), "9", "me", 10, 1, 2, 100, 0, 0, 1_000);
        snapshot_metrics(dir.path(), "9", "me", 40, 3, 5, 900, 2, 1, 2_000);
        let (first, latest, samples) = metric_growth(dir.path(), "9").expect("growth");
        assert_eq!((first, latest, samples), (100, 900, 2));
        let daily = daily_metrics(dir.path(), 0);
        assert_eq!(daily.len(), 1);
        assert_eq!(daily[0].1, 1, "one distinct post that day");
        assert_eq!(daily[0].5, 1_000, "views summed");
    }

    #[test]
    fn best_times_and_hashtags_rank() {
        let dir = tempfile::tempdir().unwrap();
        replace_best_times(dir.path(), "me", &[(2, 9, 500), (2, 17, 900)], 1);
        let times = best_times(dir.path(), "me", 5);
        assert_eq!(times[0], (2, 17, 900));
        let tags = hashtags_in("ship it #AI and #build #AI");
        assert_eq!(tags, vec!["#ai", "#build"]);
        record_hashtags(dir.path(), &tags, 100, 1_000, 5);
        record_hashtags(dir.path(), &tags, 300, 3_000, 6);
        let top = top_hashtags(dir.path(), 5);
        assert!(
            top.iter()
                .any(|(tag, uses, avg)| tag == "#ai" && *uses == 2 && *avg == 200)
        );
    }

    #[test]
    fn inbox_competitors_links_and_activity() {
        let dir = tempfile::tempdir().unwrap();
        upsert_inbox(
            dir.path(),
            "t1",
            "me",
            "ada",
            "hi",
            "https://x.com/ada/status/t1",
            "mention",
            10,
        );
        assert_eq!(unread_count(dir.path()), 1);
        set_inbox_status(dir.path(), "t1", "read");
        assert_eq!(unread_count(dir.path()), 0);
        assert_eq!(inbox(dir.path(), 5).len(), 1);

        add_competitor(dir.path(), "rival", "Rival", 1);
        snapshot_competitor(dir.path(), "rival", 1_000, 50, 20, 10);
        snapshot_competitor(dir.path(), "rival", 1_500, 60, 25, 20);
        assert_eq!(
            competitor_growth(dir.path(), "rival"),
            Some((1_000, 1_500, 2))
        );
        assert_eq!(competitors(dir.path()), vec!["rival".to_string()]);
        remove_competitor(dir.path(), "rival");
        assert!(competitors(dir.path()).is_empty());

        record_click(dir.path(), "https://example.com/x", "x", "launch", 5);
        assert_eq!(clicks_for(dir.path(), "https://example.com/x"), 1);

        log_activity(dir.path(), "post", "published a thread", 7);
        assert_eq!(recent_activity(dir.path(), 5).len(), 1);
    }
}
