//! Viral Equation Operator.
//!
//! `right channel x outlier topic + timing x excellent packaging = viral content`.
//!
//! The desk researches, plans, and drafts. The person using it adds the
//! opinion, the story, and the final say. This module never posts, replies,
//! likes, follows, or sends a DM. A number is either measured or it is not
//! used. Guesses live in their own list and never become a flag, an average,
//! or a percent.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const OPERATOR_FILE: &str = "viral_operator.json";

/// The framework's rule of thumb. It is not a number read from an account.
pub const ROI_RULE: &str =
    "Framework rule, not a measured number: 1 or 2 channels carry about 80% of the return.";

pub const EQUATION: &str =
    "right channel x outlier topic + timing x excellent packaging = viral content";

pub const APPROVAL_LINE: &str =
    "Draft only. Nothing here posts, replies, DMs, likes, or follows. You hold the final say.";

pub const SCALE_NOTE: &str = "When you scale, split the work by media type first, then by channel.";

/// Nothing in this module publishes. Callers that need a post go through the
/// existing confirm path in Write, and only after a person asks.
pub const DRAFT_ONLY: bool = true;

pub const OUTLIER_MULTIPLE: f64 = 3.0;
pub const WATCHLIST_TARGET: usize = 10;
pub const PRIMARY_CAP: usize = 2;
pub const CHANNEL_CAP: usize = 8;
pub const WATCH_CAP: usize = 40;
pub const OUTLIER_CAP: usize = 100;
pub const ANGLE_CAP: usize = 30;
pub const TITLE_SLOTS: usize = 5;
pub const HOOK_SLOTS: usize = 3;
pub const IMAGE_WORD_CAP: usize = 5;
pub const TRIGGER_STACK_MIN: usize = 2;
pub const WINNER_VERSIONS: usize = 5;
pub const REVIEW_CAP: usize = 12;

pub const TRIGGER_KEYS: &[(&str, &str)] = &[
    ("novelty", "Novelty"),
    ("self_interest", "Self-interest"),
    ("emotion", "Emotion"),
    ("proof_value", "Proof / value"),
    ("entertainment", "Entertainment"),
];

pub const PRESENTATION_KEYS: &[(&str, &str)] = &[
    ("easy", "Easy to follow"),
    ("no_waste", "Nothing extra"),
    ("mobile", "Built for a phone"),
    ("scrolling", "Works while scrolling"),
    ("sound_off", "Works with the sound off"),
];

pub const CHANNEL_PRESETS: &[(&str, ChannelRole)] = &[
    ("X", ChannelRole::RentedReach),
    ("YouTube", ChannelRole::OwnedTrust),
    ("TikTok", ChannelRole::RentedReach),
    ("Reels", ChannelRole::RentedReach),
    ("Reddit", ChannelRole::RentedReach),
    ("Newsletter", ChannelRole::OwnedTrust),
    ("Blog", ChannelRole::OwnedTrust),
    ("Email", ChannelRole::OwnedTrust),
];

pub const WATCH_PLATFORMS: &[&str] = &["X", "YouTube", "TikTok", "Reddit", "Newsletter"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepInfo {
    pub index: u8,
    pub title: &'static str,
    pub detail: &'static str,
}

pub const STEPS: &[StepInfo] = &[
    StepInfo {
        index: 1,
        title: "Channels",
        detail: "Pick 1 or 2. Map short and long, video and written. Label rented or owned.",
    },
    StepInfo {
        index: 2,
        title: "Outliers",
        detail: "Watch 10 accounts. Flag a post only at 3x that account's usual, with a real link and real numbers.",
    },
    StepInfo {
        index: 3,
        title: "Angles",
        detail: "What only you can say. Build in public or proof. TOF reach, MOF trust, or BOF convert.",
    },
    StepInfo {
        index: 4,
        title: "Packaging",
        detail: "5 titles, one image line of 5 words or fewer, 3 hooks, a promise, a CTA, and 2 or more triggers.",
    },
    StepInfo {
        index: 5,
        title: "Presentation",
        detail: "Easy to follow, no filler, a phone, scrolling, and the sound off.",
    },
    StepInfo {
        index: 6,
        title: "Team",
        detail: "Copy, editing taste, systems, and outlier research: learn or hire.",
    },
    StepInfo {
        index: 7,
        title: "Sunday",
        detail: "Measured posts against the 7-day average. Then 5 new drafts of the winner. Guesses stay separate.",
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    #[default]
    Writing,
    Talking,
    OnCamera,
}

impl Strength {
    pub fn label(self) -> &'static str {
        match self {
            Self::Writing => "Writing",
            Self::Talking => "Talking",
            Self::OnCamera => "On camera",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Writing => Self::Talking,
            Self::Talking => Self::OnCamera,
            Self::OnCamera => Self::Writing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TeamMode {
    #[default]
    Solo,
    Team,
}

impl TeamMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Solo => "Solo",
            Self::Team => "Team",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Solo => Self::Team,
            Self::Team => Self::Solo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelRole {
    RentedReach,
    OwnedTrust,
}

impl ChannelRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::RentedReach => "Rented for reach",
            Self::OwnedTrust => "Owned for trust",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::RentedReach => Self::OwnedTrust,
            Self::OwnedTrust => Self::RentedReach,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatKind {
    ShortVideo,
    LongVideo,
    ShortWritten,
    LongWritten,
}

impl FormatKind {
    pub const ALL: [Self; 4] = [
        Self::ShortVideo,
        Self::LongVideo,
        Self::ShortWritten,
        Self::LongWritten,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ShortVideo => "short video",
            Self::LongVideo => "long video",
            Self::ShortWritten => "short written",
            Self::LongWritten => "long written",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FunnelJob {
    #[default]
    TofReach,
    MofTrust,
    BofConvert,
}

impl FunnelJob {
    pub fn label(self) -> &'static str {
        match self {
            Self::TofReach => "TOF reach",
            Self::MofTrust => "MOF trust",
            Self::BofConvert => "BOF convert",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::TofReach => Self::MofTrust,
            Self::MofTrust => Self::BofConvert,
            Self::BofConvert => Self::TofReach,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProofMode {
    #[default]
    BuildInPublic,
    Proof,
}

impl ProofMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::BuildInPublic => "Build in public",
            Self::Proof => "Proof",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::BuildInPublic => Self::Proof,
            Self::Proof => Self::BuildInPublic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AngleShape {
    #[default]
    HowTo,
    BeginnerGuide,
    StepByStep,
    Other,
}

impl AngleShape {
    pub fn label(self) -> &'static str {
        match self {
            Self::HowTo => "How-to",
            Self::BeginnerGuide => "Beginner guide",
            Self::StepByStep => "Step by step",
            Self::Other => "Other",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::HowTo => Self::BeginnerGuide,
            Self::BeginnerGuide => Self::StepByStep,
            Self::StepByStep => Self::Other,
            Self::Other => Self::HowTo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    Copywriting,
    EditingTaste,
    SystemsThinking,
    OutlierResearch,
}

impl SkillKind {
    pub const ALL: [Self; 4] = [
        Self::Copywriting,
        Self::EditingTaste,
        Self::SystemsThinking,
        Self::OutlierResearch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Copywriting => "Copywriting",
            Self::EditingTaste => "Editing taste",
            Self::SystemsThinking => "Systems thinking",
            Self::OutlierResearch => "Outlier research",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SkillPlan {
    #[default]
    Learn,
    Hire,
    Covered,
}

impl SkillPlan {
    pub fn label(self) -> &'static str {
        match self {
            Self::Learn => "Learn",
            Self::Hire => "Hire",
            Self::Covered => "Covered",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Learn => Self::Hire,
            Self::Hire => Self::Covered,
            Self::Covered => Self::Learn,
        }
    }
}

/// A count that was read, or a count someone guessed. Only `Measured` may
/// drive a flag or an average.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureKind {
    Measured,
    Guess,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Figure {
    pub kind: FigureKind,
    pub value: u64,
    #[serde(default)]
    pub source: String,
}

impl Figure {
    pub fn measured(value: u64, source: &str) -> Self {
        Self {
            kind: FigureKind::Measured,
            value,
            source: source.to_string(),
        }
    }

    pub fn as_measured(&self) -> Option<u64> {
        match self.kind {
            FigureKind::Measured => Some(self.value),
            FigureKind::Guess => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub offer: String,
    /// One specific person, not a demographic.
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub strength: Strength,
    /// Empty until someone types a number of hours.
    #[serde(default)]
    pub hours_per_week: Option<u8>,
    #[serde(default)]
    pub team: TeamMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub platform: String,
    #[serde(default)]
    pub followers: Option<Figure>,
    pub role: ChannelRole,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub formats: Vec<FormatKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchAccount {
    pub handle: String,
    pub platform: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outlier {
    pub id: String,
    pub account: String,
    pub url: String,
    #[serde(default)]
    pub topic: String,
    /// What the post number counts: "views", "engagement", or "typed".
    #[serde(default)]
    pub metric: String,
    #[serde(default)]
    pub post_count: Option<Figure>,
    #[serde(default)]
    pub account_usual: Option<Figure>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutlierRead {
    pub multiple: Option<f64>,
    pub flagged: bool,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicGroup {
    pub topic: String,
    pub count: usize,
    pub urls: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Angle {
    pub id: String,
    pub topic: String,
    #[serde(default)]
    pub only_i: String,
    #[serde(default)]
    pub proof: ProofMode,
    #[serde(default)]
    pub funnel: FunnelJob,
    #[serde(default)]
    pub shape: AngleShape,
}

impl Angle {
    pub fn idea_line(&self, audience: &str) -> String {
        let who = if audience.trim().is_empty() {
            "the one person you write for"
        } else {
            audience.trim()
        };
        let subject = if self.topic.trim().is_empty() {
            self.only_i.trim()
        } else {
            self.topic.trim()
        };
        format!("{} for {who}: {subject}", self.shape.label())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triggers {
    #[serde(default)]
    pub novelty: bool,
    #[serde(default)]
    pub self_interest: bool,
    #[serde(default)]
    pub emotion: bool,
    #[serde(default)]
    pub proof_value: bool,
    #[serde(default)]
    pub entertainment: bool,
}

impl Triggers {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "novelty" => self.novelty,
            "self_interest" => self.self_interest,
            "emotion" => self.emotion,
            "proof_value" => self.proof_value,
            "entertainment" => self.entertainment,
            _ => false,
        }
    }

    pub fn toggle(&mut self, key: &str) {
        let slot = match key {
            "novelty" => &mut self.novelty,
            "self_interest" => &mut self.self_interest,
            "emotion" => &mut self.emotion,
            "proof_value" => &mut self.proof_value,
            "entertainment" => &mut self.entertainment,
            _ => return,
        };
        *slot = !*slot;
    }

    pub fn stacked(&self) -> usize {
        usize::from(self.novelty)
            + usize::from(self.self_interest)
            + usize::from(self.emotion)
            + usize::from(self.proof_value)
            + usize::from(self.entertainment)
    }

    pub fn ready(&self) -> bool {
        self.stacked() >= TRIGGER_STACK_MIN
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presentation {
    #[serde(default)]
    pub easy: bool,
    #[serde(default)]
    pub no_waste: bool,
    #[serde(default)]
    pub mobile: bool,
    #[serde(default)]
    pub scrolling: bool,
    #[serde(default)]
    pub sound_off: bool,
}

impl Presentation {
    pub fn get(&self, key: &str) -> bool {
        match key {
            "easy" => self.easy,
            "no_waste" => self.no_waste,
            "mobile" => self.mobile,
            "scrolling" => self.scrolling,
            "sound_off" => self.sound_off,
            _ => false,
        }
    }

    pub fn toggle(&mut self, key: &str) {
        let slot = match key {
            "easy" => &mut self.easy,
            "no_waste" => &mut self.no_waste,
            "mobile" => &mut self.mobile,
            "scrolling" => &mut self.scrolling,
            "sound_off" => &mut self.sound_off,
            _ => return,
        };
        *slot = !*slot;
    }

    pub fn ready(&self) -> bool {
        self.easy && self.no_waste && self.mobile && self.scrolling && self.sound_off
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub angle_id: String,
    #[serde(default)]
    pub titles: Vec<String>,
    #[serde(default)]
    pub image_brief: String,
    #[serde(default)]
    pub hooks: Vec<String>,
    #[serde(default)]
    pub promise: String,
    #[serde(default)]
    pub cta: String,
    #[serde(default)]
    pub triggers: Triggers,
    #[serde(default)]
    pub presentation: Presentation,
}

impl Package {
    pub fn is_ready(&self) -> bool {
        self.triggers.ready()
            && self.titles.iter().any(|title| !title.trim().is_empty())
            && self.hooks.iter().any(|hook| !hook.trim().is_empty())
            && image_brief_ok(&self.image_brief)
            && !self.promise.trim().is_empty()
            && !self.cta.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillRow {
    pub kind: SkillKind,
    #[serde(default)]
    pub plan: SkillPlan,
}

/// One day of counts that were actually read. Zeros are real quiet days.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayReading {
    pub day: String,
    pub posts: u64,
    pub views: u64,
    pub likes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuredWeek {
    pub read_on: String,
    pub week_ending: String,
    pub days_read: u32,
    pub posts: u64,
    pub views: u64,
    pub likes: u64,
    /// Mean daily views across the days on file. None when nothing was read.
    pub daily_avg_views: Option<f64>,
    /// Latest day against that average, in percent. None when there is no
    /// average to compare, including an average of 0.
    pub latest_vs_avg_pct: Option<f64>,
    #[serde(default)]
    pub latest_views: Option<u64>,
    #[serde(default)]
    pub best_day: Option<String>,
    #[serde(default)]
    pub best_day_views: Option<u64>,
    #[serde(default)]
    pub best_hour: Option<u8>,
}

impl MeasuredWeek {
    pub fn unread(today: &str) -> Self {
        Self {
            read_on: today.to_string(),
            week_ending: week_ending_sunday(today),
            days_read: 0,
            posts: 0,
            views: 0,
            likes: 0,
            daily_avg_views: None,
            latest_vs_avg_pct: None,
            latest_views: None,
            best_day: None,
            best_day_views: None,
            best_hour: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyReview {
    pub week_ending: String,
    pub measured: MeasuredWeek,
    #[serde(default)]
    pub guesses: Vec<String>,
    /// The person's pick. Not inferred from the measured days.
    #[serde(default)]
    pub winning_topic: String,
    #[serde(default)]
    pub winning_package_id: String,
    /// Drafts. Not results.
    #[serde(default)]
    pub versions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperatorBoard {
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub channels: Vec<Channel>,
    #[serde(default)]
    pub watchlist: Vec<WatchAccount>,
    #[serde(default)]
    pub outliers: Vec<Outlier>,
    #[serde(default)]
    pub angles: Vec<Angle>,
    #[serde(default)]
    pub packages: Vec<Package>,
    #[serde(default)]
    pub skills: Vec<SkillRow>,
    #[serde(default)]
    pub reviews: Vec<WeeklyReview>,
    /// Steps 1 and 2 were run once by hand.
    #[serde(default)]
    pub hand_run: bool,
    /// The person said the Sunday check can be a button they press.
    /// It still does not post, and it does not run on its own.
    #[serde(default)]
    pub weekly_ok: bool,
    /// The team row was looked at. Learn is a real answer, so the mark is
    /// the look, not a particular plan.
    #[serde(default)]
    pub team_checked: bool,
    #[serde(default)]
    seq: u64,
}

impl Default for OperatorBoard {
    fn default() -> Self {
        let mut board = Self {
            profile: Profile::default(),
            channels: Vec::new(),
            watchlist: Vec::new(),
            outliers: Vec::new(),
            angles: Vec::new(),
            packages: Vec::new(),
            skills: Vec::new(),
            reviews: Vec::new(),
            hand_run: false,
            weekly_ok: false,
            team_checked: false,
            seq: 0,
        };
        board.ensure_skills();
        board
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextAction {
    pub step: u8,
    pub line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquationFactors {
    pub channel: bool,
    pub outlier: bool,
    pub timing: bool,
    pub packaging: bool,
}

impl EquationFactors {
    pub fn line(self) -> String {
        fn mark(ok: bool) -> &'static str {
            if ok { "ready" } else { "open" }
        }
        format!(
            "Channel {} · outlier {} · timing {} · packaging {}",
            mark(self.channel),
            mark(self.outlier),
            mark(self.timing),
            mark(self.packaging)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultImport {
    pub author: String,
    pub url: String,
    pub views: u64,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImportReport {
    pub added: usize,
    pub skipped_link: usize,
    pub skipped_numbers: usize,
    pub skipped_duplicate: usize,
}

impl ImportReport {
    pub fn line(self) -> String {
        if self.added == 0
            && self.skipped_link == 0
            && self.skipped_numbers == 0
            && self.skipped_duplicate == 0
        {
            return "The swipe file is empty. Nothing was added.".into();
        }
        format!(
            "Added {} from the swipe file. Skipped {} with no real link, {} with no number, {} already listed. None are flagged until you type that account's usual number.",
            self.added, self.skipped_link, self.skipped_numbers, self.skipped_duplicate
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresentationRead {
    pub easy: bool,
    pub no_waste: bool,
    pub mobile: bool,
    pub scrolling: bool,
    pub sound_off: bool,
}

impl PresentationRead {
    pub fn line(self, empty: bool) -> String {
        if empty {
            return "Presentation: write the post, then read it on a phone with the sound off."
                .into();
        }
        fn mark(ok: bool, name: &str) -> String {
            if ok {
                format!("{name} ok")
            } else {
                format!("{name} needs a look")
            }
        }
        format!(
            "Presentation · {} · {} · {} · {} · {}",
            mark(self.easy, "easy"),
            mark(self.no_waste, "no waste"),
            mark(self.mobile, "phone"),
            mark(self.scrolling, "scrolling"),
            mark(self.sound_off, "sound off"),
        )
    }
}

mod logic;
use logic::*;
pub use logic::*;

impl OperatorBoard {
    fn next_id(&mut self, prefix: &str) -> String {
        self.seq = self.seq.saturating_add(1);
        format!("{prefix}{}", self.seq)
    }

    pub fn ensure_skills(&mut self) {
        let mut rows = Vec::with_capacity(SkillKind::ALL.len());
        for kind in SkillKind::ALL {
            let plan = self
                .skills
                .iter()
                .find(|row| row.kind == kind)
                .map_or(SkillPlan::default(), |row| row.plan);
            rows.push(SkillRow { kind, plan });
        }
        self.skills = rows;
    }

    pub fn normalize(&mut self) {
        if !self.hand_run {
            self.weekly_ok = false;
        }
        self.ensure_skills();
        for package in &mut self.packages {
            pad_slots(&mut package.titles, TITLE_SLOTS);
            pad_slots(&mut package.hooks, HOOK_SLOTS);
        }
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
    }

    pub fn primary_count(&self) -> usize {
        self.channels
            .iter()
            .filter(|channel| channel.primary)
            .count()
    }

    pub fn flagged_count(&self) -> usize {
        self.outliers
            .iter()
            .filter(|outlier| read_outlier(outlier).flagged)
            .count()
    }

    pub fn latest_review(&self) -> Option<&WeeklyReview> {
        self.reviews.last()
    }

    pub fn set_hours_text(&mut self, text: &str) -> Result<(), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.profile.hours_per_week = None;
            return Ok(());
        }
        if !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            return Err("Hours need digits only, like 6. A blank field means no reading.".into());
        }
        let hours: u16 = trimmed
            .parse()
            .map_err(|_| "Hours need digits only.".to_string())?;
        if hours > 168 {
            return Err("Hours in a week stop at 168.".into());
        }
        self.profile.hours_per_week = Some(hours as u8);
        Ok(())
    }

    pub fn add_channel(&mut self, platform: &str) -> Result<usize, String> {
        let platform = clean(platform)?;
        if self.channels.len() >= CHANNEL_CAP {
            return Err("Eight channels is the list. Remove one first.".into());
        }
        let role = CHANNEL_PRESETS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&platform))
            .map_or(ChannelRole::RentedReach, |(_, role)| *role);
        let id = self.next_id("c");
        self.channels.push(Channel {
            id,
            name: platform.clone(),
            platform,
            followers: None,
            role,
            primary: false,
            formats: Vec::new(),
        });
        Ok(self.channels.len() - 1)
    }

    pub fn set_channel_name(&mut self, index: usize, name: &str) {
        if let Some(channel) = self.channels.get_mut(index) {
            channel.name = name.trim().to_string();
        }
    }

    pub fn set_followers_text(&mut self, index: usize, text: &str) -> Result<(), String> {
        let Some(channel) = self.channels.get_mut(index) else {
            return Err("That channel is gone.".into());
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            channel.followers = None;
            return Ok(());
        }
        let Some(value) = parse_count(trimmed) else {
            return Err("Followers need a full number, like 1200. No k, no guesses.".into());
        };
        channel.followers = Some(Figure::measured(value, "typed by you"));
        Ok(())
    }

    pub fn toggle_role(&mut self, index: usize) {
        if let Some(channel) = self.channels.get_mut(index) {
            channel.role = channel.role.cycle();
        }
    }

    pub fn toggle_format(&mut self, index: usize, kind: FormatKind) {
        let Some(channel) = self.channels.get_mut(index) else {
            return;
        };
        if let Some(pos) = channel.formats.iter().position(|item| *item == kind) {
            channel.formats.remove(pos);
        } else {
            channel.formats.push(kind);
        }
    }

    pub fn set_primary(&mut self, index: usize, on: bool) -> Result<(), String> {
        if self.channels.get(index).is_none() {
            return Err("That channel is gone.".into());
        }
        if on {
            let others = self
                .channels
                .iter()
                .enumerate()
                .filter(|(slot, channel)| *slot != index && channel.primary)
                .count();
            if others >= PRIMARY_CAP {
                return Err(
                    "Two channels already carry the week. Unmark one before adding another.".into(),
                );
            }
        }
        if let Some(channel) = self.channels.get_mut(index) {
            channel.primary = on;
        }
        Ok(())
    }

    pub fn remove_channel(&mut self, index: usize) -> bool {
        if index >= self.channels.len() {
            return false;
        }
        self.channels.remove(index);
        true
    }

    pub fn add_watch(&mut self, handle: &str, platform: &str, url: &str) -> Result<(), String> {
        let handle = handle.trim().trim_start_matches('@').to_string();
        if handle.is_empty() || handle.chars().any(|ch| ch.is_whitespace()) {
            return Err("Type the account handle, with no spaces.".into());
        }
        if !is_real_link(url) {
            return Err("Paste a real link, starting with https://.".into());
        }
        let platform = if platform.trim().is_empty() {
            "X".to_string()
        } else {
            platform.trim().to_string()
        };
        let url = url.trim().to_string();
        if self.watchlist.iter().any(|account| {
            account.url == url
                || (account.handle.eq_ignore_ascii_case(&handle)
                    && account.platform.eq_ignore_ascii_case(&platform))
        }) {
            return Err("That account is already on the watchlist.".into());
        }
        if self.watchlist.len() >= WATCH_CAP {
            return Err(format!(
                "The watchlist holds {WATCH_CAP}. Remove one first."
            ));
        }
        self.watchlist.push(WatchAccount {
            handle,
            platform,
            url,
        });
        Ok(())
    }

    pub fn remove_watch(&mut self, index: usize) -> bool {
        if index >= self.watchlist.len() {
            return false;
        }
        self.watchlist.remove(index);
        true
    }

    pub fn add_outlier(
        &mut self,
        url: &str,
        topic: &str,
        post_number: &str,
        usual_number: &str,
    ) -> Result<OutlierRead, String> {
        if !is_real_link(url) {
            return Err("Every outlier needs a real link, starting with https://.".into());
        }
        let Some(post) = parse_count(post_number) else {
            return Err(
                "Type the post's number as digits, like 12000. A link alone is not an outlier."
                    .into(),
            );
        };
        let url = url.trim().to_string();
        if self.outliers.iter().any(|outlier| outlier.url == url) {
            return Err("That link is already in the outlier list.".into());
        }
        if self.outliers.len() >= OUTLIER_CAP {
            return Err(format!(
                "The outlier list holds {OUTLIER_CAP}. Remove one first."
            ));
        }
        let usual = if usual_number.trim().is_empty() {
            None
        } else {
            let Some(value) = parse_count(usual_number) else {
                return Err(
                    "The account's usual number needs digits, like 4000. Leave it blank if you have not read it."
                        .into(),
                );
            };
            Some(Figure::measured(value, "typed by you"))
        };
        let id = self.next_id("o");
        let outlier = Outlier {
            id,
            account: link_account(&url),
            url,
            topic: topic.split_whitespace().collect::<Vec<_>>().join(" "),
            metric: "typed".into(),
            post_count: Some(Figure::measured(post, "typed by you")),
            account_usual: usual,
            note: String::new(),
        };
        let read = read_outlier(&outlier);
        self.outliers.push(outlier);
        Ok(read)
    }

    pub fn set_outlier_topic(&mut self, index: usize, topic: &str) {
        if let Some(outlier) = self.outliers.get_mut(index) {
            outlier.topic = topic.trim().to_string();
        }
    }

    pub fn set_outlier_usual(&mut self, index: usize, text: &str) -> Result<(), String> {
        let Some(outlier) = self.outliers.get_mut(index) else {
            return Err("That outlier is gone.".into());
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            outlier.account_usual = None;
            return Ok(());
        }
        let Some(value) = parse_count(trimmed) else {
            return Err("The usual number needs digits. A guess is not saved here.".into());
        };
        outlier.account_usual = Some(Figure::measured(value, "typed by you"));
        Ok(())
    }

    pub fn remove_outlier(&mut self, index: usize) -> bool {
        if index >= self.outliers.len() {
            return false;
        }
        self.outliers.remove(index);
        true
    }

    pub fn import_vault(&mut self, rows: &[VaultImport]) -> ImportReport {
        let mut report = ImportReport::default();
        for row in rows {
            if !is_real_link(&row.url) {
                report.skipped_link += 1;
                continue;
            }
            let url = row.url.trim().to_string();
            if self.outliers.iter().any(|outlier| outlier.url == url) {
                report.skipped_duplicate += 1;
                continue;
            }
            let (value, metric, source) = if row.views > 0 {
                (row.views, "views", "swipe file views")
            } else {
                let engagement = row
                    .likes
                    .saturating_add(row.reposts.saturating_mul(2))
                    .saturating_add(row.replies);
                if engagement == 0 {
                    report.skipped_numbers += 1;
                    continue;
                }
                (
                    engagement,
                    "engagement",
                    "swipe file engagement (likes + 2 x reposts + replies)",
                )
            };
            if self.outliers.len() >= OUTLIER_CAP {
                break;
            }
            let account = {
                let author = row.author.trim().trim_start_matches('@');
                if author.is_empty() {
                    link_account(&url)
                } else {
                    author.to_string()
                }
            };
            let id = self.next_id("o");
            self.outliers.push(Outlier {
                id,
                account,
                url,
                topic: String::new(),
                metric: metric.into(),
                post_count: Some(Figure::measured(value, source)),
                account_usual: None,
                note: String::new(),
            });
            report.added += 1;
        }
        report
    }

    pub fn add_angle(
        &mut self,
        topic: &str,
        only_i: &str,
        proof: ProofMode,
        funnel: FunnelJob,
        shape: AngleShape,
    ) -> Result<String, String> {
        let topic = clean(topic)?;
        if self.angles.len() >= ANGLE_CAP {
            return Err(format!(
                "The angle list holds {ANGLE_CAP}. Remove one first."
            ));
        }
        let id = self.next_id("a");
        self.angles.push(Angle {
            id: id.clone(),
            topic,
            only_i: only_i.split_whitespace().collect::<Vec<_>>().join(" "),
            proof,
            funnel,
            shape,
        });
        Ok(id)
    }

    pub fn angle_mut(&mut self, id: &str) -> Option<&mut Angle> {
        self.angles.iter_mut().find(|angle| angle.id == id)
    }

    pub fn remove_angle(&mut self, id: &str) -> bool {
        let before = self.angles.len();
        self.angles.retain(|angle| angle.id != id);
        self.packages.retain(|package| package.angle_id != id);
        before != self.angles.len()
    }

    pub fn package_for(&self, angle_id: &str) -> Option<&Package> {
        self.packages
            .iter()
            .find(|package| package.angle_id == angle_id)
    }

    pub fn package_mut(&mut self, angle_id: &str) -> Option<&mut Package> {
        self.packages
            .iter_mut()
            .find(|package| package.angle_id == angle_id)
    }

    pub fn ensure_package(&mut self, angle_id: &str) -> Result<(), String> {
        if self.angles.iter().all(|angle| angle.id != angle_id) {
            return Err("Pick an angle first.".into());
        }
        if self.package_for(angle_id).is_some() {
            return Ok(());
        }
        let id = self.next_id("p");
        let mut package = Package {
            id,
            angle_id: angle_id.to_string(),
            titles: Vec::new(),
            image_brief: String::new(),
            hooks: Vec::new(),
            promise: String::new(),
            cta: String::new(),
            triggers: Triggers::default(),
            presentation: Presentation::default(),
        };
        pad_slots(&mut package.titles, TITLE_SLOTS);
        pad_slots(&mut package.hooks, HOOK_SLOTS);
        self.packages.push(package);
        Ok(())
    }

    pub fn cycle_skill(&mut self, kind: SkillKind) {
        self.ensure_skills();
        if let Some(row) = self.skills.iter_mut().find(|row| row.kind == kind) {
            row.plan = row.plan.cycle();
        }
        self.team_checked = true;
    }

    pub fn mark_hand_run(&mut self) -> Result<(), String> {
        if let Some(block) = hand_run_block(self) {
            return Err(block.into());
        }
        self.hand_run = true;
        Ok(())
    }

    pub fn allow_weekly(&mut self) -> Result<(), String> {
        if !self.hand_run {
            return Err("Run steps 1 and 2 by hand first. The Sunday check stays off.".into());
        }
        self.weekly_ok = true;
        Ok(())
    }

    fn review_slot(&mut self, week_ending: &str) -> &mut WeeklyReview {
        if self
            .reviews
            .iter()
            .any(|review| review.week_ending == week_ending)
        {
            return self
                .reviews
                .iter_mut()
                .find(|review| review.week_ending == week_ending)
                .expect("the week was just found");
        }
        self.reviews.push(WeeklyReview {
            week_ending: week_ending.to_string(),
            measured: MeasuredWeek::unread(week_ending),
            guesses: Vec::new(),
            winning_topic: String::new(),
            winning_package_id: String::new(),
            versions: Vec::new(),
        });
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
        self.reviews.last_mut().expect("a review was just pushed")
    }

    pub fn record_measured(&mut self, week: MeasuredWeek) {
        let ending = week.week_ending.clone();
        if let Some(review) = self
            .reviews
            .iter_mut()
            .find(|review| review.week_ending == ending)
        {
            review.measured = week;
            return;
        }
        self.reviews.push(WeeklyReview {
            week_ending: ending,
            measured: week,
            guesses: Vec::new(),
            winning_topic: String::new(),
            winning_package_id: String::new(),
            versions: Vec::new(),
        });
        if self.reviews.len() > REVIEW_CAP {
            let extra = self.reviews.len() - REVIEW_CAP;
            self.reviews.drain(0..extra);
        }
    }

    pub fn add_guess(&mut self, week_ending: &str, text: &str) -> Result<(), String> {
        let text = clean(text)?;
        let review = self.review_slot(week_ending);
        if review
            .guesses
            .iter()
            .any(|guess| guess.eq_ignore_ascii_case(&text))
        {
            return Err("That guess is already written down.".into());
        }
        if review.guesses.len() >= 20 {
            return Err("20 guesses is enough. Remove one.".into());
        }
        review.guesses.push(text);
        Ok(())
    }

    pub fn remove_guess(&mut self, week_ending: &str, index: usize) -> bool {
        let Some(review) = self
            .reviews
            .iter_mut()
            .find(|review| review.week_ending == week_ending)
        else {
            return false;
        };
        if index >= review.guesses.len() {
            return false;
        }
        review.guesses.remove(index);
        true
    }

    pub fn set_winning_topic(&mut self, week_ending: &str, topic: &str) {
        let topic = topic.trim().to_string();
        self.review_slot(week_ending).winning_topic = topic;
    }

    pub fn set_winning_package(&mut self, week_ending: &str, package_id: &str) {
        self.review_slot(week_ending).winning_package_id = package_id.to_string();
    }

    pub fn draft_versions_for(
        &mut self,
        week_ending: &str,
        package_id: &str,
    ) -> Result<(), String> {
        let Some(package) = self
            .packages
            .iter()
            .find(|package| package.id == package_id)
            .cloned()
        else {
            return Err("Pick a package first. The 5 versions copy its words.".into());
        };
        let topic = self
            .angles
            .iter()
            .find(|angle| angle.id == package.angle_id)
            .map_or(String::new(), |angle| angle.topic.clone());
        let versions = draft_winner_versions(&package, &topic);
        let review = self.review_slot(week_ending);
        review.winning_package_id = package_id.to_string();
        review.versions = versions;
        Ok(())
    }
}

pub fn operator_file(data_root: &Path) -> PathBuf {
    data_root.join(OPERATOR_FILE)
}

pub fn load_operator(data_root: &Path) -> OperatorBoard {
    let mut board: OperatorBoard = std::fs::read_to_string(operator_file(data_root))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    board.normalize();
    board
}

pub fn save_operator(data_root: &Path, board: &OperatorBoard) -> Result<(), String> {
    std::fs::create_dir_all(data_root).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(board).map_err(|error| error.to_string())?;
    std::fs::write(operator_file(data_root), text).map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "viral_operator/tests.rs"]
mod tests;
