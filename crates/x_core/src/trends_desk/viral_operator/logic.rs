use super::*;

pub(super) fn clean(text: &str) -> Result<String, String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        Err("Type something first.".into())
    } else {
        Ok(text)
    }
}

pub(super) fn pad_slots(slots: &mut Vec<String>, len: usize) {
    slots.resize(len, String::new());
    slots.truncate(len);
}

/// Digits only, with commas or underscores allowed. `12k` and `about 10` are
/// rejected so a shorthand never becomes a precise count.
pub fn parse_count(text: &str) -> Option<u64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let digits: String = trimmed
        .chars()
        .filter(|ch| *ch != ',' && *ch != '_')
        .collect();
    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

pub fn image_brief_words(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn image_brief_ok(text: &str) -> bool {
    let words = image_brief_words(text);
    (1..=IMAGE_WORD_CAP).contains(&words)
}

/// A concrete http(s) link. This checks the shape, not that the page exists.
pub fn is_real_link(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.len() > 300
        || trimmed
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return false;
    }
    let Some(rest) = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && host.chars().any(|ch| ch.is_ascii_alphanumeric())
}

pub(super) fn link_account(url: &str) -> String {
    let rest = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let mut parts = rest.split(['/', '?', '#']);
    let host = parts.next().unwrap_or("").trim_start_matches("www.");
    let first = parts.next().unwrap_or("").trim_start_matches('@');
    const GENERIC: &[&str] = &[
        "watch", "shorts", "status", "p", "post", "posts", "video", "reel", "reels", "i",
    ];
    if !first.is_empty()
        && !GENERIC.contains(&first)
        && !first.chars().all(|ch| ch.is_ascii_digit())
    {
        return first.to_string();
    }
    host.to_string()
}

pub fn read_outlier(outlier: &Outlier) -> OutlierRead {
    let post = outlier.post_count.as_ref().and_then(Figure::as_measured);
    let usual = outlier.account_usual.as_ref().and_then(Figure::as_measured);
    match (post, usual) {
        (None, _) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "No measured post number. Not flagged.".into(),
        },
        (_, None) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "No measured account average. Not flagged.".into(),
        },
        (_, Some(0)) => OutlierRead {
            multiple: None,
            flagged: false,
            reason: "Account average is 0, so there is no baseline. Not flagged.".into(),
        },
        (Some(post), Some(usual)) => {
            let multiple = post as f64 / usual as f64;
            let flagged = multiple >= OUTLIER_MULTIPLE;
            let reason = if flagged {
                format!("{multiple:.1}x this account's usual. Flagged.")
            } else {
                format!(
                    "{multiple:.1}x this account's usual. Needs {OUTLIER_MULTIPLE:.0}x to flag."
                )
            };
            OutlierRead {
                multiple: Some(multiple),
                flagged,
                reason,
            }
        }
    }
}

pub fn group_topics(outliers: &[Outlier]) -> Vec<TopicGroup> {
    let mut groups: Vec<TopicGroup> = Vec::new();
    for outlier in outliers {
        if !read_outlier(outlier).flagged {
            continue;
        }
        let topic = outlier
            .topic
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if topic.is_empty() {
            continue;
        }
        if let Some(group) = groups
            .iter_mut()
            .find(|group| group.topic.eq_ignore_ascii_case(&topic))
        {
            group.count += 1;
            if !outlier.url.is_empty() {
                group.urls.push(outlier.url.clone());
            }
        } else {
            groups.push(TopicGroup {
                topic,
                count: 1,
                urls: if outlier.url.is_empty() {
                    Vec::new()
                } else {
                    vec![outlier.url.clone()]
                },
            });
        }
    }
    groups
}

pub fn format_gaps(channels: &[Channel]) -> Vec<FormatKind> {
    let primaries: Vec<&Channel> = channels.iter().filter(|channel| channel.primary).collect();
    if primaries.is_empty() {
        return Vec::new();
    }
    FormatKind::ALL
        .into_iter()
        .filter(|kind| {
            !primaries
                .iter()
                .any(|channel| channel.formats.contains(kind))
        })
        .collect()
}

pub(super) fn parse_ymd(day: &str) -> Option<(i32, u32, u32)> {
    let mut parts = day.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day_num = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    if day_num == 0 || day_num > days_in_month(year, month) {
        return None;
    }
    Some((year, month, day_num))
}

pub(super) fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 30,
    }
}

pub(super) fn next_day(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let (year, month, day_num) = if day_num < days_in_month(year, month) {
        (year, month, day_num + 1)
    } else if month < 12 {
        (year, month + 1, 1)
    } else {
        (year + 1, 1, 1)
    };
    format!("{year:04}-{month:02}-{day_num:02}")
}

pub(super) fn prev_day(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let (year, month, day_num) = if day_num > 1 {
        (year, month, day_num - 1)
    } else if month > 1 {
        let prev = month - 1;
        (year, prev, days_in_month(year, prev))
    } else {
        (year - 1, 12, 31)
    };
    format!("{year:04}-{month:02}-{day_num:02}")
}

pub(super) fn add_days(day: &str, delta: i32) -> String {
    if delta == 0 || parse_ymd(day).is_none() {
        return day.to_string();
    }
    let mut cursor = day.to_string();
    let step = delta.signum();
    let mut left = delta.abs();
    while left > 0 {
        let next = if step > 0 {
            next_day(&cursor)
        } else {
            prev_day(&cursor)
        };
        if next == cursor {
            break;
        }
        cursor = next;
        left -= 1;
    }
    cursor
}

/// Sakamoto's method. 0 is Sunday.
pub(super) fn weekday(year: i32, month: u32, day: u32) -> Option<u8> {
    let table = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = year;
    if month < 3 {
        year -= 1;
    }
    let index = usize::try_from(month.checked_sub(1)?).ok()?;
    let mark = *table.get(index)?;
    let dow = (year + year / 4 - year / 100 + year / 400 + mark + day as i32).rem_euclid(7);
    u8::try_from(dow).ok()
}

pub fn is_sunday(day: &str) -> bool {
    parse_ymd(day)
        .and_then(|(year, month, day_num)| weekday(year, month, day_num))
        .is_some_and(|dow| dow == 0)
}

pub fn week_ending_sunday(day: &str) -> String {
    let Some((year, month, day_num)) = parse_ymd(day) else {
        return day.to_string();
    };
    let Some(dow) = weekday(year, month, day_num) else {
        return day.to_string();
    };
    let ahead = (7 - i32::from(dow)) % 7;
    add_days(day, ahead)
}

/// Layout for the operator screen. 3440 (21:9) gets three columns. Narrower
/// widths drop the side columns instead of squeezing the work.
pub fn operator_columns(width: f32) -> usize {
    if width >= 3000.0 {
        3
    } else if width >= 1400.0 {
        2
    } else {
        1
    }
}

pub fn review_from_days(days: &[DayReading], best_hour: Option<u8>, today: &str) -> MeasuredWeek {
    let best_hour = best_hour.filter(|hour| *hour < 24);
    let window: Vec<&DayReading> = days
        .iter()
        .rev()
        .take(7)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if window.is_empty() {
        let mut unread = MeasuredWeek::unread(today);
        unread.best_hour = best_hour;
        return unread;
    }
    let posts = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.posts));
    let views = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.views));
    let likes = window
        .iter()
        .fold(0u64, |sum, day| sum.saturating_add(day.likes));
    let days_read = window.len() as u32;
    let avg = views as f64 / f64::from(days_read);
    let latest = window.last().copied();
    let latest_views = latest.map(|day| day.views);
    let latest_vs_avg_pct = if avg > 0.0 {
        latest_views.map(|views| (views as f64 - avg) / avg * 100.0)
    } else {
        None
    };
    // max_by_key keeps the last tie, and the window is oldest-first, so a tie
    // names the later day.
    let best = window.iter().max_by_key(|day| day.views);
    let (best_day, best_day_views) = match best {
        Some(day) if day.views > 0 => (Some(day.day.clone()), Some(day.views)),
        _ => (None, None),
    };
    MeasuredWeek {
        read_on: today.to_string(),
        week_ending: week_ending_sunday(today),
        days_read,
        posts,
        views,
        likes,
        daily_avg_views: Some(avg),
        latest_vs_avg_pct,
        latest_views,
        best_day,
        best_day_views,
        best_hour,
    }
}

pub fn measured_summary(week: &MeasuredWeek) -> Vec<String> {
    if week.days_read == 0 {
        return vec!["No reading yet.".into()];
    }
    let mut lines = vec![format!(
        "{} days on file ending {}. {} posts, {} views, {} likes.",
        week.days_read, week.week_ending, week.posts, week.views, week.likes
    )];
    match week.daily_avg_views {
        None => lines.push("Daily average: no reading yet.".into()),
        Some(avg) if avg <= 0.0 => lines.push("Daily average is 0. Nothing to compare.".into()),
        Some(avg) => {
            lines.push(format!("Daily average {avg:.0} views."));
            match week.latest_vs_avg_pct {
                Some(pct) => lines.push(format!(
                    "Latest day {} views vs that average: {pct:+.0}%.",
                    week.latest_views.unwrap_or(0)
                )),
                None => lines.push("Latest day has no comparison.".into()),
            }
        }
    }
    match (&week.best_day, week.best_day_views) {
        (Some(day), Some(views)) if views > 0 => {
            lines.push(format!("Best day {day}: {views} views."));
        }
        _ => lines.push("Best day: no day with views yet.".into()),
    }
    match week.best_hour {
        Some(hour) => lines.push(format!("Best hour {hour}:00, from the measured desk.")),
        None => lines.push("Best hour: no reading yet.".into()),
    }
    lines
}

pub fn guess_summary(review: &WeeklyReview) -> Vec<String> {
    let mut lines = Vec::new();
    if review.winning_topic.trim().is_empty() {
        lines.push("Winning topic: your call, not measured yet.".into());
    } else {
        lines.push(format!(
            "Winning topic (your call): {}.",
            review.winning_topic.trim()
        ));
    }
    if review.guesses.is_empty() {
        lines.push("No guesses written.".into());
    } else {
        lines.push("Guesses:".into());
        for guess in &review.guesses {
            lines.push(format!("- {guess}"));
        }
    }
    if review.versions.is_empty() {
        lines.push("No draft versions yet.".into());
    } else {
        lines.push("Draft versions (not results):".into());
        for (index, version) in review.versions.iter().enumerate() {
            lines.push(format!("{}. {version}", index + 1));
        }
    }
    lines
}

pub fn measured_headline(board: &OperatorBoard) -> String {
    match board.latest_review() {
        Some(review) => measured_summary(&review.measured)
            .into_iter()
            .next()
            .unwrap_or_else(|| "No reading yet.".into()),
        None => "Measured week: no reading yet.".into(),
    }
}

pub fn guess_headline(board: &OperatorBoard) -> String {
    match board.latest_review() {
        None => "Guesses: none.".into(),
        Some(review)
            if review.guesses.is_empty()
                && review.versions.is_empty()
                && review.winning_topic.trim().is_empty() =>
        {
            "Guesses: none.".into()
        }
        Some(review) => format!(
            "Guesses: {} written, {} draft versions.",
            review.guesses.len(),
            review.versions.len()
        ),
    }
}

pub(super) fn blank_version(what: &str) -> String {
    format!("The {what} is empty. Write it in your words. This line stays blank until you do.")
}

pub(super) fn join_parts(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Five drafts built only from words already on the package. The generator
/// adds no counts and no claims.
pub fn draft_winner_versions(package: &Package, topic: &str) -> Vec<String> {
    let topic = topic.trim();
    let promise = package.promise.trim();
    let cta = package.cta.trim();
    let title = |index: usize| {
        package
            .titles
            .get(index)
            .map(String::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let hook = |index: usize| {
        package
            .hooks
            .get(index)
            .map(String::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let first = match title(0) {
        Some(text) => join_parts(&[text, promise]),
        None => blank_version("first title"),
    };
    let second = hook(0).map_or_else(|| blank_version("first hook"), str::to_string);
    let third = hook(1).map_or_else(|| blank_version("second hook"), str::to_string);
    let fourth = match hook(2) {
        Some(text) => join_parts(&[text, cta]),
        None => blank_version("third hook"),
    };
    let fifth = match title(4).or_else(|| title(1)) {
        Some(text) => join_parts(&[text, promise]),
        None if !topic.is_empty() => format!("Step by step: {topic}"),
        None => blank_version("fifth title"),
    };
    vec![first, second, third, fourth, fifth]
}

pub fn studio_seed(angle: &Angle, package: Option<&Package>) -> String {
    if let Some(package) = package {
        let mut lines = Vec::new();
        if let Some(hook) = package.hooks.iter().find(|hook| !hook.trim().is_empty()) {
            lines.push(hook.trim().to_string());
        } else if let Some(title) = package.titles.iter().find(|title| !title.trim().is_empty()) {
            lines.push(title.trim().to_string());
        }
        if !package.promise.trim().is_empty() {
            lines.push(package.promise.trim().to_string());
        }
        if !package.cta.trim().is_empty() {
            lines.push(package.cta.trim().to_string());
        }
        if !lines.is_empty() {
            return lines.join("\n");
        }
    }
    let subject = if angle.topic.trim().is_empty() {
        angle.only_i.trim()
    } else {
        angle.topic.trim()
    };
    if subject.is_empty() {
        String::new()
    } else {
        format!("{}: {subject}", angle.shape.label())
    }
}

const WASTE_PHRASES: &[&str] = &[
    "in this thread i will",
    "let me explain",
    "without further ado",
    "as an ai",
    "here's the thing",
    "buckle up",
];

const SOUND_PHRASES: &[&str] = &[
    "sound on",
    "unmute",
    "turn on audio",
    "listen to this",
    "with sound",
];

/// A local read of a draft. It does not tick the person's checklist.
pub fn presentation_read(text: &str) -> PresentationRead {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return PresentationRead {
            easy: false,
            no_waste: false,
            mobile: false,
            scrolling: false,
            sound_off: false,
        };
    }
    let lower = trimmed.to_lowercase();
    let lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let longest = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let words = trimmed.split_whitespace().count();
    PresentationRead {
        easy: words > 0 && words <= 80 && (lines.len() >= 2 || words <= 35),
        no_waste: !WASTE_PHRASES.iter().any(|phrase| lower.contains(phrase)),
        mobile: longest <= 80,
        scrolling: longest <= 90 && (lines.len() >= 2 || words <= 40),
        sound_off: !SOUND_PHRASES.iter().any(|phrase| lower.contains(phrase)),
    }
}

pub fn equation_factors(board: &OperatorBoard) -> EquationFactors {
    let primaries = board.primary_count();
    EquationFactors {
        channel: (1..=PRIMARY_CAP).contains(&primaries),
        outlier: board
            .outliers
            .iter()
            .any(|outlier| read_outlier(outlier).flagged && !outlier.topic.trim().is_empty()),
        timing: board
            .latest_review()
            .and_then(|review| review.measured.best_hour)
            .is_some(),
        packaging: board.packages.iter().any(Package::is_ready),
    }
}

pub fn step_ready(board: &OperatorBoard, step: u8) -> bool {
    match step {
        1 => {
            let primaries = board.primary_count();
            (1..=PRIMARY_CAP).contains(&primaries)
                && !board.profile.niche.trim().is_empty()
                && !board.profile.audience.trim().is_empty()
        }
        2 => board.hand_run,
        3 => !board.angles.is_empty(),
        4 => board.packages.iter().any(Package::is_ready),
        5 => board
            .packages
            .iter()
            .any(|package| package.presentation.ready()),
        6 => board.team_checked,
        7 => board
            .latest_review()
            .is_some_and(|review| review.measured.days_read > 0),
        _ => false,
    }
}

pub fn next_action(board: &OperatorBoard) -> NextAction {
    if board.profile.niche.trim().is_empty() || board.profile.audience.trim().is_empty() {
        return NextAction {
            step: 1,
            line: "Start here: your niche, your offer, and the one person you write for.".into(),
        };
    }
    if board.watchlist.len() < WATCHLIST_TARGET {
        return NextAction {
            step: 2,
            line: format!(
                "Add accounts to watch ({}/{}).",
                board.watchlist.len(),
                WATCHLIST_TARGET
            ),
        };
    }
    let primaries = board.primary_count();
    if primaries == 0 {
        return NextAction {
            step: 1,
            line: "Pick 1 or 2 primary channels. The rest can wait.".into(),
        };
    }
    if primaries > PRIMARY_CAP {
        return NextAction {
            step: 1,
            line: "More than 2 channels are marked primary. Unmark until 1 or 2 remain.".into(),
        };
    }
    if !board.hand_run {
        return NextAction {
            step: 2,
            line: "Run channels and outliers once by hand, then mark that hand run done.".into(),
        };
    }
    if !board.weekly_ok {
        return NextAction {
            step: 7,
            line: "Say OK to the Sunday check. It stays a button. Nothing posts.".into(),
        };
    }
    if board.angles.is_empty() {
        return NextAction {
            step: 3,
            line: "Write the angle only you can take, and pick its funnel job.".into(),
        };
    }
    if !board.packages.iter().any(Package::is_ready) {
        return NextAction {
            step: 4,
            line: "Package one idea: 5 titles, 3 hooks, a promise, a CTA, and at least 2 triggers."
                .into(),
        };
    }
    if !board
        .packages
        .iter()
        .any(|package| package.presentation.ready())
    {
        return NextAction {
            step: 5,
            line: "Check the draft: easy to follow, no filler, phone, scrolling, sound off.".into(),
        };
    }
    NextAction {
        step: 7,
        line: "Sunday: read the measured week, name the winner, draft 5 new versions.".into(),
    }
}

pub fn hand_run_block(board: &OperatorBoard) -> Option<&'static str> {
    if board.profile.niche.trim().is_empty() || board.profile.audience.trim().is_empty() {
        return Some("Add your niche and the one person this is for.");
    }
    if board.watchlist.len() < WATCHLIST_TARGET {
        return Some("Add 10 accounts to watch before marking the hand run.");
    }
    let primaries = board.primary_count();
    if !(1..=PRIMARY_CAP).contains(&primaries) {
        return Some("Pick 1 or 2 primary channels.");
    }
    None
}
