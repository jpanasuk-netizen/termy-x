# Ignition — design

**Date:** 2026-11-29
**Branch:** `ignition` (off XL `355f10e4`, was `termymc`)
**Status:** awaiting approval

## Intent

A single screen that tells Jeremy what to do in the next ten minutes to grow
his X account, then tells him whether it worked.

Not a scheduler. Jeremy has never planned a week of posts and does not want
to. What he actually does today: posts something daily about the project he
is building, fires off replies when something catches his eye, and leans on
TermyXL hoping one lands on a post that is taking off. Ignition removes the
decisions from that loop and closes the feedback loop afterwards.

## Why now

The desk can already fetch posts, rank them by engagement-per-hour
(`pack::heat_score`), draft takes and replies, and it now has a schema that
records a per-post engagement time series (`post_metrics`). What is missing
is a single place that answers "what now?" — today the answer is spread over
four tabs.

Metricool and friends cannot follow us here: their official-API quota is why
they show you a last-read number instead of a growth curve. We read through
Jeremy's own browser session, so per-post history is free.

## Goals

1. One screen, no configuration, useful on first open with existing data.
2. **Today's post** — one idea, already drafted, one click to edit or reroll.
3. **Today's five replies** — the highest-probability replies right now,
   ranked by how fast the source post is heating up.
4. **Streak** — consecutive days with at least one post or reply.
5. **Did it work** — yesterday's posts with their trailing engagement, and
   7/30-day deltas, best hour, and top post.
6. Every panel degrades to an honest empty state with the one action that
   fills it (never a spinner, never a fake number).

## Non-goals

- Scheduling calendar / drag-to-queue. Deferred until Jeremy asks.
- Multiple networks. X only.
- Team, approvals, roles, shared workspaces.
- The official X API, paid tiers, or any per-call billing.
- Multi-account *acting*: the schema has `accounts`, but Ignition drives the
  one account whoami reports. Switching accounts is a later project.

## Anti-goals

- A dashboard that needs setup before it says anything.
- More than one screen of its own.
- Anything that requires the user to plan ahead.
- Numbers we cannot source. If a metric needs a read we have not made, say
  "no reading yet" rather than deriving it.

## Constraints

- GPUI render. `db.rs` opens SQLite per call, so **all Ignition queries run on
  `cx.background_executor()`** and cache into the entity; the render path does
  no I/O.
- Existing modules are reused, not duplicated: `heat_score`, `card_is_posted`,
  `recommend_hooks`, `PostMethod`/`post_studio`, `analytics_stats` shapes.
- Data lives in the existing `desk.db`; no new file, no new dependency.
- Writes stay on the existing confirm path. Ignition never posts.

## Approaches

**A. Calendar + queue first (Metricool parity).** Drag-to-schedule, best-time
slots. Rejected: solves a problem the user does not have; would sit unused.

**B. Daily cockpit.** Today's post + today's five replies + streak +
yesterday's result. **Chosen** — it matches the actual behaviour described.

**C. Analytics-first.** Growth curves, best hours, top posts, deltas. **Chosen
as a strip inside B**, not as its own destination: it answers "did it work",
which is the half of the loop B was missing, but as a pure report it never
tells you what to do.

## Design

### One surface

`Surface::Ignition` and `Nav::Ignition`, first in the nav bar and the default
surface on open. Layout, top to bottom:

```
┌ Ignition ─────────────────────────────── 4-day streak ─────┐
│ TODAY'S POST                                                │
│  [idea title]                     [Edit]  [Reroll]  [Open]  │
│  [draft text, 3 lines]                                      │
├─────────────────────────────────────────────────────────────┤
│ TODAY'S REPLIES                            heats up now ↓   │
│  ▲▲▲▲▲ @handle · 2m ago · 1.2k/h   [Reply]                  │
│  ▲▲▲▲  @handle · 6m ago · 640/h    [Reply]                  │
│  ▲▲▲   @handle · 11m ago · 210/h   [Reply]                  │
│  (five rows, each one click to the existing reply box)      │
├─────────────────────────────────────────────────────────────┤
│ DID IT WORK                                                 │
│  Yesterday · 1 post · 12.4k views · 3 replies            ↑31%│
│  7-day ▲ likes 18%  views 42% · best hour 9am · top: "..."   │
└─────────────────────────────────────────────────────────────┘
```

Empty states: no drafts yet → "Pick an idea from Content Map" button; no fresh
replies → "Fetch now" runs one Reply Feed fetch; no history yet → "Day 1 —
post something and this fills in tomorrow."

### The brief (pure model)

`crates/x_core/src/trends_desk/ignition.rs`

```rust
pub struct IgnitionBrief {
    pub date: String,             // Chicago calendar day
    pub streak_days: u32,
    pub idea: Option<PostIdea>,   // today's post
    pub replies: Vec<ReplyPick>,  // ranked, max 5
    pub did_it_work: DidItWork,
    pub empty_reason: Option<EmptyReason>,
}
pub struct PostIdea { pub title: String, pub text: String, pub source: IdeaSource }
pub struct ReplyPick { pub card_id: String, pub author: String, pub text: String,
                       pub url: String, pub heat: f64, pub age_secs: i64 }
pub struct DidItWork { pub yesterday: Option<DayResult>, pub window_7: Option<Window>,
                       pub best_hour: Option<u8>, pub top_post: Option<TopPost> }
```

Pure functions, no I/O, unit-tested: `rank_replies(posts, posted_ids, now)`,
`streak_from_days(days, today)`, `delta_pct`, `pick_idea(candidates, used)`.

### Ranking: "about to pop"

Reuse `pack::heat_score` (engagement per hour) and add one term for what makes
a reply worth making *now*:

```
pop = heat_score(post)                       // engagement/hour, already exists
    * recency_boost(age)                     // ×2 under 15m, ×1.4 under 1h, ×1 after
    * reply_window(post)                     // thin reply counts score higher
```

`reply_window` prefers posts young enough that the author still reads replies
and reply counts low enough that a good reply is visible. Excluded: anything
`card_is_posted` (already replied), anything older than 6 hours, anything with
heat < 1.

### Data access (all off the UI thread)

`ignition::store` — SQL against `desk.db`, one function per panel:

- `today_idea(root)` → latest draft/idea not yet posted, from `content_map`
  idea pool + `post_studio` drafts, preferring one tied to the current Content
  Map subtopic.
- `ranked_replies(root, now)` → `posts` LEFT JOIN `replied`, excluding
  replied, scored in Rust.
- `streak(root, today)` → distinct days with a `replied` row or a
  `scheduled_posts` row in state `published`; consecutive run ending today.
- `did_it_work(root, today)` → `post_metrics` first-vs-latest per post for
  posts published yesterday; 7/30-day sums and deltas; `best_times` slot;
  top post by latest views.

One `brief(root, now) -> IgnitionBrief` composes them. Cached in the entity
and refreshed on: open, a 60s timer, after any reply/post, and on manual
refresh.

### UI

`crates/desktop_app/src/xl_ignition_view.rs`, mirroring the existing view
modules. Reuses `button`, `panel`, `design::*` tokens, `tweet_card` for the
reply rows so they look like every other card and keep gold-on-replied
semantics.

Sparkline: a `canvas()` polyline over `post_metrics` — same technique as the
reply editor's painted rows. No chart dependency.

### Tests

- `rank_replies` ordering: recency beats raw engagement for equal heat;
  replied posts excluded; >6h excluded; ties stable.
- `streak_from_days`: consecutive run, gap resets, same-day counts once,
  empty = 0.
- `delta_pct`: zero prior → `None`, not infinity.
- `did_it_work` on a temp `desk.db` with seeded `post_metrics` two days apart.
- Empty-data brief: every panel has a reason and a next action, no panic.

## What's left to the builder

- Exact sparkline geometry and the empty-state wording.
- Whether the streak counts a *reply* as showing up (design says yes; flip it
  if it feels generous).
- The 60s refresh cadence.

## Decisions (answered in conversation)

- **Today's post source.** *Pick* the best unused idea from the Content Map —
  free and instant. A model generates an idea only when the user presses
  **Reroll**, never as a side effect of opening Ignition.
- **Metric capture cadence.** Snapshot on every Ignition open, then hourly
  while the window is open, plus on manual refresh. Today's post data becomes
  available from the second open onward.

## Builder calls (not asked, mine to make)

- **Persist published posts.** Post Studio keeps `published_url` in memory
  only, so nothing durable exists to measure. Add a `published` table
  (card_id, account_id, text, url, published_unix, source) and write it on
  every successful post/reply receipt. This is the data source for streak and
  "did it work".
- **Capture the metric time series.** Nothing calls `snapshot_metrics` today.
  Ignition's capture step is the first caller: for each `published` row from
  the last 30 days, read its counts and append a snapshot.
- **Streak counts a reply.** A day with at least one published post *or* one
  replied receipt counts as showing up. One row per day maximum.
- **Ignition is the default surface** on open, with Reply Feed still one click
  away in the nav.

## Rollout

Branch `ignition`, no push until Jeremy says go. One schema addition
(`published`), created the same way as the existing tables.
