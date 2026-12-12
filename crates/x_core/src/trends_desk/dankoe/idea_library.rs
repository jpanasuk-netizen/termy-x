//! The idea library behind the Content Map's starter map.
//!
//! Hand-writing three ideas per subtopic was the original sin: the user loaded
//! the "starter map" and saw three straws. Instead, a shelf of universal
//! writer's frames is combined with concrete subjects per subtopic and the
//! account's niche, deterministically — the same map every load, hundreds of
//! distinct ideas, none generic filler.

use super::{ContentMap, MapIdea, MapSubtopic, MapTopic};

/// A writer's frame. `{x}` becomes a concrete subject, and any `{niche}`
/// inside a subject resolves to the account's niche before substitution.
const FRAMES: &[&str] = &[
    "The biggest mistake people make with {x}",
    "{x}, explained in one minute",
    "I tested {x} for 30 days — what actually worked",
    "Unpopular opinion: most {x} advice is noise",
    "Steal my {x} checklist",
    "The 80/20 of {x}",
    "What nobody tells beginners about {x}",
    "How I would start {x} from scratch today",
    "{x} is not hard — the way people teach it is",
    "Three signs you are doing {x} wrong",
    "The tool stack I use for {x} (and what I dropped)",
    "What {x} actually costs in time and money",
    "One question that changed how I think about {x}",
    "Stop doing {x} like it is 2019",
    "The fastest win I have seen in {x}",
    "Why your {x} results plateau — and the fix",
    "The boring truth about {x}",
    "{x}: what the gurus say vs what works",
    "One tweak that doubled my {x} output",
    "How to explain {x} to a skeptical friend",
    "The hidden cost of ignoring {x}",
    "My failed experiment with {x}, and what it taught me",
    "If I had one hour a week for {x}, here is the plan",
    "The counterintuitive first step of {x}",
    "What changed my mind about {x}",
    "How I review my {x} every week in 15 minutes",
    "The minimum viable approach to {x}",
    "Where most people quit {x} — and how to push through",
    "What I would tell someone starting {x} tomorrow",
    "The one metric that matters for {x}",
    "{x} in one sentence, no buzzwords",
    "The part of {x} I got completely backwards",
    "Why I keep coming back to {x}",
];

/// The shelf: `(topic name, [(subtopic name, subjects)])`. Subjects may
/// reference `{niche}`; everything is resolved at load time.
type ShelfSubjects = &'static [&'static str];
type ShelfSubtopic = (&'static str, ShelfSubjects);
type ShelfTopic = (&'static str, &'static [ShelfSubtopic]);
const SHELF: &[ShelfTopic] = &[
    (
        "Getting Started",
        &[
            (
                "Learning path",
                &[
                    "the fundamentals of {niche}",
                    "the vocabulary of {niche}",
                    "choosing a first project in {niche}",
                    "learning {niche} on five hours a week",
                    "finding people to learn {niche} with",
                    "telling signal from noise in {niche}",
                    "a realistic first month of {niche}",
                    "the prerequisites nobody mentions for {niche}",
                ],
            ),
            (
                "Common myths",
                &[
                    "what {niche} actually is",
                    "who {niche} is really for",
                    "the money people claim is in {niche}",
                    "{niche} versus the obvious alternatives",
                    "talent and {niche}",
                    "how long {niche} really takes to learn",
                    "credentials and {niche}",
                    "the overnight success story in {niche}",
                ],
            ),
            (
                "First steps",
                &[
                    "day one of {niche}",
                    "a first win in {niche}",
                    "setting up a {niche} workspace",
                    "picking a first {niche} tool",
                    "a {niche} practice routine that sticks",
                    "tracking progress in {niche}",
                    "the cheapest way to try {niche}",
                    "asking good questions about {niche}",
                ],
            ),
        ],
    ),
    (
        "Tools & Stack",
        &[
            (
                "Choosing tools",
                &[
                    "picking a {niche} tool stack",
                    "free versus paid {niche} tools",
                    "switching {niche} tools without losing work",
                    "when to upgrade a {niche} tool",
                    "the {niche} tools worth paying for",
                    "all-in-one versus best-in-class for {niche}",
                    "trying a new {niche} tool safely",
                    "the tools {niche} professionals actually use",
                ],
            ),
            (
                "Automation",
                &[
                    "automating the boring half of {niche}",
                    "what never to automate in {niche}",
                    "a first automation for {niche}",
                    "glue work and {niche}",
                    "when automation costs more than it saves in {niche}",
                    "scheduling {niche} work while you sleep",
                    "the automation that broke and why",
                    "auditing your {niche} automations",
                ],
            ),
        ],
    ),
    (
        "Workflows & Systems",
        &[
            (
                "Daily systems",
                &[
                    "a daily {niche} routine",
                    "weekly reviews for {niche}",
                    "capturing {niche} ideas before they evaporate",
                    "batching {niche} work",
                    "checklists for {niche}",
                    "a shutdown ritual for {niche} work",
                    "planning a {niche} week on Sunday",
                    "the two-minute rule applied to {niche}",
                ],
            ),
            (
                "Templates & playbooks",
                &[
                    "a reusable template for {niche} work",
                    "turning a messy {niche} process into a playbook",
                    "the checklist that catches {niche} mistakes",
                    "documenting a {niche} workflow once and reusing it",
                    "a pre-flight check before shipping {niche} work",
                    "standardizing {niche} handoffs",
                    "a post-mortem template for {niche} failures",
                    "the playbook I hand to collaborators in {niche}",
                ],
            ),
        ],
    ),
    (
        "Using AI",
        &[
            (
                "AI for leverage",
                &[
                    "using AI for research in {niche}",
                    "AI as a sparring partner for {niche} decisions",
                    "drafting with AI without sounding synthetic",
                    "where AI fails in {niche}",
                    "prompting for {niche} work that holds up",
                    "reviewing AI output in {niche}",
                    "the AI workflow that replaced my least favorite task",
                    "keeping your voice while using AI in {niche}",
                ],
            ),
            (
                "AI limits & judgment",
                &[
                    "knowing when AI is wrong in {niche}",
                    "hallucinations and {niche}",
                    "the judgment calls AI cannot make in {niche}",
                    "verifying AI claims about {niche}",
                    "the homework-versus-exam test for AI in {niche}",
                    "what AI still cannot do in {niche}",
                    "training your own taste against AI output",
                    "the AI shortcut that quietly cost me quality",
                ],
            ),
        ],
    ),
    (
        "Money & Pricing",
        &[
            (
                "Earning",
                &[
                    "the first dollar from {niche}",
                    "pricing {niche} work",
                    "value-based pricing in {niche}",
                    "retainers versus one-offs in {niche}",
                    "raising your rates in {niche}",
                    "where the money actually is in {niche}",
                    "freelancing versus employment in {niche}",
                    "the unglamorous income in {niche}",
                ],
            ),
            (
                "Spending & ROI",
                &[
                    "the real cost of a {niche} setup",
                    "calculating ROI on a {niche} purchase",
                    "subscriptions worth keeping for {niche}",
                    "what I stopped buying for {niche}",
                    "budgeting a {niche} project",
                    "the expense that paid for itself in {niche}",
                    "when cheap {niche} tools cost more",
                    "a money mistake I made in {niche}",
                ],
            ),
        ],
    ),
    (
        "Career & Skills",
        &[
            (
                "Getting hired",
                &[
                    "a {niche} portfolio that gets replies",
                    "interviewing for {niche} roles",
                    "the skills that matter for {niche} jobs",
                    "breaking into {niche} without a pedigree",
                    "resumes and {niche}",
                    "networking without cringe in {niche}",
                    "the unglamorous skill that pays in {niche}",
                    "references and reputation in {niche}",
                ],
            ),
            (
                "Leveling up",
                &[
                    "junior versus senior judgment in {niche}",
                    "deliberate practice in {niche}",
                    "finding a mentor in {niche}",
                    "feedback loops for {niche} skills",
                    "the skill adjacent to {niche} worth learning",
                    "teaching {niche} to learn it deeper",
                    "a skill gap hiding in plain sight",
                    "going from consumer to contributor in {niche}",
                ],
            ),
        ],
    ),
    (
        "Building in Public",
        &[
            (
                "Shipping openly",
                &[
                    "sharing a work-in-progress in {niche}",
                    "the update I almost did not post",
                    "a shipping cadence for {niche} projects",
                    "showing the messy middle of {niche}",
                    "naming a {niche} project publicly",
                    "launch day notes for a {niche} project",
                    "what posting daily in {niche} taught me",
                    "the post that outperformed everything",
                ],
            ),
            (
                "Metrics & feedback",
                &[
                    "reading the numbers on a {niche} post",
                    "criticism in public and {niche}",
                    "turning comments into a {niche} roadmap",
                    "the metric I ignore on purpose",
                    "when silence is data in {niche}",
                    "asking for feedback on {niche} work",
                    "what new followers actually want from {niche}",
                    "the reply that changed my {niche} plan",
                ],
            ),
        ],
    ),
    (
        "Writing & Audience",
        &[
            (
                "Writing craft",
                &[
                    "openers that earn the second line",
                    "cutting a {niche} post in half",
                    "writing about {niche} without jargon",
                    "one idea per post",
                    "the rewrite that saved a weak {niche} take",
                    "hooks versus payoffs in {niche} posts",
                    "reading your {niche} draft out loud",
                    "specifics beat adjectives in {niche}",
                ],
            ),
            (
                "Audience growth",
                &[
                    "the first hundred followers in {niche}",
                    "replying as a growth strategy in {niche}",
                    "niching down or broadening in {niche}",
                    "collaborating with peers in {niche}",
                    "a content pillar system for {niche}",
                    "consistency versus inspiration in {niche}",
                    "repurposing one {niche} insight five ways",
                    "what your {niche} profile says at a glance",
                ],
            ),
        ],
    ),
    (
        "Mistakes & Lessons",
        &[
            (
                "Expensive lessons",
                &[
                    "the mistake that cost me a client in {niche}",
                    "a wrong turn in my {niche} journey",
                    "over-engineering a {niche} solution",
                    "trusting the wrong {niche} advice",
                    "the shortcut that was not one",
                    "shipping too late in {niche}",
                    "the promise I should not have made in {niche}",
                    "burning out on {niche} and coming back",
                ],
            ),
            (
                "Recovery & repairs",
                &[
                    "apologizing well after a {niche} mistake",
                    "fixing a public {niche} failure",
                    "the post-mortem that changed my {niche} process",
                    "salvaging a doomed {niche} project",
                    "what I do differently after every {niche} failure",
                    "turning a complaint into a fix in {niche}",
                    "when to quit a {niche} project",
                    "rebuilding trust after a {niche} fumble",
                ],
            ),
        ],
    ),
    (
        "Contrarian Takes",
        &[
            (
                "Held opinions",
                &[
                    "best practices in {niche} that are neither",
                    "the advice I refuse to give about {niche}",
                    "a trend in {niche} I will not join",
                    "why the {niche} consensus is stale",
                    "the unpopular tool opinion in {niche}",
                    "hard work versus leverage in {niche}",
                    "the emperor's new clothes of {niche}",
                    "what the {niche} smart money quietly does",
                ],
            ),
            (
                "Steelmanning the other side",
                &[
                    "the strongest case against my {niche} take",
                    "when the conventional wisdom in {niche} is right",
                    "changing my mind in public about {niche}",
                    "the trade-off nobody prices in {niche}",
                    "defending the boring option in {niche}",
                    "the critique of {niche} that stung because it was true",
                    "steelmanning the beginners in {niche}",
                    "where I was wrong about {niche} last year",
                ],
            ),
        ],
    ),
    (
        "Stories & Case Studies",
        &[
            (
                "Real cases",
                &[
                    "a {niche} project from brief to delivery",
                    "the client story I tell at dinners",
                    "anonymizing a {niche} case study well",
                    "the numbers behind a {niche} result",
                    "a 48-hour {niche} turnaround",
                    "the deal that almost died in {niche}",
                    "what a normal {niche} workday looks like",
                    "before and after: a {niche} transformation",
                ],
            ),
            (
                "Other people's lessons",
                &[
                    "interviewing a veteran of {niche}",
                    "the best {niche} thread I read this month",
                    "a classic {niche} failure everyone should study",
                    "what a top performer in {niche} does differently",
                    "the pattern across ten {niche} case studies",
                    "history's lesson for modern {niche}",
                    "a small creator in {niche} worth copying",
                    "the story behind a famous {niche} quote",
                ],
            ),
        ],
    ),
    (
        "Comparisons & Choices",
        &[
            (
                "Head to head",
                &[
                    "approach A versus approach B in {niche}",
                    "the two schools of thought in {niche}",
                    "generalist versus specialist in {niche}",
                    "DIY versus hiring for {niche}",
                    "speed versus quality in {niche}",
                    "new versus established methods in {niche}",
                    "micro tools versus suites for {niche}",
                    "deep focus versus broad sampling in {niche}",
                ],
            ),
            (
                "Decision frameworks",
                &[
                    "how I decide when to switch {niche} approaches",
                    "a rubric for saying no in {niche}",
                    "the reversible-versus-irreversible test in {niche}",
                    "what I optimize for in {niche} right now",
                    "deciding under uncertainty in {niche}",
                    "sunk cost and {niche}",
                    "the ten-year test applied to {niche}",
                    "a decision I got backwards in {niche}",
                ],
            ),
        ],
    ),
    (
        "Trends & Predictions",
        &[
            (
                "Reading the wave",
                &[
                    "the shift coming to {niche}",
                    "what is overhyped in {niche} right now",
                    "the quiet trend nobody covers in {niche}",
                    "predicting the next year of {niche}",
                    "what early adopters of {niche} know",
                    "the old prediction about {niche} that landed",
                    "signals I watch in {niche}",
                    "what dies and what persists in {niche}",
                ],
            ),
            (
                "Today versus tomorrow",
                &[
                    "what {niche} looked like five years ago",
                    "the toy that becomes the standard in {niche}",
                    "price curves and {niche}",
                    "regulation on the horizon for {niche}",
                    "the audience {niche} will gain next",
                    "what the {niche} conference circuit is missing",
                    "a bet I am making on {niche}",
                    "the skill to learn before {niche} needs it",
                ],
            ),
        ],
    ),
    (
        "Questions & Open Threads",
        &[
            (
                "Asking well",
                &[
                    "a question for {niche} veterans",
                    "the dumb question about {niche} I finally asked",
                    "polling my audience about {niche}",
                    "what I cannot figure out in {niche}",
                    "asking for recommendations in {niche}",
                    "the question behind the question in {niche}",
                    "a debate I want settled in {niche}",
                    "crowdsourcing a {niche} decision",
                ],
            ),
            (
                "Answering the inbox",
                &[
                    "the most common {niche} question I get",
                    "answering a beginner's {niche} question properly",
                    "the question I am tired of hearing about {niche}",
                    "a hard question from a reader about {niche}",
                    "questions that reveal where {niche} content fails",
                    "the follow-up that made a {niche} answer better",
                    "answering with a story instead of a rule in {niche}",
                    "questions I ask myself about {niche}",
                ],
            ),
        ],
    ),
    (
        "Behind the Scenes",
        &[
            (
                "Real days",
                &[
                    "a raw look at my {niche} workflow",
                    "the tools on my desk for {niche}",
                    "my notes app and {niche}",
                    "what a failed day in {niche} looks like",
                    "the unglamorous 80% of {niche}",
                    "how I actually spend {niche} work hours",
                    "my environment for deep {niche} work",
                    "the calendar of a {niche} practitioner",
                ],
            ),
            (
                "Numbers & receipts",
                &[
                    "my {niche} numbers for the month",
                    "an honest income report from {niche}",
                    "time tracking one week of {niche}",
                    "the audit of my own {niche} advice",
                    "what worked in {niche} this quarter",
                    "receipts for the claims I made about {niche}",
                    "my {niche} scoreboard",
                    "the cost breakdown nobody posts about {niche}",
                ],
            ),
        ],
    ),
    (
        "Curated Resources",
        &[
            (
                "The good stuff",
                &[
                    "five resources that actually taught me {niche}",
                    "the one book I would keep about {niche}",
                    "newsletters worth your inbox in {niche}",
                    "a free course on {niche} that delivers",
                    "the archive every {niche} beginner should read",
                    "people who post only signal about {niche}",
                    "podcasts for {niche} commutes",
                    "the reference I reopen weekly for {niche}",
                ],
            ),
            (
                "Anti-recommendations",
                &[
                    "resources I stopped recommending for {niche}",
                    "the overpriced {niche} course trap",
                    "signal-to-noise in {niche} media",
                    "vetting a {niche} resource in ten minutes",
                    "the classic that did not age well in {niche}",
                    "guru content versus practitioner content in {niche}",
                    "paywalled versus free {niche} knowledge",
                    "the reading order I would fix for {niche}",
                ],
            ),
        ],
    ),
    (
        "Focus & Sustainability",
        &[
            (
                "Energy management",
                &[
                    "avoiding burnout in {niche}",
                    "a sustainable pace for {niche} work",
                    "saying no inside {niche}",
                    "rest as a {niche} strategy",
                    "the week I took off from {niche}",
                    "energy audits for {niche} work",
                    "the hustle narrative and {niche}",
                    "bounding work so {niche} stays fun",
                ],
            ),
            (
                "Deep work",
                &[
                    "protecting deep hours for {niche}",
                    "context switching and {niche}",
                    "a distraction protocol for {niche} work",
                    "the two-hour block that beats a scattered week",
                    "single-tasking {niche} work",
                    "notifications and {niche}",
                    "where deep {niche} work actually happens",
                    "starting the {niche} task you keep postponing",
                ],
            ),
        ],
    ),
    (
        "Community & Networking",
        &[
            (
                "Finding your people",
                &[
                    "communities worth joining in {niche}",
                    "the first conversation at a {niche} event",
                    "give before you ask in {niche}",
                    "making friends in {niche} online",
                    "the group chat that leveled up my {niche}",
                    "local versus online {niche} communities",
                    "contributing to {niche} in public",
                    "being findable in {niche}",
                ],
            ),
            (
                "Collaboration",
                &[
                    "a collaboration that worked in {niche}",
                    "co-creating content about {niche}",
                    "splitting work with a peer in {niche}",
                    "the joint project that fell apart",
                    "credit-sharing norms in {niche}",
                    "finding complementary skills for {niche}",
                    "partnering with a bigger name in {niche}",
                    "the intro message that worked in {niche}",
                ],
            ),
        ],
    ),
    (
        "Ethics & Risks",
        &[
            (
                "Doing it right",
                &[
                    "the ethical line in {niche}",
                    "disclosure norms in {niche}",
                    "shortcuts that hurt people in {niche}",
                    "the gray zone of {niche}",
                    "transparency and {niche}",
                    "the harm the {niche} industry ignores",
                    "consent and data in {niche}",
                    "being the {niche} person who says no",
                ],
            ),
            (
                "Risk literacy",
                &[
                    "risks beginners underestimate in {niche}",
                    "the failure mode nobody plans for in {niche}",
                    "safety nets for a {niche} career",
                    "legal basics of {niche}",
                    "threat modeling your {niche} work",
                    "the risk I took that paid off in {niche}",
                    "concentration risk in a {niche} career",
                    "pre-mortems for {niche} projects",
                ],
            ),
        ],
    ),
    (
        "Beginners' Questions",
        &[
            (
                "The basics, honestly",
                &[
                    "answering 'is {niche} worth it' honestly",
                    "what to learn first in {niche}",
                    "the minimum setup for {niche}",
                    "pricing your first {niche} work",
                    "am I too late for {niche}",
                    "do you need a degree for {niche}",
                    "the timeline from zero to paid in {niche}",
                    "the first client in {niche}",
                ],
            ),
            (
                "Unlearning",
                &[
                    "what school gets wrong about {niche}",
                    "bad habits from tutorials on {niche}",
                    "the beginner myth that costs months in {niche}",
                    "unlearning perfectionism in {niche}",
                    "copying versus understanding in {niche}",
                    "the plateau every {niche} beginner hits",
                    "why beginners skip the fundamentals of {niche}",
                    "the advice I needed in month one of {niche}",
                ],
            ),
        ],
    ),
    (
        "Wins & Milestones",
        &[
            (
                "Celebrating progress",
                &[
                    "a milestone I almost skipped celebrating in {niche}",
                    "the small win that kept me going in {niche}",
                    "one year of {niche}: the honest recap",
                    "the win that had nothing to do with {niche} skill",
                    "an awkward brag done right in {niche}",
                    "a thank-you to the people who helped my {niche}",
                    "from zero to the first big {niche} result",
                    "the trophy that matters in {niche}",
                ],
            ),
            (
                "Gratitude & credits",
                &[
                    "the mentor who changed my {niche} path",
                    "crediting the invisible contributors to my {niche} work",
                    "who lifted me in {niche}",
                    "the community that caught me when {niche} got hard",
                    "paying it forward in {niche}",
                    "a thank-you to the critics of my {niche} work",
                    "the shared work my {niche} depends on",
                    "passing the favor along in {niche}",
                ],
            ),
        ],
    ),
    (
        "Health & The Long Game",
        &[
            (
                "Playing long",
                &[
                    "compounding in {niche}",
                    "the decade view of {niche}",
                    "patience as a {niche} advantage",
                    "building things that still matter in ten years",
                    "reinventing without discarding in {niche}",
                    "the long game versus the hot streak in {niche}",
                    "staying a student in {niche} forever",
                    "career-length thinking in {niche}",
                ],
            ),
            (
                "Body & mind",
                &[
                    "sleep and {niche} performance",
                    "exercise as leverage for {niche} work",
                    "the health cost I paid for {niche} hustle",
                    "stress signals in {niche} work",
                    "walking and {niche} thinking",
                    "the checkup that found my {niche} burnout",
                    "fueling a long {niche} workday",
                    "scheduling {niche} work around my body",
                ],
            ),
        ],
    ),
];

/// Resolve `{niche}` inside a subject, then substitute it into a frame.
fn render(frame: &str, subject: &str, niche: &str) -> String {
    let subject = subject.replace("{niche}", niche);
    frame.replace("{x}", &subject)
}

/// Three rotating frames per subject: each subtopic rotates through the
/// frame list by position, so neighbors read differently and every rebuild
/// is identical.
fn ideas_for(subjects: &[&str], sub_index: usize, niche: &str) -> Vec<MapIdea> {
    let mut out: Vec<MapIdea> = Vec::with_capacity(subjects.len() * 3);
    for (position, subject) in subjects.iter().enumerate() {
        let subject = subject.replace("{niche}", niche);
        let first = FRAMES[(sub_index + position) % FRAMES.len()];
        let second = FRAMES[(sub_index + position + 13) % FRAMES.len()];
        let third = FRAMES[(sub_index + position + 5) % FRAMES.len()];
        for frame in [first, second, third] {
            let text = render(frame, &subject, "");
            if out.iter().any(|idea| idea.text == text) {
                continue;
            }
            out.push(MapIdea {
                text,
                draft_id: None,
            });
        }
    }
    out
}

/// The full starter library for `focus`. Empty focus falls back to a generic
/// technology niche so a fresh desk still gets a usable map.
pub fn starter_content_map(focus: &str) -> ContentMap {
    let niche = if focus.trim().is_empty() {
        "AI & Software"
    } else {
        focus.trim()
    };

    let topics: Vec<MapTopic> = SHELF
        .iter()
        .map(|(topic_name, subs)| MapTopic {
            name: topic_name.to_string(),
            subtopics: subs
                .iter()
                .enumerate()
                .map(|(sub_index, (sub_name, subjects))| MapSubtopic {
                    name: sub_name.to_string(),
                    ideas: ideas_for(subjects, sub_index * 3, niche),
                })
                .collect(),
        })
        .collect();

    ContentMap {
        point_a: format!("Overwhelmed by {niche} noise, guessing what to post or build next"),
        point_b: format!(
            "Using repeatable {niche} systems, shipping faster, and attracting high-signal peers"
        ),
        topics,
        tags: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_render_without_leftover_placeholders() {
        let text = render("The biggest mistake with {x}", "learning {niche}", "AI");
        assert_eq!(text, "The biggest mistake with learning AI");
    }

    #[test]
    fn ideas_for_produces_three_distinct_ideas_per_subject() {
        let ideas = ideas_for(&["pricing {niche}", "automation in {niche}"], 0, "AI");
        assert_eq!(ideas.len(), 6);
        let texts: std::collections::HashSet<&str> =
            ideas.iter().map(|idea| idea.text.as_str()).collect();
        assert_eq!(texts.len(), 6, "frames must not collide within a subtopic");
        for idea in &ideas {
            assert!(!idea.text.contains("niche"), "unresolved: {}", idea.text);
        }
        // A different subtopic index rotates to different frames.
        let other = ideas_for(&["pricing {niche}", "automation in {niche}"], 3, "AI");
        let overlap = other
            .iter()
            .filter(|idea| texts.contains(idea.text.as_str()))
            .count();
        assert_eq!(overlap, 0, "rotation must change the frame set");
    }
}
