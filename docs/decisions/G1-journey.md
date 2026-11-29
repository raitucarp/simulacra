# G1: Journey (levels, quests, badges, Pomodoro, forest)

Status: accepted (WS4). Code: `src/domain/journey/` (pure), `src/ui/features/journey/`,
`src/ui/features/sidebar_right/cadence/`, `src/storage/db/journey*.rs`, the shell's `journey_host.rs`.

## Principles

1. **Intrinsic first.** The Journey shows what someone already does with their second brain. It never asks for more of it.
2. **No guilt, no losses.** Nothing earned is ever taken away: no decaying XP, no broken chains, no penalties for a voided
   Pomodoro or an unfinished quest. A quest of the day that is left undone simply passes.
3. **Rest counts.** Active days earn rest days, which hold a run while the user is away. Two trophies reward resting
   (Unhurried) and coming back (Homecoming). Trees keep growing while the user rests.
4. **No grinding.** The first 12 events of a kind on a day earn in full and the rest half.
5. **Mood is never scored.** Mood check-ins and feeling posts earn nothing and count for nothing.
6. **On by default, one switch.** Settings › Journey › Show the Journey hides the screen, the sidebar card, the timer, the
   commands, the shortcuts and the cadence views. Progress is kept while it is off.
7. **Local and private.** XP is computed on this computer. Events keep ids, times and amounts, never any text. Journal,
   focus and Pomodoro activity is shown on the Journey screen only: not in the feed, the semantic index, search, Insights,
   exports or any agent's context (`tests/journey_privacy.rs`). The sidebar card counts private quests without showing
   them, and the XP notice names no activity. The whole-vault snapshot includes the tables, as it includes the journal.

## Events

An event is `(kind, source id, time, journal day, amount)`; `(kind, source id)` is unique, so recording twice changes
nothing. Events are append-only: deleting the post or entry behind one keeps it.

| Kind | Source | XP | Feeds |
|---|---|---|---|
| post | post id (not a repost, an imported passage, a feeling or a demo post) | 10 | Craft 60, Discourse 40 |
| reply | post id | 8 | Discourse 70, Insight 30 |
| journal (private) | entry id, when not blank | 15 | Insight 60, Wisdom 40 |
| review | first answer of a session (a gap over 30 minutes starts another) | 12 | Memory 80, Focus 20 |
| card | item, at its first successful recall once learnt | 6 | Memory 100 |
| focus (private) | focus session | 1 per 2 min, at most 90 | Focus 100 |
| pomodoro (private) | completed cycle | 1 per 2 min + 8 | Focus 80, Craft 20 |
| import | vault document from a file, a URL or the importer | 15 | Wisdom 70, Craft 30 |
| belief | the user's edit of a belief, or a post marked "Changed my mind" | 20 | Wisdom 60, Insight 40 |
| credence | resolved prediction | 20 | Insight 50, Wisdom 50 |
| debate | judged debate | 25 | Discourse 80, Insight 20 |
| experiment | experiment with answers | 25 | Insight 70, Discourse 30 |
| goal | done task of a learning goal, or a goal reached | 20 | Memory 50, Wisdom 50 |
| garden | note that became budding (1) or evergreen (2) | 15 × stage | Craft 70, Wisdom 30 |
| answer | question marked answered, or an accepted answer of "Ask the room" | 20 | Insight 60, Discourse 40 |
| task | ticked to-do (each round of a repeating one) | 5 | Focus 50, Craft 50 |
| quest | quest node, or `daily:`/`weekly:` day and metric | its reward | nothing |

**Store hooks.** The shell reads the sources whenever one of them changed (posts, documents, review log, journal, beliefs,
credences, Arena, goals, cycles, or the day) and adds the events it does not know yet. One reading rule for every path
(composer, capture, import, scheduled posts, the developer API) means none can be forgotten. A ticked to-do carries no
time, so it is recorded at the click and counts from the day Journey first saw it.

**Backfill.** The first reading takes in the whole history. It is told in one notice and never celebrated; quests begin
then and count only what happens after. `journey_profile.backfilled_at` remembers it.

**Reset progress** deletes events, awards, quests and trees and sets `reset_at`; nothing older is read in again.

## Levels, attributes, classes

- Total XP at level *n*: `40(n−1) + 20(n−1)²`. Level 2 takes 60 XP and each level 40 XP more than the last.
- Six attributes: Wisdom, Insight, Focus, Craft, Discourse, Memory. A rank uses the level curve on three times its XP.
- Six classes: Scholar (Memory, Wisdom), Sage (Wisdom, Insight), Artisan (Craft, Focus), Orator (Discourse, Insight),
  Explorer (Insight, Focus), Gardener (Craft, Wisdom). Titles at levels 1, 5, 12, 25 and 40, and a three-station quest
  line each. A class can be changed at any time; a line already begun stays open.

## Rhythm

Every 5 active days earn a rest day, at most 3 kept. Days away spend them while they cover the whole gap; otherwise the
run rests and the rest days stay. Today never counts against anyone before it is over.

## Badges (42)

Four tiers (bronze, silver, gold, platinum):

| Family | Counts | Goals |
|---|---|---|
| Wordsmith | thoughts | 10, 50, 250, 1000 |
| Good Company | replies | 10, 50, 200, 800 |
| Diarist | journal entries | 3, 20, 100, 365 |
| Recall | review sessions | 5, 30, 120, 400 |
| Deep Work | hours of focus | 5, 25, 100, 400 |
| Grove | Pomodoros | 4, 25, 100, 500 |
| Steady Light | active days | 7, 30, 100, 365 |

Two tiers (bronze, gold): Deep Roots (cards; 20, 250), Librarian (imports; 1, 25), Open Mind (beliefs; 1, 20), Forecaster
(predictions; 1, 25), Debater (debates and experiments; 1, 20), Green Thumb (garden; 1, 25), Seeker (questions; 1, 25).

## Trophies (15)

Full Circle (14 kinds of activity), Renaissance (every attribute at rank 10), Cartographer (the Atlas finished), Crossroads
(5 story choices), Many Masks (3 class lines), A Thousand Thoughts, Memory Palace (500 cards), A Changed Mind (25 beliefs),
Oracle (50 predictions), Evergreen Keeper (10 evergreens), Old Growth (200 trees), Four Seasons (every month of the year),
Unhurried (10 rest days), Homecoming (back after a month), Summit (level 50).

## Quests

- **The Atlas of Thought**, an original story of an atlas that draws itself as its reader thinks: 12 stations, three
  choices, two branches that meet at the Crossing, two more that meet at the Cartographer, and two endings. A station's
  objectives count from the moment it began, so history completes nothing.
- **Daily** (1 to 5, three by default) and **weekly** (two) quests come from a pool. Most suit what the user did in the
  two weeks before, one stretches. The draw depends on the date and that history alone, so it stays the same all day.

## Pomodoro

Work 25, short break 5, long break 15 after 4 work periods; all configurable, with optional auto-start, chime and notice.
The period's clock is the focus timer, so a clock set back and a sleeping computer (`SUSPEND_GAP_MS`: paused at the last
tick) behave the same. Only a work period run to its end counts: it is kept in `pomodoro_cycles` with what it worked on
(a thought, a to-do or a learning goal), earns XP and plants a tree. A Pomodoro is not also a focus session, so its
minutes are counted once. The chime is a synthesised WAV played in the app on Windows; elsewhere the system bell rings.

## Cadence views

`ActivityScale` (quartiles of the active days, the busiest always at the top) now levels every heatmap: the cadence card,
reviews, journal words and the Insights rhythm dial. Mood strength keeps its absolute range through the same type. The
activity card offers Classic grid (default), Forest, Garden, Skyline, Constellation and Year rings; all show the same days
and counts, with the same tooltip, click and day filter. Days count posts; review sessions and focus can be added in
Settings › Journey. The journal is never counted.

## Storage

Migration 11 adds `journey_events`, `journey_badges`, `journey_quests`, `journey_profile` and `pomodoro_cycles`. Rows of a
newer version (unknown kinds or lines) are skipped, never deleted.
