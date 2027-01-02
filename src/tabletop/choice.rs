//! Action choices in the selected AC-B design, "Briefing tag" (#68, built in
//! #69): a fixed list of every option, a briefing tag beside the panel that opens on
//! hover or keyboard focus and stays pinned when clicked, and a commit at the panel's foot
//! for the pinned option.
//!
//! Layout authority (foundation 4): `art/atlas/atlas-action-choice.figcraft` owns the
//! structure, placement and sizes. The constants in [`fig`] are that file's 16:9 frame
//! coordinates (6144×3456, the 1920×1280 reference ×2.7), copied from its nodes, and
//! `atlas-action-choice.layout.json` records the same nodes.
//! Every drawn plate is an admitted FigCraft or VectorCraft export (`choice.sha256`);
//! the runtime only places them and the text.
//!
//! The game owns every fact. Pinning and focus are presentation state: they
//! change nothing in the match and are not saved. Only the commit submits a decision,
//! through the same checked seam as every other control.
use super::briefing::{self, Briefing};
use super::emblems::{self, Naming};
use super::highlights::Targeting;
use super::lettering::{self, Column, Italic};
use super::pages::{self, Page, Turn};
use super::palette::{DESK, INK, PAPER, PRIMARY, QUIET, RULE};
use super::pieces::{self, Body, Setting};
use super::popover::Popover;
use super::results::{self, LineKind, OnCommit, said};
use super::*;
use crate::game::{ActiveOperation, CommittedStep, ExchangeStep, LaunderMenu, OperationDecision};
use crate::{
    Choice, EventProgress, Observation, PendingExchange, Refusal, ResultItem, Transfer, resources,
};
use bevy::text::{Justify, LetterSpacing, LineHeight};
use std::ops::Range;

/// Node coordinates in the FigCraft 16:9 frame, `art/atlas/atlas-action-choice.figcraft`.
/// The ended panel (`execution.rs`) shares the panel's place and its rows' width.
pub(super) mod fig {
    /// Frame units per reference pixel.
    pub const SCALE: f32 = 2.7;
    /// The operation panel's top-left; the reference panel sits at 1380, 280.
    pub const PANEL: [f32; 2] = [4686., 756.];
    pub const EMBLEM: [f32; 4] = [4750.8, 821.2, 59.4, 59.4];
    pub const HEADING: [f32; 3] = [4831.8, 815.4, 1139.4];
    pub const HEADING_SIZE: f32 = 59.4;
    pub const SUBTITLE: [f32; 3] = [4750.8, 897.2, 1220.4];
    pub const SUBTITLE_SIZE: f32 = 35.1;
    pub const SUBTITLE_LINE: f32 = 42.;
    /// Section labels: `section:event` and `section:operations`.
    pub const SECTIONS: [(&str, f32, &str); 2] = [
        ("section:event", 1110.8, "EVENT"),
        (
            "section:operations",
            1350.,
            "OPERATIONS · SPECIAL ACTIVITIES BENEATH",
        ),
    ];
    pub const CAPS_SIZE: f32 = 28.35;
    pub const CAPS_SPACING: f32 = 2.16;
    pub const ROW_X: f32 = 4750.8;
    pub const ROW_W: f32 = 1220.4;
    pub const ROW_H: f32 = 86.4;
    /// Each option row's top, in the game's listing order.
    pub const ROWS: [f32; 11] = [
        1013.6, 1155.6, 1252.8, 1394.8, 1492., 1589.2, 1686.4, 1783.6, 1880.8, 1978., 2075.2,
    ];
    /// A playable option's bold label inside its row, and its size.
    pub const LABEL: [f32; 2] = [40.5, 17.2];
    pub const LABEL_SIZE: f32 = 43.2;
    /// An unavailable option's label; a Special Activity's starts after its connector.
    pub const QUIET_LABEL: [f32; 2] = [37.8, 18.7];
    pub const QUIET_SIZE: f32 = 40.5;
    pub const SA_LABEL_X: f32 = 91.8;
    pub const CONNECTOR: [f32; 4] = [43.2, 43.2, 27., 2.7];
    /// A playable option's value, right-aligned to this edge.
    pub const VALUE_RIGHT: f32 = 1190.7;
    pub const VALUE_TOP: f32 = 21.2;
    pub const VALUE_SIZE: f32 = 36.45;
    pub const PILL_RIGHT: f32 = 1193.4;
    pub const PILL_TOP: f32 = 16.2;
    pub const PILL_H: f32 = 54.;
    pub const PILL_W: f32 = 287.2;
    pub const PILL_WIDE: f32 = 528.2;
    pub const PILL_TEXT: [f32; 2] = [21.6, 11.5];
    pub const PILL_SIZE: f32 = 25.65;
    pub const PILL_SPACING: f32 = 1.62;
    pub const COMMIT: [f32; 4] = [4750.8, 2354.4, 1220.4, 140.4];
    pub const COMMIT_TOP: f32 = 41.2;
    pub const COMMIT_SIZE: f32 = 48.6;
    /// The tag opens 8 reference px left of the panel, top-aligned with it.
    pub const TAG_GAP: f32 = 21.6;
    pub const TAG_W: f32 = 1263.6;
    /// Padding: top, right, bottom, left.
    pub const PAD: [f32; 4] = [43.2, 59.4, 48.6, 70.2];
    pub const GAP: f32 = 27.;
    pub const TITLE_SIZE: f32 = 59.4;
    pub const TITLE_LINE: f32 = 71.;
    pub const RULE_REF_SIZE: f32 = 37.8;
    pub const RULE_REF_TOP: f32 = 13.;
    /// Between a title's column and the rule reference's drawn width (#355): 8
    /// reference px, where the layout's title box (994.4 wide from 3471) ends before
    /// the reference (from 4487).
    pub const TITLE_GAP: f32 = 21.6;
    pub const SEPARATOR: f32 = 2.7;
    pub const ENTRY_VALUE_TOP: f32 = 39.4;
    pub const VALUE_TEXT_SIZE: f32 = 40.5;
    pub const VALUE_LINE: f32 = 54.;
    pub const RULES_SIZE: f32 = 33.75;
    pub const RULES_LINE: f32 = 41.;
    /// The pin through the tag's top-right corner, relative to the tag.
    pub const PIN: [f32; 4] = [1155.6, -16.2, 81., 81.];
    /// During Assault (#169, the frame "AC-B panel · Assault"), the panel's column
    /// under the cost lines, at the rows' left and width. First the line that sends
    /// the player to the map, in the subtitle's quiet type: its top and size.
    pub const ASSAULT_MAP_LINE: [f32; 2] = [1013.6, 35.1];
    /// Then the record of each paid space, in ink, which D's DONE items keep: the
    /// first record's top in #169's frame (before the record became a list), the
    /// pitch of one line, the type size and the line height.
    pub const ASSAULT_RECORD: [f32; 4] = [1066.4, 49., 36.45, 49.];
    /// D · Ruled headings (#357, the frame "AC-B panel · Construct, DONE (#357)"):
    /// the gap from the line above to a result list's heading.
    pub const LIST_GAP: f32 = 21.6;
    /// The heading's line, in the section labels' small capitals; the first item
    /// starts this far below the heading's top.
    pub const LIST_ITEMS: f32 = 39.4;
    /// Each DONE item's mark, relative to the item's left (the rows' left) and top.
    pub const LIST_MARK: [f32; 4] = [27., 4.5, 40., 40.];
    /// Each DONE item's words: their left from the rows' left, and their width. Their
    /// type size, line height and pitch are the record's ([`ASSAULT_RECORD`]).
    pub const LIST_TEXT: [f32; 2] = [77.8, 1142.6];
    /// An ON COMMIT item's mark and words, as [`LIST_MARK`] and [`LIST_TEXT`] (#358,
    /// the frame "AC-B panel · Profit mode, ON COMMIT (#358)").
    pub const COMMIT_MARK: [f32; 4] = [21.6, 4.5, 40., 40.];
    pub const COMMIT_TEXT: [f32; 2] = [72.4, 1148.];
    /// A rule note after the lists, in grey Lato Italic: the gap above it, its type
    /// size and its line height (#358).
    pub const NOTE_GAP: f32 = 21.6;
    pub const NOTE: [f32; 2] = [33.75, 45.];
    /// The briefing tag's ON COMMIT list (#358, the frame "Briefing · Profit Close, ON
    /// COMMIT (#358)"): each item's mark and words relative to the tag's text column
    /// and the item's top, in the value's type ([`VALUE_TEXT_SIZE`], [`VALUE_LINE`]).
    pub const TAG_COMMIT_MARK: [f32; 4] = [21.6, 7., 40., 40.];
    pub const TAG_COMMIT_TEXT: [f32; 2] = [72.4, 1061.6];
    /// What a long list leaves out, at the right of its heading's line, in grey Lato Italic
    /// (#822, `drawn-results.figcraft`): its top from the heading's, and its size.
    pub const TAG_LIST_NOTE: [f32; 2] = [-4., 33.75];
    /// The rule in the executing faction's colour, at the rows' left, beside the items.
    pub const LIST_RULE_W: f32 = 5.4;
    /// ON COMMIT's rule repeats one period of its authored dash: a 10.8-unit dash and
    /// an 8.1-unit gap, exported at 10 pixels per frame unit (CHOICE.md).
    pub const DASH_PERIOD: f32 = 18.9;
    pub const DASH_EXPORT: f32 = 10.;
    /// The gap from the last line above the rows to the first row (16 reference px).
    pub const ROWS_GAP: f32 = 43.2;
}

/// Layout E · Sectioned rows with either/or Special Activity & Launder cards
/// (`art/proposals/syndicate-march-launder/syndicate-march-launder.figcraft`,
/// frame `E · Either-or SA and Launder cards`, selected by the owner 2027-01-01 for #807).
pub(super) mod layout_e {
    use super::fig;

    pub const HEADING_SIZE: f32 = 26.;
    pub const HEADING_SPACING: f32 = 2.;
    pub const SECTION_GAP: f32 = 24.;
    pub const HEADING_TO_CONTENT: f32 = 42.;
    pub const CARD_GAP: f32 = 18.;
    pub const CARD_W: f32 = (fig::ROW_W - CARD_GAP) / 2.;
    pub const CARD_H: f32 = 108.;
    pub const CARD_RADIUS: f32 = 6.;
    pub const CARD_BORDER: f32 = 2.7;
    pub const CARD_QUIET_BORDER: f32 = 2.;
    pub const CARD_ACTIVE_BORDER: f32 = 4.05;
    pub const CARD_ACTIVE_BAR_W: f32 = 10.8;
    pub const CARD_PAD_X: f32 = 32.;
    pub const CARD_PAD_RIGHT: f32 = 20.;
    pub const CARD_TITLE_TOP: f32 = 14.;
    pub const CARD_TITLE_SIZE: f32 = 40.5;
    pub const CARD_SUB_TOP: f32 = 61.;
    pub const CARD_SUB_SIZE: f32 = 31.;
    pub const CARD_PILL_W: f32 = 230.;
    pub const CARD_PILL_H: f32 = 44.;
    pub const CARD_PILL_TOP: f32 = 14.;
    pub const CARD_PILL_TEXT_TOP: f32 = 6.5;
    pub const CARD_PILL_SIZE: f32 = 24.;
    pub const CARD_PILL_SPACING: f32 = 1.5;
    pub const CARD_PILL_RADIUS: f32 = 22.;
    pub const CARD_TITLE_PILL_GAP: f32 = 12.;

    /// Option name (without the `option:` prefix) of the Special Activity gate card/row.
    pub const SPECIAL_ACTIVITY: &str = "special-activity";
    /// Option name (without the `option:` prefix) of the submenu's Back row.
    pub const SPECIAL_ACTIVITY_BACK: &str = "special-activity:back";
}

/// The briefing tag's text column, between its paddings, in frame units.
pub(super) const TAG_TEXT_W: f32 = fig::TAG_W - fig::PAD[1] - fig::PAD[3];
/// A briefing value, broken where its drawn line is full (#356). Its faction names
/// follow the briefing's first mention (#60).
pub(super) const VALUES: Column = Column {
    size: fig::VALUE_TEXT_SIZE,
    width: TAG_TEXT_W,
    naming: Naming::FirstMention,
};
/// A labelled rule note's value in a briefing (PURPOSE, COST, NEXT and the like), in
/// the value's size and Lato Italic, broken where its italic line is full.
pub(super) const VALUE_NOTES: Italic = Italic(VALUES);
/// The briefing's rules line, a rule note in Lato Italic, which names every faction.
pub(super) const RULES: Italic = Italic(Column {
    size: fig::RULES_SIZE,
    width: TAG_TEXT_W,
    naming: Naming::Names,
});
/// The column a briefing's title breaks in (#355): the tag's text column, ending a
/// gap before the drawn width of the rule reference, which keeps its right-aligned
/// place on the title's first line. A title wider than it wraps to further lines.
pub(super) fn title_column(rule: &str) -> Column {
    let reference = if rule.is_empty() {
        0.
    } else {
        lettering::width(rule, fig::RULE_REF_SIZE, Naming::Names, &[false; 4]) + fig::TITLE_GAP
    };
    Column {
        size: fig::TITLE_SIZE,
        width: TAG_TEXT_W - reference,
        naming: Naming::Names,
    }
}
/// A result list's item of `kind`, in the item type (`fig::ASSAULT_RECORD`) across its
/// item column. Its
/// faction names follow the column's first mention (#60), as a briefing's do.
fn list_item(kind: LineKind) -> Column {
    Column {
        size: fig::ASSAULT_RECORD[2],
        width: list_place(kind).1[1],
        naming: Naming::FirstMention,
    }
}
/// How the panel sets a list of `kind`: PLANNED's piece and number, from the node `D · Pieces
/// first` in `art/proposals/drawn-results/drawn-results.figcraft`.
fn list_setting(kind: LineKind) -> Setting {
    Setting {
        column: list_item(kind),
        line: fig::ASSAULT_RECORD[1],
        words: 2.,
        piece: [5.5, 38.],
        unit: 1.,
    }
}
/// A panel list item's mark and words ([`fig::LIST_MARK`], [`fig::COMMIT_MARK`]).
fn list_place(kind: LineKind) -> ([f32; 4], [f32; 2]) {
    if kind.is_on_commit() {
        (fig::COMMIT_MARK, fig::COMMIT_TEXT)
    } else {
        (fig::LIST_MARK, fig::LIST_TEXT)
    }
}
/// A rule note after the panel's lists, in grey Lato Italic across the rows' width.
const NOTE: Italic = Italic(Column {
    size: fig::NOTE[0],
    width: fig::ROW_W,
    naming: Naming::Names,
});
/// An ON COMMIT item in the briefing tag, in the value's type; its faction names
/// follow the briefing's first mention (#60), as [`VALUES`] do.
pub(super) const TAG_ITEM: Column = Column {
    size: fig::VALUE_TEXT_SIZE,
    width: fig::TAG_COMMIT_TEXT[1],
    naming: Naming::FirstMention,
};
/// How the briefing tag sets a list ([`list_setting`]).
const TAG_LIST: Setting = Setting {
    column: TAG_ITEM,
    line: fig::VALUE_LINE,
    words: 2.5,
    piece: [6., 42.],
    unit: 1.,
};
/// The decision panel's map line, which can wrap where The Twelve names a tie.
const MAP_LINE: Column = Column {
    size: fig::ASSAULT_MAP_LINE[1],
    width: fig::ROW_W,
    naming: Naming::Names,
};

/// A frame x or y in reference pixels, on the panel's right-anchored reference.
pub(super) fn rx(x: f32) -> f32 {
    1380. + (x - fig::PANEL[0]) / fig::SCALE
}
pub(super) fn ry(y: f32) -> f32 {
    280. + (y - fig::PANEL[1]) / fig::SCALE
}
pub(super) fn rs(v: f32) -> f32 {
    v / fig::SCALE
}
pub(super) fn rect(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [rx(x), ry(y), rs(w), rs(h)]
}

/// The action choice's presentation state, kept in `Interface`.
#[derive(Default)]
pub(super) struct State {
    /// The pinned option, such as "pass": its tag stays open and the commit reads it.
    pub pinned: Option<String>,
    /// The control that has keyboard focus, by its seat name.
    pub focus: Option<String>,
    /// How many Cash markers each giving holder sends on the panel (#801), keyed by the rules
    /// authority's opaque holder handle (`CashTransferOffer::holder_id`). Missing entries use the
    /// holder's maximum offered amount.
    pub cash_send: std::collections::BTreeMap<String, u8>,
    /// The page of a March's, Garrison's or Sweep's plan.
    pub planned: planned::State,
    /// The page of a long DONE list, counted back from its newest.
    pub done: usize,
    /// Whether Layout E's Special Activity submenu is open in the panel (#807). Pure presentation
    /// state: commits nothing and is not saved.
    pub activity_menu: bool,
    /// The pointer is on a list that turns pages, so the wheel turns them and leaves the map
    /// alone ([`pages::wheel`]).
    pub takes_wheel: bool,
}
impl State {
    /// A decision committed: the pin and focus no longer apply.
    pub fn decided(&mut self, view: &Observation) {
        self.pinned = None;
        self.focus = None;
        self.cash_send.clear();
        self.done = 0;
        self.activity_menu = false;
        self.planned.decided(view);
    }
    /// An agent's decision committed: while an agent decides, what the human pinned and focused
    /// stays (#197, correction 2), except a planned group when the plan changed or a Cash
    /// transfer no longer offered. When the human decides (the agent made an out-of-turn Cash
    /// transfer), any pin no longer offered goes.
    pub fn agent_decided(
        &mut self,
        before: &Observation,
        after: &Observation,
        human_decides: bool,
    ) {
        self.done = 0;
        if !has_activity_gate(after) {
            self.activity_menu = false;
        }
        // A planned group is pinned by its place, which another group may have taken.
        if self.planned.decided(after) && self.pinned.as_deref().is_some_and(planned::removes) {
            self.pinned = None;
        }
        let pinned_was_transfer = |act: &str| {
            before
                .choices
                .iter()
                .any(|c| c.action() == act && c.cash_transfer.is_some())
        };
        if self.pinned.as_deref().is_some_and(|act| {
            (human_decides || pinned_was_transfer(act))
                && after.choices.iter().all(|c| c.action() != act)
        }) {
            self.pinned = None;
        }
        self.cash_send.retain(|holder, _| {
            after.choices.iter().any(|c| {
                c.cash_transfer
                    .as_ref()
                    .is_some_and(|offer| offer.holder_id == *holder)
            })
        });
    }
    /// Closes the pinned tag: a space or piece popover opened on the map wins over it (owner's
    /// clash rule, #58).
    pub fn close(&mut self) {
        self.pinned = None;
    }
}

/// Names a drawn part by its node name in `atlas-action-choice.figcraft`, so the seat
/// can compare native placement with the layout record.
#[derive(Component)]
pub(super) struct Part(pub String);

/// A briefing's result list as its tag draws it. The panel lists or plans the same things and
/// turns pages, so in a briefing too long for the window a list shows only its newest lines and
/// says so (#822).
struct TagList {
    /// How many lines it has, where the tag leaves some out.
    total: Option<usize>,
    /// What it leaves out, said at the heading's right.
    note: Option<String>,
    lines: Vec<pieces::Drawn>,
}

impl TagList {
    /// The fewest planned moves that a list keeps beside a commit's other results.
    const MOVES: usize = 5;

    /// The list of `entry`, `whole` or with only its newest lines. `seen` holds the factions that
    /// the briefing mentioned before it, and afterwards those that its words mention.
    fn new(entry: &briefing::Entry, whole: bool, seen: &mut [bool; 4]) -> Self {
        let kind = entry.kind;
        let mut lines = pieces::drawn(kind, &entry.items, &TAG_LIST, None, seen);
        let total = lines.len();
        let rows = |lines: &[pieces::Drawn]| -> Vec<usize> {
            lines.iter().map(pieces::Drawn::rows).collect()
        };
        let all: usize = rows(&lines).iter().sum();
        if whole || all <= pages::MOST {
            return Self {
                total: None,
                note: None,
                lines,
            };
        }
        if kind == LineKind::DoneResult {
            let newest = pages::from_newest(&rows(&lines), pages::MOST).swap_remove(0);
            lines.drain(..newest.start);
            return Self {
                total: Some(total),
                note: Some(format!(
                    "newest {} · all {total} are in the panel",
                    newest.len()
                )),
                lines,
            };
        }
        // Of what a commit does, only the moves are long, and PLANNED lists them.
        let (mut moves, others): (Vec<_>, Vec<_>) =
            lines.into_iter().partition(pieces::Drawn::moves);
        let planned = moves.len();
        let taken: usize = rows(&others).iter().sum();
        let room = pages::MOST.saturating_sub(taken).max(Self::MOVES);
        let newest = pages::from_newest(&rows(&moves), room).swap_remove(0);
        moves.drain(..newest.start);
        let note = (newest.len() < planned).then(|| {
            let shown = newest.len();
            format!("newest {shown} moves · all {planned} are in the panel")
        });
        moves.extend(others);
        Self {
            total: note.is_some().then_some(total),
            note,
            lines: moves,
        }
    }
}

/// A briefing as its tag sets it, in frame units below the tag's top.
struct TagLayout {
    title: (f32, Vec<String>),
    separator: f32,
    entries: Vec<TagEntry>,
    /// The rules line, where it has one.
    rules: (f32, Vec<String>),
    height: f32,
}

/// An entry of a [`TagLayout`]: its label's top, then what stands below that.
struct TagEntry {
    top: f32,
    body: TagBody,
}

enum TagBody {
    List(TagList),
    /// Words broken into the lines they draw, and the factions mentioned before them.
    Words(String, [bool; 4]),
}

impl TagLayout {
    /// `briefing`'s layout. Its lists are whole where it then ends above the seat cards, as the
    /// panel does.
    fn new(briefing: &Briefing) -> Self {
        let whole = Self::with(briefing, true);
        if ry(fig::PANEL[1] + whole.height) <= pages::SEAT_CARDS {
            return whole;
        }
        Self::with(briefing, false)
    }

    fn with(briefing: &Briefing, whole: bool) -> Self {
        let mut y = fig::PAD[0];
        // The title ends a gap before the reference and wraps below it (#355).
        let title = title_column(briefing.rule).lines(&briefing.title, &[false; 4]);
        let title = (y, title);
        y += fig::TITLE_LINE * title.1.len() as f32 + fig::GAP;
        let separator = y;
        y += fig::SEPARATOR + fig::GAP;
        let mut seen = [false; 4];
        let mut entries = vec![];
        for entry in &briefing.entries {
            let top = y;
            y += fig::ENTRY_VALUE_TOP;
            let body = if entry.kind.slug().is_some() {
                let list = TagList::new(entry, whole, &mut seen);
                let rows: usize = list.lines.iter().map(pieces::Drawn::rows).sum();
                y += fig::VALUE_LINE * rows as f32;
                TagBody::List(list)
            } else {
                // A labelled rule note follows the lists in grey italic; an instruction
                // stays in ink (spec #353).
                let lines = match entry.kind {
                    _ if entry.text.is_empty() => vec![],
                    LineKind::RuleNote => VALUE_NOTES.lines(&entry.text, &seen),
                    _ => VALUES.lines(&entry.text, &seen),
                };
                let before = seen;
                emblems::segments_after(&entry.text, Naming::FirstMention, false, &mut seen);
                y += fig::VALUE_LINE * lines.len() as f32;
                TagBody::Words(lines.join("\n"), before)
            };
            y += fig::GAP;
            entries.push(TagEntry { top, body });
        }
        let last = briefing.entries.last();
        let list_last = last.is_some_and(|entry| entry.kind.heading().is_some());
        let mut rules = (y, vec![]);
        if !briefing.rules.is_empty() {
            rules.1 = RULES.lines(&briefing.rules, &[false; 4]);
            y += fig::RULES_LINE * rules.1.len() as f32 + fig::PAD[2];
        } else if list_last {
            // A result list keeps the gap below it, as the frame "Briefing · Profit Close,
            // ON COMMIT (#358)" draws the plate 75.6 units below its last item.
            y += fig::PAD[2];
        } else {
            y += fig::PAD[2] - fig::GAP;
        }
        Self {
            title,
            separator,
            entries,
            rules,
            height: y,
        }
    }
}

/// What is wrong with the lines that a panel, a briefing or a popover draws for an ON COMMIT list
/// of `commit` and a DONE list of `done`.
#[cfg(test)]
pub(super) fn misdrawn(commit: &[ResultItem], done: &[ResultItem]) -> Vec<String> {
    let mut wrong = vec![];
    for (kind, items) in [(LineKind::ON_COMMIT, commit), (LineKind::DoneResult, done)] {
        let settings = [list_setting(kind), TAG_LIST].into_iter();
        for setting in settings.chain(super::popover::item_settings()) {
            wrong.extend(pieces::misdrawn(kind, items, &setting));
        }
    }
    wrong
}

/// The bottom of the briefing of `option`, in reference px from the window's top.
#[cfg(test)]
pub(super) fn briefing_bottom(view: &Observation, option: &str) -> Option<f32> {
    let briefing = briefing::content(view, option)?;
    let layout = TagLayout::new(&briefing);
    Some(ry(fig::PANEL[1] + layout.height))
}

/// How many lines each list of `option`'s briefing draws, with the note where it leaves some out.
#[cfg(test)]
pub(super) fn briefing_lists(view: &Observation, option: &str) -> Vec<(usize, Option<String>)> {
    let briefing = briefing::content(view, option).expect("a briefing");
    let entries = TagLayout::new(&briefing).entries.into_iter();
    let lists = entries.filter_map(|entry| match entry.body {
        TagBody::List(list) => Some((list.lines.len(), list.note)),
        TagBody::Words(..) => None,
    });
    lists.collect()
}

/// The briefing tag's and the active row's entities, redrawn by [`draw`].
#[derive(Component)]
pub(super) struct Tag;

/// What the briefing tag shows, as the development seat reads it.
#[derive(Component, Clone, Debug, serde::Serialize, PartialEq)]
pub(super) struct Shown {
    #[serde(flatten)]
    pub briefing: Briefing,
    pub pinned: bool,
}

/// Restyles a drawn text: Lato Bold, letter spacing, line height or alignment.
pub(super) fn style(
    commands: &mut Commands,
    entity: Entity,
    art: &Art,
    bold: bool,
    size: f32,
    spacing: f32,
    line: Option<f32>,
) {
    let mut e = commands.entity(entity);
    if bold {
        e.insert(TextFont {
            font: art.bold.clone().into(),
            font_size: size.into(),
            ..default()
        });
    }
    if spacing > 0. {
        e.insert(LetterSpacing::Px(spacing));
    }
    if let Some(line) = line {
        e.insert(LineHeight::Px(line));
    }
}

/// The commit at the panel's foot: what it reads and does for the pinned option.
struct Commit {
    label: String,
    action: Action,
    name: String,
    enabled: bool,
}

/// The confirmation label and explanation for a supported choice held by another seat.
pub(super) fn held_confirmation(owner: Faction) -> (String, String) {
    (
        format!("{}'s seat chooses", owner.name()),
        format!("Only {}'s seat can choose this option.", owner.name()),
    )
}

/// What the commit at the panel's foot reads, for the panel invariants (`discovery`).
#[cfg(test)]
pub(super) fn commit_label(view: &Observation, ui: &Interface) -> String {
    commit(view, ui).label
}

fn commit(view: &Observation, ui: &Interface) -> Commit {
    let choice = ui
        .choice
        .pinned
        .as_deref()
        .and_then(|pinned| view.choices.iter().find(|c| c.action() == pinned));
    match choice {
        Some(c) if ui.can_confirm(c) => Commit {
            label: match c.action() {
                // The gain the authority previews, possibly zero at the cap.
                act if Faction::from_pass_action(act).is_some() => c
                    .preview
                    .iter()
                    .flat_map(|p| &p.resources)
                    .map(|r| format!("Pass · +{}", resources(r.to.saturating_sub(r.from))))
                    .next()
                    .unwrap_or_else(|| {
                        if c.preview.is_some() {
                            format!("Pass · +{}", resources(0))
                        } else {
                            "Pass".into()
                        }
                    }),
                "terror" => "Choose Terror".into(),
                "rally" => "Choose Rally".into(),
                "march" => "Choose March".into(),
                "event:shaded" => "Choose shaded Event".into(),
                "event:unshaded" => "Choose unshaded Event".into(),
                crate::game::EVENT => "Choose Event".into(),
                act if planned::removes(act) => "Remove plan".into(),
                _ if let Some(offer) = c.cash_transfer.as_ref() => {
                    offer.commit_words().unwrap_or_else(|| c.label.clone())
                }
                act if act.starts_with("profit:unselect:")
                    || act.starts_with("fangio:shaded:unselect:") =>
                {
                    "Remove the selection".into()
                }
                act if let Some(ransom) = crate::game::terror::ransom_commit(view, act) => ransom,
                _ => c.label.clone(),
            },
            action: Action::Commit(c.owner, view.revision),
            name: c.id.clone(),
            enabled: true,
        },
        Some(c) if c.supported => {
            let (label, reason) = held_confirmation(c.owner);
            Commit {
                label,
                action: Action::Unsupported(reason),
                name: "choice-commit".into(),
                enabled: false,
            }
        }
        Some(c) => {
            let label = refusal_words(view, c);
            Commit {
                label,
                action: Action::Unsupported(c.explanation.clone()),
                name: "choice-commit".into(),
                enabled: false,
            }
        }
        // With no Guerrilla on the map the Event's one choice is a row (R 5.1.3).
        None if twelve_open(view)
            && !has_twelve_target(view)
            && view.removal.is_none()
            && view.transfer.is_none() =>
        {
            Commit {
                label: "Click an option to choose it".into(),
                action: Action::Unsupported(
                    "Pin Remove no Guerrillas: click it, or focus it with Tab and press Enter. This button then resolves the Event."
                        .into(),
                ),
                name: "choice-commit".into(),
                enabled: false,
            }
        }
        None if fangio_unshaded_open(view) && view.removal.is_none() && view.transfer.is_none() => {
            Commit {
                label: "Choose a City on the map".into(),
                action: Action::Unsupported(
                    "Open a City on the map to preview its shift and confirm it in its popover."
                        .into(),
                ),
                name: "choice-commit".into(),
                enabled: false,
            }
        }
        None if twelve_open(view) && view.removal.is_none() && view.transfer.is_none() => Commit {
            label: "Choose a space on the map".into(),
            action: Action::Unsupported(
                "Open a highlighted space, set the Guerrillas to return and use its Remove button."
                    .into(),
            ),
            name: "choice-commit".into(),
            enabled: false,
        },
        None if view.fangio_shaded.as_ref().is_some_and(|f| f.open)
            && view.removal.is_none()
            && view.transfer.is_none() =>
        {
            let fangio = view.fangio_shaded.as_ref().unwrap();
            let (label, explanation) = if !fangio.obsolete.is_empty() {
                (
                    "Replace or remove obsolete selection",
                    "Remove the obsolete space in the panel or pick another effect in it on the map.",
                )
            } else if fangio.selections.len() < fangio.max_effects {
                (
                    "Choose a Casino space on the map",
                    "Open a highlighted Casino space, choose its effect and commit Fangio in the panel.",
                )
            } else {
                (
                    "Click an option to choose it",
                    "Pin the commit row in the panel to resolve Fangio's shaded Event.",
                )
            };
            Commit {
                label: label.into(),
                action: Action::Unsupported(explanation.into()),
                name: "choice-commit".into(),
                enabled: false,
            }
        }
        None if view.transfer.is_some() => Commit {
            label: "Resource transfer open".into(),
            action: Action::Unsupported("Use the Resource transfer controls first.".into()),
            name: "choice-commit".into(),
            enabled: false,
        },
        None => Commit {
            label: "Click an option to choose it".into(),
            action: Action::Unsupported(
                "Pin an option first: click it, or focus it with Tab and press Enter. Its briefing stays open and this button commits it."
                    .into(),
            ),
            name: "choice-commit".into(),
            enabled: false,
        },
    }
}

/// The panel's options: every offered choice that is not a place. A choice that acts on
/// a map space is chosen on the map and nowhere else (foundation 2, #169), so the
/// panel lists none. A faction may transfer its own Cash while another decides (R 4.5.2),
/// so the panel also lists the transfers of each faction the human plays
/// (#560), even while a Resource request waits for its giver, and none of an agent's (#821).
pub(super) fn panel_options<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> impl Iterator<Item = &'a Choice> + use<'a> {
    let played = ui.played();
    let modal = super::transfer::shown(view.transfer.as_ref(), view.owner, ui);
    // Profit's +3 tags are chosen on the map; the panel lists the selected ones.
    let unselected_tag = |choice: &Choice| {
        view.profit.as_ref().is_some_and(|profit| {
            profit
                .tags
                .iter()
                .any(|tag| !tag.selected && tag.action == choice.action())
        })
    };
    view.choices.iter().filter(move |choice| {
        if choice.cash_transfer.is_some() {
            return !modal && played[choice.owner.index()];
        }
        // The asker's row stands above the asked faction's ([`pending_withdrawal`]).
        let withdraws = choice.action() == crate::game::actions::WITHDRAW;
        choice.site.is_none()
            && view.transfer.is_none()
            && !withdraws
            && (view.removal.is_none() || choice.action() == crate::game::actions::DONE_REMOVAL)
            && !unselected_tag(choice)
    })
}

/// The withdrawal that the authority offers the human who asked for Resources, in whatever
/// Operation or Event is open (#757), while the giver's modal is not shown, or for Cash to
/// Launder with (#808). The decision panel draws it as its first row.
fn pending_withdrawal<'a>(view: &'a Observation, ui: &Interface) -> Option<&'a Choice> {
    let asks_resources = matches!(view.transfer, Some(Transfer::Authorizing { .. }));
    if !(asks_resources || view.cash_request().is_some())
        || super::transfer::shown(view.transfer.as_ref(), view.owner, ui)
        || !super::execution::decision_panel(view)
    {
        return None;
    }
    view.choices.iter().find(|choice| {
        crate::game::actions::withdraws_request(choice.action()) && ui.can_confirm(choice)
    })
}

/// Whether Fangio's unshaded Event is open: its City is chosen on the map.
fn fangio_unshaded_open(view: &Observation) -> bool {
    view.fangio
        .as_ref()
        .is_some_and(|event| event.is_open() && event.text == crate::EventText::Unshaded)
}

/// Reading text replacing `fangio-map-line`'s imperative prompt while an agent holds
/// the executor of either text of Fangio (matching [`super::execution::MAP_LINE_READING`]).
const FANGIO_UNSHADED_READING: &str = "Cities are on the map; click one to preview.";
const FANGIO_SHADED_READING: &str = "Casino spaces are on the map; click one to inspect.";

/// Human map-selection instructions for Government's Laundered free Limited Operations (#898),
/// matching `terror_instruction`'s free-Operation wording; an agent-held seat replaces either
/// with [`super::execution::MAP_LINE_READING`].
const FREE_TRAIN_MAP_LINE: &str = "Choose 1 space on the map; its popover resolves the free Train.";
const FREE_ASSAULT_MAP_LINE: &str =
    "Choose 1 space on the map; its popover resolves the free Assault.";

fn panel_line_content(view: &Observation, agent: bool, line: &PanelLine) -> String {
    if !agent {
        return line.words.clone();
    }
    let flat = line.words.replace('\n', " ");
    // An instruction that opens with the map line, such as Assault's or Construct's, with
    // any Special Activity sentence after it, reads to a seat as the reading line followed
    // by the same sentence. Free Limited Train and Free Limited Assault match the same
    // reading line (#898).
    if let Some(rest) = flat.strip_prefix(super::execution::MAP_LINE) {
        if rest.is_empty() {
            return super::execution::MAP_LINE_READING.to_owned();
        }
        return MAP_LINE
            .lines(
                &format!("{}{rest}", super::execution::MAP_LINE_READING),
                &[false; 4],
            )
            .join("\n");
    }
    if matches!(flat.as_str(), FREE_TRAIN_MAP_LINE | FREE_ASSAULT_MAP_LINE) {
        return super::execution::MAP_LINE_READING.to_owned();
    }
    if line.name == "free-rally-map-line" {
        return MAP_LINE
            .lines(
                "Qualifying Base spaces are on the map; click one to inspect.",
                &[false; 4],
            )
            .join("\n");
    }
    if line.name == "fangio-map-line" {
        let reading = if view.fangio_shaded.is_some() {
            FANGIO_SHADED_READING
        } else {
            FANGIO_UNSHADED_READING
        };
        return MAP_LINE.lines(reading, &[false; 4]).join("\n");
    }
    line.words.clone()
}

/// Whether an Event of *The Twelve* or *Fangio* is open: its spaces are chosen on the map.
pub(super) fn opens_on_the_map(view: &Observation) -> bool {
    view.event_pending
        && (view.the_twelve.is_some() || view.fangio.is_some() || view.fangio_shaded.is_some())
}

/// The subtitle of such an Event, whichever faction executes it: what its text asks for, or
/// the side decision that holds the panel meanwhile.
fn map_event_subtitle(view: &Observation, agent: bool) -> String {
    let executor = view.event_executor.expect("the Event's executor").name();
    let title = view.cards.current.title;
    match &view.transfer {
        Some(Transfer::Authorizing {
            giver, recipient, ..
        }) => {
            return format!(
                "{} decides the Resource transfer\n{} has {}",
                giver.name(),
                recipient.name(),
                resources(view.resources[recipient.index()])
            );
        }
        Some(Transfer::Selecting { .. }) => {
            return format!(
                "{executor} composes the Resource transfer\n{title} stays open until resolved"
            );
        }
        None => {}
    }
    if view.removal.is_some() {
        return if agent {
            "Removal mode is on until Done.".into()
        } else {
            format!(
                "Select a marked {executor} piece on the map.\nChoose Done to return to {title}."
            )
        };
    }
    if let Some(event) = &view.the_twelve {
        return match event.targets.first() {
            Some(target) => format!(
                "Shaded Event · remove half, rounded up: {}\nEvery faction's Guerrillas count, both faces",
                target.quota
            ),
            None => {
                "Shaded Event · no Guerrilla on the map\nNo space qualifies and none returns".into()
            }
        };
    }
    match view.fangio_shaded.as_ref().map(|event| event.max_effects) {
        None => "Unshaded Event · shift a City toward Active Opposition\n1 level, or 2 levels with a 26July piece (R 1.6, 5.2)",
        Some(0) => "Shaded Event · no legal Casino space\nNo closed Casino or Available Cash with a holder",
        Some(1) => "Shaded Event · 1 of 2 spaces can resolve (R 5.1.3)\nOpen a closed Casino or place 1 Cash",
        Some(_) => "Shaded Event · 2 distinct Casino spaces\nOpen a closed Casino or place 1 Cash in each",
    }
    .into()
}

/// Whether The Twelve's shaded Event is open: its spaces are chosen on the map.
fn twelve_open(view: &Observation) -> bool {
    // While its Cash is asked about, the mix is chosen (#805).
    let event = view.the_twelve.as_ref();
    event.is_some_and(|event| event.removal.is_none()) && view.cash_question.is_none()
}

/// Whether the open Event has a space to act on: some Guerrilla is on the map.
fn has_twelve_target(view: &Observation) -> bool {
    view.the_twelve
        .as_ref()
        .is_some_and(|event| !event.targets.is_empty())
}

/// The paid Rally the panel presents: any but a finished Rally, after which the Sequence of
/// Play presents the next faction's decision (#522).
pub(super) fn shown_rally(view: &Observation) -> Option<&crate::PaidRallyView> {
    view.paid_rally
        .as_ref()
        .filter(|rally| rally.payment_open())
}

/// Whether the panel is past the action menu, so that its rows stand close together with no
/// headings, instead of under the menu's Event and Operations. The faction that decides does not
/// tell: while a request for Resources waits, it is the giver and not the one that executes
/// (#775). During Assault the rows follow the map line and the record of paid spaces (#169).
fn compact_rows(view: &Observation) -> bool {
    view.executing.is_some() || shown_rally(view).is_some()
}

/// Whether the action menu lists the card's Event: the 2nd Eligible's does only after an
/// Operation with a Special Activity (R 2.3.4).
fn lists_the_event(view: &Observation) -> bool {
    let mut choices = view.choices.iter();
    choices.any(|choice| choice.event_text().is_some())
}

/// The headings that the panel draws among its rows, each with its part's name, its top
/// (frame units) and its words. A menu without the Event has its Operations in the Event's place.
pub(super) fn sections(view: &Observation) -> Vec<(&'static str, f32, String)> {
    if compact_rows(view) {
        return vec![];
    }
    let [(_, first, _), (operations, _, words)] = fig::SECTIONS;
    if !lists_the_event(view) {
        return vec![(operations, first, words.into())];
    }
    fig::SECTIONS
        .into_iter()
        .map(|(name, top, words)| {
            let words = match name {
                "section:event" => format!(
                    "{words} · CARD {}, {}",
                    view.current_card,
                    view.cards.current.title.to_uppercase(),
                ),
                _ => words.into(),
            };
            (name, top, words)
        })
        .collect()
}

/// Visual placement of the panel's option controls: standard rows, Layout E section headings and
/// either/or Special Activity & Launder cards, or the Special Activity submenu. One builder drives
/// height, paging, focus order, hit boxes, active highlights, fit checks, and rendering.
struct PanelLayout<'a> {
    headings: Vec<SectionHeading>,
    items: Vec<PanelControl<'a>>,
    bottom: Option<f32>,
}

struct SectionHeading {
    part: String,
    top: f32,
    words: String,
    compact: bool,
}

enum PanelControl<'a> {
    /// Standard full-width option row (`ROW_X`, `top`, `ROW_W`, `ROW_H`).
    Row { choice: &'a Choice, top: f32 },
    /// Layout E two-up card (`rect = [x, y, w, h]`), for Launder or a sole Special Activity.
    Card {
        choice: &'a Choice,
        rect: [f32; 4],
        title: String,
        subtitle: String,
        pill: Option<&'static str>,
    },
    /// Layout E Special Activity gate card (when 2+ Special Activities exist beside Launder) or
    /// full-width gate row (when no Launder card stands beside it).
    ActivityGate {
        activities: Vec<&'a Choice>,
        rect: [f32; 4],
        is_card: bool,
        subtitle: String,
        pill: Option<&'static str>,
    },
    /// Full-width "Back to <Operation>" row inside Layout E's Special Activity submenu.
    ActivityBack { label: String, top: f32 },
}

impl<'a> PanelLayout<'a> {
    #[cfg(test)]
    fn top(&self) -> Option<f32> {
        let heading = self.headings.iter().map(|h| h.top);
        let item = self.items.iter().map(|item| match item {
            PanelControl::Row { top, .. } | PanelControl::ActivityBack { top, .. } => *top,
            PanelControl::Card { rect, .. } | PanelControl::ActivityGate { rect, .. } => rect[1],
        });
        heading.chain(item).reduce(f32::min)
    }
}

/// Whether the panel is inside a Special Activity's own mode, rather than its parent Operation's
/// step menu.
fn in_special_activity_mode(view: &Observation) -> bool {
    view.infiltrate_open
        || view.subvert_open
        || view.kidnap_open
        || view.assassinate_phase.is_some()
        || view.syndicate_activity_mode()
        || view
            .transport
            .as_ref()
            .is_some_and(crate::TransportView::is_open)
        || view
            .air_strike
            .as_ref()
            .is_some_and(crate::AirStrikeView::is_open)
        || view
            .reprisal
            .as_ref()
            .is_some_and(crate::ReprisalView::is_open)
}

/// Whether `choice` is a Special Activity opener listed inside an open Operation's step menu.
fn is_op_special_activity(view: &Observation, choice: &Choice) -> bool {
    let act = choice.action();
    crate::game::special_activities::SPECIAL_ACTIVITIES
        .iter()
        .any(|activity| activity.open == Some(act))
        || act == crate::game::terror::ASSASSINATE
        || (view.attack.is_some() && crate::game::attack::is_ambush(act))
}

/// Whether `act` belongs to Layout E's `TABLE ACTIONS` section.
fn is_table_action(act: &str) -> bool {
    crate::game::actions::opens_transfer(act)
        || crate::game::actions::opens_removal(act)
        || act == crate::game::actions::BACK_TO_CHOICE
}

/// The name of the open Operation for Layout E's `Back to <Operation>` submenu row.
fn open_operation_name(view: &Observation) -> &'static str {
    view.active_operation()
        .map_or("Operation", |op| op.operation().name())
}

/// Short Special Activity name for Layout E cards and gate subtitles.
fn sa_short_name(choice: &Choice) -> &str {
    let act = choice.action();
    if let Some(entry) = crate::game::special_activities::SPECIAL_ACTIVITIES
        .iter()
        .find(|activity| activity.open == Some(act))
    {
        return entry.name;
    }
    if act == crate::game::terror::ASSASSINATE {
        return "Assassinate";
    }
    if crate::game::attack::is_ambush(act) {
        return "Ambush";
    }
    let stripped = choice.label.strip_prefix("Use ").unwrap_or(&choice.label);
    stripped.split(" · ").next().unwrap_or(stripped)
}

/// Concise subtitle for the Launder card in Layout E, read directly from published
/// [`Observation`] fields (`CODING_STANDARDS.md`, "One authority").
fn launder_card_subtitle(view: &Observation, choice: &Choice) -> String {
    if choice.supported {
        return "1 Cash · free Limited Op".into();
    }
    if view.laundering_within().is_some() {
        return "Free Operation".into();
    }
    if choice.refusal == Some(Refusal::PayFirst) {
        return if view.garrison.is_some() {
            "Pay for Garrison first".into()
        } else {
            "Pay for a space first".into()
        };
    }
    if view
        .launder
        .as_ref()
        .is_some_and(|l| l.faction == choice.owner && l.phase == crate::LaunderPhase::Done)
    {
        return "Already used on card".into();
    }
    if view.special_activity.is_some() {
        return "Special Activity used".into();
    }
    if choice.refusal == Some(Refusal::EarlierStep) {
        return "Owners already asked".into();
    }
    if view.spaces.iter().all(|space| space.cash.is_empty()) {
        return "No Cash on the map".into();
    }
    "Unavailable".into()
}

/// Concise subtitle for a sole Special Activity card in Layout E.
fn single_sa_card_subtitle(view: &Observation, choice: &Choice) -> String {
    if choice.supported {
        if let Some((_, detail)) = choice.label.split_once(" · ") {
            return detail.to_owned();
        }
        return "Special Activity".into();
    }
    refusal_words(view, choice)
}

/// Partition of an open Operation's non-listed panel options into Layout E's four buckets, or
/// `None` where Layout E does not apply.
struct Sectioned<'a> {
    op_steps: Vec<&'a Choice>,
    activities: Vec<&'a Choice>,
    launder: Option<&'a Choice>,
    table_actions: Vec<&'a Choice>,
}

fn sectioned_options(view: &Observation) -> Option<Sectioned<'_>> {
    if !matches!(
        view.operation_decision(),
        Some(OperationDecision::Operation(_))
    ) || view.transfer.is_some()
        || view.removal.is_some()
        || view.cash_question.is_some()
        || in_special_activity_mode(view)
    {
        return None;
    }
    let mut op_steps = vec![];
    let mut activities = vec![];
    let mut launder = None;
    let mut table_actions = vec![];
    for choice in view.choices.iter().filter(|choice| {
        let act = choice.action();
        choice.site.is_none()
            && !planned::removes(act)
            && choice.cash_transfer.is_none()
            && choice.enemy.is_none()
    }) {
        let act = choice.action();
        if act == crate::game::launder::OPEN {
            launder = Some(choice);
        } else if is_op_special_activity(view, choice) {
            activities.push(choice);
        } else if is_table_action(act) {
            table_actions.push(choice);
        } else {
            op_steps.push(choice);
        }
    }
    if activities.is_empty() && launder.is_none() {
        return None;
    }
    Some(Sectioned {
        op_steps,
        activities,
        launder,
        table_actions,
    })
}

/// Whether `view` shows Layout E's multi-Special-Activity gate (`Special Activity` card/row).
pub(super) fn has_activity_gate(view: &Observation) -> bool {
    sectioned_options(view).is_some_and(|sectioned| sectioned.activities.len() > 1)
}

/// The briefing for Layout E's `Special Activity` gate or its submenu's `Back to <Operation>`
/// row, or `None` for any other option.
pub(super) fn activity_menu_briefing(view: &Observation, option: &str) -> Option<Briefing> {
    let Sectioned { activities, .. } = sectioned_options(view)?;
    if activities.len() <= 1 {
        return None;
    }
    if option == layout_e::SPECIAL_ACTIVITY_BACK {
        let op = open_operation_name(view);
        return Some(Briefing {
            option: option.into(),
            title: format!("Back to {op}"),
            rule: "",
            entries: vec![briefing::entry(
                "OPTION",
                format!("Return to {op} without choosing a Special Activity."),
            )],
            rules: String::new(),
        });
    }
    if option != layout_e::SPECIAL_ACTIVITY {
        return None;
    }
    let status = |c: &Choice| -> &'static str {
        if c.supported {
            "available"
        } else if c.refusal == Some(Refusal::NeedsTransfer) {
            "needs funds"
        } else if c.refusal == Some(Refusal::PayFirst) {
            "pay first"
        } else {
            "unavailable"
        }
    };
    let summary = if activities
        .iter()
        .all(|c| crate::game::attack::is_ambush(c.action()))
    {
        format!("{} Ambush choices for this space.", activities.len())
    } else {
        activities
            .iter()
            .map(|c| format!("{} ({})", sa_short_name(c), status(c)))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let (rule, sequence) = match view.operation_sequence {
        Some(crate::game::OperationSequence::FreeLimited) => (
            "R 2.3.5, 2.3.6",
            "A Launder's free Limited Operation takes no Special Activity and records no Sequence of Play box (R 2.3.5–6).",
        ),
        Some(crate::game::OperationSequence::Limited) => (
            "R 2.3.5",
            "A Limited Operation takes no Special Activity (R 2.3.5).",
        ),
        Some(crate::game::OperationSequence::SecondEligibleAfterEvent) => (
            "R 2.3.4, 2.3.6, 4.1",
            "A 2nd Eligible after the Event may accompany its Operation with a Special Activity; finishing records Operation after the Event (R 2.3.4).",
        ),
        Some(crate::game::OperationSequence::FirstEligible) | None => (
            "R 2.3.4, 2.3.6, 4.1",
            "Executing an Operation with a Special Activity records Operation + Special Activity, opening the Event to the 2nd Eligible (R 2.3.4).",
        ),
    };
    Some(Briefing {
        option: option.into(),
        title: "Special Activity".into(),
        rule,
        entries: vec![
            briefing::entry("OPTIONS", summary),
            briefing::entry("SEQUENCE OF PLAY", sequence),
            briefing::entry(
                "LAUNDER",
                "An Operation may take a Special Activity or Launder, not both (R 2.3.6, 4.1).",
            ),
        ],
        rules: "Click to view the listed Special Activities and their status; nothing commits yet."
            .into(),
    })
}

/// Gate pill and subtitle for a group of 2+ Special Activities.
fn activity_gate_summary(activities: &[&Choice]) -> (String, Option<&'static str>) {
    let subtitle = if activities
        .iter()
        .all(|c| crate::game::attack::is_ambush(c.action()))
    {
        format!("Ambush · {} options", activities.len())
    } else {
        activities
            .iter()
            .map(|c| sa_short_name(c))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let pill = if activities.iter().any(|c| c.supported) {
        None
    } else if activities
        .iter()
        .any(|c| c.refusal == Some(Refusal::NeedsTransfer))
    {
        Some("NEED FUNDS")
    } else if activities
        .iter()
        .any(|c| c.refusal == Some(Refusal::PayFirst))
    {
        Some("PAY FIRST")
    } else {
        Some("UNAVAILABLE")
    };
    (subtitle, pill)
}

/// Builds the [`PanelLayout`] with the first compact control starting at `first` (frame units).
fn build_panel_layout<'a>(view: &'a Observation, ui: &Interface, first: f32) -> PanelLayout<'a> {
    let pitch = fig::ROWS[2] - fig::ROWS[1];
    let row_gap = pitch - fig::ROW_H;

    if let Some(Sectioned {
        op_steps,
        activities,
        launder,
        table_actions,
    }) = sectioned_options(view)
    {
        if ui.choice.activity_menu && activities.len() > 1 {
            let mut headings = vec![SectionHeading {
                part: "section:special-activity".into(),
                top: first,
                words: "SPECIAL ACTIVITY · CHOOSE ONE".into(),
                compact: true,
            }];
            let mut y = first + layout_e::HEADING_TO_CONTENT;
            let mut items = vec![];
            for choice in activities {
                items.push(PanelControl::Row { choice, top: y });
                y += pitch;
            }
            items.push(PanelControl::ActivityBack {
                label: format!("Back to {}", open_operation_name(view)),
                top: y,
            });
            let bottom = Some(y + fig::ROW_H);
            return PanelLayout {
                headings: std::mem::take(&mut headings),
                items,
                bottom,
            };
        }

        let mut headings = vec![];
        let mut items = vec![];
        let mut y = first;
        let mut last_bottom: Option<f32> = None;

        for choice in op_steps {
            items.push(PanelControl::Row { choice, top: y });
            last_bottom = Some(y + fig::ROW_H);
            y += pitch;
        }

        // Section 2: Special Activity and/or Launder.
        let sec2_top = last_bottom.map_or(y, |b| b + layout_e::SECTION_GAP);
        match (activities.is_empty(), launder) {
            (false, Some(launder)) => {
                headings.push(SectionHeading {
                    part: "section:add-to-operation".into(),
                    top: sec2_top,
                    words: "ADD TO OPERATION · AT MOST ONE".into(),
                    compact: true,
                });
                let card_y = sec2_top + layout_e::HEADING_TO_CONTENT;
                let left_rect = [fig::ROW_X, card_y, layout_e::CARD_W, layout_e::CARD_H];
                let right_rect = [
                    fig::ROW_X + layout_e::CARD_W + layout_e::CARD_GAP,
                    card_y,
                    layout_e::CARD_W,
                    layout_e::CARD_H,
                ];
                if activities.len() > 1 {
                    let (subtitle, pill) = activity_gate_summary(&activities);
                    items.push(PanelControl::ActivityGate {
                        activities,
                        rect: left_rect,
                        is_card: true,
                        subtitle,
                        pill,
                    });
                } else {
                    let sa = activities[0];
                    items.push(PanelControl::Card {
                        choice: sa,
                        rect: left_rect,
                        title: sa_short_name(sa).to_owned(),
                        subtitle: single_sa_card_subtitle(view, sa),
                        pill: refusal_pill(view, sa),
                    });
                }
                items.push(PanelControl::Card {
                    choice: launder,
                    rect: right_rect,
                    title: launder.label.clone(),
                    subtitle: launder_card_subtitle(view, launder),
                    pill: refusal_pill(view, launder),
                });
                last_bottom = Some(card_y + layout_e::CARD_H);
                y = card_y + layout_e::CARD_H + row_gap;
            }
            (true, Some(launder)) => {
                headings.push(SectionHeading {
                    part: "section:add-to-operation".into(),
                    top: sec2_top,
                    words: "ADD TO OPERATION".into(),
                    compact: true,
                });
                let row_y = sec2_top + layout_e::HEADING_TO_CONTENT;
                items.push(PanelControl::Row {
                    choice: launder,
                    top: row_y,
                });
                last_bottom = Some(row_y + fig::ROW_H);
                y = row_y + pitch;
            }
            (false, None) => {
                headings.push(SectionHeading {
                    part: "section:add-to-operation".into(),
                    top: sec2_top,
                    words: "ADD TO OPERATION".into(),
                    compact: true,
                });
                let row_y = sec2_top + layout_e::HEADING_TO_CONTENT;
                if activities.len() > 1 {
                    let (subtitle, pill) = activity_gate_summary(&activities);
                    items.push(PanelControl::ActivityGate {
                        activities,
                        rect: [fig::ROW_X, row_y, fig::ROW_W, fig::ROW_H],
                        is_card: false,
                        subtitle,
                        pill,
                    });
                } else {
                    items.push(PanelControl::Row {
                        choice: activities[0],
                        top: row_y,
                    });
                }
                last_bottom = Some(row_y + fig::ROW_H);
                y = row_y + pitch;
            }
            (true, None) => {}
        }

        // Section 3: Table actions.
        if !table_actions.is_empty() {
            let sec3_top = last_bottom.map_or(y, |b| b + layout_e::SECTION_GAP);
            headings.push(SectionHeading {
                part: "section:table-actions".into(),
                top: sec3_top,
                words: "TABLE ACTIONS".into(),
                compact: true,
            });
            y = sec3_top + layout_e::HEADING_TO_CONTENT;
            for choice in table_actions {
                items.push(PanelControl::Row { choice, top: y });
                last_bottom = Some(y + fig::ROW_H);
                y += pitch;
            }
        }

        return PanelLayout {
            headings,
            items,
            bottom: last_bottom,
        };
    }

    // Standard non-sectioned layout (action menu, Event, SA mode, Launder menu, transfer/removal).
    let headings = sections(view)
        .into_iter()
        .map(|(part, top, words)| SectionHeading {
            part: part.to_owned(),
            top,
            words,
            compact: false,
        })
        .collect();
    let items: Vec<PanelControl<'a>> = rows_from(view, ui, first)
        .map(|(choice, top)| PanelControl::Row { choice, top })
        .collect();
    let withdrawal = pending_withdrawal(view, ui).map(|_| first);
    let bottom = items
        .iter()
        .filter_map(|item| match item {
            PanelControl::Row { top, .. } => Some(*top),
            _ => None,
        })
        .chain(withdrawal)
        .reduce(f32::max)
        .map(|top| top + fig::ROW_H);
    PanelLayout {
        headings,
        items,
        bottom,
    }
}

/// The panel's directly shown option rows and cards, each with its top. The planned groups and the
/// enemy pieces to remove are no rows: they stand in their own lists above ([`planned::list`],
/// [`enemy_pieces`]). Nor are the Cash transfers, which stand below them ([`transfers`]).
#[cfg(test)]
pub(super) fn panel_rows<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> impl Iterator<Item = (&'a Choice, f32)> + use<'a> {
    let layout = build_panel_layout(view, ui, rows_top(view, ui));
    let rows: Vec<(&'a Choice, f32)> = layout
        .items
        .into_iter()
        .filter_map(|item| match item {
            PanelControl::Row { choice, top } => Some((choice, top)),
            PanelControl::Card { choice, rect, .. } => Some((choice, rect[1])),
            PanelControl::ActivityGate { .. } | PanelControl::ActivityBack { .. } => None,
        })
        .collect();
    rows.into_iter()
}

/// The choices of the panel's option rows and cards (including Special Activities gated behind
/// Layout E's Special Activity card), and of the enemy pieces above them.
#[cfg(test)]
pub(super) fn rows_and_pieces<'a>(view: &'a Observation, ui: &Interface) -> Vec<&'a Choice> {
    let layout = build_panel_layout(view, ui, rows_top(view, ui));
    let mut all: Vec<&'a Choice> = vec![];
    for item in layout.items {
        match item {
            PanelControl::Row { choice, .. } | PanelControl::Card { choice, .. } => {
                all.push(choice)
            }
            PanelControl::ActivityGate { activities, .. } => all.extend(activities),
            PanelControl::ActivityBack { .. } => {}
        }
    }
    let pieces = enemy_pieces(view, ui);
    let listed = |choice: &&Choice| pieces.as_ref().is_some_and(|block| block.lists(choice));
    all.extend(view.choices.iter().filter(listed));
    all
}

/// Where the enemy pieces to remove stand, or without them the panel's first row where the rows
/// stand close together: below the planned groups, or the column of D's lists, or in the column's
/// place when there is neither.
fn below_lists(view: &Observation, ui: &Interface) -> f32 {
    planned::list(view, ui)
        .map(|list| list.rows_top())
        .or_else(|| record_rows_top(view, ui))
        .unwrap_or(fig::ROWS[0])
}

/// The enemy pieces that Attack, Ambush or Assassinate may remove, above the option rows (#846).
pub(super) fn enemy_pieces<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> Option<enemy_pieces::Block<'a>> {
    enemy_pieces::block(view, ui, below_lists(view, ui))
}

/// The top of the panel's first row where the rows stand close together.
fn rows_top(view: &Observation, ui: &Interface) -> f32 {
    rows_top_from(view, ui, below_lists(view, ui))
}

/// [`rows_top`] where the enemy pieces, or without them the rows, stand from `first`.
fn rows_top_from(view: &Observation, ui: &Interface, first: f32) -> f32 {
    enemy_pieces::block(view, ui, first).map_or(first, |block| block.rows_top())
}

/// [`panel_rows`] with the first compact row at `first`.
fn rows_from<'a>(
    view: &'a Observation,
    ui: &Interface,
    first: f32,
) -> impl Iterator<Item = (&'a Choice, f32)> + use<'a> {
    let compact = compact_rows(view);
    let one_section = !compact && !lists_the_event(view);
    let within_section_pitch = fig::ROWS[2] - fig::ROWS[1];
    let tops = if compact {
        std::array::from_fn(|i| first + i as f32 * within_section_pitch)
    } else if one_section {
        // Pass, then the Operations from the first Event row's place on.
        std::array::from_fn(|i| match i {
            0 => fig::ROWS[0],
            _ => fig::ROWS[1] + (i - 1) as f32 * within_section_pitch,
        })
    } else {
        fig::ROWS
    };
    // Rows past the authored ones keep their pitch, and the panel grows for them
    // ([`panel_growth`]).
    let last = tops[tops.len() - 1];
    let more = (1..).map(move |i| last + i as f32 * within_section_pitch);
    // An Event with a single text leaves the second Event slot empty, so that the
    // Operations still begin at their authored position.
    let single = !compact && !one_section && view.cards.current.kind == crate::EventKind::Single;
    let tops = tops
        .into_iter()
        .enumerate()
        .filter_map(move |(i, top)| (!single || i != 2).then_some(top))
        .chain(more);
    // The pending withdrawal stands on the first row.
    let tops = tops.skip(usize::from(pending_withdrawal(view, ui).is_some()));
    panel_options(view, ui)
        .filter(|choice| {
            let act = choice.action();
            !planned::removes(act) && choice.cash_transfer.is_none() && choice.enemy.is_none()
        })
        .zip(tops)
}

/// The Cash transfers of the factions the human plays, below the option rows (#821).
pub(super) fn transfers<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> Option<cash_transfers::Block<'a>> {
    transfers_from(view, ui, rows_top(view, ui))
}

/// [`transfers`] with the first compact row at `first`.
fn transfers_from<'a>(
    view: &'a Observation,
    ui: &Interface,
    first: f32,
) -> Option<cash_transfers::Block<'a>> {
    cash_transfers::block(view, ui, rows_bottom_from(view, ui, first), first)
}

/// The drawn row or card of `option` (frame units: left, top, width, height) and whether it is a
/// Layout E two-up card, or None when the panel lists none for it.
fn option_row(view: &Observation, ui: &Interface, option: &str) -> Option<([f32; 4], bool)> {
    let layout = build_panel_layout(view, ui, rows_top(view, ui));
    for item in layout.items {
        match item {
            PanelControl::Row { choice, top } if choice.action() == option => {
                return Some(([fig::ROW_X, top, fig::ROW_W, fig::ROW_H], false));
            }
            PanelControl::Card { choice, rect, .. } if choice.action() == option => {
                return Some((rect, true));
            }
            PanelControl::ActivityGate { rect, is_card, .. }
                if option == layout_e::SPECIAL_ACTIVITY =>
            {
                return Some((rect, is_card));
            }
            PanelControl::ActivityBack { top, .. } if option == layout_e::SPECIAL_ACTIVITY_BACK => {
                return Some(([fig::ROW_X, top, fig::ROW_W, fig::ROW_H], false));
            }
            _ => {}
        }
    }
    None
}

/// The bottom of the panel's last option row or line of Cash transfers (frame units), the
/// pending withdrawal's included, or None when it draws none.
fn last_row_bottom(view: &Observation, ui: &Interface) -> Option<f32> {
    last_row_bottom_from(view, ui, rows_top(view, ui))
}

/// [`last_row_bottom`] with the first compact row at `first`.
fn last_row_bottom_from(view: &Observation, ui: &Interface, first: f32) -> Option<f32> {
    transfers_from(view, ui, first)
        .map(|block| block.bottom())
        .or_else(|| rows_bottom_from(view, ui, first))
}

/// The bottom of the last option row or card, the pending withdrawal's included, with the first
/// compact row at `first`.
fn rows_bottom_from(view: &Observation, ui: &Interface, first: f32) -> Option<f32> {
    build_panel_layout(view, ui, first).bottom
}

/// How low the first of the panel's compact rows, or the enemy pieces above it, can stand (frame
/// units) for the panel to end at `limit`, in reference px from the window's top.
pub(super) fn lowest_first_row(view: &Observation, ui: &Interface, limit: f32) -> f32 {
    let rows = last_row_bottom_from(view, ui, rows_top_from(view, ui, 0.)).unwrap_or(0.);
    lowest_last(beneath_rows(view, ui), limit) - rows
}

/// How low a panel's last line or row can reach (frame units) for the panel to end at `limit`,
/// where what is drawn beneath it stands from `beneath` to `foot` at its authored place; all
/// three in reference px from the window's top.
pub(super) fn lowest_last((beneath, foot): (f32, f32), limit: f32) -> f32 {
    let [_, top, _, height] = super::PANEL;
    let growth = limit - (top + height).max(foot);
    fig::PANEL[1] + (beneath + growth - ry(fig::PANEL[1])) * fig::SCALE - fig::ROWS_GAP
}

/// The panel's lines and lists as drawn above its rows ([`panel_lines`]): a DONE list too long
/// for the panel to end above the seat cards shows one page. While a plan stands below the
/// column, DONE leaves it its share of the room ([`pages::left_for_plan`], #844).
pub(super) fn column(view: &Observation, ui: &Interface) -> PanelText {
    let text = panel_lines(view);
    if text.is_empty() {
        return text;
    }
    let first_row = lowest_first_row(view, ui, pages::SEAT_CARDS);
    let mut lowest = first_row - fig::ROWS_GAP;
    let groups = planned::removals(view, ui).count();
    if let (Some(bottom), 1..) = (text.bottom, groups) {
        let line = fig::ASSAULT_RECORD[1];
        let done = text.done_rows();
        // The lines of both lists together: all that PLANNED would have if DONE had none.
        let first = bottom - line * done as f32;
        let room = planned::lines_below(first, first_row);
        lowest = first + line * (room - pages::left_for_plan(room, done, groups)) as f32;
    }
    text.paged(lowest, ui.choice.done)
}

/// The page controls that the panel shows: DONE's, then PLANNED's.
pub(super) fn turns(view: &Observation, ui: &Interface) -> Vec<Turn> {
    if let Some(ended) = super::execution::ended_shown(view, ui) {
        return ended.column.turns();
    }
    let planned = planned::list(view, ui).map_or_else(Vec::new, |list| list.turns_to());
    column(view, ui)
        .turns()
        .into_iter()
        .chain(planned)
        .collect()
}

/// The top of the panel's enemy pieces, or without them of its first option row/heading (frame
/// units), the pending withdrawal's included, or of its Cash transfers where it has no row, or
/// None when it draws none.
#[cfg(test)]
pub(super) fn first_row_top(view: &Observation, ui: &Interface) -> Option<f32> {
    let withdrawal = pending_withdrawal(view, ui).map(|_| rows_top(view, ui));
    let layout_top = build_panel_layout(view, ui, rows_top(view, ui)).top();
    let transfers = transfers(view, ui).map(|block| block.top());
    let pieces = enemy_pieces(view, ui).map(|block| block.top());
    layout_top
        .into_iter()
        .chain(withdrawal)
        .chain(transfers)
        .chain(pieces)
        .reduce(f32::min)
}

/// How far the decision panel grows below its authored foot, in reference px. When the
/// result lists push the rows down, the panel keeps 16 reference px ([`fig::ROWS_GAP`])
/// between its last row and what is drawn beneath them: the commit, or while an agent
/// decides (#206) the inert strip's hint. The strip draws its hint whenever the panel
/// lists options; with the pending withdrawal as its only row it draws none, and the
/// panel still keeps the hint's place, so it may grow up to 26 reference px more than
/// its plate needs. The plate extends and that element moves down by this much (the
/// owner's ruling on the #363 playtest, 2026-12-01). A panel whose rows fit does not grow.
pub(super) fn panel_growth(view: &Observation, ui: &Interface) -> f32 {
    let Some(last) = last_row_bottom(view, ui) else {
        return 0.;
    };
    let (foot, _) = beneath_rows(view, ui);
    growth_past(last, foot)
}

/// How far a panel grows, in reference px, to keep [`fig::ROWS_GAP`] between `last`, the
/// bottom of its last line or row (frame units), and `foot`, the authored top of what is
/// drawn beneath it (reference px from the window's top).
pub(super) fn growth_past(last: f32, foot: f32) -> f32 {
    (ry(last) + rs(fig::ROWS_GAP) - foot).max(0.)
}

/// The top and bottom of what stands beneath the decision panel's rows at its authored
/// place, in reference px from the window's top: the commit, or while an agent decides
/// the inert strip, from its hint's place ([`super::seat_cards::strip`], which
/// [`panel`] also reads to choose between them).
fn beneath_rows(view: &Observation, ui: &Interface) -> (f32, f32) {
    if super::seat_cards::strip(view, ui).is_some() {
        (
            super::seat_cards::hint_top(),
            super::seat_cards::strip_bottom(),
        )
    } else {
        (ry(fig::COMMIT[1]), ry(fig::COMMIT[1] + fig::COMMIT[3]))
    }
}

/// Where the decision panel's parts are placed once it has grown by [`panel_growth`], in
/// reference px from the window's top, recomputed from the places the renderer uses
/// (`execution::panel`'s plate, [`primary`]'s `down`, `seat_cards::panel_strip`'s
/// `down`), for the layout invariants the commit oracle checks at every state it
/// reaches (#370).
#[cfg(test)]
#[derive(Debug, PartialEq)]
pub(super) struct PanelExtents {
    /// How far the panel grew.
    pub growth: f32,
    /// The bottom of its last option row or line of Cash transfers, or `None` when it draws none.
    pub last_row: Option<f32>,
    /// The top of what stands beneath the rows: the commit, or while an agent decides
    /// the place of the inert strip's hint, which it keeps even when the hint is not
    /// drawn.
    pub beneath: f32,
    /// The lower of the plate's bottom and the bottom of the commit or the strip,
    /// whichever is drawn.
    pub bottom: f32,
}

/// The decision panel's [`PanelExtents`] at `view` with `ui`.
#[cfg(test)]
pub(super) fn panel_extents(view: &Observation, ui: &Interface) -> PanelExtents {
    let growth = panel_growth(view, ui);
    let [_, top, _, height] = super::PANEL;
    let (beneath, foot) = beneath_rows(view, ui);
    PanelExtents {
        growth,
        last_row: last_row_bottom(view, ui).map(ry),
        beneath: beneath + growth,
        bottom: (top + height).max(foot) + growth,
    }
}

/// The top of the seat cards and Save · quit on a 16:9 window, in reference px.
#[cfg(test)]
pub(super) fn seat_cards_top() -> f32 {
    let layout: serde_json::Value =
        serde_json::from_str(include_str!("../../art/atlas/atlas-main-view.layout.json")).unwrap();
    let top = layout["areas"]["seats"]["bounds"][1].as_f64().unwrap();
    top as f32 * super::results::WINDOW_HEIGHT / 2160.
}

/// The panel's extents at `view` with `ui`, where it reaches the seat cards or, as `results`'
/// check of every panel asks, leaves less than 16 reference px below its last row.
#[cfg(test)]
pub(super) fn over_the_seat_cards(view: &Observation, ui: &Interface) -> Option<String> {
    let extents = panel_extents(view, ui);
    let last = extents.last_row.expect("the options have rows");
    let crowded = extents.bottom > seat_cards_top() || last + 16. > extents.beneath + 1e-3;
    crowded.then(|| format!("{extents:?}"))
}

/// Whether the panel shows Assault's own steps: Government executes it, and neither
/// a Resource transfer, removal mode nor a Cash-removal question holds the panel.
fn assault_open(view: &Observation) -> bool {
    view.government_assaults()
        && view.transfer.is_none()
        && view.removal.is_none()
        && view.cash_question.is_none()
}

/// Lines of a panel, each with its part's name.
pub(super) type Named = Vec<(String, String)>;

/// Items of a result list, each with its part's name.
pub(super) type Results = Vec<(String, ResultItem)>;

/// What each faction decided in the Manifesto so far: the placements, which are DONE items, and the
/// declines, which changed nothing and so are rule notes.
pub(super) fn manifesto_outcomes(view: &Observation, event: &crate::Manifesto) -> (Results, Named) {
    let outcomes = event.outcomes();
    let done = outcomes.iter().filter_map(|outcome| {
        let part = format!("manifesto-done:{}", outcome.faction().slug());
        Some((part, outcome.done(&view.spaces)?))
    });
    let declined = outcomes.iter().filter_map(|outcome| {
        let part = format!("manifesto-declined:{}", outcome.faction().slug());
        Some((part, outcome.declined_note()?))
    });
    (done.collect(), declined.collect())
}

/// A line the decision panel draws above its rows: a map instruction, a line of the
/// committed record, a result or a note. Its kind is set where it is built (#357).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PanelLine {
    /// The part's name, for example `assault-map-line` or `manifesto-done:26july`.
    pub name: String,
    pub kind: LineKind,
    /// The words; a record's are broken into the lines they draw ([`RECORD`]) and a note's
    /// into [`NOTE`]'s.
    pub words: String,
    /// The line's top in the FigCraft frame.
    pub top: f32,
}

/// A line of a [`PanelList`]: an item in words, or a line of its pieces.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PanelItem {
    /// The part's name, for example `construct-record:havana`.
    pub name: String,
    pub drawn: pieces::Drawn,
    /// The line's top in the FigCraft frame.
    pub top: f32,
}

impl PanelItem {
    /// Its words, broken into the lines they draw.
    #[cfg(test)]
    pub(super) fn words(&self) -> &str {
        self.drawn.words()
    }
}

/// A result list in D · Ruled headings: the heading's top, then the lines that draw the
/// authority's items ([`pieces::drawn`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PanelList {
    pub kind: LineKind,
    pub top: f32,
    /// The lines drawn: all of them, or those of the page shown.
    pub items: Vec<PanelItem>,
    /// The authority's items in its order, on whichever page they stand.
    pub results: Vec<ResultItem>,
    /// For an ON COMMIT list, the id of the offered commit whose list it is.
    pub commit: Option<String>,
    /// The page shown, where the list has more than one.
    pub page: Option<ShownPage>,
}

/// The page of a DONE list that the panel shows (#822).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShownPage {
    /// Its lines, and how many the list has.
    lines: Range<usize>,
    total: usize,
    /// How many rows the longest page takes. The page line stands below them on every page, so
    /// that turning one moves nothing beneath the list.
    rows: usize,
    /// How many lines the page before it and the one after it have.
    neighbours: [Option<usize>; 2],
    /// Its place, counted back from the newest page.
    back: usize,
}

/// The seat names of DONE's page controls.
const PREVIOUS: &str = "done:previous";
const NEXT: &str = "done:next";

impl PanelList {
    /// Each item as the authority words it, in its order.
    pub(super) fn said(&self) -> Vec<String> {
        said(&self.results)
    }

    /// The part name, kind and authority's words of each item shown, in the authority's order.
    #[cfg(test)]
    pub(super) fn said_items(&self) -> Vec<(String, LineKind, String)> {
        let items = self.items.iter().filter(|line| line.drawn.nth == 0);
        let mut items: Vec<_> = items.map(|line| (line.drawn.item, &line.name)).collect();
        items.sort();
        let said = |n: usize| self.results[n].text.clone();
        let items = items.into_iter();
        items
            .map(|(n, name)| (name.clone(), self.kind, said(n)))
            .collect()
    }

    /// The top of the first line shown and the bottom of the last.
    fn items_span(&self) -> (f32, f32) {
        let first = self.top + fig::LIST_ITEMS;
        let rows: usize = self.items.iter().map(|item| item.drawn.rows()).sum();
        (first, first + fig::ASSAULT_RECORD[1] * rows as f32)
    }

    /// The top of its page line, where it turns pages.
    fn page_line(&self) -> Option<f32> {
        let rows = self.page.as_ref()?.rows;
        Some(self.items_span().0 + fig::ASSAULT_RECORD[1] * rows as f32)
    }

    /// The bottom of the list, with its page line.
    fn bottom(&self) -> f32 {
        let page_line = self.page_line();
        page_line.map_or(self.items_span().1, |top| top + fig::ASSAULT_RECORD[1])
    }

    /// Its page controls: the older page's, then the newer one's.
    fn turns(&self) -> Vec<Turn> {
        let Some(page) = &self.page else {
            return vec![];
        };
        let [older, newer] = page.neighbours;
        let older = older.map(|n| pages::previous(PREVIOUS, n, Page::Done(page.back + 1)));
        let newer = newer.map(|n| pages::next(NEXT, n, Page::Done(page.back - 1)));
        older.into_iter().chain(newer).collect()
    }

    /// The list with only its page `back` from the newest, each page holding at most `room` rows.
    fn page(mut self, room: usize, back: usize) -> Self {
        let rows: Vec<usize> = self.items.iter().map(|item| item.drawn.rows()).collect();
        let pages = pages::from_newest(&rows, room);
        let back = back.min(pages.len() - 1);
        let lines = pages[back].clone();
        let older = pages.get(back + 1).map(Range::len);
        let newer = back.checked_sub(1).map(|newer| pages[newer].len());
        let total = self.items.len();
        self.items = self.items.drain(lines.clone()).collect();
        let mut top = self.items_span().0;
        for item in &mut self.items {
            item.top = top;
            top += fig::ASSAULT_RECORD[1] * item.drawn.rows() as f32;
        }
        let taken = pages.iter().map(|page| rows[page.clone()].iter().sum());
        self.page = Some(ShownPage {
            lines,
            total,
            rows: taken.max().expect("a list has a page"),
            neighbours: [older, newer],
            back,
        });
        self
    }

    /// Its heading, with how many lines it has where it turns pages.
    fn heading(&self) -> Option<String> {
        let heading = self.kind.heading()?;
        Some(match &self.page {
            Some(page) => format!("{heading} · {}", page.total),
            None => heading.to_owned(),
        })
    }
}

/// What the decision panel draws above its rows: its lines and, where the panel is
/// drawn as D's lists (Construct and Profit mode), the lists and the bottom of the
/// whole column.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct PanelText {
    pub lines: Vec<PanelLine>,
    pub lists: Vec<PanelList>,
    /// Set for a column of D's lists: the bottom of its last line or list, which the
    /// rows follow after [`fig::ROWS_GAP`]. A record column leaves it unset.
    pub bottom: Option<f32>,
    /// The factions that its lists' words mention, so that a faction's first mention keeps its
    /// name and later ones are emblems (#60).
    pub seen: [bool; 4],
}

impl From<Vec<PanelLine>> for PanelText {
    fn from(lines: Vec<PanelLine>) -> Self {
        Self {
            lines,
            ..Self::default()
        }
    }
}

impl PanelText {
    /// A column of D's lists under the instruction at the map line's place, broken
    /// where its drawn line is full ([`MAP_LINE`]), so Bevy decides no break.
    fn instructed(name: &str, words: String) -> Self {
        let [top, _] = fig::ASSAULT_MAP_LINE;
        let words = MAP_LINE.lines(&words, &[false; 4]).join("\n");
        let bottom = top + fig::SUBTITLE_LINE * words.lines().count() as f32;
        Self {
            lines: vec![PanelLine {
                name: name.into(),
                kind: LineKind::Instruction,
                words,
                top,
            }],
            bottom: Some(bottom),
            ..Self::default()
        }
    }

    /// A column of D's lists with no instruction: its first list or note stands at
    /// the map line's place.
    pub(super) fn uninstructed() -> Self {
        Self {
            bottom: Some(fig::ASSAULT_MAP_LINE[0] - fig::LIST_GAP),
            ..Self::default()
        }
    }

    /// Whether the column draws nothing.
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.lists.is_empty()
    }

    /// Adds a rule note under the column, after its lists.
    fn note(&mut self, name: &str, words: &str) {
        self.notes([(name.to_owned(), words.to_owned())]);
    }

    /// Adds rule notes under the column, after its lists, one paragraph each, with
    /// the notes' gap above the first only.
    pub(super) fn notes(&mut self, notes: impl IntoIterator<Item = (String, String)>) {
        self.notes_in(NOTE, notes);
    }

    /// Adds rule notes as [`notes`](Self::notes) does, each broken in `column`, whose
    /// naming is the one the notes are drawn with.
    pub(super) fn notes_in(
        &mut self,
        column: Italic,
        notes: impl IntoIterator<Item = (String, String)>,
    ) {
        let bottom = self.bottom.expect("Notes follow a column of D's lists");
        let mut top = bottom + fig::NOTE_GAP;
        for (name, words) in notes {
            let words = note_lines(column, &words).join("\n");
            let next = top + fig::NOTE[1] * words.lines().count() as f32;
            self.lines.push(PanelLine {
                name,
                kind: LineKind::RuleNote,
                words,
                top,
            });
            self.bottom = Some(next);
            top = next;
        }
    }

    /// Adds a DONE list under the column, of the authority's `items` each with its
    /// part name. An empty list draws nothing.
    pub(super) fn done(&mut self, items: impl IntoIterator<Item = (String, ResultItem)>) {
        self.list(LineKind::DoneResult, None, items);
    }

    /// Adds an offered commit's ON COMMIT list under the column ([`OnCommit`]), its
    /// items named `<part>:1`, `<part>:2`, …. An empty list draws nothing.
    pub(super) fn on_commit(&mut self, part: &str, list: OnCommit) {
        let lines: Vec<(LineKind, ResultItem)> = list.lines().collect();
        let Some(&(kind, _)) = lines.first() else {
            return;
        };
        self.list(
            kind,
            Some(list.choice().id.clone()),
            lines
                .into_iter()
                .enumerate()
                .map(|(i, (_, said))| (format!("{part}:{}", i + 1), said)),
        );
    }

    /// Adds a list of `kind` under the column, of the authority's `items` each with
    /// its part name. An empty list draws nothing.
    fn list(
        &mut self,
        kind: LineKind,
        commit: Option<String>,
        items: impl IntoIterator<Item = (String, ResultItem)>,
    ) {
        let bottom = self
            .bottom
            .expect("Lists are drawn in a column of D's lists");
        let (names, items): (Vec<String>, Vec<ResultItem>) = items.into_iter().unzip();
        if items.is_empty() {
            return;
        }
        // The column's lists are read together: a faction named in an earlier item
        // is an emblem here (#60).
        let mut seen = self.seen;
        let mut list = PanelList {
            kind,
            top: bottom + fig::LIST_GAP,
            items: vec![],
            results: items,
            commit,
            page: None,
        };
        let (mut top, _) = list.items_span();
        for drawn in pieces::drawn(kind, &list.results, &list_setting(kind), None, &mut seen) {
            let rows = drawn.rows();
            list.items.push(PanelItem {
                name: drawn.part(&names[drawn.item]),
                drawn,
                top,
            });
            top += fig::ASSAULT_RECORD[1] * rows as f32;
        }
        self.seen = seen;
        self.bottom = Some(list.bottom());
        self.lists.push(list);
    }

    /// The place of its DONE list among its lists.
    fn done_list(&self) -> Option<usize> {
        let done = |list: &PanelList| list.kind == LineKind::DoneResult;
        self.lists.iter().position(done)
    }

    /// How many lines its DONE list draws.
    fn done_rows(&self) -> usize {
        let list = self.done_list().map(|at| &self.lists[at]);
        let items = list.into_iter().flat_map(|list| &list.items);
        items.map(|item| item.drawn.rows()).sum()
    }

    /// The column with its DONE list on the page `back` from the newest, where the column would
    /// reach below `lowest` with the whole list. A page has up to [`pages::MOST`] lines, and what
    /// follows the list moves up.
    pub(super) fn paged(mut self, lowest: f32, back: usize) -> Self {
        let line = fig::ASSAULT_RECORD[1];
        let (Some(bottom), Some(at)) = (self.bottom, self.done_list()) else {
            return self;
        };
        let list = &self.lists[at];
        let rows = self.done_rows();
        // A hair of a line over, from the units' conversion, is no line over.
        let over = ((bottom - lowest) / line - 0.01).ceil().max(0.) as usize;
        if over == 0 {
            return self;
        }
        // The page line takes the place of one line.
        let room = rows.saturating_sub(over + 1).clamp(1, pages::MOST);
        let whole = list.bottom();
        let list = list.clone().page(room, back);
        let up = whole - list.bottom();
        self.lists[at] = list;
        for below in &mut self.lists[at + 1..] {
            below.top -= up;
            for item in &mut below.items {
                item.top -= up;
            }
        }
        for note in self.lines.iter_mut().filter(|note| note.top > whole - 1.) {
            note.top -= up;
        }
        self.bottom = Some(bottom - up);
        self
    }

    /// The page controls of its lists.
    pub(super) fn turns(&self) -> Vec<Turn> {
        self.lists.iter().flat_map(PanelList::turns).collect()
    }

    /// Those controls as stops for Tab.
    pub(super) fn focusable(&self) -> Vec<(String, Action)> {
        let turns = self.turns().into_iter();
        turns
            .map(|(name, _, page)| (name.to_owned(), Action::Page(page)))
            .collect()
    }

    /// The name, kind and words of each line and of each list's items, from the column's top. A
    /// list's items keep the authority's order and words.
    #[cfg(test)]
    fn all_lines(&self) -> Vec<(String, LineKind, String)> {
        let words = |line: &PanelLine| vec![(line.name.clone(), line.kind, line.words.clone())];
        let lines = self.lines.iter().map(|line| (line.top, words(line)));
        let lists = self.lists.iter().map(|list| (list.top, list.said_items()));
        let mut blocks: Vec<_> = lines.chain(lists).collect();
        blocks.sort_by(|a, b| a.0.total_cmp(&b.0));
        blocks.into_iter().flat_map(|(_, lines)| lines).collect()
    }
}

/// A rule note's drawn lines in [`NOTE`]'s column. A note's closing parenthesis that
/// holds a citation, such as "(local policy, #301; R 5.1.3).", stays whole on one
/// line: the measure takes it as one unit.
fn note_lines(column: Italic, words: &str) -> Vec<String> {
    const GLUE: char = '\u{a0}';
    let glued = match words.rfind(" (") {
        Some(open) if words.ends_with(").") && words[open..].contains("R ") => {
            let (head, tail) = words.split_at(open + 1);
            format!("{head}{}", tail.replace(' ', &GLUE.to_string()))
        }
        _ => words.to_owned(),
    };
    column
        .lines(&glued, &[false; 4])
        .into_iter()
        .map(|line| line.replace(GLUE, " "))
        .collect()
}

/// The Special Activities offered now inside the open Operation, in
/// the words its instructions use (CODING_STANDARDS.md, "Special Activity instruction
/// parity"), from [`crate::game::special_activities::SPECIAL_ACTIVITIES`]: "Transport",
/// "Transport or Air Strike", and with three "A, B or C".
fn open_special_activities(view: &Observation) -> Option<String> {
    let offered = |action: &str| {
        let mut choices = view.choices.iter();
        choices.any(|c| c.action() == action && c.supported)
    };
    let names: Vec<&str> = crate::game::special_activities::SPECIAL_ACTIVITIES
        .iter()
        .filter(|activity| activity.open.is_some_and(offered))
        .map(|activity| activity.name)
        .collect();
    match names.as_slice() {
        [] => None,
        [one] => Some((*one).to_owned()),
        [rest @ .., last] => Some(format!("{} or {last}", rest.join(", "))),
    }
}

/// `instructions`, followed by the Special Activities [`open_special_activities`] names. The
/// Government phases that word their own (such as Sweep's `Done`) do not call it.
fn also_special_activities(view: &Observation, instructions: String) -> String {
    match open_special_activities(view) {
        Some(activity) => format!("{instructions} You may also use {activity}."),
        None => instructions,
    }
}

/// The Assault panel's column under its cost lines (#169, D's lists in #360): the
/// line that sends the player to the map, then DONE with each paid space in the order
/// paid, in the authority's summary of what it paid and what was removed or closed.
/// Empty while the panel shows anything but Assault's own steps.
fn assault_lines(view: &Observation) -> PanelText {
    if !assault_open(view) {
        return PanelText::default();
    }
    let can_finish = view
        .choices
        .iter()
        .any(|c| c.supported && c.action() == crate::game::assault::FINISH);
    // A space that is paid for comes before any other.
    let line = if let Some(space) = &view.assault_ahead {
        format!(
            "Assault {} on the map. It is paid for.",
            view.space_name(space)
        )
    } else if let Some(outer) = view.laundering_within() {
        if view
            .choices
            .iter()
            .any(|c| c.supported && c.space().is_some())
        {
            FREE_ASSAULT_MAP_LINE.into()
        } else if can_finish {
            format!("Finish Assault to go on with {}.", outer.name())
        } else {
            "Assault 1 space on the map before finishing.".into()
        }
    } else if can_finish && view.choices.iter().all(|c| c.space().is_none()) {
        // An underfunded ordinary Assault still emits refused space choices; no space choice
        // remains once Limited Assault resolves its one space (or ordinary Assault pays all).
        if view.operation_sequence == Some(crate::game::OperationSequence::Limited) {
            "One space paid. Finish Assault to record the Limited Operation.".into()
        } else {
            "Finish Assault to record Government's action.".into()
        }
    } else {
        super::execution::MAP_LINE.into()
    };
    let mut text = PanelText::instructed("assault-map-line", also_special_activities(view, line));
    text.done(committed_done(view));
    text
}

/// What the panel says to do now in an open Terror. Kidnap has no row of its own until it opens:
/// its space's popover offers it, so the instruction names it.
fn terror_instruction(view: &Observation, faction: Faction) -> String {
    use crate::game::AssassinatePhase;
    // No step can be taken while a request waits (#769).
    if let Some(Transfer::Authorizing { giver, .. }) = view.transfer {
        return giver_decides(giver);
    }
    if view.kidnap_open {
        // A ransom that the Terror waits for says what is missing.
        let mut commits = view
            .choices
            .iter()
            .filter(|c| c.action().starts_with("kidnap:ransom"));
        if let Some(refused) = commits.find(|c| !c.supported) {
            return refused.explanation.clone();
        }
        let ransom = view.kidnap_stakes.as_ref().filter(|stakes| stakes.ransom());
        return match ransom {
            Some(stakes) => format!(
                "Choose the Guerrilla that takes 1 Cash from {}, or cancel Kidnap.",
                stakes.target.name()
            ),
            None => "Roll the die for Kidnap, or cancel it.".into(),
        };
    }
    if let Some(phase) = view.assassinate_phase {
        return match phase {
            AssassinatePhase::Space => "Choose an Assassinate space on the map.",
            AssassinatePhase::Target => "Choose one enemy piece to remove or close.",
        }
        .into();
    }
    if let Some(ahead) = view.terror.as_ref().and_then(|t| t.ahead.as_deref()) {
        let kidnap = view.choices.iter().any(|c| c.supported && c.opens_kidnap());
        let also = if kidnap {
            " You may also use Kidnap."
        } else {
            ""
        };
        return also_special_activities(
            view,
            format!(
                "Terror in {} on the map. It is paid for.{also}",
                view.space_name(ahead)
            ),
        );
    }
    if let Some(owed) = &view.owed_terror {
        let place = view.spaces.iter().find(|space| space.id == *owed);
        let name = place.map_or(owed.as_str(), |space| space.name.as_str());
        return format!("Resolve the Terror owed in {name}.");
    }
    let mut choices = view.choices.iter();
    let kidnap = choices.any(|c| c.supported && c.opens_kidnap());
    let also = if kidnap {
        " You may also use Kidnap."
    } else {
        ""
    };
    let offers = |of: &dyn Fn(&Choice) -> bool| view.choices.iter().any(of);
    if let Some(outer) = view.laundering_within() {
        return if offers(&|c| c.supported && c.space().is_some()) {
            "Choose 1 space on the map; its popover resolves the free Terror.".into()
        } else if offers(&|c| c.supported && c.action() == crate::game::terror::FINISH) {
            format!("Finish Terror to go on with {}.", outer.name())
        } else {
            "Resolve a Terror space before finishing.".into()
        };
    }
    if offers(&|c| c.supported && c.space().is_some()) {
        also_special_activities(view, format!("{}{also}", super::execution::MAP_LINE))
    } else if offers(&|c| c.supported && c.action() == crate::game::terror::FINISH) {
        also_special_activities(
            view,
            format!("Finish Terror to record {}'s action.", faction.name()),
        )
    } else if offers(&|c| c.space().is_some() && c.refusal == Some(Refusal::NeedsTransfer)) {
        also_special_activities(view, "Request a Resource transfer to fund Terror.".into())
    } else if faction == Faction::Syndicate
        && offers(&|c| {
            c.action() == crate::game::bribe::USE && (c.supported || !c.remedies.is_empty())
        })
    {
        "Use Bribe to flip a Guerrilla Underground first.".into()
    } else {
        also_special_activities(view, "Resolve a Terror space before finishing.".into())
    }
}

/// The Twelve's line when no Guerrilla is on the map: nothing changes, so it is a rule
/// note (#359's inventory).
const TWELVE_NONE: &str =
    "No Guerrilla is on the map, so the Event removes none (local policy, #301; R 5.1.3).";

/// The lines above the action rows, all drawn as D's lists (#357, #358, #360): the
/// instruction, then DONE, then ON COMMIT, then the rule notes. The Twelve's
/// record, shown while the next faction decides, is of 26July's ended Event, not this
/// decision's action, so it is a rule note (#359's Exception 1).
pub(super) fn panel_lines(view: &Observation) -> PanelText {
    if let Some(q) = &view.cash_question {
        let space = view.space_name(&q.space);
        let line = match q.phase {
            crate::CashQuestionPhase::Owner => format!(
                "Before {} removes a piece in {space}, transfer its Cash or let it go.",
                q.action.name()
            ),
            crate::CashQuestionPhase::Seize => {
                format!("Choose a Government cube in {space} to receive the seized Cash.")
            }
            crate::CashQuestionPhase::Take => format!("{}.", q.receiver_words(space)),
        };
        return PanelText::instructed("cash-question-line", line);
    }
    match view.operation_decision() {
        Some(OperationDecision::Launder(menu)) => {
            let line = match menu {
                LaunderMenu::ChoosingCash { .. } => {
                    let offers = |found: fn(&str) -> bool| {
                        let mut choices = view.choices.iter().filter(|c| c.supported);
                        choices.any(|c| found(c.action()))
                    };
                    let own = offers(|action| action.starts_with(crate::game::launder::CASH));
                    let others = offers(|action| action.starts_with(crate::game::launder::ASK));
                    let words = match (own, others) {
                        (true, true) => {
                            "Choose on the map the piece whose Cash pays for the Launder, or ask another faction to spend 1 Cash."
                        }
                        (false, _) => "Ask another faction to spend 1 Cash for the Launder.",
                        (true, false) => {
                            "Choose on the map the piece whose Cash pays for the Launder."
                        }
                    };
                    words.to_owned()
                }
                LaunderMenu::Asking { faction, .. } => format!(
                    "{} asks for 1 Cash to Launder with. Choose on the map the piece whose Cash pays, or decline.",
                    faction.name()
                ),
                LaunderMenu::ChoosingOperation { operation, .. } => format!(
                    "Choose a free Limited Operation. {} then goes on.",
                    operation.name()
                ),
            };
            let mut text = PanelText::instructed("launder-line", line);
            text.done(committed_done(view));
            return text;
        }
        Some(OperationDecision::Operation(active)) => {
            return operation_panel_lines(view, active);
        }
        None => {}
    }
    if let Some(fangio) = view.fangio_shaded.as_ref().filter(|event| event.open) {
        if view.removal.is_some() || view.transfer.is_some() {
            return PanelText::default();
        }
        let mut text = if fangio.max_effects == 0 && fangio.obsolete.is_empty() {
            PanelText::uninstructed()
        } else {
            let line = if !fangio.obsolete.is_empty() {
                "Replace or remove the obsolete selection before committing.".into()
            } else if fangio.selections.len() < fangio.max_effects {
                if fangio.selections.is_empty() {
                    format!(
                        "Choose {} distinct Casino {} on the map.",
                        fangio.max_effects,
                        if fangio.max_effects == 1 {
                            "space"
                        } else {
                            "spaces"
                        }
                    )
                } else {
                    "Choose a second distinct Casino space on the map.".into()
                }
            } else {
                "Selection ready · commit in the panel or edit on the map.".into()
            };
            PanelText::instructed("fangio-map-line", line)
        };
        if let Some(commit) = view
            .choices
            .iter()
            .find(|c| c.action() == crate::game::fangio_shaded::COMMIT)
            && !commit.on_commit().is_empty()
        {
            text.on_commit("fangio-outcome", OnCommit::of(commit));
            text.notes(
                commit
                    .rule_notes
                    .iter()
                    .enumerate()
                    .map(|(i, note)| (format!("fangio-note:{}", i + 1), note.clone())),
            );
        } else if !fangio.obsolete.is_empty()
            && let Some(commit) = view
                .choices
                .iter()
                .find(|c| c.action() == crate::game::fangio_shaded::COMMIT)
        {
            text.note("fangio-obsolete", &commit.explanation);
        } else if let Some(unselected) = &fangio.unselected {
            text.note("fangio-unselected", unselected);
        } else if fangio.selections.len() < fangio.max_effects {
            text.note(
                "fangio-incomplete",
                "1 of 2 spaces selected. Choose a second Casino space before committing (R 5.1.3).",
            );
        }
        return text;
    }
    if fangio_unshaded_open(view) {
        if view.removal.is_some() || view.transfer.is_some() {
            return PanelText::default();
        }
        return PanelText::instructed(
            "fangio-map-line",
            "Choose a City on the map to preview and confirm the shift.".into(),
        );
    }
    if let Some(event) = view.the_twelve.as_ref().filter(|_| twelve_open(view)) {
        // The executor's removal mode and transfer hold the panel: no space is chosen then.
        if view.removal.is_some() || view.transfer.is_some() {
            return PanelText::default();
        }
        let names: Vec<&str> = event
            .targets
            .iter()
            .filter_map(|t| view.spaces.iter().find(|s| s.id == t.space))
            .map(|s| s.name.as_str())
            .collect();
        let words = match (names.as_slice(), event.targets.first()) {
            ([one], Some(t)) => format!(
                "{one} has the most Guerrillas, {}. Choose it on the map.",
                t.guerrillas
            ),
            ([init @ .., last], Some(t)) => format!(
                "{} and {last} are tied at {} Guerrillas. Choose one on the map.",
                init.join(", "),
                t.guerrillas
            ),
            _ => {
                let mut text = PanelText::uninstructed();
                text.note("twelve-map-line", TWELVE_NONE);
                return text;
            }
        };
        return PanelText::instructed("twelve-map-line", words);
    }
    if let Some(event) = view.manifesto.as_ref().filter(|event| !event.complete()) {
        // While the Event is in progress, each placement made so far is a DONE item in
        // the authority's words (corrections item 13); a decline changes nothing, so it
        // is a rule note (the final review's W3).
        let mut text = if view.choices.iter().any(|c| c.supported && c.site.is_some()) {
            PanelText::instructed(
                "manifesto-map-line",
                "Choose a highlighted space to inspect its legal mixes.".into(),
            )
        } else {
            PanelText::uninstructed()
        };
        let (done, declined) = manifesto_outcomes(view, event);
        text.done(done);
        text.notes(declined);
        if !text.is_empty() {
            return text;
        }
    }
    if let Some(EventProgress::Rally(rally)) = &view.event
        && view.choices.iter().any(|c| c.site.is_some())
        && view.transfer.is_none()
        && view.removal.is_none()
    {
        let mut text = PanelText::instructed(
            "free-rally-map-line",
            match &rally.pending_exchange {
                Some(pending) => exchange_line(view, pending),
                None => "Choose a qualifying Base space on the map.".into(),
            },
        );
        text.done(free_rally_done(view, rally, "free-rally"));
        text.notes(rally.resolutions.iter().filter_map(|step| {
            let space = view.spaces.iter().find(|s| s.id == step.space)?;
            Some((
                format!("free-rally-none:{}", step.space),
                step.free_note(&space.name, rally.beneficiary)?,
            ))
        }));
        return text;
    }
    if let Some(resolve) = view
        .choices
        .iter()
        .find(|choice| choice.action() == "resolve-shaded")
    {
        // Card 17's shaded Event, pending: what resolving it flips (#360).
        let mut text = PanelText::uninstructed();
        text.on_commit("shaded-activation", OnCommit::of(resolve));
        text.notes(
            resolve
                .rule_notes
                .iter()
                .enumerate()
                .map(|(i, note)| (format!("shaded-note:{}", i + 1), note.clone())),
        );
        return text;
    }
    PanelText::default()
}

/// The lines above the action rows while `active` is the Operation governing the decision.
fn operation_panel_lines(view: &Observation, active: ActiveOperation) -> PanelText {
    // What Government's Finish leads to.
    let ends = match view.laundering_within() {
        Some(operation) => format!("go on with {}", operation.name()),
        None => "record Government's action".into(),
    };
    if view.infiltrate_open {
        return PanelText::instructed(
            "infiltrate-map-line",
            "Choose an Infiltrate space on the map.".into(),
        );
    }
    if view.subvert_open {
        return PanelText::instructed(
            "subvert-map-line",
            "Choose a Directorio-Controlled Province on the map to Subvert.".into(),
        );
    }
    if let Some(transport) = &view.transport {
        match transport.phase {
            crate::TransportPhaseView::SelectingOrigin => {
                return PanelText::instructed(
                    "transport-map-line",
                    "Choose a City or Government Base with Troops on the map.".into(),
                );
            }
            crate::TransportPhaseView::SelectingDestination => {
                let origin = transport
                    .origin
                    .as_deref()
                    .and_then(|id| {
                        view.spaces
                            .iter()
                            .find(|s| s.id == id)
                            .map(|s| s.name.as_str())
                    })
                    .unwrap_or("the selected origin");
                return PanelText::instructed(
                    "transport-map-line",
                    format!("Transport from {origin}: choose any other space on the map."),
                );
            }
            crate::TransportPhaseView::Used => {}
        }
    }
    if view
        .air_strike
        .as_ref()
        .is_some_and(crate::AirStrikeView::is_open)
    {
        return PanelText::instructed(
            "air-strike-map-line",
            "Choose a Province or economic center on the map, then the piece to strike.".into(),
        );
    }
    if let Some(reprisal) = &view.reprisal {
        match reprisal.phase {
            crate::ReprisalPhaseView::SelectingSpace => {
                return PanelText::instructed(
                    "reprisal-map-line",
                    "Choose a Government-controlled Province or City on the map.".into(),
                );
            }
            crate::ReprisalPhaseView::Relocating => {
                let space = reprisal
                    .space
                    .as_deref()
                    .and_then(|id| {
                        view.spaces
                            .iter()
                            .find(|s| s.id == id)
                            .map(|s| s.name.as_str())
                    })
                    .unwrap_or("the chosen space");
                return PanelText::instructed(
                    "reprisal-map-line",
                    format!(
                        "Reprisal in {space}: choose an adjacent space on the map, then the Guerrilla to move there."
                    ),
                );
            }
            crate::ReprisalPhaseView::Used => {}
        }
    }
    if let Some(profit) = view.profit.as_ref().filter(|profit| profit.mode) {
        let side = match profit.side {
            Some(crate::ProfitSide::Close) => "Close for Resources",
            _ => "Place Cash",
        };
        return activity_mode_lines(
            view,
            "profit",
            format!("Profit mode · choose on the map · {side}"),
            PROFIT_COMMIT,
            profit.unselected.as_deref(),
            ("profit-sides", profit_sides(view)),
        );
    }
    if let Some(muscle) = view.muscle.as_ref().filter(|muscle| muscle.mode) {
        return muscle_lines(view, muscle);
    }
    if let Some(bribe) = view.bribe.as_ref().filter(|bribe| bribe.mode) {
        return bribe_lines(view, bribe);
    }
    match active {
        ActiveOperation::GovernmentGarrison => {
            let (Some(garrison), true, true) = (
                &view.garrison,
                view.removal.is_none(),
                view.transfer.is_none(),
            ) else {
                return PanelText::default();
            };
            use crate::GarrisonPhaseView;
            let space_name = |id: Option<&str>| -> Option<&str> {
                id.and_then(|id| {
                    view.spaces
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.name.as_str())
                })
            };
            let instructions: String = match garrison.phase {
                GarrisonPhaseView::PlanningOrigin => {
                    if view
                        .choices
                        .iter()
                        .any(|c| c.action() == crate::game::garrison::COMMIT_MOVES && c.supported)
                    {
                        // Nothing is left to pay after an early payment, or in a Launder.
                        let pays = garrison.paid.is_none() && view.laundering_within().is_none();
                        if !pays && garrison.moves.is_empty() {
                            "Click a space with Government cubes to plan a move, or commit 0 moves."
                                .into()
                        } else if !pays {
                            "Plan more cube moves on the map, remove a plan, or commit.".into()
                        } else if garrison.moves.is_empty() {
                            "Click a space with Government cubes to plan a move, or pay now to move 0 cubes."
                                .into()
                        } else {
                            "Plan more cube moves on the map, remove a plan, or commit & pay."
                                .into()
                        }
                    } else if view.choices.iter().any(|c| {
                        c.action() == crate::game::garrison::COMMIT_MOVES
                            && c.refusal == Some(Refusal::NeedsTransfer)
                    }) {
                        "Request a Resource transfer to pay for Garrison, or go back.".into()
                    } else {
                        "Government cannot afford Garrison. Go back to the action choice.".into()
                    }
                }
                GarrisonPhaseView::PlanningDestination => {
                    match space_name(garrison.origin.as_deref()) {
                        Some(name) => format!(
                            "Choose a destination City or Economic Center on the map for cubes from {name}."
                        ),
                        None => "Choose a destination City or Economic Center on the map.".into(),
                    }
                }
                GarrisonPhaseView::PlanningQuantity => match &garrison.planning {
                    Some(plan) => {
                        let from = space_name(Some(plan.origin.as_str())).unwrap_or(&plan.origin);
                        let to = space_name(Some(plan.destination.as_str()))
                            .unwrap_or(&plan.destination);
                        format!(
                            "Choose Troops and Police in {to} on the map (from {from}), then plan or cancel."
                        )
                    }
                    None => "Choose Troops and Police on the map, then plan or cancel.".into(),
                },
                GarrisonPhaseView::Activating => {
                    "Choose an Economic Center on the map to Activate Underground Guerrillas."
                        .into()
                }
                GarrisonPhaseView::OptionalAssault => {
                    let target = view
                        .choices
                        .iter()
                        .any(|c| c.supported && c.action().starts_with("garrison:assault:"));
                    match (target, open_special_activities(view)) {
                        (true, Some(activity)) => format!(
                            "Choose 1 Economic Center on the map for an optional free Assault, use {activity}, or Finish Garrison."
                        ),
                        (true, None) => {
                            "Choose 1 Economic Center on the map for an optional free Assault, or Finish Garrison."
                                .into()
                        }
                        (false, Some(activity)) => format!(
                            "No eligible Economic Center has removable Active Guerrillas. Use {activity}, or Finish Garrison."
                        ),
                        (false, None) => {
                            "No eligible Economic Center has removable Active Guerrillas. Finish Garrison."
                                .into()
                        }
                    }
                }
                GarrisonPhaseView::ResolvingAssault => String::new(),
                GarrisonPhaseView::AssaultDone => match open_special_activities(view) {
                    Some(activity) => {
                        format!(
                            "Free Assault complete. Use {activity}, or Finish Garrison to {ends}."
                        )
                    }
                    None => format!("Free Assault complete. Finish Garrison to {ends}."),
                },
            };
            let instructions = if matches!(
                garrison.phase,
                GarrisonPhaseView::OptionalAssault | GarrisonPhaseView::AssaultDone
            ) {
                instructions
            } else {
                also_special_activities(view, instructions)
            };
            let mut text = PanelText::instructed("garrison-map-line", instructions);
            text.done(committed_done(view));
            text
        }
        ActiveOperation::GovernmentSweep => {
            let (Some(sweep), true, true) =
                (&view.sweep, view.removal.is_none(), view.transfer.is_none())
            else {
                return PanelText::default();
            };
            use crate::SweepPhaseView;
            let space_name = |id: Option<&str>| -> Option<&str> {
                id.and_then(|id| {
                    view.spaces
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.name.as_str())
                })
            };
            let instructions: String = match sweep.phase {
                SweepPhaseView::Planning => {
                    let back_open = view
                        .choices
                        .iter()
                        .any(|c| c.action() == crate::game::sweep::BACK && c.supported);
                    let multi_dest = sweep.destinations.len() > 1;
                    if sweep.paid.is_some() {
                        "Move adjacent Troops on the map, or commit. The spaces are paid for."
                            .into()
                    } else if view.laundering_within().is_some() && !sweep.destinations.is_empty() {
                        "Move adjacent Troops on the map, or commit.".into()
                    } else if sweep.destinations.is_empty() {
                        "Click a City or Province on the map to select a Sweep destination.".into()
                    } else if view
                        .choices
                        .iter()
                        .any(|c| c.action() == crate::game::sweep::COMMIT && c.supported)
                    {
                        let can_add_more = view.choices.iter().any(|c| {
                            c.action().starts_with(crate::game::sweep::DEST_ADD_PREFIX)
                                && c.supported
                        });
                        if can_add_more {
                            "Select more spaces or move adjacent Troops on the map, or commit & pay."
                                .into()
                        } else {
                            "Move adjacent Troops on the map, or commit & pay.".into()
                        }
                    } else if view.choices.iter().any(|c| {
                        c.action() == crate::game::sweep::COMMIT
                            && c.refusal == Some(Refusal::NeedsTransfer)
                    }) {
                        match (multi_dest, back_open) {
                            (true, true) => {
                                "Request a Resource transfer, remove a destination, or go back."
                                    .into()
                            }
                            (true, false) => {
                                "Request a Resource transfer or remove a destination.".into()
                            }
                            (false, true) => "Request a Resource transfer or go back.".into(),
                            (false, false) => "Request a Resource transfer.".into(),
                        }
                    } else {
                        match (multi_dest, back_open) {
                            (true, true) => {
                                "Not enough Resources for the selected spaces. Remove a space or go back."
                                    .into()
                            }
                            (true, false) => {
                                "Not enough Resources for the selected spaces. Remove a destination."
                                    .into()
                            }
                            (false, true) => {
                                "Not enough Resources for this space. Go back to the action choice."
                                    .into()
                            }
                            (false, false) => "Not enough Resources for this space.".into(),
                        }
                    }
                }
                SweepPhaseView::PlanningOrigin => match space_name(sweep.destination.as_deref()) {
                    Some(name) => {
                        format!("Choose an adjacent space on the map to move Troops into {name}.")
                    }
                    None => "Choose an adjacent space on the map to move Troops.".into(),
                },
                SweepPhaseView::PlanningQuantity => match &sweep.planning {
                    Some(plan) => {
                        let from = space_name(Some(plan.origin.as_str())).unwrap_or(&plan.origin);
                        let to = space_name(Some(plan.destination.as_str()))
                            .unwrap_or(&plan.destination);
                        format!(
                            "Choose Troops in {to} on the map (from {from}), then plan or cancel."
                        )
                    }
                    None => "Choose Troops to move on the destination, then plan or cancel.".into(),
                },
                SweepPhaseView::Activating => {
                    "Choose a selected space on the map to Activate Underground Guerrillas.".into()
                }
                SweepPhaseView::Done => match open_special_activities(view) {
                    Some(activity) => {
                        format!("Sweep complete. Use {activity}, or Finish Sweep to {ends}.")
                    }
                    None => format!("Sweep complete. Finish Sweep to {ends}."),
                },
            };
            let instructions = if sweep.phase == SweepPhaseView::Done {
                instructions
            } else {
                also_special_activities(view, instructions)
            };
            let mut text = PanelText::instructed("sweep-map-line", instructions);
            text.done(committed_done(view));
            text
        }
        ActiveOperation::GovernmentTrain => {
            let (Some(train), true, true) =
                (&view.train, view.removal.is_none(), view.transfer.is_none())
            else {
                return PanelText::default();
            };
            use crate::TrainPhaseView;
            let free = view.laundering_within().is_some();
            let space_name = |id: Option<&str>| -> Option<&str> {
                id.and_then(|id| {
                    view.spaces
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.name.as_str())
                })
            };
            let instructions: String = match train.phase {
                TrainPhaseView::PlacingCubes => match space_name(
                    train.placing.as_ref().map(|p| p.space.as_str()),
                ) {
                    Some(name) if train.placing.as_ref().is_some_and(|placing| placing.paid) => {
                        format!(
                            "Choose Troops and Police to place in {name} (up to 4 Available cubes), then confirm. It is paid for."
                        )
                    }
                    Some(name) => format!(
                        "Choose Troops and Police to place in {name} (up to 4 Available cubes), then confirm or cancel."
                    ),
                    None => "Choose Troops and Police to place (up to 4 Available cubes), then confirm or cancel.".into(),
                },
                TrainPhaseView::ChoosingBaseSpace => if free {
                    "Choose the free Train space on the map to replace 2 cubes with 1 Government Base."
                } else {
                    "Choose a paid Train space on the map to replace 2 cubes with 1 Government Base."
                }
                .into(),
                TrainPhaseView::ChoosingBaseCubes => match space_name(train.base_space.as_deref()) {
                    Some(name) => format!(
                        "Choose 2 Government cubes in {name} to replace with 1 Available Government Base."
                    ),
                    None => "Choose which 2 Government cubes to replace with 1 Available Government Base.".into(),
                },
                TrainPhaseView::AssigningBaseCash => match space_name(train.base_space.as_deref()) {
                    Some(name) => format!(
                        "Choose each replaced holder's Cash destination in {name}, then commit or cancel."
                    ),
                    None => "Choose each replaced holder's Cash destination, then commit or cancel."
                        .into(),
                },
                TrainPhaseView::ChoosingCivicSpace => if free {
                    "Choose the free Train space on the map for Civic Action (4 Resources per step)."
                } else {
                    "Choose a paid Train space on the map for Civic Action (4 Resources per step)."
                }
                .into(),
                TrainPhaseView::CivicActionActive => {
                    let where_phrase =
                        space_name(train.civic_action.as_ref().map(|c| c.space.as_str()))
                            .map_or_else(|| "this space".to_owned(), str::to_owned);
                    if view
                        .choices
                        .iter()
                        .any(|c| c.action() == "train:civic:step" && c.supported)
                    {
                        format!(
                            "Spend 4 Resources for another Civic Action step in {where_phrase}, or Finish Train."
                        )
                    } else if view.choices.iter().any(|c| {
                        c.action() == "train:civic:step"
                            && c.refusal == Some(Refusal::NeedsTransfer)
                    }) {
                        format!(
                            "Request a Resource transfer for another Civic Action step in {where_phrase}, or Finish Train."
                        )
                    } else {
                        format!(
                            "Civic Action complete in {where_phrase}. Finish Train to {ends}."
                        )
                    }
                }
                TrainPhaseView::FollowUpDone => {
                    if let Some(activity) = open_special_activities(view) {
                        format!(
                            "Follow-up complete. Use {activity}, or Finish Train to {ends}."
                        )
                    } else {
                        format!("Follow-up complete. Finish Train to {ends}.")
                    }
                }
                TrainPhaseView::SelectingSpace
                    if view
                        .choices
                        .iter()
                        .any(|c| c.supported && c.space().is_some()) =>
                {
                    if free {
                        FREE_TRAIN_MAP_LINE.into()
                    } else {
                        super::execution::MAP_LINE.into()
                    }
                }
                TrainPhaseView::SelectingSpace if !train.paid.is_empty() => {
                    if free {
                        let has_followup = view.choices.iter().any(|c| {
                            c.supported
                                && matches!(
                                    c.action(),
                                    crate::game::train::FOLLOWUP_BASE
                                        | crate::game::train::FOLLOWUP_CIVIC
                                )
                        });
                        if has_followup {
                            format!(
                                "Choose a follow-up in the free Train space, or Finish Train to {ends}."
                            )
                        } else {
                            format!("Finish Train to {ends}.")
                        }
                    } else {
                        "Choose a follow-up in one paid space, or Finish Train.".into()
                    }
                }
                TrainPhaseView::SelectingSpace
                    if view.choices.iter().any(|c| {
                        c.space().is_some() && c.refusal == Some(Refusal::NeedsTransfer)
                    }) =>
                {
                    "Request a Resource transfer to fund Train.".into()
                }
                TrainPhaseView::SelectingSpace => {
                    if free {
                        "Train in 1 space on the map before finishing.".into()
                    } else {
                        "Pay for a Train space on the map before finishing.".into()
                    }
                }
            };
            let instructions = if train.phase == TrainPhaseView::FollowUpDone {
                instructions
            } else {
                also_special_activities(view, instructions)
            };
            let mut text = PanelText::instructed("train-map-line", instructions);
            text.done(committed_done(view));
            text
        }
        ActiveOperation::Terror => {
            let Some(terror) = &view.terror else {
                return PanelText::default();
            };
            // A side decision offers none of Terror's own steps.
            let aside = matches!(view.transfer, Some(Transfer::Selecting { .. }));
            let mut text = if aside || view.removal.is_some() {
                PanelText::uninstructed()
            } else {
                PanelText::instructed("terror-map-line", terror_instruction(view, terror.faction))
            };
            text.done(committed_done_for(view, terror.faction));
            text
        }
        ActiveOperation::March => {
            let (Some(march), true, true) =
                (&view.march, view.removal.is_none(), view.transfer.is_none())
            else {
                return PanelText::default();
            };
            let mut text = PanelText::instructed(
                "march-map-line",
                also_special_activities(view, march.instruction().into()),
            );
            text.done(committed_done_for(view, march.faction()));
            text
        }
        ActiveOperation::Attack => {
            let Some(attack) = &view.attack else {
                return PanelText::default();
            };
            // A side decision offers none of Attack's own steps.
            let aside = matches!(view.transfer, Some(Transfer::Selecting { .. }));
            let mut text = if aside || view.removal.is_some() {
                PanelText::uninstructed()
            } else {
                PanelText::instructed("attack instruction", attack_instruction(view, attack))
            };
            text.done(committed_done(view));
            text
        }
        ActiveOperation::PaidRally => {
            let Some(rally) = shown_rally(view) else {
                return PanelText::default();
            };
            let mut text = if view.transfer.is_none() && view.removal.is_none() {
                let line = if let Some(pending) = &rally.pending_exchange {
                    exchange_line(view, pending)
                } else if let Some(space) = &rally.ahead {
                    format!(
                        "Rally in {} on the map. It is paid for.",
                        view.space_name(space)
                    )
                } else if let Some(outer) = view.laundering_within() {
                    if rally.resolutions.is_empty() {
                        "Choose 1 space on the map for the free Limited Rally.".into()
                    } else {
                        format!(
                            "Free Limited Rally complete. Finish Rally to go on with {}.",
                            outer.name()
                        )
                    }
                } else if view
                    .choices
                    .iter()
                    .any(|choice| choice.site.is_some() && choice.supported)
                {
                    if view
                        .choices
                        .iter()
                        .any(|c| c.action() == "paid-rally:finish" && c.supported)
                    {
                        "Choose a space on the map or finish Rally.".into()
                    } else {
                        "Choose a space on the map.".into()
                    }
                } else if view.eligibility.follows_first_operation(rally.faction)
                    && !rally.resolutions.is_empty()
                {
                    "Limited Rally's one space is paid. Finish Rally records the Limited Operation (R 2.3.5)."
                        .into()
                } else {
                    "No spaces can be paid for now.".into()
                };
                PanelText::instructed("rally-map-line", also_special_activities(view, line))
            } else {
                PanelText::uninstructed()
            };
            text.done(rally_done(view, rally));
            // A paid space whose Rally moved nothing, or a flip that carried Cash, is a rule note.
            text.notes(rally.resolutions.iter().filter_map(|step| {
                let space = view.spaces.iter().find(|space| space.id == step.space)?;
                Some((
                    format!("rally-none:{}", step.space),
                    step.paid_note(&space.name, rally.faction)?,
                ))
            }));
            text
        }
        ActiveOperation::SyndicateConstruct => {
            if view.transfer.is_some() || view.removal.is_some() {
                return PanelText::default();
            }
            let line = if let Some(space) = &view.construct_ahead {
                format!(
                    "Construct in {} on the map. It is paid for.",
                    view.space_name(space)
                )
            } else if view.construct_paid.is_empty() {
                super::execution::MAP_LINE.into()
            } else if !view.eligibility.construct_limited() {
                if view
                    .choices
                    .iter()
                    .any(|c| c.supported && c.space().is_some())
                {
                    "Choose another space or finish Construct.".to_owned()
                } else {
                    // The box the authority records at Finish.
                    view.construct_box.map_or_else(
                        || "Finish to record the Operation.".to_owned(),
                        |record| format!("Finish to record {}.", record.record_words()),
                    )
                }
            } else {
                "One space paid. Finish to record the Limited Operation.".into()
            };
            let mut text =
                PanelText::instructed("construct-map-line", also_special_activities(view, line));
            text.done(construct_done(view));
            text
        }
        ActiveOperation::GovernmentAssault => assault_lines(view),
    }
}

/// Each space Construct paid for, in the order paid, with its part name: its DONE items
/// in the authority's words.
fn construct_paid(view: &Observation) -> impl Iterator<Item = (String, ResultItem)> + '_ {
    view.construct_paid.iter().map(|paid| {
        let space = view
            .spaces
            .iter()
            .find(|space| space.id == paid.space)
            .expect("A paid Construct space is on the map");
        (
            format!("construct-record:{}", paid.space),
            paid.done(&space.name),
        )
    })
}

/// What Construct has done, under DONE: each paid space (with any paid-ahead or Laundered
/// steps in order), then what its committed Special Activity did. Its Finish briefing and ended
/// panel repeat them.
pub(super) fn construct_done(view: &Observation) -> Results {
    committed_done_for(view, Faction::Syndicate)
}

/// What the Special Activity committed in Syndicate's Operation did, one DONE item each in
/// the authority's words: Profit's Cash placed with its holder and owner, or its Casinos
/// closed and Cash removed (R 4.5.1–4.5.2), Muscle's cubes moved (R 4.5.3), or Bribe's
/// payment and pieces (R 4.5.4). An Operation takes one (R 4.1). The first is
/// `profit-record`, `muscle-record` or `bribe-record`, the rest `<part>-record:<n>`.
pub(super) fn syndicate_activity_done(
    view: &Observation,
) -> impl Iterator<Item = (String, ResultItem)> + '_ {
    let profit = view.profit.iter().filter(|profit| profit.committed);
    let muscle = view.muscle.iter().filter(|muscle| muscle.committed);
    let bribe = view.bribe.iter().filter(|bribe| bribe.committed);
    let named = |part, done| {
        std::iter::zip(1.., done).map(move |(n, item): (usize, &ResultItem)| {
            let name = match n {
                1 => format!("{part}-record"),
                n => format!("{part}-record:{n}"),
            };
            (name, item.clone())
        })
    };
    profit
        .flat_map(move |profit| named("profit", &profit.done))
        .chain(muscle.flat_map(move |muscle| named("muscle", &muscle.done)))
        .chain(bribe.flat_map(move |bribe| named("bribe", &bribe.done)))
}

/// The panel while a Special Activity of Syndicate's pauses its Operation, as D's lists
/// (#358): Profit mode (B+, #346, #347), Muscle mode (#558) and Bribe mode (#559). It says
/// what to choose on the map, lists the Operation's paid spaces under DONE and what the selection would do, the
/// `commit` row's own list, whole (the final review's S2), under ON COMMIT, then adds what
/// the selection lacks and the mode's own `note`. The rows hold the selection, the commit and
/// the ways out. `part` begins the other parts' names, as in `profit-map-line`.
fn activity_mode_lines(
    view: &Observation,
    part: &str,
    instruction: String,
    commit: &str,
    unselected: Option<&str>,
    note: (&str, String),
) -> PanelText {
    let mut text = PanelText::instructed(&format!("{part}-map-line"), instruction);
    text.done(construct_paid(view));
    if let Some(rally) = shown_rally(view).filter(|r| r.faction == Faction::Syndicate) {
        text.done(rally_done(view, rally));
    }
    if view
        .march
        .as_ref()
        .is_some_and(|m| m.faction() == Faction::Syndicate)
        || view
            .terror
            .as_ref()
            .is_some_and(|t| t.faction == Faction::Syndicate)
    {
        text.done(committed_done(view));
    }
    if let Some(commit) = view.choices.iter().find(|c| c.action() == commit) {
        text.on_commit(&format!("{part}-outcome"), OnCommit::of(commit));
    }
    if let Some(unselected) = unselected {
        text.note(&format!("{part}-unselected"), unselected);
    }
    text.note(note.0, &note.1);
    text
}

/// That the paused Operation resumes when the Special Activity `name` is done.
fn activity_pause(view: &Observation, name: &str) -> String {
    format!(
        "{} resumes when {name} is done.",
        super::transfer::activity(view)
    )
}

/// Muscle mode's instruction, over the panel it shares ([`activity_mode_lines`]).
fn muscle_lines(view: &Observation, muscle: &crate::MuscleView) -> PanelText {
    let destination = muscle
        .destination
        .as_ref()
        .and_then(|id| view.spaces.iter().find(|space| space.id == *id));
    let instruction = match (destination, muscle.kind) {
        (Some(space), Some(kind)) => format!(
            "Muscle mode · choose 1 or 2 {} on the map · to {}",
            crate::game::muscle::kind_name(kind),
            space.name
        ),
        _ => "Muscle mode · choose a destination on the map".to_owned(),
    };
    activity_mode_lines(
        view,
        "muscle",
        instruction,
        crate::game::muscle::COMMIT,
        muscle.unselected.as_deref(),
        ("muscle-pause", activity_pause(view, "Muscle")),
    )
}

/// Bribe mode's instruction, over the panel it shares ([`activity_mode_lines`]).
fn bribe_lines(view: &Observation, bribe: &crate::BribeView) -> PanelText {
    let space = bribe
        .space
        .as_ref()
        .and_then(|id| view.spaces.iter().find(|space| space.id == *id));
    let instruction = match (space, bribe.full_selection()) {
        (None, _) => "Bribe mode · choose a piece on the map".to_owned(),
        (Some(space), None) => format!("Bribe mode · choose up to 2 pieces in {}", space.name),
        (Some(space), Some(chosen)) => format!("Bribe mode · {chosen} chosen in {}", space.name),
    };
    activity_mode_lines(
        view,
        "bribe",
        instruction,
        crate::game::bribe::COMMIT,
        bribe.unselected.as_deref(),
        ("bribe-pause", activity_pause(view, "Bribe")),
    )
}

/// The Profit commit's action (`profit:commit`).
const PROFIT_COMMIT: &str = "profit:commit";

/// Profit mode's statement of its two sides and of its Operation's pause (frame "B+
/// Profit mode merged").
fn profit_sides(view: &Observation) -> String {
    format!(
        "Profit takes one side or the other, not both (R 4.5.1). {}",
        activity_pause(view, "Profit")
    )
}

/// What card 17's free `rally` has done, in order: each space that changed, then its Cash moves,
/// their rows named after `prefix`.
pub(super) fn free_rally_done(view: &Observation, rally: &crate::Rally, prefix: &str) -> Results {
    let done = rally.resolutions.iter().flat_map(|step| {
        let id = &step.space;
        let space = view.spaces.iter().find(|space| space.id == *id);
        let item = space.and_then(|space| step.free_done(&space.name, rally.beneficiary));
        let item = item.map(|item| (format!("{prefix}-record:{id}"), item));
        let cash = step.cash_done().into_iter().enumerate();
        let cash = cash.map(move |(n, item)| (format!("{prefix}-cash:{id}:{}", n + 1), item));
        item.into_iter().chain(cash)
    });
    done.collect()
}

/// What the open Base `pending` exchange waits for.
fn exchange_line(view: &Observation, pending: &PendingExchange) -> String {
    let space_name = view
        .spaces
        .iter()
        .find(|s| s.id == pending.space)
        .map_or(pending.space.as_str(), |s| s.name.as_str());
    let offers = |step: &dyn Fn(ExchangeStep) -> bool| {
        (view.choices.iter()).any(|c| c.supported && c.exchange_step().is_some_and(step))
    };
    if offers(&|step| matches!(step, ExchangeStep::Cash { .. })) {
        format!("Choose Cash destination in {space_name} on the map, or cancel below.")
    } else if offers(&|step| step == ExchangeStep::Commit) {
        format!("Confirm {space_name}'s Base exchange on the map, or cancel below.")
    } else if offers(&|step| step == ExchangeStep::Rechoose) {
        format!(
            "Pending Base exchange in {space_name} cannot commit now. Change Cash destination or cancel below."
        )
    } else {
        format!(
            "Pending Base exchange in {space_name} is obsolete. Cancel the pending Base exchange below."
        )
    }
}

/// What a paid Rally, the card's newest Operation, has done, in the order paid: each space,
/// then its Cash moves, with 26July's Infiltrate or Directorio's Subvert where it came. In
/// Syndicate's Rally what its committed Special Activity did follows (#556, #558, #559), as
/// Construct lists it.
pub(super) fn rally_done(view: &Observation, rally: &crate::PaidRallyView) -> Results {
    committed_done_for(view, rally.faction)
}

/// The rows follow the column of D's lists after [`fig::ROWS_GAP`] (16 reference px,
/// spec #353), or start in its place when the panel draws no column.
fn record_rows_top(view: &Observation, ui: &Interface) -> Option<f32> {
    let text = column(view, ui);
    if text.is_empty() {
        return None;
    }
    text.bottom.map(|bottom| bottom + fig::ROWS_GAP)
}

/// Draws a result list of D · Ruled headings at the rows' left: its heading in the
/// section labels' small capitals, the rule beside its items in `faction`'s colour
/// (solid for DONE, the faction's authored dash repeated for ON COMMIT), and each item
/// in ink after its mark, which only an item's first line carries. The heading
/// carries the list for the seat ([`results::Listed`]).
pub(super) fn draw_list(
    commands: &mut Commands,
    art: &Art,
    list: &PanelList,
    faction: Faction,
    s: f32,
    o: Vec2,
) {
    let (Some(heading), Some(slug)) = (list.heading(), list.kind.slug()) else {
        return;
    };
    let name = format!("results-label:{slug}");
    let label = text(
        commands,
        art,
        heading,
        rx(fig::ROW_X),
        ry(list.top),
        rs(fig::ROW_W),
        rs(fig::CAPS_SIZE),
        s,
        o,
        5,
    );
    commands.entity(label).insert((
        TextColor(QUIET),
        Part(name.clone()),
        results::Listed {
            part: name,
            kind: list.kind,
            items: list.said(),
        },
    ));
    style(
        commands,
        label,
        art,
        true,
        rs(fig::CAPS_SIZE) * s,
        rs(fig::CAPS_SPACING) * s,
        None,
    );
    let (top, bottom) = list.items_span();
    let rule = list_rule(
        commands,
        art,
        list.kind,
        faction,
        rect(fig::ROW_X, top, fig::LIST_RULE_W, bottom - top),
        s,
        o,
    );
    commands
        .entity(rule)
        .insert((GlobalZIndex(5), Part(format!("results-rule:{slug}"))));
    let [_, _, size, height] = fig::ASSAULT_RECORD;
    let ([mx, my, mw, mh], [tx, tw]) = list_place(list.kind);
    for item in &list.items {
        if let Some(mark) = item.drawn.mark(list.kind) {
            let at = rect(fig::ROW_X + mx, item.top + my, mw, mh);
            let mark = picture(commands, art, mark, at, s, o, 5);
            commands
                .entity(mark)
                .insert(Part(format!("results-mark:{}", item.name)));
        }
        let words = match &item.drawn.body {
            Body::Pieces(laid) => {
                let at = [fig::ROW_X + tx, item.top];
                let named = (&*item.name, list.kind);
                laid.draw(commands, art, at, size, named, s, o);
                continue;
            }
            Body::Words(words) => words.clone(),
        };
        let words = text(
            commands,
            art,
            Prose::first_mention(words, item.drawn.before),
            rx(fig::ROW_X + tx),
            ry(item.top),
            rs(tw),
            rs(size),
            s,
            o,
            5,
        );
        // Drawn as `list_item` broke it (`lettering`).
        commands.entity(words).insert((
            TextColor(INK),
            list.kind,
            Part(item.name.clone()),
            TextLayout::no_wrap(),
        ));
        style(commands, words, art, false, 0., 0., Some(rs(height) * s));
    }
    if let (Some(page), Some(line)) = (&list.page, list.page_line()) {
        // The lines and their page line turn the page under the wheel ([`pages::wheel`]).
        let [x, y, w, h] = rect(fig::ROW_X, top, fig::ROW_W, line + height - top);
        commands.spawn((
            UiRoot,
            pages::DoneLines,
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + x * s),
                top: px(o.y + y * s),
                width: px(w * s),
                height: px(h * s),
                ..default()
            },
            GlobalZIndex(2),
            Pickable::default(),
        ));
        let shown = (page.lines.clone(), page.total);
        pages::draw(commands, art, shown, list.turns(), [tx, line], slug, s, o);
    }
}

/// A result list's rule at `place` (reference pixels, as [`rect`] gives): solid in
/// `faction`'s colour for DONE, or ON COMMIT's authored dash for `faction`, which PLANNED
/// uses too, repeated down its length at the dash's own scale (`atlas-results.vectorcraft`). The caller
/// sets its layer and part.
pub(super) fn list_rule(
    commands: &mut Commands,
    art: &Art,
    kind: LineKind,
    faction: Faction,
    place: [f32; 4],
    s: f32,
    o: Vec2,
) -> Entity {
    let [x, y, w, h] = place;
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(o.x + x * s),
        top: px(o.y + y * s),
        width: px(w * s),
        height: px(h * s),
        ..default()
    };
    match kind.dash(faction) {
        Some(dash) => commands
            .spawn((
                UiRoot,
                ImageNode::new(art.images[&dash].clone()).with_mode(NodeImageMode::Tiled {
                    tile_x: false,
                    tile_y: true,
                    // Bevy repeats a tile of the image's pixel height × this value:
                    // one period of the dash, 18.9 frame units, at this window's scale.
                    stretch_value: rs(fig::DASH_PERIOD) * s / (fig::DASH_PERIOD * fig::DASH_EXPORT),
                }),
                node,
                Pickable::IGNORE,
            ))
            .id(),
        None => commands
            .spawn((
                UiRoot,
                BackgroundColor(super::victory::color(faction)),
                node,
                Pickable::IGNORE,
            ))
            .id(),
    }
}

/// Who answers a waiting Resource request.
fn giver_decides(giver: Faction) -> String {
    format!("{} decides the Resource transfer", giver.name())
}

/// The subtitle's rule note: a previous faction's recorded action, shown while the
/// next faction decides. It is not a result of this decision's action (#359's
/// Exception 1), so it is drawn as a rule note in grey italic, its words kept.
pub(super) fn subtitle_note(view: &Observation) -> Option<String> {
    if view.cash_question.is_some() || view.cash_request().is_some() {
        return None;
    }
    // Removal in a paid Rally has two lines of its own.
    let rally_s_own = shown_rally(view).is_some() && view.removal.is_some();
    if rally_s_own {
        return None;
    }
    if !view.event_pending
        && let Some(last) = view.eligibility.card_actions.last()
    {
        return match last.kind {
            // The committed balances, which a later transfer cannot change.
            crate::CardActionKind::Pass { from, to } => Some(format!(
                "{} Passed · +{} ({from} → {to}) (R 2.3.3)",
                last.faction.name(),
                to.saturating_sub(from),
            )),
            crate::CardActionKind::OperationOnly(_)
            | crate::CardActionKind::LimitedOperation(_) => Some(format!(
                "{} recorded {} (R 2.3.4)",
                last.faction.name(),
                view.eligibility.recorded_box(last.faction)?.name()
            )),
            crate::CardActionKind::Event(text) => {
                let side = match text {
                    Some(crate::EventText::Unshaded) => "unshaded ",
                    Some(crate::EventText::Shaded) => "shaded ",
                    None => "",
                };
                Some(format!(
                    "{} executed the {side}Event (R 2.3.4)",
                    last.faction.name()
                ))
            }
            // What it opened is chosen at the menu alone.
            crate::CardActionKind::OperationWithSpecialActivity {
                special_activity, ..
            } if view.executing.is_none() => Some(format!(
                "{}'s {} opened the Event (R 2.3.4)",
                last.faction.name(),
                special_activity.name()
            )),
            crate::CardActionKind::OperationWithSpecialActivity { .. }
            | crate::CardActionKind::OperationAfterEvent { .. } => None,
        };
    }
    None
}

/// The panel's two lines under its heading: where the match stands, and how the human
/// works the rows, which an `agent`'s panel says above its strip instead.
pub(super) fn panel_subtitle(view: &Observation, executor: Faction, agent: bool) -> String {
    const BRIEFING_HINT: &str = "Hover or focus an option for its briefing · click to pin it";
    if let Some(q) = &view.cash_question {
        let space = view.space_name(&q.space);
        let action = match q.action {
            crate::CashQuestionAction::GarrisonAssault => "Free Assault",
            action => action.name(),
        };
        return if q.total > 1 {
            format!("{action} · {space} · {}/{}", q.marker, q.total)
        } else {
            format!("{action} · {space}")
        };
    }
    match view.operation_decision() {
        Some(OperationDecision::Launder(menu)) => {
            let position = match menu {
                LaunderMenu::Asking {
                    faction, operation, ..
                } => format!("Launder · {}'s {}", faction.name(), operation.name()),
                LaunderMenu::ChoosingCash { faction, .. }
                | LaunderMenu::ChoosingOperation { faction, .. } => executing_line(view, faction),
            };
            return if agent || subtitle_note(view).is_some() {
                position
            } else {
                format!("{position}\n{BRIEFING_HINT}")
            };
        }
        Some(OperationDecision::Operation(active)) => {
            if view.infiltrate_open {
                return "Special Activity · 0 Resources".into();
            }
            if view.subvert_open {
                return "Special Activity · gains Resources".into();
            }
            if view
                .transport
                .as_ref()
                .is_some_and(crate::TransportView::is_open)
                || view
                    .air_strike
                    .as_ref()
                    .is_some_and(crate::AirStrikeView::is_open)
                || view
                    .reprisal
                    .as_ref()
                    .is_some_and(crate::ReprisalView::is_open)
            {
                return "Special Activity · 0 Resources".into();
            }
            match active {
                ActiveOperation::Attack => {
                    let faction = view
                        .attack
                        .as_ref()
                        .map_or(executor, crate::Attack::faction);
                    // Its instruction says who decides while a request waits (#769).
                    return executing_line(view, faction);
                }
                ActiveOperation::PaidRally => {
                    if let Some(rally) = shown_rally(view) {
                        let faction = rally.faction;
                        if let Some(Transfer::Authorizing { giver, .. }) = view.transfer {
                            return giver_decides(giver);
                        }
                        if view.removal.is_some() {
                            return if faction == Faction::Syndicate {
                                "Select a Syndicate piece on the map.\nChoose Done to return to Rally."
                                    .into()
                            } else {
                                format!("Choose a {} piece to remove.", faction.name())
                            };
                        }
                        let detail = if view.laundering_within().is_some() {
                            "Free Limited Rally · 0 Resources".into()
                        } else if let Some(activity) = &view.special_activity {
                            format!("{activity} used")
                        } else {
                            "1 Resource per Rally space".into()
                        };
                        return format!(
                            "{detail} · {} left",
                            resources(view.resources[faction.index()])
                        );
                    }
                }
                ActiveOperation::March
                | ActiveOperation::Terror
                | ActiveOperation::GovernmentTrain
                | ActiveOperation::GovernmentGarrison
                | ActiveOperation::GovernmentSweep
                | ActiveOperation::GovernmentAssault
                | ActiveOperation::SyndicateConstruct => {}
            }
        }
        None => {
            if opens_on_the_map(view) {
                return map_event_subtitle(view, agent);
            }
            if let Some(pending) = view.manifesto.as_ref().and_then(crate::Manifesto::pending) {
                let placement = pending.name();
                let event = view.event_executor.expect("Manifesto executor").name();
                return match &view.transfer {
                    Some(Transfer::Authorizing { giver, .. }) => format!(
                        "A Resource request awaits {}.\nPlacement decision · {placement}",
                        giver.name()
                    ),
                    Some(Transfer::Selecting { .. }) => format!(
                        "{event} chooses a Resource transfer.\nPlacement decision · {placement}"
                    ),
                    None if view.removal.is_some() => format!(
                        "{event} removes its own pieces.\n{placement} decides placement after Done."
                    ),
                    None => format!(
                        "{event} executes the Event.\n{placement} decides whether to place."
                    ),
                };
            }
        }
    }
    let position = match &view.event {
        Some(EventProgress::ExecuteShaded) => {
            format!("Alberto Bayo · {} executes (R 5.2)", executor.name())
        }
        Some(EventProgress::ChooseRallyBeneficiary) => {
            format!("Alberto Bayo · {} chooses the beneficiary", executor.name())
        }
        Some(EventProgress::Rally(rally)) => {
            let owner_name = view.event_executor.unwrap_or(Faction::Directorio).name();
            let places = rally
                .remaining_spaces(&view.spaces)
                .map(|space| space.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            if places.is_empty() {
                format!("{owner_name}'s Event · No qualifying Base spaces remain")
            } else {
                format!("{owner_name}'s Event · {places} · 0 Resources (R 5.5)")
            }
        }
        // While a request waits, the owner is its giver, and the role and the balance are
        // still the executing faction's (#769).
        _ => executing_line(view, executor),
    };
    // The subtitle note of an earlier action on this card occupies line 2, and
    // the rows begin below it. An open Resource transfer's line then stands alone, as
    // Rally's does while the giver decides: the decider's role and balance would push the
    // note into the first row.
    let noted = subtitle_note(view).is_some();
    let transfer = match &view.transfer {
        Some(Transfer::Authorizing { giver, .. }) => Some(giver_decides(*giver)),
        Some(Transfer::Selecting { .. }) => Some(format!(
            "{} composes the Resource transfer",
            executor.name()
        )),
        None => None,
    };
    let instruction = match transfer {
        Some(transfer) if noted => return transfer,
        Some(transfer) => transfer,
        None if agent || noted => return position,
        None if view.removal.is_some() => {
            if executor == Faction::Syndicate {
                "Select a Syndicate piece on the map, or select Done".into()
            } else {
                "Click a marked piece, or select Done".into()
            }
        }
        None if view.active_operation() == Some(ActiveOperation::March) => return position,
        None if let Some(also) = view.also_may_act() => {
            let rally = if view.choices.iter().any(|c| c.site.is_some()) {
                "Click a map space".to_owned()
            } else {
                format!("{} Rallies", executor.name())
            };
            format!(
                "{rally} · {} may also {}",
                also.name(),
                side_decisions(also)
            )
        }
        None if matches!(view.event, Some(EventProgress::Rally(_)))
            && view.choices.iter().any(|c| c.site.is_some()) =>
        {
            "Click a highlighted map space · hover side options below".into()
        }
        None => BRIEFING_HINT.into(),
    };
    format!("{position}\n{instruction}")
}

/// The deciding or executing faction's role and balance: "1st Eligible on card 17 · 26July has
/// 0 Resources".
fn executing_line(view: &Observation, executor: Faction) -> String {
    // While an Operation is open no handoff is pending (#524): the role is the one that its
    // faction holds on the track.
    let held = if view.eligibility.first == executor {
        "1st Eligible"
    } else {
        "2nd Eligible"
    };
    let role = view.next.as_ref().map_or(held, |n| n.role.as_str());
    format!(
        "{role} on card {} · {} has {}",
        view.current_card,
        executor.name(),
        resources(view.resources[executor.index()])
    )
}

/// What the panel tells the faction to do now in its Attack.
fn attack_instruction(view: &Observation, attack: &crate::Attack) -> String {
    use crate::{CapturedGoods, game::attack};
    // The stage's step cannot be taken while a request waits (#769).
    if let Some(Transfer::Authorizing { giver, .. }) = view.transfer {
        return giver_decides(giver);
    }
    let offered = |action: &str| {
        let mut choices = view.choices.iter();
        choices.any(|c| c.supported && c.action() == action)
    };
    let Some(open) = attack.open_space() else {
        let more = view
            .choices
            .iter()
            .any(|c| c.supported && c.space().is_some());
        if let Some(outer) = view.laundering_within() {
            return match attack.spaces().is_empty() {
                true => "Choose 1 Attack space on the map (free).".into(),
                false => format!("Finish Attack to go on with {}.", outer.name()),
            };
        }
        return match (attack.spaces().is_empty(), more) {
            (true, _) => "Choose an Attack space on the map. Pay 1 Resource per space.",
            (false, true) => "Choose another Attack space on the map, or finish Attack.",
            (false, false) => "Finish Attack to record it.",
        }
        .into();
    };
    let space = view.spaces.iter().find(|space| space.id == open.space);
    let space = space.map_or("", |space| space.name.as_str());
    let Some(result) = &open.result else {
        let mut offered = view.choices.iter().filter(|c| c.supported);
        let or = if offered.any(|c| attack::is_ambush(c.action())) {
            " or choose Ambush"
        } else {
            ""
        };
        return if open.paid == 0 {
            format!("Roll for the free Attack in {space}{or}.")
        } else {
            format!("{space} is paid. Roll for Attack{or}.")
        };
    };
    let takes = |start: &str| {
        let mut choices = view.choices.iter();
        choices.any(|c| c.supported && c.action().starts_with(start))
    };
    match result.remaining {
        0 => {
            let earned = match result.face {
                Some(_) => "The roll of 1",
                None => "Ambush",
            };
            let none = result.captured_goods == CapturedGoods::Owed && !offered(attack::PLACE);
            if none {
                format!(
                    "{earned} places a Guerrilla in {space}, and none is Available. Return one from the map first, or place none."
                )
            } else {
                format!("Place the Guerrilla in {space}.")
            }
        }
        _ if !takes(attack::REMOVE) => {
            let mut choices = view.choices.iter();
            let stop = choices.find(|c| c.action() == attack::REMOVE_NO_MORE);
            let stop = stop.map_or("", |choice| &choice.label);
            format!("Only pieces that hold Cash are left to remove in {space}. Choose {stop}.")
        }
        _ => match result.removed.last() {
            None => format!("Choose up to 2 enemy pieces to remove in {space}, or none."),
            Some(first) => {
                // While its faction has another to take, a second piece can only be one of those.
                let another = takes(&format!("{}{}:", attack::REMOVE, first.faction.slug()));
                let whose = if another {
                    first.faction.name()
                } else {
                    "enemy"
                };
                format!("Remove 1 more {whose} piece in {space}, or no more there.")
            }
        },
    }
}

/// What the card's newest Operation has done, as far as [`CommittedStep`] covers it, as DONE
/// items in the order it happened: each step is an item, and Cash that moved with it follows as
/// its own. The open panel, Finish briefing and ended panel share Government's list (#841).
pub(super) fn committed_done(view: &Observation) -> Results {
    let mut items = vec![];
    let mut moves = 0;
    for step in &view.committed_steps {
        let (part, cash) = done_parts(view, step, &mut moves);
        items.push((part, step.done(&view.spaces)));
        items.extend(cash);
    }
    items
}

/// The part that `step` is under DONE, and the items of its Cash below it. `moves` counts the
/// groups moved before it, which names them apart.
fn done_parts(view: &Observation, step: &CommittedStep, moves: &mut usize) -> (String, Results) {
    let mut move_id = |operation: &str| {
        let id = format!("{operation}-move:{moves}");
        *moves += 1;
        id
    };
    let removed = step.removed_cash().iter().enumerate();
    let removed = |part: String| -> Results {
        let name = |n: usize| format!("{part}:{}", n + 1);
        removed.map(|(n, went)| (name(n), went.done())).collect()
    };
    match step {
        CommittedStep::Train(paid) => (format!("train-done:{}", paid.space), vec![]),
        CommittedStep::TrainBase(base) => {
            let moved = base.cash_done().into_iter().enumerate();
            (
                "train-base-done".to_owned(),
                moved
                    .map(|(n, item)| (format!("train-base-cash:{}", n + 1), item))
                    .collect(),
            )
        }
        CommittedStep::CivicAction(_) => ("train-civic-done".to_owned(), vec![]),
        CommittedStep::GarrisonPaid { .. } => ("garrison-paid".to_owned(), vec![]),
        CommittedStep::GarrisonMove(_) => (move_id("garrison"), vec![]),
        CommittedStep::GarrisonActivation(act) => {
            (format!("garrison-activate:{}", act.space), vec![])
        }
        CommittedStep::GarrisonAssault(_) => (
            "garrison-assault-done".to_owned(),
            removed("garrison-assault-cash".into()),
        ),
        CommittedStep::SweepPaid { .. } => ("sweep-paid".to_owned(), vec![]),
        CommittedStep::SweepMove(_) => (move_id("sweep"), vec![]),
        CommittedStep::SweepActivation(act) => (format!("sweep-activate:{}", act.space), vec![]),
        CommittedStep::Assault(paid) => (
            format!("assault-record:{}", paid.space),
            removed(format!("assault-cash:{}", paid.space)),
        ),
        CommittedStep::Transport(_) => ("transport-done".to_owned(), vec![]),
        CommittedStep::AirStrike(_) => (
            "air-strike-done".to_owned(),
            removed("air-strike-cash".into()),
        ),
        CommittedStep::Reprisal(_) => ("reprisal-done".to_owned(), vec![]),
        CommittedStep::MarchPaid { .. } => ("march-paid".to_owned(), vec![]),
        CommittedStep::MarchMove(..) => (move_id("march"), vec![]),
        CommittedStep::Terror(_, resolved) => (format!("terror-done:{}", resolved.space), vec![]),
        CommittedStep::Construct(paid) => (format!("construct-record:{}", paid.space), vec![]),
        CommittedStep::Launder(_) => ("launder-cash".to_owned(), vec![]),
        CommittedStep::Laundered(step) => {
            let (part, cash) = done_parts(view, step, moves);
            let named = |part: String| format!("launder:{part}");
            let cash = cash.into_iter().map(|(part, item)| (named(part), item));
            (named(part), cash.collect())
        }
        CommittedStep::PaidAhead(space, _) | CommittedStep::PaidUnused(space, _) => {
            (format!("paid-ahead:{space}"), vec![])
        }
        CommittedStep::Kidnap(_) => ("kidnap-done".to_owned(), vec![]),
        CommittedStep::Ransom(ransom) => {
            let space = view.spaces.iter().find(|space| space.id == ransom.space());
            let moved = space.map(|space| ransom.transfer.item(&space.name));
            let moved = moved.map(|item| ("kidnap-cash-done".to_owned(), item));
            ("kidnap-done".to_owned(), moved.into_iter().collect())
        }
        CommittedStep::Attack(_, attacked) => (
            format!("attack-done:{}", attacked.space),
            removed(format!("attack-cash:{}", attacked.space)),
        ),
        CommittedStep::Rally(_, paid) => {
            let moved = paid.cash_done().into_iter().enumerate();
            let part = |n| format!("rally-cash:{}:{}", paid.space, n + 1);
            (
                format!("rally-record:{}", paid.space),
                moved.map(|(n, item)| (part(n), item)).collect(),
            )
        }
        CommittedStep::Infiltrate(_) => (
            "infiltrate-done".to_owned(),
            removed("infiltrate-cash".into()),
        ),
        CommittedStep::Subvert(_) => ("subvert-done".to_owned(), vec![]),
        CommittedStep::Assassinate(_) => (
            "assassinate-done".to_owned(),
            removed("assassinate-cash".into()),
        ),
    }
}

/// What `faction`'s open or settling Operation has done, as far as [`CommittedStep`] covers it,
/// with Syndicate's committed Special Activity (`profit-record`, `muscle-record`, `bribe-record`)
/// following its steps as Construct lists it (#556, #558, #559, #798). Shared by the open panel,
/// its Finish briefing and the ended panel.
pub(super) fn committed_done_for(view: &Observation, faction: Faction) -> Results {
    let mut items = committed_done(view);
    if faction == Faction::Syndicate {
        items.extend(syndicate_activity_done(view));
    }
    items
}

/// The name of `faction`'s Operation in a panel heading: "Limited Rally" when it follows
/// another faction's 1st Eligible Operation (R 2.3.4–5), as Syndicate's heading names
/// "Limited Construct", and "Free Limited Sweep" inside a Launder.
pub(super) fn operation_heading(view: &Observation, faction: Faction, operation: &str) -> String {
    // The free one of a Launder is always Limited (R 2.3.6).
    if view.laundering_within().is_some() {
        format!("Free Limited {operation}")
    } else if view.eligibility.follows_first_operation(faction) {
        format!("Limited {operation}")
    } else {
        operation.to_owned()
    }
}

/// The decision panel's heading: the faction and what it is doing.
pub(super) fn panel_title(view: &Observation) -> String {
    if let Some(q) = &view.cash_question {
        return match q.phase {
            crate::CashQuestionPhase::Owner => format!("{} · Cash", view.owner.name()),
            crate::CashQuestionPhase::Seize | crate::CashQuestionPhase::Take => {
                let taking = q.taking.map_or("Cash", crate::Taking::name);
                format!("{} · {taking}", view.owner.name())
            }
        };
    }
    if view.removal.is_some() && view.executing == Some(Faction::Syndicate) {
        return "Syndicate · Manage own pieces".into();
    }
    let executor = view.executing.unwrap_or(view.owner);
    match view.operation_decision() {
        Some(OperationDecision::Launder(menu)) => {
            return match menu {
                LaunderMenu::Asking { asked, .. } => format!("{} · Cash", asked.name()),
                LaunderMenu::ChoosingCash { faction, .. }
                | LaunderMenu::ChoosingOperation { faction, .. } => {
                    format!("{} · Launder", faction.name())
                }
            };
        }
        Some(OperationDecision::Operation(active)) => {
            if view.infiltrate_open {
                return "26July · Infiltrate".into();
            }
            if view.subvert_open {
                return "Directorio · Subvert".into();
            }
            if view
                .transport
                .as_ref()
                .is_some_and(crate::TransportView::is_open)
            {
                return "Government · Transport".into();
            }
            if view
                .air_strike
                .as_ref()
                .is_some_and(crate::AirStrikeView::is_open)
            {
                return "Government · Air Strike".into();
            }
            if view
                .reprisal
                .as_ref()
                .is_some_and(crate::ReprisalView::is_open)
            {
                return "Government · Reprisal".into();
            }
            return match active {
                ActiveOperation::March => {
                    let faction = view.march.as_ref().map_or(executor, crate::March::faction);
                    format!(
                        "{} · {}",
                        faction.name(),
                        operation_heading(view, faction, "March")
                    )
                }
                ActiveOperation::Attack => {
                    let faction = view
                        .attack
                        .as_ref()
                        .map_or(executor, crate::Attack::faction);
                    format!(
                        "{} · {}",
                        faction.name(),
                        operation_heading(view, faction, "Attack")
                    )
                }
                ActiveOperation::SyndicateConstruct => {
                    format!("Syndicate · {}", view.eligibility.construct_name())
                }
                ActiveOperation::PaidRally => {
                    let faction = shown_rally(view).map_or(executor, |rally| rally.faction);
                    format!(
                        "{} · {}",
                        faction.name(),
                        operation_heading(view, faction, "Rally")
                    )
                }
                ActiveOperation::Terror
                | ActiveOperation::GovernmentTrain
                | ActiveOperation::GovernmentGarrison
                | ActiveOperation::GovernmentSweep
                | ActiveOperation::GovernmentAssault
                    if view.removal.is_some() =>
                {
                    format!("{} · Voluntary removal", executor.name())
                }
                ActiveOperation::Terror => {
                    let faction = view.terror.as_ref().map_or(executor, |t| t.faction);
                    format!(
                        "{} · {}",
                        faction.name(),
                        operation_heading(view, faction, "Terror")
                    )
                }
                ActiveOperation::GovernmentTrain => format!(
                    "Government · {}",
                    operation_heading(view, Faction::Government, "Train")
                ),
                ActiveOperation::GovernmentGarrison => format!(
                    "Government · {}",
                    operation_heading(view, Faction::Government, "Garrison")
                ),
                ActiveOperation::GovernmentSweep => format!(
                    "Government · {}",
                    operation_heading(view, Faction::Government, "Sweep")
                ),
                ActiveOperation::GovernmentAssault => format!(
                    "Government · {}",
                    operation_heading(view, Faction::Government, "Assault")
                ),
            };
        }
        None => {}
    }
    match &view.event {
        _ if view.manifesto.is_some() && view.event_pending => view.cards.current.title.into(),
        _ if view.removal.is_some() => format!("{} · Voluntary removal", executor.name()),
        _ if opens_on_the_map(view) => {
            format!("{} · {}", executor.name(), view.cards.current.title)
        }
        Some(EventProgress::ExecuteShaded) => {
            format!("{} · Shaded Event", executor.name())
        }
        Some(EventProgress::ChooseRallyBeneficiary) => "Choose who Rallies".into(),
        // The Event's executor removes pieces or transfers during the free Rally.
        Some(EventProgress::Rally(rally)) if executor != rally.beneficiary => {
            format!("{} · Unshaded Event", executor.name())
        }
        Some(EventProgress::Rally(rally)) => format!("{} · Free Rally", rally.beneficiary.name()),
        _ => {
            let role = view
                .next
                .as_ref()
                .map_or("1st Eligible", |n| n.role.as_str());
            format!("{} · {role}", view.owner.name())
        }
    }
}

/// The displayed row label and optional status pill (`INSPECT`, `PAY FIRST`, etc.)
/// for one option row in [`panel`]. Shared with [`check_panel_row_and_commit_fit`] so
/// automated width checks measure the exact text and pill bounds drawn on screen (#550 retro).
pub(super) fn row_presentation<'a>(
    view: &Observation,
    choice: &'a Choice,
) -> (&'a str, Option<&'static str>) {
    let label = match choice.action() {
        // The commit gives the gain.
        act if Faction::from_pass_action(act).is_some() => "Pass",
        // Beside the Operation it accompanies, the pill says when it is offered.
        "attack:ambush" if choice.accompanies.is_some() => "Ambush · with Attack",
        "terror:kidnap" if choice.accompanies.is_some() => "Kidnap · with Terror",
        _ => &choice.label,
    };
    (label, refusal_pill(view, choice))
}

/// Why the rules refuse `choice`, a refused one. `discovery` fails on a panel row that states
/// no reason; should one be drawn, it reads as one that the rules refuse.
fn refusal(choice: &Choice) -> Refusal {
    choice.refusal.unwrap_or(Refusal::Rules)
}

/// The pill of a refused row, or `None` for a choice the rules offer (CHOICE.md, "Refused
/// rows").
fn refusal_pill(view: &Observation, choice: &Choice) -> Option<&'static str> {
    (!choice.supported).then(|| match refusal(choice) {
        Refusal::NotBuilt => "INSPECT",
        Refusal::NeedsTransfer => "NEED FUNDS",
        Refusal::PayFirst => "PAY FIRST",
        Refusal::EarlierStep => earlier_step(view, choice).0,
        Refusal::OtherOperation | Refusal::Rules | Refusal::NoGuerrilla | Refusal::NoSpace => {
            "UNAVAILABLE"
        }
        Refusal::Chosen => "CHOSEN",
    })
}

/// What the commit reads for a pinned choice that the rules refuse (CHOICE.md, "Refused
/// rows").
fn refusal_words(view: &Observation, choice: &Choice) -> String {
    let first_remedy = || {
        choice
            .remedies
            .first()
            .cloned()
            .unwrap_or_else(|| unavailable(view, choice))
    };
    match refusal(choice) {
        Refusal::NotBuilt => "Not built yet".into(),
        // It is paid for once, and not by the space.
        Refusal::PayFirst if view.garrison.is_some() => "Pay for Garrison first".into(),
        Refusal::PayFirst => "Pay for one space first".into(),
        Refusal::NoGuerrilla => "No Guerrilla on the map".into(),
        Refusal::NoSpace if choice.opens_construct() => "No space for Construct".into(),
        Refusal::NoSpace if choice.opens_attack() => "No space for Attack".into(),
        Refusal::NoSpace if choice.opens_terror() => "No space for Terror".into(),
        Refusal::NoSpace => "No space to Rally in".into(),
        // Only Profit has a side in use.
        Refusal::Chosen => "Profit is on this side".into(),
        Refusal::NeedsTransfer | Refusal::OtherOperation => first_remedy(),
        Refusal::EarlierStep => earlier_step(view, choice)
            .1
            .map_or_else(first_remedy, str::to_owned),
        Refusal::Rules => unavailable(view, choice),
    }
}

/// The pill of a row that waits for an earlier step, and what the commit reads where that is
/// more exact than its first remedy.
fn earlier_step(view: &Observation, choice: &Choice) -> (&'static str, Option<&'static str>) {
    use crate::game::{attack, bribe, fangio_shaded, launder, muscle, special_activities, sweep};
    match choice.action() {
        "rally:infiltrate" => ("DURING RALLY", Some("Choose Rally first")),
        "march:infiltrate" => ("DURING MARCH", Some("Choose March first")),
        attack::AMBUSH if view.attack.is_none() => {
            ("DURING ATTACK", Some("Select an Attack space first"))
        }
        "terror:kidnap" => (
            "OFFERED ONCE TERROR IS CHOSEN",
            Some("Kidnap is offered once Terror is chosen"),
        ),
        "directorio:ambush" => ("WITH ATTACK", None),
        act if special_activities::SPECIAL_ACTIVITIES
            .iter()
            .any(|activity| activity.menu == Some(act)) =>
        {
            ("NOT YET", Some("Choose an Operation first"))
        }
        sweep::COMMIT
            if view
                .sweep
                .as_ref()
                .is_some_and(|sweep| sweep.destinations.is_empty()) =>
        {
            ("SELECT", Some("Select a space first"))
        }
        PROFIT_COMMIT => (
            "CHOOSE FIRST",
            Some(match view.profit.as_ref().and_then(|profit| profit.side) {
                Some(crate::ProfitSide::Close) => "Choose a +3 tag on the map first",
                _ => "Choose a holder on the map first",
            }),
        ),
        muscle::COMMIT => (
            "CHOOSE FIRST",
            Some(match &view.muscle {
                Some(muscle) if muscle.from.is_empty() => "Choose cubes on the map first",
                _ => "Choose other cubes first",
            }),
        ),
        bribe::COMMIT => ("CHOOSE FIRST", Some("Choose a second piece first")),
        launder::OPEN => ("ASKED", Some("Each owner was asked already")),
        act if act.starts_with(launder::ASK) => ("ASKED", Some("Asked already")),
        fangio_shaded::COMMIT => match &view.fangio_shaded {
            Some(event) if !event.obsolete.is_empty() => {
                ("UPDATE FIRST", Some("Replace or remove obsolete selection"))
            }
            Some(event) if event.max_effects == 1 => {
                ("CHOOSE FIRST", Some("Choose a Casino space first"))
            }
            _ => ("CHOOSE FIRST", Some("Choose 2 Casino spaces first")),
        },
        _ => ("NOT YET", None),
    }
}

/// The faction that the open space's Attack has targeted, where `choice` is refused because its
/// pieces come first (R 3.1).
pub(super) fn waits_for(view: &Observation, choice: &Choice) -> Option<Faction> {
    choice.part(crate::Gist::TargetedFirst)?;
    let open = view.attack.as_ref()?.open_space()?;
    Some(open.result.as_ref()?.removed.last()?.faction)
}

/// What the panel says of a piece that waits for the pieces of `first`.
pub(super) fn come_first(first: Faction) -> String {
    format!("{}'s pieces come first", first.name())
}

/// What the commit reads for a choice that nothing in this decision makes available, naming
/// it by its label before the " · ", or as the panel names the Special Activity it opens.
fn unavailable(view: &Observation, choice: &Choice) -> String {
    use crate::game::{actions, attack, garrison, special_activities, sweep};
    let act = choice.action();
    // Its label names the piece, too long for the button.
    if act.starts_with(attack::REMOVE) {
        return match waits_for(view, choice) {
            Some(first) => come_first(first),
            _ if act.ends_with("casino") => "The Casino is safe".into(),
            _ => "The Base comes last".into(),
        };
    }
    if act == "profit" {
        return "Profit is unavailable now".into();
    }
    // The label names the owner and the space, too long for the button.
    if choice.cash_transfer.is_some() {
        return "Cash transfer is unavailable".into();
    }
    // Only their cost refuses these, with no giver who could cover it.
    if matches!(act, garrison::COMMIT_MOVES | sweep::COMMIT)
        || (act == actions::REMOVE && (view.garrison.is_some() || view.sweep.is_some()))
    {
        return "Not enough Resources".into();
    }
    let name = special_activities::SPECIAL_ACTIVITIES
        .iter()
        .find(|activity| activity.open == Some(act))
        .map_or_else(
            || choice.label.split(" · ").next().unwrap_or(&choice.label),
            |activity| activity.name,
        );
    format!("{name} is unavailable")
}

/// The options for which the panel has no row or card left, or no line for a planned group, an
/// enemy piece or a Cash transfer, with every faction the human's.
#[cfg(test)]
pub(super) fn options_without_a_row(view: &Observation) -> Vec<&str> {
    let ui = Interface::default();
    let placed: std::collections::BTreeSet<&str> = rows_and_pieces(view, &ui)
        .into_iter()
        .map(|choice| choice.id.as_str())
        .collect();
    let list = planned::list(view, &ui);
    let groups = || list.iter().flat_map(|list| &list.groups);
    let block = transfers(view, &ui);
    let lines = || block.iter().flat_map(|block| block.all_choices());
    panel_options(view, &ui)
        .filter(|choice| {
            let act = choice.action();
            if planned::removes(act) || choice.cash_transfer.is_some() {
                let mut in_lists = groups().map(|group| group.choice).chain(lines());
                in_lists.all(|listed| listed.id != choice.id)
            } else {
                !placed.contains(choice.id.as_str())
            }
        })
        .map(Choice::action)
        .collect()
}

/// How wide the pending withdrawal's label draws, and how wide its row is, when the decision
/// panel draws one.
#[cfg(test)]
pub(super) fn withdrawal_label_width(view: &Observation, ui: &Interface) -> Option<[f32; 2]> {
    let withdrawal = pending_withdrawal(view, ui)?;
    let (label, _) = row_presentation(view, withdrawal);
    let column = Column {
        size: fig::LABEL_SIZE,
        width: fig::ROW_W - 2. * fig::LABEL[0],
        naming: Naming::Names,
    };
    let drawn = column.width_in(lettering::Face::Bold, label, &[false; 4]);
    Some([drawn, column.width])
}

/// Checks that every option row on `view`'s decision panel, offered or refused, fits on one
/// line inside its row (leaving clear margin before any status pill), that a planned group, the
/// enemy pieces with their words, and a Cash holder with its receivers fit on their lines, and that
/// the commit button that pinning any of them shows fits on one line at `COMMIT_SIZE` (#550 retro,
/// #755, #821, #846).
#[cfg(test)]
pub(super) fn check_panel_row_and_commit_fit(view: &Observation) -> Vec<String> {
    let mut violations = vec![];
    let seen = [false; 4];
    let mut ui = Interface::default();
    let commit_max = fig::COMMIT[2] - fig::LABEL[0] * 2.;
    if let Some(list) = planned::list(view, &ui) {
        violations.extend(list.too_wide());
    }
    let block = transfers(view, &ui);
    violations.extend(block.iter().flat_map(|block| block.too_wide()));
    let transfers = block.iter().flat_map(|block| block.all_choices());
    let pieces = enemy_pieces(view, &ui);
    violations.extend(pieces.iter().flat_map(|block| block.too_wide()));
    let enemies = view.choices.iter().filter(|choice| choice.enemy.is_some());
    let mut commit_fits = |act: &str| {
        ui.choice.pinned = Some(act.to_owned());
        let button = commit(view, &ui);
        let column = Column {
            size: fig::COMMIT_SIZE,
            width: commit_max,
            naming: Naming::Names,
        };
        let wide = column.width_in(lettering::Face::Bold, &button.label, &seen);
        (wide > commit_max).then(|| {
            format!(
                "commit `{act}` ({:?}) measures {wide:.1} > {commit_max:.1}",
                button.label
            )
        })
    };
    let listed = transfers.chain(enemies);
    violations.extend(listed.filter_map(|choice| commit_fits(choice.action())));
    let check_row_fit =
        |choice: &Choice,
         ui_ref: &Interface,
         violations: &mut Vec<String>,
         commit_fits: &mut dyn FnMut(&str) -> Option<String>| {
            let act = choice.action();
            let (label, pill) = row_presentation(view, choice);
            let offered = ui_ref.can_confirm(choice);
            let accompanies = choice.accompanies.is_some();
            let (lx, size, face) = if offered {
                (fig::LABEL[0], fig::LABEL_SIZE, lettering::Face::Bold)
            } else if accompanies {
                (fig::SA_LABEL_X, fig::QUIET_SIZE, lettering::Face::Regular)
            } else {
                (
                    fig::QUIET_LABEL[0],
                    fig::QUIET_SIZE,
                    lettering::Face::Regular,
                )
            };
            // Room for Kidnap's longer reasons.
            let wide_pill = act == "terror:kidnap";
            let pill_width = if wide_pill {
                fig::PILL_WIDE
            } else {
                fig::PILL_W
            };
            let label_right = if pill.is_some() {
                fig::PILL_RIGHT - pill_width - fig::PILL_TEXT[0]
            } else {
                fig::ROW_W - fig::LABEL[0]
            };
            let row_col = Column {
                size,
                width: label_right - lx,
                naming: Naming::Names,
            };
            let row_w = row_col.width_in(face, label, &seen);
            if row_w > row_col.width {
                violations.push(format!(
                "row `{act}` ({label:?}) measures {row_w:.1} > {:.1} (supported={}, pill={pill:?})",
                row_col.width, choice.supported
            ));
            }
            violations.extend(commit_fits(act));
        };
    let check_card_fit = |name: &str,
                          title: &str,
                          subtitle: &str,
                          pill: Option<&'static str>,
                          offered: bool,
                          violations: &mut Vec<String>| {
        let title_right = if pill.is_some() {
            layout_e::CARD_W
                - layout_e::CARD_PAD_RIGHT
                - layout_e::CARD_PILL_W
                - layout_e::CARD_TITLE_PILL_GAP
        } else {
            layout_e::CARD_W - layout_e::CARD_PAD_RIGHT
        };
        let title_col = Column {
            size: layout_e::CARD_TITLE_SIZE,
            width: title_right - layout_e::CARD_PAD_X,
            naming: Naming::Names,
        };
        let face = if offered {
            lettering::Face::Bold
        } else {
            lettering::Face::Regular
        };
        let title_w = title_col.width_in(face, title, &seen);
        if title_w > title_col.width {
            violations.push(format!(
                "card `{name}` title ({title:?}) measures {title_w:.1} > {:.1} (pill={pill:?})",
                title_col.width
            ));
        }
        let sub_col = Column {
            size: layout_e::CARD_SUB_SIZE,
            width: layout_e::CARD_W - layout_e::CARD_PAD_X - layout_e::CARD_PAD_RIGHT,
            naming: Naming::Names,
        };
        let sub_w = sub_col.width_in(lettering::Face::Regular, subtitle, &seen);
        if sub_w > sub_col.width {
            violations.push(format!(
                "card `{name}` subtitle ({subtitle:?}) measures {sub_w:.1} > {:.1}",
                sub_col.width
            ));
        }
        if let Some(pill) = pill {
            let pill_w =
                lettering::line_width(lettering::Face::Bold, layout_e::CARD_PILL_SIZE, pill)
                    + layout_e::CARD_PILL_SPACING * pill.chars().count().saturating_sub(1) as f32;
            if pill_w > layout_e::CARD_PILL_W - 12. {
                violations.push(format!(
                    "card `{name}` pill ({pill:?}) measures {pill_w:.1} > {:.1}",
                    layout_e::CARD_PILL_W - 12.
                ));
            }
        }
    };
    let main_ui = Interface::default();
    let main_layout = build_panel_layout(view, &main_ui, rows_top(view, &main_ui));
    let mut has_gate = false;
    for item in &main_layout.items {
        match item {
            PanelControl::Row { choice, .. } => {
                check_row_fit(choice, &main_ui, &mut violations, &mut commit_fits);
            }
            PanelControl::Card {
                choice,
                title,
                subtitle,
                pill,
                ..
            } => {
                check_card_fit(
                    choice.action(),
                    title,
                    subtitle,
                    *pill,
                    main_ui.can_confirm(choice),
                    &mut violations,
                );
                violations.extend(commit_fits(choice.action()));
            }
            PanelControl::ActivityGate {
                activities,
                is_card,
                subtitle,
                pill,
                ..
            } => {
                has_gate = true;
                let offered = activities.iter().any(|c| main_ui.can_confirm(c));
                if *is_card {
                    check_card_fit(
                        layout_e::SPECIAL_ACTIVITY,
                        "Special Activity",
                        subtitle,
                        *pill,
                        offered,
                        &mut violations,
                    );
                }
            }
            PanelControl::ActivityBack { .. } => {}
        }
    }
    if has_gate {
        let mut sub_ui = Interface::default();
        sub_ui.choice.activity_menu = true;
        let sub_layout = build_panel_layout(view, &sub_ui, rows_top(view, &sub_ui));
        for item in &sub_layout.items {
            if let PanelControl::Row { choice, .. } = item {
                check_row_fit(choice, &sub_ui, &mut violations, &mut commit_fits);
            }
        }
        if activity_menu_briefing(view, layout_e::SPECIAL_ACTIVITY).is_none() {
            violations.push("missing briefing for Special Activity gate".into());
        }
        if activity_menu_briefing(view, layout_e::SPECIAL_ACTIVITY_BACK).is_none() {
            violations.push("missing briefing for Special Activity Back row".into());
        }
    }
    violations
}

/// Single table of every named Operation action-menu choice ID paired with its official
/// Living Rules Operation name and optional fixed Limited-vs-ordinary expectation
/// (R 2.3.4–2.3.5, 3.2.1–3.2.4, 3.3.1–3.3.5; #649).
#[cfg(test)]
pub(super) const NAMED_OPERATION_SPECS: [(&str, &str, Option<bool>); 19] = [
    ("government:train", "Train", None),
    ("government:garrison", "Garrison", None),
    ("government:sweep", "Sweep", None),
    ("government:assault", "Assault", None),
    ("rally", "Rally", None),
    ("march", "March", None),
    ("attack", "Attack", None),
    ("terror", "Terror", None),
    ("directorio:rally", "Rally", Some(false)),
    ("directorio:limited-operation", "Rally", Some(true)),
    ("directorio:march", "March", None),
    ("directorio:attack", "Attack", None),
    ("directorio:terror", "Terror", None),
    ("syndicate:rally", "Rally", None),
    ("syndicate:limited-rally", "Rally", Some(true)),
    ("syndicate:march", "March", None),
    ("syndicate:terror", "Terror", None),
    ("syndicate:construct", "Construct", Some(false)),
    ("syndicate:limited-operation", "Construct", Some(true)),
];

#[cfg(test)]
fn named_operation_spec(action: &str) -> Option<(&'static str, &'static str, Option<bool>)> {
    NAMED_OPERATION_SPECS
        .iter()
        .copied()
        .find(|&(id, _, _)| id == action)
}

/// Non-Operation choices permitted on an action-choice menu alongside named Operations:
/// Pass, Event, voluntary Cash transfer and Special Activities (#649).
#[cfg(test)]
fn is_known_non_operation_menu_choice(choice: &Choice) -> bool {
    let act = choice.action();
    Faction::from_pass_action(act).is_some()
        || act.starts_with("event:")
        || act == "event"
        || choice.cash_transfer.is_some()
        || choice.accompanies.is_some()
        || choice.label.ends_with(" · Special Activity")
}

/// Checks that every named Operation and Limited Operation menu choice in `view` uses
/// `<Name> · Operation` or `<Name> · Limited Operation` identically across `Choice.label`,
/// `row_presentation`, and any action-menu `Briefing.title`, and rejects any unclassified
/// choice on an action-choice menu so future Operations cannot bypass the convention
/// (#649). Returns `(seen_actions, violations)`.
#[cfg(test)]
pub(super) fn check_operation_menu_labels(view: &Observation) -> (Vec<&'static str>, Vec<String>) {
    let mut seen = vec![];
    let mut violations = vec![];
    let first_non_pass = view
        .eligibility
        .card_actions
        .iter()
        .find(|a| !matches!(a.kind, crate::CardActionKind::Pass { .. }));
    let is_action_menu = view.executing.is_none()
        && view
            .choices
            .iter()
            .any(|c| Faction::from_pass_action(c.action()).is_some());
    for choice in &view.choices {
        let act = choice.action();
        let Some((id, name, fixed_limited)) = named_operation_spec(act) else {
            if is_action_menu && !is_known_non_operation_menu_choice(choice) {
                violations.push(format!(
                    "unclassified action-menu choice `{act}` ({:?}) — add to NAMED_OPERATION_SPECS or non-Operation menu list",
                    choice.label
                ));
            }
            continue;
        };
        seen.push(id);
        let limited = matches!(
            view.operation_decision(),
            Some(OperationDecision::Launder(_))
        ) || first_non_pass.is_some_and(|first| {
            first.faction != choice.owner && !matches!(first.kind, crate::CardActionKind::Event(_))
        });
        if let Some(fixed) = fixed_limited
            && fixed != limited
        {
            violations.push(format!(
                "action `{act}` fixed_limited={fixed} disagrees with Sequence of Play limited={limited}"
            ));
        }
        let expected = if limited {
            format!("{name} · Limited Operation")
        } else {
            format!("{name} · Operation")
        };
        if choice.label != expected {
            violations.push(format!(
                "Choice.label for `{act}` is {:?}, expected {expected:?}",
                choice.label
            ));
        }
        let (panel_label, _) = row_presentation(view, choice);
        if panel_label != expected {
            violations.push(format!(
                "row_presentation for `{act}` is {panel_label:?}, expected {expected:?}"
            ));
        }
        if let Some(content) = super::briefing::content(view, act)
            && content.title != expected
        {
            violations.push(format!(
                "briefing.title for `{act}` is {:?}, expected {expected:?}",
                content.title
            ));
        }
    }
    (seen, violations)
}

/// The action choice inside the operation panel: heading, every listed option and
/// the commit. `offset` is the right-anchored letterbox offset.
pub(super) fn panel(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    s: f32,
    o: Vec2,
) {
    let executor = view.executing.unwrap_or(view.owner);
    let emblem_faction = if view.cash_question.is_some()
        || view.cash_request().is_some()
        || (view.manifesto.is_some() && view.event_pending)
    {
        view.owner
    } else {
        executor
    };
    // While an agent's faction decides, the panel is inert (#206): no plates, and the
    // strip in the commit's place.
    let agent = super::seat_cards::deciding(view, ui).is_some();
    let part = |commands: &mut Commands, entity: Entity, name: &str| {
        commands.entity(entity).insert(Part(name.into()));
    };
    let [x, y, w, h] = fig::EMBLEM;
    let emblem = picture(
        commands,
        art,
        &emblems::image(emblem_faction),
        rect(x, y, w, h),
        s,
        o,
        3,
    );
    part(commands, emblem, "choice-heading-emblem");
    let [x, y, w] = fig::HEADING;
    let title = panel_title(view);
    let heading = text(
        commands,
        art,
        Prose::named(title),
        rx(x),
        ry(y),
        rs(w),
        rs(fig::HEADING_SIZE),
        s,
        o,
        5,
    );
    commands.entity(heading).insert(TextColor(INK));
    part(commands, heading, "choice-heading");
    let [x, y, w] = fig::SUBTITLE;
    let subtitle_words = panel_subtitle(view, executor, agent);
    if let Some(note) = subtitle_note(view) {
        // The note's line follows the subtitle's, in grey italic (#359's Exception 1).
        let below = y + fig::SUBTITLE_LINE * subtitle_words.lines().count() as f32;
        let words = styled(
            commands,
            art,
            Prose::named(note),
            &art.italic,
            QUIET,
            [rx(x), ry(below), rs(w), rs(fig::SUBTITLE_SIZE)],
            s,
            o,
            5,
        );
        commands
            .entity(words)
            .insert((TextColor(QUIET), LineKind::RuleNote));
        style(
            commands,
            words,
            art,
            false,
            0.,
            0.,
            Some(rs(fig::SUBTITLE_LINE) * s),
        );
        part(commands, words, "choice-subtitle-note");
    }
    let subtitle = text(
        commands,
        art,
        Prose::named(subtitle_words),
        rx(x),
        ry(y),
        rs(w),
        rs(fig::SUBTITLE_SIZE),
        s,
        o,
        5,
    );
    commands.entity(subtitle).insert(TextColor(QUIET));
    style(
        commands,
        subtitle,
        art,
        false,
        0.,
        0.,
        Some(rs(fig::SUBTITLE_LINE) * s),
    );
    part(commands, subtitle, "choice-subtitle");
    let column = column(view, ui);
    for line in column.lines {
        // An instruction is in the subtitle's quiet type, a rule note in grey italic;
        // the results are the lists'. Each was broken where its drawn line is full
        // (`MAP_LINE`, `NOTE`), so Bevy decides no break.
        let note = line.kind == LineKind::RuleNote;
        let [size, height] = if note {
            fig::NOTE
        } else {
            [fig::ASSAULT_MAP_LINE[1], fig::SUBTITLE_LINE]
        };
        let content = panel_line_content(view, agent, &line);
        let place = [rx(fig::ROW_X), ry(line.top), rs(fig::ROW_W), rs(size)];
        let words = if note {
            // Every run of a note, its emblems' neighbours included, in grey italic.
            styled(
                commands,
                art,
                Prose::named(content),
                &art.italic,
                QUIET,
                place,
                s,
                o,
                5,
            )
        } else {
            let [x, y, w, size] = place;
            text(commands, art, Prose::named(content), x, y, w, size, s, o, 5)
        };
        commands
            .entity(words)
            .insert((TextColor(QUIET), line.kind, TextLayout::no_wrap()));
        style(commands, words, art, false, 0., 0., Some(rs(height) * s));
        part(commands, words, &line.name);
    }
    for list in &column.lists {
        draw_list(commands, art, list, executor, s, o);
    }
    if let Some(list) = planned::list(view, ui) {
        planned::draw(commands, art, &list, ui, executor, s, o);
    }
    if let Some(block) = enemy_pieces(view, ui) {
        enemy_pieces::draw(commands, art, &block, ui, s, o);
    }
    if let Some(block) = transfers(view, ui) {
        cash_transfers::draw(commands, art, &block, ui, s, o);
    }
    let withdrawal = pending_withdrawal(view, ui);
    let withdrawal_top = rows_top(view, ui);
    let layout = build_panel_layout(view, ui, withdrawal_top);
    for heading in &layout.headings {
        let (size, spacing) = if heading.compact {
            (layout_e::HEADING_SIZE, layout_e::HEADING_SPACING)
        } else {
            (fig::CAPS_SIZE, fig::CAPS_SPACING)
        };
        let label = text(
            commands,
            art,
            Prose::named(heading.words.clone()),
            rx(fig::ROW_X),
            ry(heading.top),
            rs(fig::ROW_W),
            rs(size),
            s,
            o,
            5,
        );
        commands.entity(label).insert(TextColor(QUIET));
        style(
            commands,
            label,
            art,
            true,
            rs(size) * s,
            rs(spacing) * s,
            None,
        );
        part(commands, label, &heading.part);
    }
    for item in &layout.items {
        match item {
            PanelControl::Row { choice, top } => {
                draw_option_row(commands, art, view, ui, choice, *top, false, s, o);
            }
            PanelControl::Card {
                choice,
                rect: box_rect,
                title,
                subtitle,
                pill,
            } => {
                let act = choice.action();
                let name = format!("option:{act}");
                draw_layout_e_card(
                    commands,
                    art,
                    *box_rect,
                    &name,
                    Control {
                        name: name.clone(),
                        choice: false,
                        action: Action::Pin(act.into()),
                    },
                    title,
                    subtitle,
                    *pill,
                    ui.can_confirm(choice),
                    choice.supported,
                    s,
                    o,
                );
            }
            PanelControl::ActivityGate {
                activities,
                rect: box_rect,
                is_card,
                subtitle,
                pill,
            } => {
                let name = format!("option:{}", layout_e::SPECIAL_ACTIVITY);
                let any_supported = activities.iter().any(|c| c.supported);
                let any_confirmable = activities.iter().any(|c| ui.can_confirm(c));
                let control = Control {
                    name: name.clone(),
                    choice: false,
                    action: Action::ActivityMenu(true),
                };
                if *is_card {
                    draw_layout_e_card(
                        commands,
                        art,
                        *box_rect,
                        &name,
                        control,
                        "Special Activity",
                        subtitle,
                        *pill,
                        any_confirmable,
                        any_supported,
                        s,
                        o,
                    );
                } else {
                    draw_gate_row(
                        commands,
                        art,
                        box_rect[1],
                        &name,
                        control,
                        "Special Activity",
                        *pill,
                        any_confirmable,
                        any_supported,
                        s,
                        o,
                    );
                }
            }
            PanelControl::ActivityBack { label, top } => {
                let name = format!("option:{}", layout_e::SPECIAL_ACTIVITY_BACK);
                draw_gate_row(
                    commands,
                    art,
                    *top,
                    &name,
                    Control {
                        name: name.clone(),
                        choice: false,
                        action: Action::ActivityMenu(false),
                    },
                    label,
                    None,
                    ui.plays(view.owner),
                    true,
                    s,
                    o,
                );
            }
        }
    }
    if let Some(choice) = withdrawal {
        draw_option_row(commands, art, view, ui, choice, withdrawal_top, true, s, o);
    }
    if let Some(strip) = super::seat_cards::strip(view, ui) {
        let hint = strip_hint(view, ui, strip.0);
        let down = panel_growth(view, ui);
        return super::seat_cards::panel_strip(commands, art, strip, hint.as_deref(), down, s, o);
    }
    let commit = commit(view, ui);
    primary(
        commands,
        art,
        Control {
            name: commit.name,
            choice: commit.enabled,
            action: commit.action,
        },
        &commit.label,
        commit.enabled,
        "choice-commit",
        panel_growth(view, ui) * fig::SCALE,
        s,
        o,
    );
}

/// What a faction executing beside another may do meanwhile (R 1.4.1, 1.4.5, 1.5.1).
fn side_decisions(faction: Faction) -> &'static str {
    if faction == Faction::Syndicate {
        "transfer or manage pieces"
    } else {
        "transfer or remove pieces"
    }
}

/// The line above the strip while an agent's faction decides and the panel lists options:
/// how to read them, who chooses, or what the human may do of their own.
fn strip_hint(view: &Observation, ui: &Interface, faction: Faction) -> Option<String> {
    let mut options = panel_options(view, ui).peekable();
    options.peek()?;
    let own_cash = |choice: &Choice| choice.cash_transfer.is_some() && ui.can_confirm(choice);
    Some(if options.any(own_cash) {
        format!(
            "{}'s seat decides. You may transfer your own Cash.",
            faction.name()
        )
    } else if let Some(also) = view.also_may_act().filter(|&also| ui.plays(also)) {
        format!(
            "{}'s seat decides. You may also {}.",
            faction.name(),
            side_decisions(also)
        )
    } else if view.removal.is_none()
        && let Some(faction) = view.manifesto.as_ref().and_then(crate::Manifesto::pending)
    {
        format!(
            "Hover an option for its briefing. {} decides placement.",
            faction.name()
        )
    } else {
        super::seat_cards::hint(faction)
    })
}

/// How wide the line above the strip is drawn, and the room it has on its one line.
#[cfg(test)]
pub(super) fn strip_hint_width(view: &Observation, ui: &Interface) -> Option<[f32; 2]> {
    let (faction, ..) = super::seat_cards::strip(view, ui)?;
    let (width, room) = super::seat_cards::hint_width(&strip_hint(view, ui, faction)?);
    Some([width, room])
}

/// The full-width primary action at the panel's foot (FigCraft `choice-commit`): the
/// panel's commit, and Continue on a presented die (#74, the die-presented frame). Its parts are `part_name` and `part_name-label`. `down` moves
/// it below its authored place when the panel grows ([`growth_past`], in frame units).
#[allow(clippy::too_many_arguments)]
pub(super) fn primary(
    commands: &mut Commands,
    art: &Art,
    control: Control,
    label: &str,
    enabled: bool,
    part_name: &str,
    down: f32,
    s: f32,
    o: Vec2,
) {
    let plate = if enabled {
        "atlas-choice-commit.png"
    } else {
        "atlas-choice-commit-disabled.png"
    };
    let [x, top, w, h] = fig::COMMIT;
    let y = top + down;
    let node = picture(commands, art, plate, rect(x, y, w, h), s, o, 3);
    commands
        .entity(node)
        .remove::<Pickable>()
        .insert((control, Part(part_name.into())))
        .observe(super::click);
    let words = text(
        commands,
        art,
        Prose::named(label),
        rx(x),
        ry(y + fig::COMMIT_TOP),
        rs(w),
        rs(fig::COMMIT_SIZE),
        s,
        o,
        5,
    );
    commands.entity(words).insert((
        TextColor(if enabled { PAPER } else { QUIET }),
        TextLayout::justify(Justify::Center),
    ));
    style(
        commands,
        words,
        art,
        true,
        rs(fig::COMMIT_SIZE) * s,
        0.,
        None,
    );
    commands
        .entity(words)
        .insert(Part(format!("{part_name}-label")));
}

/// A click on an option row, a Layout E Special Activity gate/back, or a page. Neither changes
/// the match.
pub(super) fn activate(ui: &mut Interface, action: &Action) {
    match action {
        Action::Pin(option) => {
            ui.choice.pinned = if ui.choice.pinned.as_deref() == Some(option) {
                None
            } else {
                Some(option.clone())
            };
        }
        Action::ActivityMenu(open) => {
            ui.choice.activity_menu = *open;
            ui.choice.pinned = None;
        }
        Action::Page(page) => pages::turn(ui, *page),
        _ => {}
    }
    ui.dirty = true;
}

/// Shared plate, label, and refusal-pill drawing for full-width option and gate rows.
#[allow(clippy::too_many_arguments)]
fn draw_full_row(
    commands: &mut Commands,
    art: &Art,
    top: f32,
    name: &str,
    control: Control,
    label: &str,
    pill: Option<&'static str>,
    offered: bool,
    supported: bool,
    accompanies: bool,
    wide_pill: bool,
    s: f32,
    o: Vec2,
) {
    let row = rect(fig::ROW_X, top, fig::ROW_W, fig::ROW_H);
    let node = if offered {
        let plate = picture(commands, art, "atlas-choice-row.png", row, s, o, 3);
        commands.entity(plate).remove::<Pickable>();
        plate
    } else {
        commands
            .spawn((
                UiRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + row[0] * s),
                    top: px(o.y + row[1] * s),
                    width: px(row[2] * s),
                    height: px(row[3] * s),
                    ..default()
                },
                GlobalZIndex(3),
            ))
            .id()
    };
    commands
        .entity(node)
        .insert((control, Part(name.into())))
        .observe(super::click);
    let (lx, ly, size) = if offered {
        (fig::LABEL[0], fig::LABEL[1], fig::LABEL_SIZE)
    } else if accompanies {
        (fig::SA_LABEL_X, fig::QUIET_LABEL[1], fig::QUIET_SIZE)
    } else {
        (fig::QUIET_LABEL[0], fig::QUIET_LABEL[1], fig::QUIET_SIZE)
    };
    if accompanies {
        let [cx, cy, cw, ch] = fig::CONNECTOR;
        picture(
            commands,
            art,
            "atlas-briefing-rule.png",
            rect(fig::ROW_X + cx, top + cy, cw, ch),
            s,
            o,
            5,
        );
    }
    let pill_width = if wide_pill {
        fig::PILL_WIDE
    } else {
        fig::PILL_W
    };
    let label_right = if pill.is_some() {
        fig::PILL_RIGHT - pill_width - fig::PILL_TEXT[0]
    } else {
        fig::ROW_W
    };
    let words = text(
        commands,
        art,
        Prose::named(label),
        rx(fig::ROW_X + lx),
        ry(top + ly),
        rs(label_right - lx),
        rs(size),
        s,
        o,
        5,
    );
    commands
        .entity(words)
        .insert(TextColor(if supported { INK } else { QUIET }));
    style(commands, words, art, offered, rs(size) * s, 0., None);
    commands.entity(words).insert(Part(format!("{name}-label")));
    if let Some(pill) = pill {
        let slug = name.strip_prefix("option:").unwrap_or(name);
        let left = fig::ROW_X + fig::PILL_RIGHT - pill_width;
        let plate = picture(
            commands,
            art,
            if wide_pill {
                "atlas-choice-pill-wide.png"
            } else {
                "atlas-choice-pill.png"
            },
            rect(left, top + fig::PILL_TOP, pill_width, fig::PILL_H),
            s,
            o,
            5,
        );
        commands.entity(plate).insert(Part(format!("pill:{slug}")));
        let words = text(
            commands,
            art,
            Prose::named(pill),
            rx(left + fig::PILL_TEXT[0]),
            ry(top + fig::PILL_TOP + fig::PILL_TEXT[1]),
            rs(pill_width - fig::PILL_TEXT[0]),
            rs(fig::PILL_SIZE),
            s,
            o,
            6,
        );
        commands.entity(words).insert(TextColor(QUIET));
        style(
            commands,
            words,
            art,
            true,
            rs(fig::PILL_SIZE) * s,
            rs(fig::PILL_SPACING) * s,
            None,
        );
        commands
            .entity(words)
            .insert(Part(format!("pill:{slug}-label")));
    }
}

/// Draws one standard full-width option row (`atlas-choice-row.png` when offered).
#[allow(clippy::too_many_arguments)]
fn draw_option_row(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    choice: &Choice,
    top: f32,
    is_withdrawal: bool,
    s: f32,
    o: Vec2,
) {
    let act = choice.action();
    let name = format!("option:{act}");
    let (label, pill) = row_presentation(view, choice);
    let offered = ui.can_confirm(choice);
    let control = if is_withdrawal {
        Control {
            name: choice.id.clone(),
            choice: true,
            action: Action::Decision(choice.owner, view.revision),
        }
    } else {
        Control {
            name: name.clone(),
            choice: false,
            action: Action::Pin(act.into()),
        }
    };
    draw_full_row(
        commands,
        art,
        top,
        &name,
        control,
        label,
        pill,
        offered,
        choice.supported,
        choice.accompanies.is_some(),
        act == "terror:kidnap",
        s,
        o,
    );
    if pill.is_none() && Faction::from_pass_action(act).is_some() {
        let value = choice.label.split_once(" · ").map_or("", |(_, gain)| gain);
        let words = text(
            commands,
            art,
            Prose::named(value),
            rx(fig::ROW_X),
            ry(top + fig::VALUE_TOP),
            rs(fig::VALUE_RIGHT),
            rs(fig::VALUE_SIZE),
            s,
            o,
            5,
        );
        commands
            .entity(words)
            .insert((TextColor(QUIET), TextLayout::justify(Justify::Right)));
        commands.entity(words).insert(Part(format!("{name}-value")));
    }
}

/// Draws one Layout E full-width gate or submenu-back row (`Special Activity`, `Back to <Op>`).
#[allow(clippy::too_many_arguments)]
fn draw_gate_row(
    commands: &mut Commands,
    art: &Art,
    top: f32,
    name: &str,
    control: Control,
    label: &str,
    pill: Option<&'static str>,
    offered: bool,
    supported: bool,
    s: f32,
    o: Vec2,
) {
    draw_full_row(
        commands, art, top, name, control, label, pill, offered, supported, false, false, s, o,
    );
}

/// Draws one Layout E two-up card (`Special Activity` / sole SA on the left, `Launder` on the
/// right), matching `E · Either-or SA and Launder cards` in `syndicate-march-launder.figcraft`.
#[allow(clippy::too_many_arguments)]
fn draw_layout_e_card(
    commands: &mut Commands,
    art: &Art,
    box_rect: [f32; 4],
    name: &str,
    control: Control,
    title: &str,
    subtitle: &str,
    pill: Option<&'static str>,
    offered: bool,
    supported: bool,
    s: f32,
    o: Vec2,
) {
    let [x, y, w, h] = box_rect;
    let r = rect(x, y, w, h);
    let border_w = if offered {
        layout_e::CARD_BORDER
    } else {
        layout_e::CARD_QUIET_BORDER
    };
    let mut node_entity = commands.spawn((
        UiRoot,
        Node {
            position_type: PositionType::Absolute,
            left: px(o.x + r[0] * s),
            top: px(o.y + r[1] * s),
            width: px(r[2] * s),
            height: px(r[3] * s),
            border: UiRect::all(px(rs(border_w) * s)),
            border_radius: BorderRadius::all(px(rs(layout_e::CARD_RADIUS) * s)),
            ..default()
        },
        BorderColor::all(RULE),
        GlobalZIndex(3),
        control,
        Part(name.into()),
    ));
    if offered {
        node_entity.insert(BackgroundColor(PAPER));
    }
    node_entity.observe(super::click);

    let title_right = if pill.is_some() {
        w - layout_e::CARD_PAD_RIGHT - layout_e::CARD_PILL_W - layout_e::CARD_TITLE_PILL_GAP
    } else {
        w - layout_e::CARD_PAD_RIGHT
    };
    let title_ent = text(
        commands,
        art,
        Prose::named(title),
        rx(x + layout_e::CARD_PAD_X),
        ry(y + layout_e::CARD_TITLE_TOP),
        rs(title_right - layout_e::CARD_PAD_X),
        rs(layout_e::CARD_TITLE_SIZE),
        s,
        o,
        5,
    );
    commands.entity(title_ent).insert((
        TextColor(if supported { INK } else { QUIET }),
        TextLayout::no_wrap(),
    ));
    style(
        commands,
        title_ent,
        art,
        offered,
        rs(layout_e::CARD_TITLE_SIZE) * s,
        0.,
        None,
    );
    commands
        .entity(title_ent)
        .insert(Part(format!("{name}-label")));

    let sub_ent = text(
        commands,
        art,
        Prose::named(subtitle),
        rx(x + layout_e::CARD_PAD_X),
        ry(y + layout_e::CARD_SUB_TOP),
        rs(w - layout_e::CARD_PAD_X - layout_e::CARD_PAD_RIGHT),
        rs(layout_e::CARD_SUB_SIZE),
        s,
        o,
        5,
    );
    commands
        .entity(sub_ent)
        .insert((TextColor(QUIET), TextLayout::no_wrap()));
    commands
        .entity(sub_ent)
        .insert(Part(format!("{name}-subtitle")));

    if let Some(pill) = pill {
        let px_left = x + w - layout_e::CARD_PAD_RIGHT - layout_e::CARD_PILL_W;
        let py_top = y + layout_e::CARD_PILL_TOP;
        let pr = rect(
            px_left,
            py_top,
            layout_e::CARD_PILL_W,
            layout_e::CARD_PILL_H,
        );
        let slug = name.strip_prefix("option:").unwrap_or(name);
        commands.spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + pr[0] * s),
                top: px(o.y + pr[1] * s),
                width: px(pr[2] * s),
                height: px(pr[3] * s),
                border: UiRect::all(px(rs(layout_e::CARD_BORDER) * s)),
                border_radius: BorderRadius::all(px(rs(layout_e::CARD_PILL_RADIUS) * s)),
                ..default()
            },
            BackgroundColor(DESK),
            BorderColor::all(RULE),
            GlobalZIndex(5),
            Pickable::IGNORE,
            Part(format!("pill:{slug}")),
        ));
        let pill_ent = text(
            commands,
            art,
            Prose::named(pill),
            rx(px_left),
            ry(py_top + layout_e::CARD_PILL_TEXT_TOP),
            rs(layout_e::CARD_PILL_W),
            rs(layout_e::CARD_PILL_SIZE),
            s,
            o,
            6,
        );
        commands
            .entity(pill_ent)
            .insert((TextColor(QUIET), TextLayout::justify(Justify::Center)));
        style(
            commands,
            pill_ent,
            art,
            true,
            rs(layout_e::CARD_PILL_SIZE) * s,
            rs(layout_e::CARD_PILL_SPACING) * s,
            None,
        );
        commands
            .entity(pill_ent)
            .insert(Part(format!("pill:{slug}-label")));
    }
}

/// The controls Tab moves through, in order, by their seat names, each with what
/// Enter does to it: the panel's; the spaces the map offers (#168); the marker supply
/// (#173) and the Available Forces ledger's four rows above the panel, whose tags
/// focus opens as hover does (#160); Draft dispatch when available; the current and preview card (#139) and
/// the two piles (#144), whose tags it opens too; the card's editions (#208); the seat
/// controls (#206); and last Save · quit, whose tag focus opens too and which Enter
/// activates (#174). Over the transfer modal, [`keys`] keeps to a card's question.
pub(super) fn focusable(
    view: &Observation,
    ui: &Interface,
    targeting: &Targeting,
    popover: &Popover,
    dispatch: bool,
) -> Vec<(String, Action)> {
    let mut controls = panel_focusable(view, ui);
    controls.extend(map_focusable(view, ui, targeting, popover));
    controls.extend(super::eligibility::focusable(view));
    controls.extend(super::supply::focusable());
    controls.extend(super::available::focusable());
    if dispatch {
        controls.push((
            proclamation_composer::WRITE.to_owned(),
            Action::ComposeProclamation(proclamation_composer::Press::Open),
        ));
    }
    controls.extend(
        super::cards::Slot::ALL
            .into_iter()
            .filter(|slot| slot.facts(view).is_some())
            .map(|slot| (slot.name().to_owned(), Action::Card(slot))),
    );
    controls
        .extend(super::piles::Pile::ALL.map(|pile| (pile.name().to_owned(), Action::Pile(pile))));
    controls.extend(super::newspaper::focusable(ui));
    controls.extend(super::seat_cards::focusable(ui));
    controls.push((super::save_quit::NAME.to_owned(), Action::Quit));
    controls
}

/// While map targeting is active, the spaces it offers in `targets::focus_order`
/// (#168), each Enter-activated as a click on it; an open space popover's rows and
/// button follow its space. None while targeting is suspended.
fn map_focusable(
    view: &Observation,
    ui: &Interface,
    targeting: &Targeting,
    popover: &Popover,
) -> Vec<(String, Action)> {
    if let Some(removal) = targeting.removal.as_ref() {
        return super::popover::pieces_focusable(view, ui, removal, popover);
    }
    // Profit's +3 tags are stops of their own, whatever the spaces offer (#347).
    let tags = super::profit_tags::focusable(view);
    let Some(targets) = targeting.targets.as_deref() else {
        return tags;
    };
    let open = popover.space(view.revision);
    let mut stops = vec![];
    for space in crate::targets::focus_order(targets) {
        stops.push((format!("space:{space}"), Action::Space(space.into())));
        if let Some((open, selected)) = open
            && open == space
        {
            stops.extend(super::popover::focusable(view, ui, space, selected));
        }
    }
    stops.extend(tags);
    stops
}

/// The panel's controls Tab moves through.
pub(super) fn panel_focusable(view: &Observation, ui: &Interface) -> Vec<(String, Action)> {
    let ended = || {
        let ended = super::execution::ended_shown(view, ui);
        ended.map_or_else(Vec::new, |ended| ended.column.focusable())
    };
    if let Some(advance) = view.choices.iter().find(|c| c.action() == "advance-card") {
        let mut stops = ended();
        let decision = Action::Decision(advance.owner, view.revision);
        stops.push((advance.id.clone(), decision));
        return stops;
    }
    if view.card_complete() {
        let strip = super::seat_cards::strip_focusable(view, ui);
        return ended().into_iter().chain(strip).collect();
    }
    let withdrawal = pending_withdrawal(view, ui)
        .map(|c| (c.id.clone(), Action::Decision(c.owner, view.revision)));
    let options = || {
        let done = column(view, ui).focusable();
        let plan = planned::list(view, ui).map_or_else(Vec::new, |list| list.focusable());
        let pieces = enemy_pieces(view, ui).map_or_else(Vec::new, |block| block.focusable());
        let layout = build_panel_layout(view, ui, rows_top(view, ui));
        let rows: Vec<(String, Action)> = layout
            .items
            .into_iter()
            .map(|item| match item {
                PanelControl::Row { choice, .. } | PanelControl::Card { choice, .. } => (
                    format!("option:{}", choice.action()),
                    Action::Pin(choice.action().into()),
                ),
                PanelControl::ActivityGate { .. } => (
                    format!("option:{}", layout_e::SPECIAL_ACTIVITY),
                    Action::ActivityMenu(true),
                ),
                PanelControl::ActivityBack { .. } => (
                    format!("option:{}", layout_e::SPECIAL_ACTIVITY_BACK),
                    Action::ActivityMenu(false),
                ),
            })
            .collect();
        let block = transfers(view, ui);
        let lines = block.map_or_else(Vec::new, |block| block.focusable());
        let above = done.into_iter().chain(plan).chain(pieces);
        above.chain(rows).chain(lines)
    };
    let commit = commit(view, ui);
    let pinned_commit = commit
        .enabled
        .then(|| (commit.name.clone(), commit.action.clone()));
    if matches!(
        view.transfer,
        Some(Transfer::Authorizing { waited: true, .. })
    ) && let Some(choice) = view
        .choices
        .iter()
        .find(|choice| choice.action() == "reopen" && ui.can_confirm(choice))
    {
        return std::iter::once((
            choice.id.clone(),
            Action::Decision(choice.owner, view.revision),
        ))
        .chain(withdrawal)
        .chain(options())
        .chain(pinned_commit)
        .collect();
    }
    // The commit, or the strip that stands there (#206).
    let foot = match super::seat_cards::strip(view, ui) {
        Some(_) => super::seat_cards::strip_focusable(view, ui),
        None => Some((commit.name, commit.action)),
    };
    withdrawal
        .into_iter()
        .chain(options())
        .chain(foot)
        .collect()
}

/// The stop Tab (or, `back`, Shift+Tab) moves to among `n`, from the focused one
/// `at`, wrapping at either end.
fn step(n: usize, at: Option<usize>, back: bool) -> usize {
    match (at, back) {
        (None, false) => 0,
        (None, true) => n - 1,
        (Some(i), false) => (i + 1) % n,
        (Some(i), true) => (i + n - 1) % n,
    }
}

/// The control Enter would press, by its seat name, with what Enter does to it: the
/// focused one, while it is a stop. The focus mark is on it (#179).
pub(super) fn pressed(
    view: &Observation,
    ui: &Interface,
    targeting: &Targeting,
    popover: &Popover,
    dispatch: bool,
) -> Option<(String, Action)> {
    let focus = ui.choice.focus.as_ref()?;
    focusable(view, ui, targeting, popover, dispatch)
        .into_iter()
        .find(|(name, _)| name == focus)
}

/// The keys that press the control with keyboard focus.
pub(super) const ACTIVATION_KEYS: [KeyCode; 3] =
    [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space];

/// Keyboard reach: Tab and Shift+Tab move focus through the options, the commit, the
/// spaces the map offers and an open space popover's rows and button; Enter or Space
/// activates the focused one as a click would; Escape unpins the briefing, and closes an
/// open space or piece popover, leaving focus on a closed space popover's space (#168).
#[allow(clippy::too_many_arguments)] // The decision and presentation both govern keyboard input.
pub(super) fn keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut play: ResMut<Play>,
    mut ui: ResMut<Interface>,
    mut popover: ResMut<Popover>,
    targeting: Res<Targeting>,
    roll: Res<super::die::Roll>,
    advance: Res<super::piles::Advance>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
) {
    let tab = keys.just_pressed(KeyCode::Tab);
    let enter = keys.any_just_pressed(ACTIVATION_KEYS);
    let escape = keys.just_pressed(KeyCode::Escape);
    if !(tab || enter || escape) || play.session.is_none() {
        return;
    }
    // The transfer modal takes the keyboard (`transfer::keys`) but from a card's question, and
    // a presented Kidnap die takes it too: Space or Enter skips it, then continues (#74).
    let game = play.game();
    if super::transfer::has_keyboard(game.transfer.as_ref(), game.owner(), &ui)
        || super::die::presented(game.revision, game.kidnap(), game.attack(), &roll).is_some()
    {
        return;
    }
    let view = play.observe();
    if escape {
        // An open card tag closes first, and alone (#139).
        if super::cards::escape(&mut ui) {
            ui.dirty = true;
            return;
        }
        // Then what the seat controls have open, and alone (#206).
        if super::seat_cards::put_away(&mut ui) {
            // The transfer modal has the keyboard again, and reads it after this.
            keys.clear_just_pressed(KeyCode::Escape);
            ui.dirty = true;
            return;
        }
        // An open space or piece popover closes as the tag does (#75); nothing is
        // decided. Keyboard focus on the space or in its popover returns to the space
        // (#168); a popover the pointer opened leaves focus where it was.
        let popover_target = popover
            .space(view.revision)
            .map(|(space, _)| format!("space:{space}"))
            .or_else(|| {
                popover
                    .piece(view.revision)
                    .map(|key| format!("own-piece:{key}"))
            });
        if let Some(stop) = popover_target
            && ui
                .choice
                .focus
                .as_deref()
                .is_some_and(|f| f == stop || f.starts_with("popover:"))
        {
            ui.choice.focus = Some(stop);
        }
        popover.close_all();
        if ui.choice.pinned.is_none() && ui.choice.activity_menu {
            ui.choice.activity_menu = false;
            ui.choice.focus = Some(format!("option:{}", layout_e::SPECIAL_ACTIVITY));
        } else {
            ui.choice.close();
        }
        ui.dirty = true;
        return;
    }
    let flying = advance.in_the_air(&view, time.elapsed_secs_f64());
    let dispatch = proclamation_composer::entry_available(&view, &ui, &roll, flying);
    let mut order = focusable(&view, &ui, &targeting, &popover, dispatch);
    if super::transfer::shown(view.transfer.as_ref(), view.owner, &ui) {
        // Nothing beneath its scrim.
        order.retain(|(name, _)| super::seat_cards::answers(&ui, name));
    }
    if order.is_empty() {
        return;
    }
    let at = ui
        .choice
        .focus
        .as_ref()
        .and_then(|f| order.iter().position(|(n, _)| n == f));
    if tab {
        let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        ui.choice.focus = Some(order[step(order.len(), at, back)].0.clone());
        ui.dirty = true;
        return;
    }
    let Some((focused, action)) = pressed(&view, &ui, &targeting, &popover, dispatch) else {
        return;
    };
    // An activated control can open a modal in this update. Its next decision
    // needs a fresh key press, even though the modal's input system runs below.
    for key in ACTIVATION_KEYS {
        keys.clear_just_pressed(key);
    }
    match action {
        Action::ComposeProclamation(proclamation_composer::Press::Open) => {
            proclamation_composer::open(&play, &mut ui);
        }
        Action::Pin(_) => activate(&mut ui, &action),
        Action::ActivityMenu(open) => {
            activate(&mut ui, &action);
            if open {
                if let Some((first, _)) = panel_focusable(&view, &ui).into_iter().find(|(n, _)| {
                    n.starts_with("option:")
                        && n != &format!("option:{}", layout_e::SPECIAL_ACTIVITY_BACK)
                }) {
                    ui.choice.focus = Some(first);
                }
            } else {
                ui.choice.focus = Some(format!("option:{}", layout_e::SPECIAL_ACTIVITY));
            }
        }
        Action::CashAmount(holder, amount) => {
            cash_transfers::choose_amount(&view, &mut ui, &holder, amount);
        }
        Action::Page(page) => {
            activate(&mut ui, &action);
            pages::refocus(&view, &mut ui, page);
        }
        Action::Commit(owner, revision) | Action::Decision(owner, revision) => {
            decide(&mut play, &mut ui, owner, revision, &focused);
            ui.dirty = true;
        }
        Action::Submit(owner, revision, choice) => {
            decide(&mut play, &mut ui, owner, revision, &choice);
            ui.dirty = true;
        }
        Action::Unsupported(reason) => super::notice::refuse(&mut ui, reason),
        // Save · quit closes the game: every decision is already saved (#174).
        Action::Quit => {
            exit.write(AppExit::Success);
        }
        // Enter or Space on a focused card pins its tag, as a click does.
        Action::Card(slot) => {
            super::cards::activate(&mut ui, slot);
            ui.dirty = true;
        }
        // On a focused space they open or close its popover, and on a popover row they
        // choose it, as a click does (#168); neither decides anything.
        Action::Space(space) => {
            if popover.click_space(&space, &targeting) {
                ui.choice.close();
            }
            ui.dirty = true;
        }
        Action::Row(action) => {
            popover.choose_row(&action);
            ui.notice.superseded();
            ui.dirty = true;
        }
        Action::Piece(key) => {
            popover.click_piece(&key, &targeting);
            if popover.open() {
                ui.choice.close();
            }
            ui.dirty = true;
        }
        Action::Quantity(step) => {
            popover.step(step, &targeting);
            if let Some(key) = popover.piece(view.revision)
                && !focusable(&view, &ui, &targeting, &popover, dispatch)
                    .iter()
                    .any(|(name, _)| name == &focused)
            {
                ui.choice.focus = Some(format!("own-piece:{key}"));
            }
            ui.dirty = true;
        }
        Action::Dismiss => {
            if let Some(key) = popover.piece(view.revision) {
                ui.choice.focus = Some(format!("own-piece:{key}"));
                popover.close();
            } else if let Some((space, _)) = popover.space(view.revision) {
                // Back in The Twelve's popover: the selected quantities are discarded
                // and focus returns to the space.
                ui.choice.focus = Some(format!("space:{space}"));
                popover.close_all();
            }
            ui.dirty = true;
        }
        // Enter or Space on the pile takes its latest edition (#208).
        Action::Edition(press) => super::newspaper::press(&mut ui, press),
        // `faction_seats::serve` reads it in this frame. Focus moves to the button that
        // takes the pressed one's place on the card, if one does at once.
        Action::Seat(press) => {
            ui.presses.push(press);
            ui.seat_press = Some(super::double_press::SeatPress::key(Instant::now()));
            if focused.starts_with("seat:")
                && let Some(next) = super::seat_cards::focus_after(press)
            {
                ui.choice.focus = Some(next);
            }
        }
        _ => {}
    }
}

/// What the tag shows now, and whether it is pinned: the hovered option, else the focused one,
/// else the pinned one.
fn wanted(game: &Game, ui: &Interface, popover: bool) -> Option<(String, bool)> {
    let pinned = kept(game, ui, popover)?;
    let of = |name: &str| name.strip_prefix("option:").map(str::to_owned);
    let hovered = match ui.hover.visible() {
        Some(Target::Choice(name)) => of(name),
        _ => None,
    };
    let focused = ui.choice.focus.as_deref().and_then(of);
    let option = hovered.or(focused).or_else(|| pinned.cloned())?;
    let pinned = pinned == Some(&option);
    Some((option, pinned))
}

/// Whether the human keeps a briefing open: a pinned option.
pub(super) fn opened(game: &Game, ui: &Interface, popover: bool) -> bool {
    kept(game, ui, popover).flatten().is_some()
}

/// The pinned option, whose tag stays open without a hover or focus. The outer `None` says that
/// no tag shows: once the card is settled, and in an open Event under a popover or the transfer
/// modal.
fn kept<'a>(game: &Game, ui: &'a Interface, popover: bool) -> Option<Option<&'a String>> {
    let covered = popover || super::transfer::shown(game.transfer.as_ref(), game.owner(), ui);
    let hidden = game.card_settled() || (game.event_pending() && covered);
    (!hidden).then_some(ui.choice.pinned.as_ref())
}

/// A text run of one briefing: faction names become emblems after the briefing's
/// first mention of each (`seen`), as #60's rule asks. The words come broken by
/// [`VALUES`] and are drawn as broken, in ink.
#[allow(clippy::too_many_arguments)] // Content, layout rectangle and type.
fn run(
    commands: &mut Commands,
    art: &Art,
    words: &str,
    seen: &mut [bool; 4],
    at: [f32; 3],
    size: f32,
    line: f32,
    z: i32,
) -> Entity {
    run_in(commands, art, words, seen, at, [size, line], z, false)
}

/// A briefing run as [`run`] draws it, or, for a rule note (`note`), in grey Lato
/// Italic, the words broken by [`VALUE_NOTES`] (spec #353: the kind decides the
/// style).
#[allow(clippy::too_many_arguments)] // Content, layout rectangle and type.
fn run_in(
    commands: &mut Commands,
    art: &Art,
    words: &str,
    seen: &mut [bool; 4],
    at: [f32; 3],
    [size, line]: [f32; 2],
    z: i32,
    note: bool,
) -> Entity {
    let (face, colour) = if note {
        (&art.italic, QUIET)
    } else {
        (&art.font, INK)
    };
    let font = TextFont {
        font: face.clone().into(),
        font_size: size.into(),
        ..default()
    };
    let segments = emblems::segments_after(words, Naming::FirstMention, false, seen);
    let (first, rest) = match segments.split_first() {
        Some((emblems::Segment::Words(w), rest)) => (w.clone(), rest),
        _ => (String::new(), &segments[..]),
    };
    let root = commands
        .spawn((
            Tag,
            Text::new(first),
            TextLayout::no_wrap(),
            emblems::Plain(words.into()),
            font.clone(),
            TextColor(colour),
            LineHeight::Px(line),
            Node {
                position_type: PositionType::Absolute,
                left: px(at[0]),
                top: px(at[1]),
                width: px(at[2]),
                ..default()
            },
            GlobalZIndex(z),
            Pickable::IGNORE,
        ))
        .id();
    emblems::spawn_rest(
        commands,
        art,
        root,
        rest,
        &font,
        TextColor(colour),
        size * emblems::HEIGHT,
    );
    root
}

/// What [`draw`] last drew: the revision, the shown option and whether it is pinned, the
/// factions the human plays, the chosen Cash transfer amounts, whether the Special Activity
/// submenu is open, and the window size.
type Drawn = (
    u64,
    Option<(String, bool)>,
    [bool; 4],
    std::collections::BTreeMap<String, u8>,
    bool,
    [u32; 2],
);

/// The state [`draw`] draws from: it draws again when this changes.
fn drawn(revision: u64, wanted: Option<&(String, bool)>, ui: &Interface, size: [f32; 2]) -> Drawn {
    let size = size.map(f32::to_bits);
    (
        revision,
        wanted.cloned(),
        ui.played(),
        ui.choice.cash_send.clone(),
        ui.choice.activity_menu,
        size,
    )
}

/// Draws the briefing tag and the active row's outline when what they show changes.
#[allow(clippy::too_many_arguments)] // The shared hover, layout and drawn entities.
pub(super) fn draw(
    mut commands: Commands,
    play: Res<Play>,
    ui: Res<Interface>,
    art: Res<Art>,
    window: Single<&Window, With<PrimaryWindow>>,
    roots: Query<Entity, (With<Tag>, Without<ChildOf>)>,
    popover: Res<super::popover::Popover>,
    mut previous: Local<Option<Drawn>>,
) {
    let Some(game) = play.session.as_ref().map(Session::game) else {
        return;
    };
    let wanted = wanted(game, &ui, popover.open());
    let size = [window.width(), window.height()];
    let key = drawn(game.revision, wanted.as_ref(), &ui, size);
    if previous.as_ref() == Some(&key) {
        return;
    }
    *previous = Some(key);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some((option, pinned)) = wanted else {
        return;
    };
    let view = play.observe();
    let s = reference_pixel(&window);
    let o = Vec2::new(window.width() - WIDTH * s, 0.);
    let block = transfers(&view, &ui);
    let said = block
        .and_then(|block| cash_transfers::say(&mut commands, &art, &block, &option, pinned, s, o));
    let of_piece = enemy_pieces(&view, &ui)
        .and_then(|block| enemy_pieces::say(&mut commands, &art, &block, (&option, pinned), s, o));
    for words in said.into_iter().chain(of_piece) {
        commands.entity(words).insert((Tag, layers::Beneath));
    }
    let Some(briefing) = briefing::content(&view, &option) else {
        return;
    };
    let at = |x: f32, y: f32| o + Vec2::new(rx(x), ry(y)) * s;
    // The active row's outline.
    let line = planned::list(&view, &ui).and_then(|list| list.line(&option));
    if let Some(place) = line {
        let plate = planned::outline(&mut commands, place, s, o);
        commands
            .entity(plate)
            .insert((Tag, layers::Beneath, Part("option-active".into())));
    }
    if let Some(([x, y, w, h], is_card)) = option_row(&view, &ui, &option) {
        if is_card {
            let r = rect(x, y, w, h);
            commands.spawn((
                Tag,
                layers::Beneath,
                Part("option-active".into()),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + r[0] * s),
                    top: px(o.y + r[1] * s),
                    width: px(r[2] * s),
                    height: px(r[3] * s),
                    border: UiRect::all(px(rs(layout_e::CARD_ACTIVE_BORDER) * s)),
                    border_radius: BorderRadius::all(px(rs(layout_e::CARD_RADIUS) * s)),
                    ..default()
                },
                BorderColor::all(INK),
                GlobalZIndex(4),
                Pickable::IGNORE,
            ));
            let bar = rect(x, y, layout_e::CARD_ACTIVE_BAR_W, h);
            commands.spawn((
                Tag,
                layers::Beneath,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + bar[0] * s),
                    top: px(o.y + bar[1] * s),
                    width: px(bar[2] * s),
                    height: px(bar[3] * s),
                    ..default()
                },
                BackgroundColor(PRIMARY),
                GlobalZIndex(4),
                Pickable::IGNORE,
            ));
        } else {
            let plate = picture(
                &mut commands,
                &art,
                "atlas-choice-row-active.png",
                rect(x, y, w, h),
                s,
                o,
                4,
            );
            commands.entity(plate).remove::<UiRoot>().insert((
                Tag,
                layers::Beneath,
                Part("option-active".into()),
            ));
        }
    }
    // The tag's plate, text and pin on one layer, so nothing draws between them
    // (#354); the active row's outline stays on the panel's.
    let layer = layers::layer(&mut commands, 7, Tag);
    let tag_x = fig::PANEL[0] - fig::TAG_GAP - fig::TAG_W;
    let left_x = tag_x + fig::PAD[3];
    let width = fig::TAG_W - fig::PAD[1] - fig::PAD[3];
    let layout = TagLayout::new(&briefing);
    let below = |y: f32| fig::PANEL[1] + y;
    let mut spawned: Vec<(Entity, String)> = vec![];
    let words = |commands: &mut Commands,
                 content: &str,
                 x: f32,
                 y: f32,
                 w: f32,
                 size: f32,
                 ink: Color,
                 bold: bool,
                 spacing: f32| {
        let p = at(x, y);
        let entity = text(
            commands,
            &art,
            Prose::named(content),
            p.x,
            p.y,
            rs(w) * s,
            rs(size) * s,
            1.,
            Vec2::ZERO,
            6,
        );
        layers::onto(commands, layer, entity, 6);
        commands.entity(entity).insert((Tag, TextColor(ink)));
        style(
            commands,
            entity,
            &art,
            bold,
            rs(size) * s,
            rs(spacing) * s,
            None,
        );
        entity
    };
    let (y, lines) = &layout.title;
    let y = below(*y);
    let title = words(
        &mut commands,
        &lines.join("\n"),
        left_x,
        y,
        title_column(briefing.rule).width,
        fig::TITLE_SIZE,
        INK,
        false,
        0.,
    );
    commands.entity(title).insert((
        LineHeight::Px(rs(fig::TITLE_LINE) * s),
        TextLayout::no_wrap(),
    ));
    spawned.push((title, "briefing-title".into()));
    if !briefing.rule.is_empty() {
        let rule = words(
            &mut commands,
            briefing.rule,
            left_x,
            y + fig::RULE_REF_TOP,
            width,
            fig::RULE_REF_SIZE,
            QUIET,
            false,
            0.,
        );
        commands
            .entity(rule)
            .insert(TextLayout::justify(Justify::Right));
        spawned.push((rule, "briefing-rule-ref".into()));
    }
    let separator = picture(
        &mut commands,
        &art,
        "atlas-briefing-rule.png",
        rect(left_x, below(layout.separator), width, fig::SEPARATOR),
        s,
        o,
        6,
    );
    layers::onto(&mut commands, layer, separator, 6);
    spawned.push((separator, "briefing-separator".into()));
    let faction = view.owner;
    // Items are numbered across the tag's lists: DONE's, then ON COMMIT's.
    let mut listed = 0;
    for (entry, laid) in briefing.entries.iter().zip(&layout.entries) {
        let top = below(laid.top);
        let label = match &laid.body {
            TagBody::List(TagList { total: Some(n), .. }) => format!("{} · {n}", entry.label),
            _ => entry.label.clone(),
        };
        let label = words(
            &mut commands,
            &label,
            left_x,
            top,
            width,
            fig::CAPS_SIZE,
            QUIET,
            true,
            fig::CAPS_SPACING,
        );
        let mut y = top + fig::ENTRY_VALUE_TOP;
        if let (kind, Some(slug), TagBody::List(list)) = (entry.kind, entry.kind.slug(), &laid.body)
        {
            // A result list (spec #353): its rule at the column's left, beside the
            // plate's faction bar, and each item after its mark.
            let name = format!("briefing-results-label:{slug}");
            commands.entity(label).insert(results::Listed {
                part: name.clone(),
                kind,
                items: results::said(&entry.items),
            });
            spawned.push((label, name));
            if let Some(note) = &list.note {
                let [below, size] = fig::TAG_LIST_NOTE;
                let p = at(left_x, top + below);
                let note = styled(
                    &mut commands,
                    &art,
                    Prose::named(note.clone()),
                    &art.italic,
                    QUIET,
                    [p.x, p.y, rs(width) * s, rs(size) * s],
                    1.,
                    Vec2::ZERO,
                    6,
                );
                commands
                    .entity(note)
                    .insert((Tag, TextLayout::justify(Justify::Right)));
                layers::onto(&mut commands, layer, note, 6);
                spawned.push((note, format!("briefing-results-note:{slug}")));
            }
            let top = y;
            let [mx, my, mw, mh] = fig::TAG_COMMIT_MARK;
            let [tx, tw] = fig::TAG_COMMIT_TEXT;
            for line in &list.lines {
                let n = listed + line.item + 1;
                let part = line.part(&format!("briefing-result:{n}"));
                if let Some(mark) = line.mark(kind) {
                    let mark = picture(
                        &mut commands,
                        &art,
                        mark,
                        rect(left_x + mx, y + my, mw, mh),
                        s,
                        o,
                        6,
                    );
                    layers::onto(&mut commands, layer, mark, 6);
                    let part = line.part(&format!("briefing-results-mark:{n}"));
                    spawned.push((mark, part));
                }
                let height = fig::VALUE_LINE * line.rows() as f32;
                let words = match &line.body {
                    Body::Words(words) => words,
                    Body::Pieces(laid) => {
                        let place = [left_x + tx, y];
                        let size = fig::VALUE_TEXT_SIZE;
                        let named = (&*part, kind);
                        for drawn in laid.draw(&mut commands, &art, place, size, named, s, o) {
                            layers::onto(&mut commands, layer, drawn, 6);
                            commands.entity(drawn).remove::<UiRoot>().insert(Tag);
                        }
                        y += height;
                        continue;
                    }
                };
                let p = at(left_x + tx, y);
                let value = run(
                    &mut commands,
                    &art,
                    words,
                    &mut line.before.clone(),
                    [p.x, p.y, rs(tw) * s],
                    rs(fig::VALUE_TEXT_SIZE) * s,
                    rs(fig::VALUE_LINE) * s,
                    6,
                );
                commands.entity(value).insert(kind);
                layers::onto(&mut commands, layer, value, 6);
                spawned.push((value, part));
                y += height;
            }
            listed += entry.items.len();
            let rule = list_rule(
                &mut commands,
                &art,
                kind,
                faction,
                rect(left_x, top, fig::LIST_RULE_W, y - top),
                s,
                o,
            );
            layers::onto(&mut commands, layer, rule, 6);
            spawned.push((rule, format!("briefing-results-rule:{slug}")));
            continue;
        }
        spawned.push((label, format!("briefing-label:{}", entry.label)));
        if let TagBody::Words(words, before) = &laid.body
            && !words.is_empty()
        {
            let p = at(left_x, y);
            let value = run_in(
                &mut commands,
                &art,
                words,
                &mut before.clone(),
                [p.x, p.y, rs(width) * s],
                [rs(fig::VALUE_TEXT_SIZE) * s, rs(fig::VALUE_LINE) * s],
                6,
                entry.kind == LineKind::RuleNote,
            );
            layers::onto(&mut commands, layer, value, 6);
            commands.entity(value).insert(entry.kind);
            spawned.push((value, format!("briefing-value:{}", entry.label)));
        }
    }
    let (y, lines) = &layout.rules;
    if !lines.is_empty() {
        // The rules line is the tag's rule note, in grey Lato Italic (spec #353).
        let p = at(left_x, below(*y));
        let rules = styled(
            &mut commands,
            &art,
            Prose::named(lines.join("\n")),
            &art.italic,
            QUIET,
            [p.x, p.y, rs(width) * s, rs(fig::RULES_SIZE) * s],
            1.,
            Vec2::ZERO,
            6,
        );
        layers::onto(&mut commands, layer, rules, 6);
        commands.entity(rules).insert((
            Tag,
            results::LineKind::RuleNote,
            LineHeight::Px(rs(fig::RULES_LINE) * s),
            TextLayout::no_wrap(),
        ));
        spawned.push((rules, "briefing-rules".into()));
    }
    let plate = picture(
        &mut commands,
        &art,
        &format!("atlas-victory-tag-{}.png", faction.slug()),
        rect(tag_x, fig::PANEL[1], fig::TAG_W, layout.height),
        s,
        o,
        5,
    );
    layers::onto(&mut commands, layer, plate, 5);
    commands.entity(plate).insert((
        Tag,
        // Opaque to the pointer: a click on the tag never reaches the map beneath it
        // (it covers Santiago and Oriente; the owner accepted the coverage).
        Pickable::default(),
        Part("briefing".into()),
        Shown { briefing, pinned },
    ));
    if pinned {
        let [px_, py, pw, ph] = fig::PIN;
        let pin = picture(
            &mut commands,
            &art,
            "atlas-briefing-pin.png",
            rect(tag_x + px_, fig::PANEL[1] + py, pw, ph),
            s,
            o,
            7,
        );
        layers::onto(&mut commands, layer, pin, 7);
        spawned.push((pin, "briefing-pin".into()));
    }
    for (entity, name) in spawned {
        commands
            .entity(entity)
            .remove::<UiRoot>()
            .insert((Tag, Part(name)));
    }
}

/// The action choice's presentation state as the seat reads it.
pub(super) fn observe(ui: &Interface) -> serde_json::Value {
    serde_json::json!({
        "pinned": ui.choice.pinned,
        "focus": ui.choice.focus,
        "focused_space": super::status::focused(ui),
    })
}

#[cfg(test)]
mod tests {
    /// La Habana's open Casino lets 26July Kidnap from Syndicate even after its
    /// only Guerrilla has turned Active during Terror (R 4.3.3).
    #[test]
    fn card_14_terror_names_kidnap_before_and_after_the_space() {
        let mut game = crate::Start {
            current_card: 14,
            draw_deck: vec![5],
            ..crate::Start::standard(1)
        }
        .game()
        .unwrap();
        for action in ["terror", "terror:la-habana"] {
            game.apply(action).unwrap();
            let panel = super::panel_lines(&game.observe());
            assert!(panel.lines[0].words.contains("Kidnap"));
        }
        game.apply("kidnap:la-habana:syndicate").unwrap();
        game.apply("kidnap:roll").unwrap();
        let panel = super::panel_lines(&game.observe());
        assert!(!panel.lines[0].words.contains("Kidnap"));
    }

    #[test]
    fn directorio_terror_without_resources_explains_funding() {
        let mut game = crate::Game::opening();
        for action in ["pass", "directorio:terror", "transfer", "give:0:5"] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let panel = super::panel_lines(&view);
        assert!(panel.lines[0].words.contains("Resource transfer"));
        let remove = view
            .choices
            .iter()
            .find(|row| row.action() == "remove")
            .unwrap();
        assert!(!remove.supported);
        assert_eq!(remove.remedies, ["Request a Resource transfer"]);
    }

    use super::*;

    /// The layout's row tops step by the authored pitch (97.2 frame units, 36 px at
    /// the reference) apart from the two section labels, and the commit sits at the
    /// accepted panel foot (592 reference px from the panel top, 52 tall).
    #[test]
    fn layout_constants_convert_to_the_reference_panel() {
        assert!((rx(fig::PANEL[0]) - 1380.).abs() < 1e-3);
        assert!((ry(fig::PANEL[1]) - 280.).abs() < 1e-3);
        let [x, y, w, h] = rect(
            fig::COMMIT[0],
            fig::COMMIT[1],
            fig::COMMIT[2],
            fig::COMMIT[3],
        );
        assert!(
            (x - 1404.).abs() < 0.01 && (y - 872.).abs() < 0.01,
            "{x} {y}"
        );
        assert!((w - 452.).abs() < 0.01 && (h - 52.).abs() < 0.01, "{w} {h}");
        let tag = rx(fig::PANEL[0] - fig::TAG_GAP - fig::TAG_W);
        assert!((tag - 904.).abs() < 0.01, "{tag}");
        assert!((rs(fig::TAG_W) - 468.).abs() < 0.01);
    }

    /// Card 17's heading names a Limited Rally and a Limited Assault, as Syndicate's names
    /// a Limited Construct (R 2.3.4–5; repair C of #521). A Rally as 1st Eligible and an
    /// Assault after the Event keep their names.
    #[test]
    fn card_17_headings_name_limited_rally_and_limited_assault() {
        let title = |actions: &[&str]| {
            let mut game = Game::opening();
            for action in actions {
                let view = game.observe();
                let id = format!("{}:{action}", view.revision);
                let owner = view
                    .choices
                    .iter()
                    .find(|c| c.id == id)
                    .map_or(view.owner, |c| c.owner);
                game.submit(owner, view.revision, &id)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            panel_title(&game.observe())
        };
        assert_eq!(
            title(&[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
                "directorio:limited-operation"
            ]),
            "Directorio · Limited Rally"
        );
        assert_eq!(title(&["pass", "directorio:rally"]), "Directorio · Rally");
        assert_eq!(
            title(&[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
                "directorio:pass",
                "government:assault"
            ]),
            "Government · Limited Assault"
        );
        assert_eq!(
            title(&[
                "event:shaded",
                "resolve-shaded",
                "directorio:pass",
                "government:assault"
            ]),
            "Government · Assault"
        );
    }

    #[test]
    fn every_listed_option_has_a_row_label() {
        let view = Game::opening().observe();
        assert_eq!(view.choices.len(), fig::ROWS.len());
        for choice in &view.choices {
            let (label, pill) = row_presentation(&view, choice);
            assert!(!label.is_empty(), "{}", choice.id);
            assert_eq!(pill.is_none(), choice.supported, "{}", choice.id);
        }
    }

    /// The commit follows the pinned option: Pass and Terror commit their choice;
    /// a refused option is refused with the game's own explanation.
    #[test]
    fn the_commit_reads_the_pinned_option() {
        let view = Game::opening().observe();
        let mut ui = Interface::default();
        let none = commit(&view, &ui);
        assert!(!none.enabled);
        assert_eq!(none.name, "choice-commit");
        ui.choice.pinned = Some("pass".into());
        let pass = commit(&view, &ui);
        assert!(pass.enabled);
        assert_eq!(pass.name, "0:pass");
        assert_eq!(pass.label, "Pass · +1 Resource");
        // The gain is the authority's preview, not a fixed "+1": at the 49 cap it is
        // nothing (R 1.8).
        let mut capped = view.clone();
        let preview = capped
            .choices
            .iter_mut()
            .find(|c| c.action() == "pass")
            .and_then(|c| c.preview.as_mut())
            .unwrap();
        preview.resources[0].from = 49;
        preview.resources[0].to = 49;
        assert_eq!(commit(&capped, &ui).label, "Pass · +0 Resources");
        ui.choice.pinned = Some("terror".into());
        let terror = commit(&view, &ui);
        assert_eq!(
            (terror.name.as_str(), terror.label.as_str()),
            ("0:terror", "Choose Terror")
        );
        ui.choice.pinned = Some("rally".into());
        let rally = commit(&view, &ui);
        assert_eq!(
            (rally.name.as_str(), rally.label.as_str()),
            ("0:rally", "Choose Rally")
        );
        ui.choice.pinned = Some("march".into());
        let march = commit(&view, &ui);
        assert!(march.enabled);
        assert_eq!(march.label, "Choose March");
        ui.choice.pinned = Some("terror:kidnap".into());
        assert_eq!(
            commit(&view, &ui).label,
            "Kidnap is offered once Terror is chosen"
        );
    }

    /// The map's targeting states as `highlights::refresh` computes them for `view`.
    fn aim(view: &Observation) -> Targeting {
        let mut targeting = Targeting::default();
        targeting.targets = crate::targets::space_targets(view);
        targeting.view = Some(view.clone());
        targeting
    }

    fn stops(
        view: &Observation,
        ui: &Interface,
        targeting: &Targeting,
        popover: &Popover,
    ) -> Vec<String> {
        focusable(view, ui, targeting, popover, false)
            .into_iter()
            .map(|(n, _)| n)
            .collect()
    }

    /// While map targeting is active, Tab goes from the panel's controls to the
    /// spaces it reaches, by [`crate::targets::SpaceState::FOCUS_ORDER`], each group in
    /// the observation's space order, then on to the stops that follow the panel (#168).
    /// An open space popover
    /// puts its rows and its button right after its space. Where targeting is
    /// suspended no space is a stop.
    #[test]
    fn tab_reaches_the_offered_spaces_by_map_state_after_the_panel() {
        let mut game = Game::opening();
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        let view = game.observe();
        let ui = Interface::default();
        let targeting = aim(&view);
        let closed = Popover::default();
        // At 0 Resources neither Terror can be paid (1 Resource a space, R 3.3.4).
        // Kidnap can act in Santiago, where 26July's Guerrillas outnumber the Police
        // (R 4.3.3): Santiago is selectable. Oriente's Terror waits for a Resource
        // transfer: it is blocked.
        let order = stops(&view, &ui, &targeting, &closed);
        let commit = order.iter().position(|n| n == "choice-commit").unwrap();
        assert_eq!(
            order[commit..commit + 4],
            [
                "choice-commit",
                "space:santiago",
                "space:oriente",
                "marker-supply"
            ],
            "{order:?}"
        );
        // The group decides before the observation's space order: with Oriente
        // selectable and Santiago blocked, Oriente comes first.
        let mut swapped = view.clone();
        for choice in &mut swapped.choices {
            match choice.space() {
                Some("oriente") => choice.supported = true,
                Some("santiago") => {
                    choice.supported = false;
                    choice.remedies = vec!["Request a Resource transfer".into()];
                }
                _ => {}
            }
        }
        let order = stops(&swapped, &ui, &aim(&swapped), &closed);
        let spaces: Vec<_> = order.iter().filter(|n| n.starts_with("space:")).collect();
        assert_eq!(spaces, ["space:oriente", "space:santiago"]);

        // Santiago's popover open: its choosable row (Kidnap; Terror is not yet) and
        // its button follow Santiago, before Oriente.
        let mut open = Popover::default();
        assert!(open.click_space("santiago", &targeting));
        let order = stops(&view, &ui, &targeting, &open);
        let at = order.iter().position(|n| n == "space:santiago").unwrap();
        assert_eq!(
            order[at..at + 4],
            [
                "space:santiago",
                "popover:row:kidnap",
                "popover:commit",
                "space:oriente"
            ],
            "{order:?}"
        );
        let Some((_, Action::Submit(owner, revision, choice))) =
            focusable(&view, &ui, &targeting, &open, false)
                .into_iter()
                .find(|(n, _)| n == "popover:commit")
        else {
            panic!("the popover's button submits its chosen row's choice")
        };
        assert_eq!(
            (owner, revision, choice.as_str()),
            (Faction::M26, 1, "1:kidnap")
        );

        // Targeting is suspended at the action choice, while Kidnap is open, during a
        // Resource transfer, in removal mode and once Terror has ended: no space is a
        // stop. (A presented die holds the keyboard before any of these: `keys`.)
        let opening = Game::opening().observe();
        let mut suspended = vec![opening];
        // Removal and Finish Terror follow the Resource Terror's first space needs (#563).
        for steps in [
            &["kidnap"][..],
            &["transfer"],
            &["transfer", "ask:3:1", "authorize:1", "remove"],
            &[
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
            ],
        ] {
            let mut game = game.clone();
            for step in steps {
                decide(&mut game, step);
            }
            suspended.push(game.observe());
        }
        for view in &suspended {
            let order = stops(view, &ui, &aim(view), &open);
            assert!(
                !order
                    .iter()
                    .any(|n| n.starts_with("space:") || n.starts_with("popover:")),
                "revision {}: {order:?}",
                view.revision
            );
        }
    }

    /// Shift+Tab walks the same stops backwards, and both directions wrap.
    #[test]
    fn shift_tab_reverses_the_tab_order() {
        let forward: Vec<usize> = std::iter::successors(Some(step(5, None, false)), |&i| {
            Some(step(5, Some(i), false))
        })
        .take(6)
        .collect();
        assert_eq!(forward, [0, 1, 2, 3, 4, 0]);
        let back: Vec<usize> =
            std::iter::successors(Some(step(5, None, true)), |&i| Some(step(5, Some(i), true)))
                .take(6)
                .collect();
        assert_eq!(back, [4, 3, 2, 1, 0, 4]);
    }

    #[test]
    fn tab_order_covers_every_option_then_the_commit() {
        let names = |view: &Observation, ui: &Interface| -> Vec<String> {
            stops(view, ui, &aim(view), &Popover::default())
        };
        let view = Game::opening().observe();
        let ui = Interface::default();
        let order = names(&view, &ui);
        assert_eq!(order.len(), 26);
        assert_eq!(order[0], "option:pass");
        assert_eq!(order[11], "choice-commit");
        // Then the marker supply (#173) and the Available Forces rows above the panel
        // (#160), both cards and both piles, whose tags focus opens (#139, #144), the
        // seat cards' buttons (#206), and last Save · quit (#174).
        assert_eq!(
            order[12..],
            [
                "marker-supply",
                "available:government",
                "available:26july",
                "available:directorio",
                "available:syndicate",
                "card:current",
                "card:preview",
                "pile:played",
                "pile:deck",
                "seat:government:hand-over",
                "seat:26july:hand-over",
                "seat:directorio:hand-over",
                "seat:syndicate:hand-over",
                "quit"
            ]
        );
        // During Terror: the panel's rows, the commit, then the spaces the map offers (#168),
        // which are Terror's only targets (#171).
        let mut game = Game::opening();
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        let mut ui = Interface::default();
        assert_eq!(
            names(&game.observe(), &ui),
            [
                "option:terror:finish",
                "option:launder",
                "option:back-to-choice",
                "option:transfer",
                "option:remove",
                "choice-commit",
                "space:santiago",
                "space:oriente",
                "marker-supply",
                "available:government",
                "available:26july",
                "available:directorio",
                "available:syndicate",
                "card:current",
                "card:preview",
                "pile:played",
                "pile:deck",
                "seat:government:hand-over",
                "seat:26july:hand-over",
                "seat:directorio:hand-over",
                "seat:syndicate:hand-over",
                "quit"
            ]
        );
        ui.choice.pinned = Some("back-to-choice".into());
        assert!(names(&game.observe(), &ui).contains(&"1:back-to-choice".to_owned()));
    }

    /// What the human pins while an agent plays stays when the agent decides (#197, correction
    /// 2), and goes with the human's own decision.
    #[test]
    fn a_pin_outlasts_an_agent_s_decision_and_not_the_human_s() {
        let mut game = crate::terror_chosen(Game::opening());
        for action in ["transfer", "ask:3:1", "authorize:1", "kidnap"] {
            decide(&mut game, action);
        }
        let after = game.observe();
        let mut ui = Interface::default();
        ui.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
        activate(&mut ui, &Action::Pin("kidnap:cancel".into()));
        ui.choice
            .agent_decided(&after, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned.as_deref(), Some("kidnap:cancel"));
        assert!(opened(&game, &ui, false));
        ui.choice.decided(&after);
        assert!(!opened(&game, &ui, false));
    }

    /// #801: when an agent makes an out-of-turn Cash transfer during the human's turn, a pin
    /// whose choice disappeared goes, while a choice that is still offered stays pinned.
    #[test]
    fn an_agents_out_of_turn_cash_transfer_clears_a_vanished_pin_during_the_humans_turn() {
        use crate::{CashHolder, Group, Kind, Start, State as PieceState};
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            eligible: [false, false, false, true],
            resources: [10, 10, 10, 15],
            ..Start::standard(1)
        };
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana
            .pieces
            .retain(|g| matches!(g.kind, Kind::Base | Kind::Casino));
        havana.pieces.push(Group {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            count: 1,
        });
        havana.pieces.push(Group {
            faction: Faction::Government,
            kind: Kind::Police,
            state: PieceState::Ordinary,
            count: 1,
        });
        havana.cash.push(CashHolder {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            cash: 2,
        });
        let mut game = start.game().unwrap();
        for action in [
            "syndicate:construct",
            "bribe",
            "bribe:flip:havana:directorio-underground:cash:2",
        ] {
            decide(&mut game, action);
        }
        let mut ui = Interface::default();
        ui.seats[Faction::Directorio.index()] = crate::faction_seats::SeatState::Thinking;
        activate(
            &mut ui,
            &Action::Pin("bribe:drop:flip:havana:directorio-underground:cash:2".into()),
        );
        // Directorio's agent transfers 1 of its 2 Cash out of turn while Syndicate decides.
        let before = game.observe();
        let rev = before.revision;
        game.submit(
            Faction::Directorio,
            rev,
            &format!(
                "{rev}:cash-transfer:havana:directorio:underground:1:to:government:police:amount:1"
            ),
        )
        .unwrap();
        let after = game.observe();
        assert_eq!(after.owner, Faction::Syndicate);
        ui.choice
            .agent_decided(&before, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned, None);

        // Pin a choice that stays offered (`bribe:commit`), then Directorio moves its last Cash.
        activate(&mut ui, &Action::Pin("bribe:commit".into()));
        let before = after;
        let rev = before.revision;
        game.submit(
            Faction::Directorio,
            rev,
            &format!("{rev}:cash-transfer:havana:directorio:underground:1:to:government:police:1"),
        )
        .unwrap();
        let after = game.observe();
        ui.choice
            .agent_decided(&before, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned.as_deref(), Some("bribe:commit"));
    }

    /// #918: while an agent decides, an action that pauses a space clears the human's vanished
    /// Cash-transfer pin and drops its stale `cash_send` entry, while preserving a surviving
    /// holder's `cash_send`, a surviving Cash-transfer pin, and a non-transfer pin.
    #[test]
    fn an_agents_decision_clears_a_vanished_cash_transfer_pin_and_stale_amount_while_keeping_live_ones()
     {
        use crate::{CashHolder, Group, Kind, Start, State as PieceState};
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            resources: [20; 4],
            ..Start::standard(1)
        };
        for (id, pieces, held) in [
            (
                "havana",
                &[
                    (Faction::Government, Kind::Police, PieceState::Ordinary),
                    (
                        Faction::Directorio,
                        Kind::Guerrilla,
                        PieceState::Underground,
                    ),
                ][..],
                &[
                    ((Faction::Government, Kind::Police, PieceState::Ordinary), 1),
                    (
                        (
                            Faction::Directorio,
                            Kind::Guerrilla,
                            PieceState::Underground,
                        ),
                        2,
                    ),
                ][..],
            ),
            (
                "santiago",
                &[
                    (
                        Faction::Directorio,
                        Kind::Guerrilla,
                        PieceState::Underground,
                    ),
                    (Faction::Government, Kind::Troops, PieceState::Ordinary),
                ][..],
                &[(
                    (
                        Faction::Directorio,
                        Kind::Guerrilla,
                        PieceState::Underground,
                    ),
                    1,
                )][..],
            ),
        ] {
            let space = start.spaces.iter_mut().find(|s| s.id == id).unwrap();
            space
                .pieces
                .retain(|g| matches!(g.kind, Kind::Base | Kind::Casino));
            for &(faction, kind, state) in pieces {
                space.pieces.push(Group {
                    faction,
                    kind,
                    state,
                    count: 1,
                });
            }
            for &((faction, kind, state), cash) in held {
                space.cash.push(CashHolder {
                    faction,
                    kind,
                    state,
                    cash,
                });
            }
        }
        let mut game = start.game().unwrap();
        for action in [
            "government:assault",
            "assault:camaguey-city:none",
            "launder",
        ] {
            decide(&mut game, action);
        }
        let before = game.observe();
        assert_eq!(before.owner, Faction::Government);

        let havana_holder = "cash-transfer:havana:directorio:underground:1";
        let santiago_holder = "cash-transfer:santiago:directorio:underground:1";
        let havana_pin = format!("{havana_holder}:to:government:police:1:amount:1");
        let santiago_pin = format!("{santiago_holder}:to:government:troops");
        assert!(before.choices.iter().any(|c| c.action() == havana_pin));
        assert!(before.choices.iter().any(|c| c.action() == santiago_pin));

        // Government (agent) chooses its Havana Cash marker for Launder -> Havana pauses while
        // Government still decides which free Limited Operation to take (`human_decides == false`).
        decide(&mut game, "launder:cash:havana:government:police:1");
        let after = game.observe();
        assert_eq!(after.owner, Faction::Government);

        // 1. Pinned vanished Havana Cash transfer clears, Havana cash_send drops, Santiago stays.
        let mut ui = Interface::default();
        ui.seats[Faction::Government.index()] = crate::faction_seats::SeatState::Thinking;
        ui.choice.cash_send.insert(havana_holder.into(), 1);
        ui.choice.cash_send.insert(santiago_holder.into(), 1);
        activate(&mut ui, &Action::Pin(havana_pin));
        ui.choice
            .agent_decided(&before, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned, None);
        assert_eq!(ui.choice.cash_send.get(havana_holder), None);
        assert_eq!(ui.choice.cash_send.get(santiago_holder), Some(&1));

        // 2. A surviving Cash-transfer pin in Santiago stays pinned while the agent decides.
        activate(&mut ui, &Action::Pin(santiago_pin.clone()));
        ui.choice
            .agent_decided(&before, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned.as_deref(), Some(santiago_pin.as_str()));

        // 3. A non-transfer pin that vanished during the agent's turn stays pinned (#197 corr. 2).
        ui.choice.pinned = Some("launder:back".into());
        ui.choice
            .agent_decided(&before, &after, ui.plays(after.owner));
        assert_eq!(ui.choice.pinned.as_deref(), Some("launder:back"));
    }

    /// #803: when a Cash transfer lands on a cube in Muscle's selected origin, Muscle drops that
    /// stale origin so Syndicate re-selects with the new Cash holders.
    #[test]
    fn mid_muscle_cash_transfer_drops_stale_origin_and_asks_syndicate_to_reselect() {
        use crate::{CashHolder, Group, Kind, Start, State as PieceState};
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            eligible: [false, false, false, true],
            resources: [10, 10, 10, 15],
            ..Start::standard(1)
        };
        for space in &mut start.spaces {
            if space.id == "santiago" {
                space
                    .pieces
                    .retain(|g| matches!(g.kind, Kind::Base | Kind::Casino));
                space.pieces.push(Group {
                    faction: Faction::Government,
                    kind: Kind::Police,
                    state: PieceState::Ordinary,
                    count: 1,
                });
                space.pieces.push(Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: PieceState::Underground,
                    count: 1,
                });
                space.cash.push(CashHolder {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: PieceState::Underground,
                    cash: 1,
                });
            } else if space.id != "havana" {
                space
                    .pieces
                    .retain(|g| !(g.faction == Faction::Government && g.kind == Kind::Police));
            }
        }
        let mut game = start.game().unwrap();
        for action in [
            "syndicate:construct",
            "muscle",
            "muscle:to:havana",
            "muscle:take:santiago:1",
        ] {
            decide(&mut game, action);
        }
        let rev = game.observe().revision;
        game.submit(
            Faction::M26,
            rev,
            &format!("{rev}:cash-transfer:santiago:26july:underground:1:to:government:police"),
        )
        .unwrap();
        let view = game.observe();
        assert!(view.muscle.as_ref().unwrap().from.is_empty());
        let commit = view
            .choices
            .iter()
            .find(|c| c.action() == crate::game::muscle::COMMIT)
            .unwrap();
        assert_eq!(refusal_pill(&view, commit), Some("CHOOSE FIRST"));
        assert_eq!(
            refusal_words(&view, commit),
            "Choose cubes on the map first"
        );
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "muscle:take:santiago:1:cash:1" && c.supported)
        );
    }

    /// While an agent's faction decides, no stop submits anything: the strip's Take back
    /// stands for the commit, the rows and the map's spaces stay to be read, and a seat's
    /// buttons are stops whatever its state. At each of its decisions in card 17's play.
    #[test]
    fn tab_reaches_nothing_that_submits_for_an_agent() {
        use crate::faction_seats::SeatState;
        let mut game = Game::opening();
        let mut seen = std::collections::BTreeSet::new();
        for action in [
            "terror",
            "transfer",
            "back",
            // A removal waits for the Resource Terror's first space needs (#563).
            "transfer",
            "ask:3:1",
            "authorize:1",
            "remove",
            "done-removal",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "",
        ] {
            let view = game.observe();
            for pinned in [
                None,
                Some("terror"),
                Some("terror:finish"),
                Some("event:shaded"),
            ] {
                let mut ui = Interface {
                    seats: [SeatState::Thinking; 4],
                    ..default()
                };
                ui.choice.pinned = pinned.map(Into::into);
                let mut popover = Popover::default();
                let targeting = aim(&view);
                popover.click_space("santiago", &targeting);
                for (name, action) in focusable(&view, &ui, &targeting, &popover, false) {
                    assert!(
                        !matches!(
                            action,
                            Action::Commit(..) | Action::Decision(..) | Action::Submit(..)
                        ),
                        "{name} at revision {}",
                        view.revision
                    );
                    seen.insert(name);
                }
                // The human's own: the same stops submit again.
                ui.seats = [SeatState::Human; 4];
                let own = focusable(&view, &ui, &targeting, &popover, false);
                assert!(
                    own.iter().all(|(name, _)| name != "seat-strip:take-back"),
                    "{own:?}",
                    own = own.iter().map(|(name, _)| name).collect::<Vec<_>>()
                );
            }
            if !action.is_empty() {
                decide(&mut game, action);
            }
        }
        for stop in [
            "seat-strip:take-back",
            "option:event:shaded",
            "option:terror:finish",
            "space:santiago",
            "popover:row:kidnap",
            "seat:syndicate:take-back",
        ] {
            assert!(seen.contains(stop), "{stop}");
        }
    }

    /// Card 18 with Government's Assault opened (#169). Seed 2's Kidnap roll takes 5
    /// of Government's 6 Resources; 26July then gives `give` back, and the shaded
    /// Event makes every 26July Guerrilla Active.
    fn assault(give: u8) -> Game {
        let mut game = crate::terror_chosen(Game::opening_with_seed(2));
        let mut actions = vec!["kidnap".to_owned(), "kidnap:roll".into()];
        actions.push("terror:santiago:opposition".into());
        if give > 0 {
            actions.extend(["transfer".to_owned(), format!("give:0:{give}")]);
        }
        actions.extend(
            [
                "terror:finish",
                "event:shaded",
                "resolve-shaded",
                "advance-card",
            ]
            .map(String::from),
        );
        actions.push("government:assault".into());
        for action in actions {
            decide(&mut game, &action);
        }
        game
    }

    fn decide(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id).unwrap();
    }

    /// #169, D's lists since #360: during Assault the panel lists no place. Its rows
    /// are the steps that select no space, Back included before the first effect
    /// (#563); under the cost lines one line sends
    /// the player to the map, then DONE lists each paid space in the order paid, one
    /// item each in the authority's summary. The rows stand 43.2 frame units (16
    /// reference px) under the last line.
    #[test]
    fn the_assault_panel_lists_its_steps_the_map_line_and_each_paid_space() {
        let mut game = assault(4);
        let view = game.observe();
        // 6 − 5 (Kidnap) + 4 (given) = 5.
        assert_eq!(
            panel_subtitle(&view, Faction::Government, false),
            "1st Eligible on card 18 · Government has 5 Resources\nHover or focus an option for its briefing · click to pin it"
        );
        let rows = |view: &Observation| -> Vec<(String, f32)> {
            panel_rows(view, &Interface::default())
                .map(|(c, top)| (c.action().to_owned(), top))
                .collect()
        };
        let pitch = fig::ROWS[2] - fig::ROWS[1];
        // The map line names the Special Activities on a second line: Layout E's sections follow
        // it after the gap: Operation step (`end-assault`), `ADD TO OPERATION · AT MOST ONE`
        // (`Special Activity` gate + `Launder` card), and `TABLE ACTIONS` (`transfer`, `remove`,
        // `back-to-choice`).
        let map_line = fig::ASSAULT_MAP_LINE[0];
        let top = map_line + 2. * fig::SUBTITLE_LINE + fig::ROWS_GAP;
        let card_top = top + fig::ROW_H + layout_e::SECTION_GAP + layout_e::HEADING_TO_CONTENT;
        let table_top =
            card_top + layout_e::CARD_H + layout_e::SECTION_GAP + layout_e::HEADING_TO_CONTENT;
        assert_eq!(
            rows(&view),
            [
                ("end-assault".to_owned(), top),
                ("launder".to_owned(), card_top),
                ("transfer".to_owned(), table_top),
                ("remove".to_owned(), table_top + pitch),
                // Before its first effect an Assault may go back (local policy, #563).
                ("back-to-choice".to_owned(), table_top + 2. * pitch),
            ]
        );
        // Opening Layout E's Special Activity gate reveals all three Government Special Activities.
        let mut sub_ui = Interface::default();
        activate(&mut sub_ui, &Action::ActivityMenu(true));
        let sub_top = top + layout_e::HEADING_TO_CONTENT;
        assert_eq!(
            panel_rows(&view, &sub_ui)
                .map(|(c, y)| (c.action().to_owned(), y))
                .collect::<Vec<_>>(),
            [
                ("transport".to_owned(), sub_top),
                ("air-strike".to_owned(), sub_top + pitch),
                ("reprisal".to_owned(), sub_top + 2. * pitch),
            ]
        );
        let text = assault_lines(&view);
        assert_eq!(
            text.lines,
            [PanelLine {
                name: "assault-map-line".into(),
                kind: LineKind::Instruction,
                words: "Choose a space on the map; its popover pays and resolves. You may also use\nTransport, Air Strike or Reprisal.".into(),
                top: map_line,
            }]
        );
        assert!(text.lists.is_empty());
        // The map line clears the cost lines above it.
        const {
            assert!(fig::ASSAULT_MAP_LINE[0] >= fig::SUBTITLE[1] + 2. * fig::SUBTITLE_LINE);
        }

        // Santiago first, then Havana, though Havana comes first on the map: 2 Active
        // 26July Guerrillas return (R 3.2.4), then Syndicate's Casino closes (R 1.4.5).
        decide(&mut game, "assault:santiago:26july");
        decide(&mut game, "assault:havana:syndicate");
        let view = game.observe();
        let text = assault_lines(&view);
        let [list] = text.lists.as_slice() else {
            panic!("one DONE list: {text:?}");
        };
        assert_eq!(list.kind, LineKind::DoneResult);
        let heading = map_line + 2. * fig::SUBTITLE_LINE + fig::LIST_GAP;
        assert_eq!(list.top, heading);
        let [_, line, ..] = fig::ASSAULT_RECORD;
        let first = heading + fig::LIST_ITEMS;
        assert_eq!(
            list.items
                .iter()
                .map(|l| (l.name.as_str(), list.kind, l.words(), l.top))
                .collect::<Vec<_>>(),
            [
                (
                    "assault-record:santiago",
                    LineKind::DoneResult,
                    "Santiago de Cuba · returned · paid 2",
                    first
                ),
                (
                    "assault-record:havana",
                    LineKind::DoneResult,
                    "Havana · closed · paid 2",
                    first + line
                ),
            ]
        );
        // The items are the authority's summaries, one per paid space.
        assert_eq!(
            list.said(),
            view.assault_paid
                .iter()
                .map(|p| p.summary())
                .collect::<Vec<_>>()
        );
        // Two one-line items: the rows follow the last after the gap.
        assert_eq!(
            rows(&view)[0],
            ("end-assault".to_owned(), first + 2. * line + fig::ROWS_GAP)
        );
        // Removal mode and a transfer hold the panel: the lines wait.
        decide(&mut game, "remove");
        assert!(assault_lines(&game.observe()).is_empty());
        assert_eq!(
            rows(&game.observe()),
            [("done-removal".to_owned(), fig::ROWS[0])]
        );
    }

    /// Foundation 2, "Engine authority": legal-action discovery stays complete. Every
    /// choice an open Assault offers has the one surface that presents it: a plan in
    /// its space's popover, which a click opens because the map marks the space
    /// choosable (the chosen row with the button when Government can pay, else a
    /// refused row with the reason), and a step that selects no space as a panel row.
    #[test]
    fn every_assault_choice_is_presented_by_its_space_s_popover_or_a_panel_row() {
        let mut paid = assault(4);
        decide(&mut paid, "assault:santiago:26july");
        for game in [assault(4), assault(0), paid] {
            let view = game.observe();
            let targeting = aim(&view);
            let rows: Vec<&str> = rows_and_pieces(&view, &Interface::default())
                .into_iter()
                .map(|c| c.id.as_str())
                .collect();
            assert!(view.choices.iter().any(|c| c.site.is_some()));
            for choice in &view.choices {
                let Some(space) = choice.space() else {
                    assert!(rows.contains(&choice.id.as_str()), "{}", choice.id);
                    continue;
                };
                assert!(!rows.contains(&choice.id.as_str()), "{}", choice.id);
                assert!(
                    targeting
                        .state(space)
                        .is_some_and(crate::targets::SpaceState::choosable),
                    "{}",
                    choice.id
                );
                let card =
                    super::super::popover::content(&view, space, Some(choice.action())).unwrap();
                let row = card
                    .rows
                    .iter()
                    .find(|r| r.choice.as_ref() == Some(&choice.id))
                    .unwrap_or_else(|| panic!("no row for {}", choice.id));
                if choice.supported {
                    assert!(row.chosen && row.button.is_some(), "{}", choice.id);
                } else {
                    assert!(
                        row.button.is_none() && !row.lines.is_empty(),
                        "{}",
                        choice.id
                    );
                    assert_eq!(row.remedies, choice.remedies);
                }
            }
        }
    }

    /// The Assault panel's tops are the layout record's: the frame "AC-B panel ·
    /// Assault, DONE (#360)" with two spaces paid, and beside it with nothing paid.
    #[test]
    fn the_assault_panel_s_constants_are_the_layout_record_s() {
        let record: serde_json::Value = serde_json::from_str(include_str!(
            "../../art/atlas/atlas-action-choice.layout.json"
        ))
        .unwrap();
        let assault = &record["assault"];
        let at = |group: &str, part: &str, edge: usize| -> f32 {
            assault[group][part][edge]
                .as_f64()
                .unwrap_or_else(|| panic!("{group} {part}")) as f32
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let map_line = fig::ASSAULT_MAP_LINE[0];
        near(at("text", "assault-map-line", 0), fig::ROW_X);
        near(at("text", "assault-map-line", 1), map_line);
        let heading = map_line + fig::SUBTITLE_LINE + fig::LIST_GAP;
        near(at("text", "results-label:done", 1), heading);
        let [_, pitch, _, height] = fig::ASSAULT_RECORD;
        let first = heading + fig::LIST_ITEMS;
        let [mx, my, ..] = fig::LIST_MARK;
        let [tx, tw] = fig::LIST_TEXT;
        for (i, space) in ["santiago", "matanzas"].into_iter().enumerate() {
            let top = first + pitch * i as f32;
            let item = format!("assault-record:{space}");
            near(at("text", &item, 0), fig::ROW_X + tx);
            near(at("text", &item, 1), top);
            near(at("text", &item, 2), tw);
            let mark = format!("results-mark:{item}");
            near(at("parts", &mark, 0), fig::ROW_X + mx);
            near(at("parts", &mark, 1), top + my);
        }
        near(at("parts", "results-rule:done", 1), first);
        near(at("parts", "results-rule:done", 3), 2. * pitch);
        near(assault["item_line"].as_f64().unwrap() as f32, height);
        // Two one-line items, then the rows at the within-section pitch.
        let rows = first + 2. * pitch + fig::ROWS_GAP;
        let opened = map_line + fig::SUBTITLE_LINE + fig::ROWS_GAP;
        let row = fig::ROWS[2] - fig::ROWS[1];
        for (i, part) in ["option:end-assault", "option:transfer", "option:remove"]
            .into_iter()
            .enumerate()
        {
            near(at("parts", part, 1), rows + row * i as f32);
            near(
                assault["opened"]["parts"][part][1].as_f64().unwrap() as f32,
                opened + row * i as f32,
            );
            near(at("parts", part, 3), fig::ROW_H);
        }
        near(
            at("text", "option:end-assault-label", 0),
            fig::ROW_X + fig::LABEL[0],
        );
        near(
            at("text", "option:end-assault-label", 1),
            rows + fig::LABEL[1],
        );
        near(at("parts", "choice-commit", 1), fig::COMMIT[1]);
    }

    /// #357, D · Ruled headings: Construct draws the instruction, then DONE with each
    /// paid space in the order paid, one item each in the authority's words, then the
    /// rows 43.2 frame units (16 reference px) below the last item. The tops are the
    /// frame "AC-B panel · Construct, DONE (#357)", the heading at 1077.2, the items at
    /// 1116.6 and 1165.6 and the first row at 1257.8, each 42 lower for the instruction's
    /// second line. Card 20 is the played Havana tie of
    /// #349's photographs; card 18 is Syndicate's Operation Only after Government's Pass.
    #[test]
    fn construct_lists_each_paid_space_under_done_above_the_rows() {
        let lines = |text: &PanelText| -> Vec<(String, LineKind, String)> { text.all_lines() };
        let first_row =
            |view: &Observation| panel_rows(view, &Interface::default()).next().unwrap().1;
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let placed = |name: &str| format!("{name} · paid 5 Resources · placed 1 closed Casino");

        let mut card_20 = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct",
            ])
        {
            decide(&mut card_20, action);
        }
        // Nothing paid: the instruction alone, which names the Special Activities (#703),
        // and the rows 16 px under it.
        let open = card_20.observe();
        let text = panel_lines(&open);
        assert_eq!(
            lines(&text),
            [(
                "construct-map-line".to_owned(),
                LineKind::Instruction,
                format!(
                    "{} You may also use\nProfit, Muscle or Bribe.",
                    super::super::execution::MAP_LINE
                )
            )]
        );
        near(first_row(&open), 1013.6 + 2. * 42. + 43.2);

        let mut card_18 = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:construct",
        ] {
            decide(&mut card_18, action);
        }
        // Construct may still use a Special Activity, so its instruction names each (#703), on
        // two lines.
        for (mut game, paid) in [
            (
                card_20,
                [
                    ("santiago", "Santiago de Cuba"),
                    ("pinar-del-rio", "Pinar del Río"),
                ],
            ),
            (
                card_18,
                [("camaguey-city", "Camagüey City"), ("havana", "Havana")],
            ),
        ] {
            for (space, _) in paid {
                decide(&mut game, &format!("construct:{space}:place"));
            }
            let view = game.observe();
            let text = panel_lines(&view);
            assert_eq!(
                lines(&text),
                [
                    (
                        "construct-map-line".to_owned(),
                        LineKind::Instruction,
                        "Choose another space or finish Construct. You may also use Profit, Muscle\nor Bribe."
                            .to_owned()
                    ),
                    (
                        format!("construct-record:{}", paid[0].0),
                        LineKind::DoneResult,
                        placed(paid[0].1)
                    ),
                    (
                        format!("construct-record:{}", paid[1].0),
                        LineKind::DoneResult,
                        placed(paid[1].1)
                    ),
                ],
                "card {}",
                view.current_card
            );
            let [list] = text.lists.as_slice() else {
                panic!("one list: {:?}", text.lists)
            };
            assert_eq!(list.kind, LineKind::DoneResult);
            near(text.lines[0].top, 1013.6);
            near(list.top, 1119.2);
            near(list.items[0].top, 1158.6);
            near(list.items[1].top, 1207.6);
            near(first_row(&view), 1299.8);
            // One paid space per item (corrections item 12), each drawn on one line
            // with no doubled punctuation.
            for item in &list.items {
                assert!(!item.words().contains('\n') && !item.words().contains(".."));
            }
            assert_eq!(list.said(), [placed(paid[0].1), placed(paid[1].1)]);
        }
    }

    /// The list constants are the layout record's: the frame "AC-B panel · Construct,
    /// DONE (#357)", two spaces paid on card 20.
    #[test]
    fn the_construct_list_constants_are_the_layout_record_s() {
        let record: serde_json::Value = serde_json::from_str(include_str!(
            "../../art/atlas/atlas-action-choice.layout.json"
        ))
        .unwrap();
        let construct = &record["construct"];
        let at = |group: &str, part: &str| -> [f32; 4] {
            let r = construct[group][part]
                .as_array()
                .unwrap_or_else(|| panic!("{group} {part}"));
            std::array::from_fn(|i| r[i].as_f64().unwrap() as f32)
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let [x, top, _, height] = at("text", "construct-map-line");
        near(x, fig::ROW_X);
        near(top, fig::ASSAULT_MAP_LINE[0]);
        near(height, fig::SUBTITLE_LINE);
        let [x, heading, ..] = at("text", "results-label:done");
        near(x, fig::ROW_X);
        near(heading, top + height + fig::LIST_GAP);
        let pitch = construct["item_line"].as_f64().unwrap() as f32;
        near(pitch, fig::ASSAULT_RECORD[1]);
        near(pitch, fig::ASSAULT_RECORD[3]);
        let first = heading + fig::LIST_ITEMS;
        for (i, space) in ["santiago", "pinar-del-rio"].into_iter().enumerate() {
            let item = first + pitch * i as f32;
            let [x, y, w, _] = at("text", &format!("construct-record:{space}"));
            near(x, fig::ROW_X + fig::LIST_TEXT[0]);
            near(y, item);
            near(w, fig::LIST_TEXT[1]);
            let [x, y, w, h] = at("parts", &format!("results-mark:construct-record:{space}"));
            let [mx, my, mw, mh] = fig::LIST_MARK;
            near(x, fig::ROW_X + mx);
            near(y, item + my);
            near(w, mw);
            near(h, mh);
        }
        let [x, y, w, h] = at("parts", "results-rule:done");
        near(x, fig::ROW_X);
        near(y, first);
        near(w, fig::LIST_RULE_W);
        near(h, 2. * pitch);
        let row = fig::ROWS[2] - fig::ROWS[1];
        for (i, part) in [
            "option:profit",
            "option:end-construct",
            "option:transfer",
            "option:remove",
        ]
        .into_iter()
        .enumerate()
        {
            near(
                at("parts", part)[1],
                first + 2. * pitch + fig::ROWS_GAP + row * i as f32,
            );
        }
        near(at("parts", "choice-commit")[1], fig::COMMIT[1]);
    }

    /// Card 20's Syndicate decision after the played Havana tie and The Twelve's
    /// split return (#349), with `then` decided.
    fn card_20(then: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct",
            ])
            .chain(then.iter().copied())
        {
            decide(&mut game, action);
        }
        game
    }

    /// #357, and #358 after #357's review: once Profit is committed, each item it did
    /// is its own DONE item after the paid spaces, in the authority's words (card 20,
    /// Las Villas paid, then Profit places Cash in Havana, or closes two Casinos).
    #[test]
    fn committed_profit_is_the_last_done_item() {
        let game = card_20(&[
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ]);
        let text = panel_lines(&game.observe());
        let [list] = text.lists.as_slice() else {
            panic!("one list: {:?}", text.lists)
        };
        // Beside its pieces, the record fits on one line.
        assert_eq!(list.items[1].words(), "Havana · Profit");
        assert_eq!(
            list.said_items(),
            [
                (
                    "construct-record:las-villas".to_owned(),
                    LineKind::DoneResult,
                    "Las Villas · paid 5 Resources · placed 1 closed Casino".to_owned()
                ),
                (
                    "profit-record".to_owned(),
                    LineKind::DoneResult,
                    "Profit · Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it"
                        .to_owned()
                ),
            ]
        );

        let game = card_20(&[
            "construct:las-villas:place",
            "profit",
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:close:havana:casino:1",
            "profit:commit",
        ]);
        let text = panel_lines(&game.observe());
        let [list] = text.lists.as_slice() else {
            panic!("one list: {:?}", text.lists)
        };
        assert_eq!(
            list.items
                .iter()
                .map(|i| i.name.as_str())
                .zip(&list.said())
                .map(|(name, said)| (name, said.as_str()))
                .collect::<Vec<_>>(),
            [
                (
                    "construct-record:las-villas",
                    "Las Villas · paid 5 Resources · placed 1 closed Casino"
                ),
                ("profit-record", "Profit · La Habana: 1 open Casino closed"),
                ("profit-record:2", "Profit · Havana: 1 open Casino closed"),
            ]
        );
    }

    /// #358, D · Ruled headings in Profit mode, at the #349 photographs' position
    /// (Santiago de Cuba and Pinar del Río paid, Havana's Syndicate Guerrilla selected
    /// on the Place Cash side): the instruction, DONE with the paid spaces, ON COMMIT
    /// with the selection's outcome, then the rule note in grey italic, and the rows
    /// 43.2 frame units (16 reference px) below it. The tops are the frame "AC-B panel
    /// · Profit mode, ON COMMIT (#358)", D's panel 2: the map line at 1013.6, DONE at
    /// 1077.2, ON COMMIT at 1236.2, its items at 1275.6 and 1324.6, the note at 1395.2
    /// on two 45-unit lines, the first row at 1528.4.
    #[test]
    fn profit_mode_lists_done_then_on_commit_then_the_rule_note() {
        let lines = kinds;
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let placed = |name: &str| format!("{name} · paid 5 Resources · placed 1 closed Casino");
        let mut game = card_20(&[
            "construct:santiago:place",
            "construct:pinar-del-rio:place",
            "profit",
        ]);
        // Nothing selected yet: no ON COMMIT list, and the selection's note first.
        let text = panel_lines(&game.observe());
        assert_eq!(
            text.lists.iter().map(|l| l.kind).collect::<Vec<_>>(),
            [LineKind::DoneResult]
        );
        assert_eq!(
            text.lines
                .iter()
                .map(|l| (l.name.as_str(), l.kind))
                .collect::<Vec<_>>(),
            [
                ("profit-map-line", LineKind::Instruction),
                ("profit-unselected", LineKind::RuleNote),
                ("profit-sides", LineKind::RuleNote),
            ]
        );
        decide(&mut game, "profit:place:havana:syndicate:underground");
        let view = game.observe();
        let text = panel_lines(&view);
        assert_eq!(
            lines(&text),
            [
                (
                    "profit-map-line".to_owned(),
                    LineKind::Instruction,
                    "Profit mode · choose on the map · Place Cash".to_owned()
                ),
                (
                    "construct-record:santiago".to_owned(),
                    LineKind::DoneResult,
                    placed("Santiago de Cuba")
                ),
                (
                    "construct-record:pinar-del-rio".to_owned(),
                    LineKind::DoneResult,
                    placed("Pinar del Río")
                ),
                (
                    "profit-outcome:1".to_owned(),
                    LineKind::ON_COMMIT,
                    "Syndicate holds 1 Cash in Havana".to_owned()
                ),
                (
                    "profit-outcome:2".to_owned(),
                    LineKind::ON_COMMIT,
                    "Cash Available 4 → 3".to_owned()
                ),
                // The commit's own list, whole: Profit is then used (R 4.1, 4.5.1;
                // the final review's S2).
                (
                    "profit-outcome:3".to_owned(),
                    LineKind::ON_COMMIT,
                    "Profit is then used for this action (R 4.1, 4.5.1)".to_owned()
                ),
                (
                    "profit-sides".to_owned(),
                    LineKind::RuleNote,
                    "Profit takes one side or the other, not both (R 4.5.1). Construct resumes when Profit is done.".to_owned()
                ),
            ]
        );
        let [done, commit] = text.lists.as_slice() else {
            panic!("two lists: {:?}", text.lists)
        };
        assert_eq!(
            (done.kind, commit.kind),
            (LineKind::DoneResult, LineKind::ON_COMMIT)
        );
        near(text.lines[0].top, 1013.6);
        near(done.top, 1077.2);
        near(done.items[0].top, 1116.6);
        near(commit.top, 1236.2);
        near(commit.items[0].top, 1275.6);
        near(commit.items[1].top, 1324.6);
        near(commit.items[2].top, 1373.6);
        let note = &text.lines[1];
        near(note.top, 1444.2);
        assert_eq!(note.words.lines().count(), 2, "{:?}", note.words);
        let first_row = panel_rows(&view, &Interface::default()).next().unwrap();
        assert_eq!(first_row.0.action(), "profit:side:place");
        near(first_row.1, 1577.4);
        // The seat's items are the authority's, whatever the drawn breaks.
        assert_eq!(
            commit.said(),
            [
                "Syndicate holds 1 Cash in Havana",
                "Cash Available 4 → 3",
                "Profit is then used for this action (R 4.1, 4.5.1)"
            ]
        );
    }

    /// The briefing's ON COMMIT constants are the layout record's: the frame
    /// "Briefing · Profit Close, ON COMMIT (#358)", translated to the tag's place.
    #[test]
    fn the_briefing_list_constants_are_the_layout_record_s() {
        let record: serde_json::Value = serde_json::from_str(include_str!(
            "../../art/atlas/atlas-action-choice.layout.json"
        ))
        .unwrap();
        let tag = &record["profit_briefing"];
        let at = |group: &str, part: &str| -> [f32; 4] {
            let r = tag[group][part]
                .as_array()
                .unwrap_or_else(|| panic!("{group} {part}"));
            std::array::from_fn(|i| r[i].as_f64().unwrap() as f32)
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let left = fig::PANEL[0] - fig::TAG_GAP - fig::TAG_W + fig::PAD[3];
        let [x, label, ..] = at("text", "briefing-results-label:on-commit");
        near(x, left);
        let first = label + fig::ENTRY_VALUE_TOP;
        let pitch = tag["item_line"].as_f64().unwrap() as f32;
        near(pitch, fig::VALUE_LINE);
        let [mx, my, mw, mh] = fig::TAG_COMMIT_MARK;
        let [tx, tw] = fig::TAG_COMMIT_TEXT;
        for n in 1..=6 {
            let item = first + pitch * (n - 1) as f32;
            let [x, y, w, _] = at("text", &format!("briefing-result:{n}"));
            near(x, left + tx);
            near(y, item);
            near(w, tw);
            let [x, y, w, h] = at("parts", &format!("briefing-results-mark:{n}"));
            near(x, left + mx);
            near(y, item + my);
            near(w, mw);
            near(h, mh);
        }
        let [x, y, w, h] = at("parts", "briefing-results-rule:on-commit");
        near(x, left);
        near(y, first);
        near(w, fig::LIST_RULE_W);
        near(h, 6. * pitch);
    }

    /// The Profit-mode constants are the layout record's: the frame "AC-B panel ·
    /// Profit mode, ON COMMIT (#358)".
    #[test]
    fn the_profit_mode_constants_are_the_layout_record_s() {
        let record: serde_json::Value = serde_json::from_str(include_str!(
            "../../art/atlas/atlas-action-choice.layout.json"
        ))
        .unwrap();
        let profit = &record["profit"];
        let at = |group: &str, part: &str| -> [f32; 4] {
            let r = profit[group][part]
                .as_array()
                .unwrap_or_else(|| panic!("{group} {part}"));
            std::array::from_fn(|i| r[i].as_f64().unwrap() as f32)
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.05, "{a} is not {b}");
        let [x, heading, ..] = at("text", "results-label:on-commit");
        near(x, fig::ROW_X);
        let first = heading + fig::LIST_ITEMS;
        let pitch = fig::ASSAULT_RECORD[1];
        // The Profit commit's three items, its outcome and that Profit is then used
        // (the final review's S2).
        for i in 0..3 {
            let item = first + pitch * i as f32;
            let name = format!("profit-outcome:{}", i + 1);
            let [x, y, w, _] = at("text", &name);
            let [tx, tw] = fig::COMMIT_TEXT;
            near(x, fig::ROW_X + tx);
            near(y, item);
            near(w, tw);
            let [x, y, w, h] = at("parts", &format!("results-mark:{name}"));
            let [mx, my, mw, mh] = fig::COMMIT_MARK;
            near(x, fig::ROW_X + mx);
            near(y, item + my);
            near(w, mw);
            near(h, mh);
        }
        let [x, y, w, h] = at("parts", "results-rule:on-commit");
        near(x, fig::ROW_X);
        near(y, first);
        near(w, fig::LIST_RULE_W);
        near(h, 3. * pitch);
        let [x, note, w, h] = at("text", "profit-sides");
        near(x, fig::ROW_X);
        near(note, first + 3. * pitch + fig::NOTE_GAP);
        near(w, fig::ROW_W);
        near(h, 2. * fig::NOTE[1]);
        near(
            at("parts", "option:profit:side:place")[1],
            note + h + fig::ROWS_GAP,
        );
    }

    /// The DONE list holds every space Government could pay for: with all 13 paid and
    /// 5 of the items wrapped, the last row still ends above the commit.
    #[test]
    fn thirteen_recorded_spaces_leave_the_rows_above_the_commit() {
        let mut text = PanelText::instructed("assault-map-line", "Choose.".into());
        text.done((0..13).map(|i| (format!("assault-record:{i}"), ResultItem::new("Havana"))));
        let lines = 13 + 5;
        let bottom = text.lists[0].top + fig::LIST_ITEMS + fig::ASSAULT_RECORD[1] * lines as f32;
        let pitch = fig::ROWS[2] - fig::ROWS[1];
        let last = bottom + fig::ROWS_GAP + 2. * pitch;
        assert!(last + fig::ROW_H < fig::COMMIT[1], "{last}");
    }

    /// The owner's #363 playtest: with Santiago de Cuba and Pinar del Río paid and three
    /// Casinos selected on Profit's Close side, the lists push the rows past the commit's
    /// place. The panel grows so that the commit sits 16 reference px below the last row
    /// (the owner's ruling, 2026-12-01), and while an agent holds Syndicate the inert
    /// strip's hint does (#206); a panel whose rows fit does not grow.
    #[test]
    fn a_long_profit_close_grows_the_panel_below_its_last_row() {
        let game = card_20(&[
            "construct:santiago:place",
            "construct:pinar-del-rio:place",
            "profit",
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:close:pinar-del-rio:casino:1",
            "profit:close:havana:casino:1",
        ]);
        let view = game.observe();
        let last =
            ry(last_row_bottom(&view, &Interface::default()).expect("Profit mode draws rows"));
        let gap = rs(fig::ROWS_GAP);
        assert!(
            (gap - 16.).abs() < 1e-3,
            "16 reference px is {gap} reference px"
        );
        let commit = ry(fig::COMMIT[1]);
        assert!(
            last + gap > commit,
            "the position must overflow the fixed commit: {last}"
        );
        let mut ui = Interface::default();
        let growth = panel_growth(&view, &ui);
        assert!(
            (commit + growth - (last + gap)).abs() < 0.05,
            "commit at {} for a last row ending at {last}",
            commit + growth
        );
        // While an agent holds Syndicate, the strip's hint stands above the commit's
        // place, so the panel grows further to keep it 16 reference px below the rows.
        ui.seats[Faction::Syndicate.index()] = crate::faction_seats::SeatState::Thinking;
        assert!(super::super::seat_cards::strip(&view, &ui).is_some());
        let hint = super::super::seat_cards::hint_top();
        assert!(
            hint < commit,
            "the hint at {hint} sits above the commit at {commit}"
        );
        let strip_growth = panel_growth(&view, &ui);
        assert!(
            (hint + strip_growth - (last + gap)).abs() < 0.05,
            "hint at {} for a last row ending at {last}",
            hint + strip_growth
        );
        let paid = card_20(&["construct:santiago:place"]);
        assert_eq!(panel_growth(&paid.observe(), &Interface::default()), 0.);
    }

    #[test]
    fn a_record_breaks_where_its_drawn_line_is_full() {
        let item = list_item(LineKind::DoneResult);
        let short = "Santiago de Cuba · paid 2 Resources · returned 2 26July Guerrillas";
        assert_eq!(item.lines(short, &[false; 4]), [short]);
        let long = format!("{short}, closed 1 Casino and removed 2 Syndicate Guerrillas");
        let lines = item.lines(&long, &[false; 4]);
        assert!(lines.len() > 1, "{lines:?}");
        for line in &lines {
            let drawn = item.width(line, &[false; 4]);
            assert!(drawn <= item.width, "{line}: {drawn}");
        }
        assert_eq!(lines.join(" "), long);
    }

    /// #169: Tab goes from the panel's steps and its commit to the spaces by
    /// map state, the no-effect spaces last (R 3.2.4 on the handoff's position:
    /// Havana and Santiago are the only spaces where Assault affects a piece).
    #[test]
    fn tab_reaches_assault_s_spaces_by_map_state_with_the_no_effect_spaces_last() {
        let game = assault(4);
        let view = game.observe();
        let ui = Interface::default();
        let order = stops(&view, &ui, &aim(&view), &Popover::default());
        assert_eq!(
            order[..20],
            [
                "option:end-assault",
                "option:special-activity",
                "option:launder",
                "option:transfer",
                "option:remove",
                // Before its first effect an Assault may go back (local policy, #563).
                "option:back-to-choice",
                "choice-commit",
                "space:havana",
                "space:santiago",
                "space:camaguey-city",
                "space:pinar-del-rio",
                "space:la-habana",
                "space:matanzas",
                "space:las-villas",
                "space:camaguey-province",
                "space:oriente",
                "space:sierra-maestra",
                "space:ec-pinar-la-habana",
                "space:ec-las-villas-camaguey",
                "space:ec-oriente-sierra",
            ],
            "{order:?}"
        );
        assert_eq!(order[20], "marker-supply");
        // Opening Layout E's Special Activity submenu exposes all three SAs and Back to Assault.
        let mut sub = Interface::default();
        activate(&mut sub, &Action::ActivityMenu(true));
        let sub_order = stops(&view, &sub, &aim(&view), &Popover::default());
        assert_eq!(
            sub_order[..5],
            [
                "option:transport",
                "option:air-strike",
                "option:reprisal",
                "option:special-activity:back",
                "choice-commit",
            ]
        );
        // With Government short of the cost, Havana and Santiago are blocked and still
        // come before the no-effect spaces.
        let short = assault(0).observe();
        let order = stops(&short, &ui, &aim(&short), &Popover::default());
        assert_eq!(
            order[7..10],
            ["space:havana", "space:santiago", "space:camaguey-city"]
        );
        // A paid space is no stop.
        let mut paid = assault(4);
        decide(&mut paid, "assault:santiago:26july");
        let view = paid.observe();
        let order = stops(&view, &ui, &aim(&view), &Popover::default());
        assert!(!order.contains(&"space:santiago".to_owned()));
        // Santiago's popover open: its plans and the button follow it.
        let view = game.observe();
        let targeting = aim(&view);
        let mut open = Popover::default();
        assert!(open.click_space("santiago", &targeting));
        let order = stops(&view, &ui, &targeting, &open);
        let at = order.iter().position(|n| n == "space:santiago").unwrap();
        assert_eq!(
            order[at..at + 5],
            [
                "space:santiago",
                "popover:row:assault:santiago:26july",
                "popover:row:assault:santiago:none",
                "popover:commit",
                "space:camaguey-city",
            ]
        );
    }

    /// The played Havana tie's first `n` actions (seed `KIDNAP_ROLLS_1`, #300): card
    /// 17's Terror and shaded Event, card 18's Passes, card 19's Manifesto and paid
    /// Rally, then card 20.
    fn played(n: usize) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in &crate::game::the_twelve::HAVANA_TIE_ACTIONS[..n] {
            decide(&mut game, action);
        }
        game
    }

    /// A briefing's entries as (label, kind, text, items).
    fn entries(view: &Observation, option: &str) -> Vec<(String, LineKind, String, Vec<String>)> {
        briefing::content(view, option)
            .unwrap_or_else(|| panic!("{option} has no briefing"))
            .entries
            .into_iter()
            .map(|e| (e.label, e.kind, e.text, said(&e.items)))
            .collect()
    }

    /// Each kinded line of a column from its top, with each list's items in the authority's order.
    fn kinds(text: &PanelText) -> Vec<(String, LineKind, String)> {
        let lines = text.all_lines().into_iter();
        lines
            .map(|(name, kind, words)| (name, kind, words.replace('\n', " ")))
            .collect()
    }

    /// #360: card 17's shaded Event. Choosing it commits nothing, so Directorio's
    /// briefing tells what resolving it does in a rule note; once chosen, the pending
    /// panel lists those items ON COMMIT where the subtitle's "Pending · …" stood, and the rows
    /// follow 43.2 below. Each item is one space's flip of Underground 26July
    /// Guerrillas to Active (R 5.1, card 17 shaded).
    ///
    /// The expected items come from the printed text, "All 26July Guerrillas Active"
    /// (`CARD_17_SHADED`), and the position: every space holding Underground 26July
    /// Guerrillas, in map order.
    #[test]
    fn card_17_s_shaded_event_lists_its_activation_on_commit() {
        assert!(crate::CARD_17_SHADED.starts_with("All 26July Guerrillas Active."));
        let game = played(5);
        let view = game.observe();
        let expected: Vec<String> = view
            .spaces
            .iter()
            .filter_map(|space| {
                let n: u8 = space
                    .pieces
                    .iter()
                    .filter(|p| {
                        p.faction == Faction::M26
                            && p.kind == crate::Kind::Guerrilla
                            && p.state == crate::State::Underground
                    })
                    .map(|p| p.count)
                    .sum();
                let s = if n == 1 { "" } else { "s" };
                (n > 0).then(|| {
                    format!(
                        "{}: {n} 26July Guerrilla{s} Underground → Active",
                        space.name
                    )
                })
            })
            .collect();
        assert!(!expected.is_empty());
        // The Event resolved completes card 17 (the final review's W1): after the flips, the
        // board's box for the 2nd Eligible after an Operation with a Special Activity, the
        // Eligibility R 2.3.7 adjusts for card 18 (26July executed Terror and
        // Directorio the Event, so both are Ineligible; Government and Syndicate took
        // no Operation or Event, so both are Eligible), then the card's own "26July
        // Ineligible through next card".
        let mut on_resolve = expected.clone();
        on_resolve.extend(
            [
                "Takes the Limited Operation or Event box (R 2.3.4)",
                "Government · Eligible for card 18 · took no Operation or Event",
                "26July · Ineligible for card 18 · executed Terror",
                "Directorio · Ineligible for card 18 · executed the Event",
                "Syndicate · Eligible for card 18 · took no Operation or Event",
                "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas",
            ]
            .map(String::from),
        );
        // Choosing the Event only opens it, so its briefing lists nothing ON COMMIT;
        // its rules line tells what Resolve shaded Event, the next commit, will do
        // (OPS-4 resume, item 1).
        let briefing = entries(&view, "event:shaded");
        assert!(
            briefing.iter().all(|e| e.1 != LineKind::ON_COMMIT),
            "{briefing:?}"
        );
        assert!(briefing.iter().all(|e| e.0 != "ACTIVATE"));
        // The note keeps each fact of that list in one sentence (cleanup R3): the
        // flips by space, from the position, R 2.3.7's Eligibility and the card's text.
        let flips: Vec<String> = view
            .spaces
            .iter()
            .filter_map(|space| {
                let n: u8 = space
                    .pieces
                    .iter()
                    .filter(|p| {
                        p.faction == Faction::M26
                            && p.kind == crate::Kind::Guerrilla
                            && p.state == crate::State::Underground
                    })
                    .map(|p| p.count)
                    .sum();
                (n > 0).then(|| (n, space.name.clone()))
            })
            .enumerate()
            .map(|(i, (n, name))| {
                let s = if n == 1 { "" } else { "s" };
                if i == 0 {
                    format!("{n} Underground 26July Guerrilla{s} in {name}")
                } else {
                    format!("{n} in {name}")
                }
            })
            .collect();
        let told = format!(
            "Choosing it commits nothing yet. Resolving it then flips {}; ends card 17 with Government and Syndicate Eligible for card 18 (took no Operation or Event), 26July Ineligible (executed Terror) and Directorio Ineligible (executed the Event) (R 2.3.7); and keeps 26July Ineligible through card 18, Pact of Caracas (the card's text).",
            match flips.as_slice() {
                [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => flips.join(""),
            }
        );
        let rules = briefing::content(&view, "event:shaded").unwrap().rules;
        assert!(rules.contains(&told), "{rules}");
        // A held seat reads the choice's explanation and preview, not its rule notes:
        // the sentence is in the preview's notes once and not in the explanation.
        let shaded = view
            .choices
            .iter()
            .find(|c| c.action() == "event:shaded")
            .unwrap();
        assert!(!shaded.explanation.contains("Resolving it then"));
        let notes = &shaded.preview.as_ref().unwrap().notes;
        assert_eq!(notes.iter().filter(|n| **n == told).count(), 1, "{notes:?}");

        let pending = played(6).observe();
        assert!(!panel_subtitle(&pending, Faction::Directorio, false).contains("Pending"),);
        let text = panel_lines(&pending);
        let [list] = text.lists.as_slice() else {
            panic!("one ON COMMIT list: {text:?}");
        };
        assert_eq!(list.kind, LineKind::ON_COMMIT);
        assert_eq!(list.said(), on_resolve);
        assert_eq!(list.top, fig::ASSAULT_MAP_LINE[0]);
        assert!(text.lines.is_empty());
        let (_, bottom) = list.items_span();
        let first_row = panel_rows(&pending, &Interface::default())
            .next()
            .unwrap()
            .1;
        assert_eq!(first_row, bottom + fig::ROWS_GAP);
    }

    /// The 0577 review's item 1: each commit has one ON COMMIT list, built by the
    /// rules authority. The briefing draws the list the seat reads
    /// (`preview.on_commit`), for card 17's Pass and shaded Event, card 18's two
    /// Passes, Finish Rally on card 19, and Finish Construct and Syndicate's Pass on
    /// card 20.
    #[test]
    fn each_commit_s_briefing_draws_the_preview_s_on_commit_list() {
        let mut card_20_pass = played(crate::game::the_twelve::HAVANA_TIE_ACTIONS.len());
        decide(&mut card_20_pass, "event:shaded");
        decide(
            &mut card_20_pass,
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        );
        for (game, option) in [
            (Game::opening(), "pass"),
            (played(6), "resolve-shaded"),
            (played(8), "government:pass"),
            (played(9), "syndicate:pass"),
            (played(18), "paid-rally:finish"),
            (card_20(&["construct:santiago:place"]), "end-construct"),
            (card_20_pass, "syndicate:pass"),
        ] {
            let view = game.observe();
            let choice = view
                .choices
                .iter()
                .find(|c| c.action() == option)
                .unwrap_or_else(|| panic!("{option} is not listed"));
            let seat: Vec<String> = choice
                .preview
                .as_ref()
                .unwrap()
                .on_commit
                .iter()
                .map(|item| item.text.clone())
                .collect();
            assert!(!seat.is_empty(), "{option}");
            let drawn: Vec<Vec<String>> = entries(&view, option)
                .into_iter()
                .filter(|e| e.1 == LineKind::ON_COMMIT)
                .map(|e| e.3)
                .collect();
            assert_eq!(drawn, [seat], "{option}");
        }
    }

    /// #753: the Rally panel names the Special Activity its own Rally has used. After
    /// 26July's Terror with Kidnap, Directorio's Limited Rally still takes none (R 2.3.5).
    #[test]
    fn a_rally_panel_names_only_the_special_activity_its_rally_used() {
        let funded = ["rally", "transfer", "ask:3:1", "authorize:1"];
        let after_kidnap = [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
        ];
        let syndicate = ["pass", "directorio:pass", "government:pass"];
        let profit = [
            "syndicate:rally",
            "paid-rally:havana:place:1",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ];
        for (route, faction, detail) in [
            (funded.to_vec(), Faction::M26, "1 Resource per Rally space"),
            (
                [&funded[..], &["infiltrate", "infiltrate:santiago:replace"]].concat(),
                Faction::M26,
                "Infiltrate used",
            ),
            (
                vec!["pass", "directorio:rally"],
                Faction::Directorio,
                "1 Resource per Rally space",
            ),
            (
                vec![
                    "pass",
                    "directorio:rally",
                    "subvert",
                    "subvert:camaguey-province",
                ],
                Faction::Directorio,
                "Subvert used",
            ),
            (
                [
                    &after_kidnap[..],
                    &["terror:finish", "directorio:limited-operation"],
                ]
                .concat(),
                Faction::Directorio,
                "1 Resource per Rally space",
            ),
            (
                [&syndicate[..], &profit[..1]].concat(),
                Faction::Syndicate,
                "1 Resource per Rally space",
            ),
            (
                [&syndicate[..], &profit].concat(),
                Faction::Syndicate,
                "Profit used",
            ),
        ] {
            let mut game = Game::opening_with_seed(5);
            for action in &route {
                decide(&mut game, action);
            }
            let view = game.observe();
            let left = resources(view.resources[faction.index()]);
            assert_eq!(
                panel_subtitle(&view, faction, false),
                format!("{detail} · {left} left"),
                "{route:?}"
            );
        }
    }

    /// #360, #359's Exception 1: on card 18 Syndicate decides after Government's Pass.
    /// The subtitle keeps where the match stands; Government's Pass is a rule note
    /// under it. Syndicate's Pass briefing lists its commit under ON COMMIT: its
    /// Resources, the Pass box and the four factions' Eligibility for card 19, which
    /// ends with it (R 2.3.3, 2.3.7): nobody executed an Operation or Event on card 18.
    #[test]
    fn card_18_s_pass_lists_the_box_and_card_19_s_eligibility_on_commit() {
        let view = played(9).observe();
        assert_eq!(view.owner, Faction::Syndicate);
        let government = view.resources[Faction::Government.index()];
        // Government gained 3 (R 2.3.3).
        assert_eq!(
            subtitle_note(&view).as_deref(),
            Some(
                format!(
                    "Government Passed · +3 ({} → {government}) (R 2.3.3)",
                    government - 3
                )
                .as_str()
            )
        );
        let subtitle = panel_subtitle(&view, Faction::Syndicate, false);
        assert!(!subtitle.contains("Passed"), "{subtitle}");
        assert!(
            subtitle.starts_with("1st Eligible on card 18 · "),
            "{subtitle}"
        );
        let syndicate = view.resources[Faction::Syndicate.index()];
        assert_eq!(syndicate, 15);
        // Syndicate's standing is its open Casinos against more than 7, and its margin
        // the lesser of that and its Resources against more than 30 (R 7.2). With 15
        // Resources the Resource term binds, so the Pass's +1 moves the margin.
        let open: u8 = view
            .spaces
            .iter()
            .flat_map(|s| &s.pieces)
            .filter(|p| {
                p.faction == Faction::Syndicate
                    && p.kind == crate::Kind::Casino
                    && p.state == crate::State::Open
            })
            .map(|p| p.count)
            .sum();
        assert!(open < 8);
        let pass = entries(&view, "syndicate:pass");
        assert_eq!(pass.len(), 1);
        assert_eq!(
            (pass[0].0.as_str(), pass[0].1),
            ("ON COMMIT", LineKind::ON_COMMIT)
        );
        assert_eq!(
            pass[0].3,
            [
                "Syndicate Resources 15 → 16".to_owned(),
                format!("Syndicate {open} → {open} (margin -15 → -14)"),
                "Records Pass (R 2.3.3)".into(),
                "Government · Eligible for card 19 · Passed".into(),
                "26July · Eligible for card 19 · took no Operation or Event".into(),
                "Directorio · Eligible for card 19 · took no Operation or Event".into(),
                "Syndicate · Eligible for card 19 · Passed".into(),
            ]
        );
        let rules = briefing::content(&view, "syndicate:pass").unwrap().rules;
        assert!(rules.contains("(R 2.3.7)"), "{rules}");
        // No item joins effects with "·" beyond a faction's own fields, and none ends
        // in doubled punctuation.
        for item in &pass[0].3 {
            assert!(!item.contains(".."), "{item}");
        }
    }

    /// Corrections item 13: while the Manifesto is in progress, each placement made so
    /// far is a DONE item, after the map line; a decline changes nothing, so it is a
    /// rule note (the final review's W3). Played: the Havana tie route to card 19,
    /// where the Manifesto asks each faction in card 19's order, 26July first, then
    /// Directorio. 26July declined (`manifesto:decline`) and Directorio placed a
    /// Guerrilla and a Base in Camagüey Province (`…:camaguey-province:guerrilla-base`);
    /// a placed Guerrilla is Underground (R 1.4.3). The expectations come from those
    /// decisions and the space's name, not from the authority's builder (G3).
    #[test]
    fn the_manifesto_in_progress_lists_its_placements_under_done() {
        assert_eq!(
            &crate::game::the_twelve::HAVANA_TIE_ACTIONS[11..14],
            [
                "event",
                "manifesto:decline",
                "manifesto:place:camaguey-province:guerrilla-base"
            ]
        );
        let view = played(14).observe();
        assert!(!view.manifesto.as_ref().unwrap().complete());
        let text = panel_lines(&view);
        assert_eq!(text.lists.len(), 1);
        let list = &text.lists[0];
        assert_eq!(list.kind, LineKind::DoneResult);
        assert_eq!(
            list.said(),
            ["Camagüey Province · Directorio placed 1 Underground Guerrilla + 1 Base"]
        );
        let notes: Vec<(&str, &str)> = text
            .lines
            .iter()
            .filter(|l| l.kind == LineKind::RuleNote)
            .map(|l| (l.name.as_str(), l.words.as_str()))
            .collect();
        assert!(
            notes
                .iter()
                .any(|(name, words)| *name == "manifesto-declined:26july"
                    && words.replace('\n', " ") == "26July declined its placement."),
            "{notes:?}"
        );
        // The rows follow the list 16 reference px below.
        let first_row = panel_rows(&view, &Interface::default()).next().unwrap().1;
        assert_eq!(first_row, text.bottom.unwrap() + fig::ROWS_GAP);
    }

    /// OPS-4 resume, item 7: a paid Rally space where Directorio placed none (R 3.3.1
    /// lets the procedure place 0) changed only its payment, 1 Resource (R 3.3.1). DONE
    /// states the payment alone; that nothing was placed is a rule note.
    #[test]
    fn a_paid_space_that_placed_none_is_its_payment_and_a_note() {
        let mut game = played(17);
        decide(&mut game, "paid-rally:camaguey-province:place:0");
        let text = panel_lines(&game.observe());
        let [list] = text.lists.as_slice() else {
            panic!("one DONE list: {text:?}");
        };
        assert_eq!(list.said(), ["Camagüey Province · paid 1 Resource"]);
        assert!(
            kinds(&text)
                .iter()
                .any(|(name, kind, words)| name == "rally-none:camaguey-province"
                    && *kind == LineKind::RuleNote
                    && words == "Camagüey Province: Rally placed no Guerrillas."),
            "{:?}",
            kinds(&text)
        );
    }

    /// #360: paid Rally lists each paid space under DONE in the authority's words, and
    /// its Finish lists card 20's Eligibility under ON COMMIT: 26July executed the
    /// Manifesto, which keeps its executor Eligible; Directorio executed Rally, so it
    /// is Ineligible; Government and Syndicate took no action on card 19 (R 2.3.7).
    #[test]
    fn paid_rally_lists_done_and_its_finish_lists_card_20_s_eligibility() {
        let view = played(18).observe();
        let text = panel_lines(&view);
        assert_eq!(
            kinds(&text),
            [
                (
                    "rally-map-line".to_owned(),
                    LineKind::Instruction,
                    "Choose a space on the map or finish Rally. You may also use Subvert."
                        .to_owned()
                ),
                (
                    "rally-record:camaguey-province".to_owned(),
                    LineKind::DoneResult,
                    "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
                        .to_owned()
                ),
            ]
        );
        let finish = entries(&view, "paid-rally:finish");
        assert_eq!(finish.len(), 1);
        assert_eq!(finish[0].1, LineKind::ON_COMMIT);
        assert_eq!(
            finish[0].3,
            [
                "Takes the Operation after the Event box (R 2.3.4)",
                "Government · Eligible for card 20 · took no Operation or Event",
                "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible",
                "Directorio · Ineligible for card 20 · executed Rally",
                "Syndicate · Eligible for card 20 · took no Operation or Event",
            ]
        );
    }

    /// #360 on card 20 (#349's played position): Syndicate's Pass lists its commit
    /// under ON COMMIT; once Syndicate has Passed, Government decides, and its menu names
    /// Syndicate's Pass.
    #[test]
    fn card_20_s_pass_lists_its_commit_and_names_it_to_the_next_faction() {
        let mut game = played(crate::game::the_twelve::HAVANA_TIE_ACTIONS.len());
        decide(&mut game, "event:shaded");
        decide(
            &mut game,
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        );
        let view = game.observe();
        assert_eq!(view.owner, Faction::Syndicate);
        let pass = entries(&view, "syndicate:pass");
        assert_eq!(pass.len(), 1);
        assert_eq!(pass[0].1, LineKind::ON_COMMIT);
        assert_eq!(
            pass[0].3,
            // Syndicate's margin is the lesser of its open Casinos against more than 7
            // and its Resources against more than 30 (R 7.2); at 16 Resources the
            // second binds, so the Pass's +1 moves it from -14 to -13.
            [
                "Syndicate Resources 16 → 17",
                "Syndicate 3 → 3 (margin -14 → -13)",
                "Records Pass (R 2.3.3)",
                "Syndicate stays Eligible for card 21",
            ]
        );
        assert!(
            briefing::content(&view, "syndicate:pass")
                .unwrap()
                .rules
                .contains("Government becomes 2nd Eligible")
        );
        decide(&mut game, "syndicate:pass");
        let view = game.observe();
        assert_eq!(view.owner, Faction::Government);
        assert_eq!(
            subtitle_note(&view).as_deref(),
            Some("Syndicate Passed · +1 (16 → 17) (R 2.3.3)")
        );
        let subtitle = panel_subtitle(&view, Faction::Government, false);
        assert_eq!(
            subtitle,
            "2nd Eligible on card 20 · Government has 8 Resources"
        );
        assert_eq!(kinds(&panel_lines(&view)), []);
    }

    /// #360, the #356 review's item 2: The Twelve's line with no Guerrilla on the map
    /// is a rule note, broken by its measured column, and its closing
    /// "(local policy, #301; R 5.1.3)." is never split. The position is
    /// `seat/tests/the_twelve.rs`'s rule fixture: every Guerrilla returned.
    #[test]
    fn the_twelve_s_no_guerrilla_note_keeps_its_citation_whole() {
        let mut game = played(crate::game::the_twelve::HAVANA_TIE_ACTIONS.len());
        crate::game::the_twelve::fixture::clear_guerrillas(&mut game);
        decide(&mut game, "event:shaded");
        let view = game.observe();
        let text = panel_lines(&view);
        let [note] = text.lines.as_slice() else {
            panic!("one note: {text:?}");
        };
        assert_eq!(note.kind, LineKind::RuleNote);
        assert_eq!(note.words.replace('\n', " "), TWELVE_NONE);
        assert!(
            note.words
                .lines()
                .any(|l| l.ends_with("(local policy, #301; R 5.1.3).")),
            "{:?}",
            note.words
        );
        for line in note.words.lines() {
            let drawn = NOTE.0.width_in(lettering::Face::Italic, line, &[false; 4]);
            assert!(drawn <= NOTE.0.width, "{line}: {drawn}");
        }
        // In a column too narrow for the sentence, the parenthesis moves whole.
        let narrow = Italic(Column {
            width: 900.,
            ..NOTE.0
        });
        let lines = note_lines(narrow, TWELVE_NONE);
        assert!(lines.len() > 1, "{lines:?}");
        assert!(
            lines
                .last()
                .unwrap()
                .ends_with(" (local policy, #301; R 5.1.3)."),
            "{lines:?}"
        );
        assert_eq!(lines.join(" "), TWELVE_NONE);
    }

    /// #60's first mention in a panel's result lists: the column's lists are read
    /// together, so a faction named in an earlier item, of this list or an earlier
    /// one, draws as its emblem; its first mention keeps its name.
    #[test]
    fn panel_lists_name_each_faction_once_then_draw_its_emblem() {
        let mut text = PanelText::instructed("assault-map-line", "Choose a space.".into());
        text.done([
            (
                "a".to_owned(),
                ResultItem::new("Santiago de Cuba · returned 2 26July Guerrillas"),
            ),
            (
                "b".to_owned(),
                ResultItem::new("Oriente · returned 1 26July Guerrilla"),
            ),
        ]);
        text.list(
            LineKind::ON_COMMIT,
            None,
            [(
                "c".to_owned(),
                ResultItem::new("Government becomes Ineligible for card 19"),
            )],
        );
        let m26 = Faction::M26.index();
        let government = Faction::Government.index();
        let before = |list: &PanelList| -> Vec<[bool; 4]> {
            list.items.iter().map(|item| item.drawn.before).collect()
        };
        let done = before(&text.lists[0]);
        assert!(!done[0][m26]);
        assert!(done[1][m26]);
        let commit = before(&text.lists[1]);
        assert!(commit[0][m26] && !commit[0][government]);
        // The second mention is an emblem, the first its name and emblem.
        let second = emblems::segments_after(
            text.lists[0].items[1].words(),
            Naming::FirstMention,
            false,
            &mut done[1].clone(),
        );
        assert!(
            !second
                .iter()
                .any(|s| matches!(s, emblems::Segment::Words(w) if w.contains("26July")))
        );
    }

    /// #703: card 20's Construct names each Special Activity in each phase that offers it
    /// (R 4.1), and none once one is used or all are refused. It is the panel test
    /// that docs/agents/special-activities.md, "Later cards", asks for.
    #[test]
    fn card_20_construct_names_the_special_activities_while_they_are_offered() {
        const ALL: &str = " You may also use Profit, Muscle or Bribe.";
        let read = |then: &[&str]| {
            let view = card_20(then).observe();
            assert!(check_panel_row_and_commit_fit(&view).is_empty());
            let text = panel_lines(&view);
            let line = text.lines.first().unwrap();
            assert_eq!(line.name, "construct-map-line");
            let offered = view
                .choices
                .iter()
                .find(|c| c.action() == "profit")
                .map(|c| c.supported);
            let words = |agent| panel_line_content(&view, agent, line).replace('\n', " ");
            (offered, words(false), words(true))
        };
        let [first, second, third] = [
            "construct:santiago:place",
            "construct:pinar-del-rio:place",
            "construct:las-villas:place",
        ];
        let used = [
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ];

        for (then, line, reading, named) in [
            (
                &[][..],
                super::super::execution::MAP_LINE,
                super::super::execution::MAP_LINE_READING,
                ALL,
            ),
            (
                &[first, second],
                "Choose another space or finish Construct.",
                "Choose another space or finish Construct.",
                ALL,
            ),
            // 1 Resource is left, so no space can be paid for, but closing Casinos is free.
            // Bribe costs 3 (R 4.5.3).
            (
                &[first, second, third],
                "Finish to record it in the Operation after the Event box.",
                "Finish to record it in the Operation after the Event box.",
                " You may also use Profit or Muscle.",
            ),
        ] {
            assert_eq!(
                read(then),
                (
                    Some(true),
                    format!("{line}{named}"),
                    format!("{reading}{named}")
                ),
                "{then:?}"
            );
        }

        for (paid, line) in [
            (&[][..], super::super::execution::MAP_LINE),
            (&[third], "Choose another space or finish Construct."),
        ] {
            let then = [paid, &used].concat();
            let (offered, words, _) = read(&then);
            assert_eq!((offered, words.as_str()), (None, line), "{then:?}");
        }

        // Refused: the offer alone decides the sentence.
        let mut refused = card_20(&[]).observe();
        for choice in &mut refused.choices {
            if ["profit", "muscle", "bribe"].contains(&choice.action()) {
                choice.supported = false;
            }
        }
        assert_eq!(
            panel_lines(&refused).lines[0].words.replace('\n', " "),
            super::super::execution::MAP_LINE
        );
    }

    /// #360: the instructions break with the measured column, so Bevy decides no
    /// panel break: every drawn line fits the rows' width.
    #[test]
    fn instructions_break_by_their_drawn_width() {
        let long = "Havana, Camagüey Province, Las Villas and Santiago de Cuba are tied at 4 Guerrillas. Choose one on the map.";
        let text = PanelText::instructed("twelve-map-line", long.into());
        let words = &text.lines[0].words;
        assert!(words.lines().count() > 1, "{words}");
        for line in words.lines() {
            assert!(
                MAP_LINE.width(line, &[false; 4]) <= MAP_LINE.width,
                "{line}"
            );
        }
        assert_eq!(
            text.bottom,
            Some(fig::ASSAULT_MAP_LINE[0] + fig::SUBTITLE_LINE * words.lines().count() as f32)
        );
    }

    /// #360: Finish Construct's briefing repeats what Construct has done under DONE,
    /// then lists what Finish records under ON COMMIT: the box, and card 21's
    /// Eligibility, since Finish ends card 20 (R 2.3.4, 2.3.7).
    #[test]
    fn finish_construct_lists_done_then_on_commit() {
        let game = card_20(&["construct:santiago:place", "construct:pinar-del-rio:place"]);
        let view = game.observe();
        let finish = entries(&view, "end-construct");
        assert_eq!(
            finish
                .iter()
                .map(|e| (e.0.as_str(), e.1))
                .collect::<Vec<_>>(),
            [
                ("DONE", LineKind::DoneResult),
                ("ON COMMIT", LineKind::ON_COMMIT)
            ]
        );
        assert_eq!(
            finish[0].3,
            [
                "Santiago de Cuba · paid 5 Resources · placed 1 closed Casino",
                "Pinar del Río · paid 5 Resources · placed 1 closed Casino",
            ]
        );
        // The 2nd Eligible's Finish completes card 20 (R 2.3.7): 26July executed the Event
        // and Syndicate Construct, so both are Ineligible for card 21; Government and
        // Directorio took no action (R 2.3.7).
        assert_eq!(
            finish[1].3,
            [
                "Takes the Operation after the Event box (R 2.3.4)",
                "Government · Eligible for card 21 · took no Operation or Event",
                "26July · Ineligible for card 21 · executed the Event",
                "Directorio · Eligible for card 21 · took no Operation or Event",
                "Syndicate · Ineligible for card 21 · executed Construct",
            ]
        );
    }

    #[test]
    fn agent_held_fangio_map_line_uses_single_line_reading_text() {
        for text in [FANGIO_UNSHADED_READING, FANGIO_SHADED_READING] {
            let lines = MAP_LINE.lines(text, &[false; 4]);
            assert_eq!(lines.len(), 1, "{text:?} wrapped into {lines:?}");
        }
        let mut unshaded = card_20(&[
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
        ]);
        unshaded.apply("event:unshaded").unwrap();
        let unshaded_view = unshaded.observe();
        let line = panel_lines(&unshaded_view).lines.remove(0);
        assert_eq!(line.name, "fangio-map-line");
        assert_eq!(
            panel_line_content(&unshaded_view, true, &line),
            FANGIO_UNSHADED_READING
        );

        let mut shaded = card_20(&[
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
        ]);
        shaded.apply("event:shaded").unwrap();
        let shaded_view = shaded.observe();
        let line = panel_lines(&shaded_view).lines.remove(0);
        assert_eq!(line.name, "fangio-map-line");
        assert_eq!(
            panel_line_content(&shaded_view, true, &line),
            FANGIO_SHADED_READING
        );
    }

    #[test]
    fn panel_lines_show_obsolete_instruction_when_unassigned_pending_exchange_breaks() {
        use crate::{CashHolder, Group, Kind, State};

        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::CAMAGUEY_RALLY_ACTIONS {
            game.apply(action).unwrap();
        }
        let cam_idx = game
            .spaces
            .iter()
            .position(|s| s.id == "camaguey-province")
            .unwrap();
        game.available
            .iter_mut()
            .find(|p| p.faction == Faction::Directorio && p.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 1;
        game.spaces[cam_idx]
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == Faction::Directorio
                    && p.kind == Kind::Guerrilla
                    && p.state == State::Underground
            })
            .unwrap()
            .count += 1;
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        game.available
            .iter_mut()
            .find(|p| p.faction == Faction::Government && p.kind == Kind::Troops)
            .unwrap()
            .count -= 1;
        game.spaces[cam_idx].pieces.push(Group {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            count: 1,
        });

        game.apply("paid-rally:camaguey-province:base:2:holders:underground:1,underground:2")
            .unwrap();

        // Case 1: Obsolete holder BEFORE any Cash destination is chosen (`next_unassigned() == Some(0)`).
        let mut obs_holder = game.clone();
        obs_holder.apply("remove").unwrap();
        obs_holder
            .apply("remove:camaguey-province:underground:1:holder:1:cash:available")
            .unwrap();
        obs_holder.apply("done-removal").unwrap();
        let view = obs_holder.observe();
        assert_eq!(
            view.paid_rally
                .as_ref()
                .unwrap()
                .pending_exchange
                .as_ref()
                .unwrap()
                .next_unassigned(),
            Some(0)
        );
        let line = panel_lines(&view).lines.remove(0);
        assert_eq!(line.name, "rally-map-line");
        let flat = line.words.replace('\n', " ");
        assert!(
            flat.contains("obsolete") && flat.contains("Cancel"),
            "unexpected instruction for obsolete pre-destination holder: {:?}",
            line.words
        );
        assert!(
            !flat.contains("Choose Cash destination"),
            "must not tell player to choose Cash destination when holder is obsolete: {:?}",
            line.words
        );

        // Case 2: Obsolete slot-1 destination while slot 2 is STILL unassigned (`next_unassigned() == Some(1)`).
        let mut obs_dest = game.clone();
        obs_dest
            .apply("paid-rally:exchange:cash:1:directorio:underground")
            .unwrap();
        obs_dest.apply("remove").unwrap();
        obs_dest
            .apply("remove:camaguey-province:underground:1")
            .unwrap();
        obs_dest.apply("done-removal").unwrap();
        let view = obs_dest.observe();
        assert_eq!(
            view.paid_rally
                .as_ref()
                .unwrap()
                .pending_exchange
                .as_ref()
                .unwrap()
                .next_unassigned(),
            Some(1)
        );
        let line = panel_lines(&view).lines.remove(0);
        assert_eq!(line.name, "rally-map-line");
        let flat = line.words.replace('\n', " ");
        assert!(
            flat.contains("cannot commit now") && flat.contains("Change Cash destination"),
            "unexpected instruction for obsolete slot-1 destination: {:?}",
            line.words
        );
        assert!(
            !flat.contains("Choose Cash destination"),
            "must not tell player to choose Cash destination when slot-1 destination is obsolete: {:?}",
            line.words
        );
    }

    /// Card 17 after three Passes and the first steps of Syndicate's Operation in Havana,
    /// whose Profit put 1 Cash under Government's Police.
    fn card_17_cash_in(operation: [&str; 2]) -> Game {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            operation[0],
            operation[1],
            "profit",
            "profit:place:havana:government:police",
            "profit:commit",
        ] {
            decide(&mut game, action);
        }
        game
    }

    fn card_17_cash() -> Game {
        card_17_cash_in(["syndicate:construct", "construct:havana:place"])
    }

    const TO_TROOPS: &str = "cash-transfer:havana:government:police:1:to:government:troops";
    const TO_DIRECTORIO: &str =
        "cash-transfer:havana:government:police:1:to:directorio:underground";

    /// The seats with an agent at the table for each of `agents`, the human elsewhere.
    fn seated(agents: &[Faction]) -> Interface {
        let mut ui = Interface::default();
        for faction in agents {
            ui.seats[faction.index()] = crate::faction_seats::SeatState::Thinking;
        }
        ui
    }

    /// The options that the panel lists, its Cash transfers after its rows.
    fn listed(view: &Observation, ui: &Interface) -> Vec<String> {
        let rows = panel_rows(view, ui).map(|(choice, _)| choice.action().to_owned());
        let block = transfers(view, ui);
        let transfers = block.iter().flat_map(|block| block.choices());
        rows.chain(transfers.map(|choice| choice.action().to_owned()))
            .collect()
    }

    /// Government's Cash, while Syndicate decides (#560, R 4.5.2): its transfers are listed
    /// wherever the human plays Government, with a commit of their own even while an
    /// agent decides, and not while an agent plays Government.
    #[test]
    fn a_cash_owner_the_human_plays_has_its_transfers_while_another_faction_decides() {
        let view = card_17_cash().observe();
        assert_eq!(view.owner, Faction::Syndicate);
        for (agents, shown) in [
            (&[][..], true),
            (&[Faction::Syndicate], true),
            (&[Faction::Government], false),
            (&[Faction::Government, Faction::Syndicate], false),
        ] {
            let mut ui = seated(agents);
            let options = listed(&view, &ui);
            assert!(options.contains(&"end-construct".to_owned()));
            for act in [TO_TROOPS, TO_DIRECTORIO] {
                assert_eq!(
                    options.contains(&act.to_owned()),
                    shown,
                    "{agents:?}: {options:?}"
                );
                let stop = format!("option:{act}");
                let stops = panel_focusable(&view, &ui);
                assert_eq!(stops.iter().any(|(name, _)| *name == stop), shown);
            }
            if let Some(strip) = super::super::seat_cards::strip(&view, &ui) {
                assert_eq!(
                    strip_hint(&view, &ui, strip.0).unwrap(),
                    if shown {
                        "Syndicate's seat decides. You may transfer your own Cash."
                    } else {
                        "Hover an option for its briefing. Only Syndicate's seat can choose."
                    }
                );
            }
            if !shown {
                continue;
            }
            ui.choice.pinned = Some(TO_TROOPS.into());
            assert!(super::super::seat_cards::strip(&view, &ui).is_none());
            let button = commit(&view, &ui);
            assert_eq!(button.label, "Transfer 1 Cash to Government Troops");
            assert!(button.enabled);
            assert!(matches!(
                button.action,
                Action::Commit(Faction::Government, revision) if revision == view.revision
            ));
            let id = view.choices.iter().find(|c| c.action() == TO_TROOPS);
            assert_eq!(button.name, id.unwrap().id);
            assert_eq!(panel_focusable(&view, &ui).last().unwrap().0, button.name);
        }
    }

    /// A transfer's briefing states the move, the owner and the rule.
    #[test]
    fn a_cash_transfer_s_briefing_states_the_move() {
        let view = card_17_cash().observe();
        let briefing = super::super::briefing::content(&view, TO_DIRECTORIO).unwrap();
        assert_eq!(
            briefing.title,
            "Transfer 1 Cash in Havana from Government Police to Directorio Guerrilla · Underground"
        );
        assert_eq!(briefing.rule, "R 1.5.1, 4.5.2");
        let said: Vec<String> = briefing
            .entries
            .iter()
            .flat_map(|e| said(&e.items))
            .collect();
        assert_eq!(
            said,
            [
                "Havana: 1 Cash goes from Government's Police to Directorio's Guerrilla (Underground), Directorio owns it"
            ]
        );
        assert_eq!(check_panel_row_and_commit_fit(&view), [""; 0]);
    }

    /// A Resource request that waits for its giver does not stop the Cash owner (R 4.5.2
    /// "at any time"): the transfers stand below the withdrawal, and are out of reach only
    /// under the human's own open transfer window.
    #[test]
    fn cash_transfers_stay_in_the_panel_while_a_resource_request_waits() {
        let mut game = card_17_cash_in(["syndicate:rally", "paid-rally:havana:place:1"]);
        const TO_SYNDICATE: &str =
            "cash-transfer:havana:government:police:1:to:syndicate:underground";
        let all = [TO_TROOPS, TO_DIRECTORIO, TO_SYNDICATE];
        decide(&mut game, "transfer");
        let selecting = game.observe();
        assert_eq!(listed(&selecting, &Interface::default()), [""; 0]);
        let agent_selects = seated(&[Faction::Syndicate]);
        assert_eq!(listed(&selecting, &agent_selects), all);

        decide(&mut game, &format!("ask:{}:1", Faction::Directorio.index()));
        let asked = game.observe();
        assert_eq!(asked.owner, Faction::Directorio);
        assert_eq!(listed(&asked, &Interface::default()), [""; 0]);
        let ui = seated(&[Faction::Directorio]);
        assert_eq!(listed(&asked, &ui), all);
        let withdrawal = pending_withdrawal(&asked, &ui).expect("Syndicate may withdraw");
        let first = record_rows_top(&asked, &ui).unwrap_or(fig::ROWS[0]);
        assert!(transfers(&asked, &ui).unwrap().top() >= first + fig::ROW_H);
        let stops: Vec<String> = panel_focusable(&asked, &ui)
            .into_iter()
            .map(|(name, _)| name)
            .take(3)
            .collect();
        assert_eq!(
            stops,
            [
                withdrawal.id.clone(),
                format!("option:{TO_TROOPS}"),
                format!("option:{TO_DIRECTORIO}")
            ]
        );

        decide(&mut game, "wait");
        let aside = game.observe();
        let mut ui = Interface::default();
        assert_eq!(listed(&aside, &ui), all);
        ui.choice.pinned = Some(TO_TROOPS.into());
        let names: Vec<String> = panel_focusable(&aside, &ui)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert!(names[0].ends_with(":reopen"), "{names:?}");
        assert!(names.contains(&format!("option:{TO_DIRECTORIO}")));
        assert!(names.last().unwrap().ends_with(TO_TROOPS), "{names:?}");
    }

    /// An agent's Rally waits for Directorio's agent, and the human has pinned Government's
    /// transfer. Once the human takes Syndicate back, its withdrawal takes the first row and
    /// the transfers move down, with no new decision: the words below one must be drawn again.
    #[test]
    fn taking_a_seat_back_draws_what_marks_a_moved_option_again() {
        let mut game = card_17_cash_in(["syndicate:rally", "paid-rally:havana:place:1"]);
        decide(&mut game, "transfer");
        decide(&mut game, &format!("ask:{}:1", Faction::Directorio.index()));
        let view = game.observe();
        let mut agents = seated(&[Faction::Syndicate, Faction::Directorio]);
        let mut taken = seated(&[Faction::Directorio]);
        for ui in [&mut agents, &mut taken] {
            ui.choice.pinned = Some(TO_TROOPS.into());
        }
        let top = |ui: &Interface| transfers(&view, ui).unwrap().top();
        assert!(top(&taken) >= top(&agents) + fig::ROW_H);
        let key = |ui: &Interface| {
            let wanted = wanted(&game, ui, false);
            assert_eq!(wanted.as_ref().unwrap().0, TO_TROOPS);
            drawn(view.revision, wanted.as_ref(), ui, [3840., 2160.])
        };
        assert_eq!(key(&agents), key(&agents));
        assert_ne!(key(&agents), key(&taken));
    }

    /// While a Resource request waits during Construct, the subtitle is the request's line,
    /// so the note of Government's Pass keeps line 2 and the first row stands below both.
    #[test]
    fn a_waiting_request_during_construct_leaves_the_rows_clear_of_the_subtitle() {
        let mut game = card_17_cash();
        for action in ["transfer", "ask:0:1", "wait"] {
            decide(&mut game, action);
        }
        let view = game.observe();
        assert_eq!(
            panel_subtitle(&view, Faction::Syndicate, false),
            "Government decides the Resource transfer"
        );
        let note = subtitle_note(&view).unwrap();
        assert_eq!(note, "Government Passed · +3 (6 → 9) (R 2.3.3)");
        let two_lines = fig::SUBTITLE[1] + fig::SUBTITLE_LINE * 2.;
        assert!(first_row_top(&view, &Interface::default()).unwrap() >= two_lines);
    }

    /// While an agent places under the Manifesto, 26July keeps its own side decisions
    /// (#243): the hint above the strip names the placement, not a Cash transfer
    /// (SEATS.md).
    #[test]
    fn the_strip_s_hint_names_the_manifesto_s_placement_beside_26july_s_own_choices() {
        let view = (1..16)
            .map(|steps| played(steps).observe())
            .find(|view| {
                view.manifesto.as_ref().and_then(crate::Manifesto::pending)
                    == Some(Faction::Directorio)
            })
            .expect("Directorio places under the Manifesto");
        let ui = seated(&[Faction::Directorio]);
        assert!(panel_options(&view, &ui).any(|choice| ui.can_confirm(choice)));
        let strip =
            super::super::seat_cards::strip(&view, &ui).expect("Directorio's agent decides");
        assert_eq!(
            strip_hint(&view, &ui, strip.0).unwrap(),
            "Hover an option for its briefing. Directorio decides placement."
        );
    }

    /// #801: Syndicate's Finish settles card 17 directly without a separate Cash question.
    #[test]
    fn syndicate_finish_settles_without_a_separate_cash_question() {
        let mut game = card_17_cash();
        decide(&mut game, "end-construct");
        let view = game.observe();
        assert!(view.card_complete());
        assert_eq!(view.choices.len(), 1);
        assert_eq!(view.choices[0].action(), "advance-card");
    }

    /// Decisions from the opening (seed 5) that grant 26July the free Rally in each other
    /// faction's Event, with what the panel says that faction may also do.
    const RALLY_GRANTS: [(Faction, &[&str], &str); 3] = [
        (Faction::Directorio, &["pass"], "transfer or remove pieces"),
        (
            Faction::Government,
            &["pass", "directorio:pass"],
            "transfer or remove pieces",
        ),
        (
            Faction::Syndicate,
            &["pass", "directorio:pass", "government:pass"],
            "transfer or manage pieces",
        ),
    ];

    fn granted(before: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(5);
        for action in before
            .iter()
            .chain(&["event:unshaded", "rally:beneficiary:26july"])
        {
            decide(&mut game, action);
        }
        game
    }

    /// #122: the owner saw the free Rally's rows, placing 0 to 4 in Sierra Maestra, unevenly
    /// spaced, because they stood where the opening's sections leave gaps.
    #[test]
    fn the_free_rally_lists_zero_to_four_at_one_pitch() {
        let view = granted(&[]).observe();
        let tops: Vec<f32> = panel_rows(&view, &Interface::default())
            .filter(|(choice, _)| choice.action().contains(":place:"))
            .map(|(_, top)| top)
            .collect();
        assert_eq!(tops.len(), 5);
        for pair in tops.windows(2) {
            assert!((pair[1] - pair[0] - 97.2).abs() < 0.01, "{tops:?}");
        }
    }

    /// The panel's title and its subtitle's second line.
    fn headed(view: &Observation, agent: bool) -> (String, String) {
        let executor = view.executing.unwrap();
        let subtitle = panel_subtitle(view, executor, agent);
        let second = subtitle.lines().nth(1).unwrap_or_default().to_owned();
        (panel_title(view), second)
    }

    /// During the free Rally 26July and the Event's executor each remove pieces and transfer
    /// (#737): the panel lists both factions' choices under their names and says so. While
    /// the executor's own side decision is open, the panel is the executor's.
    #[test]
    fn the_free_rally_s_panel_names_whose_side_choices_it_lists() {
        for (executor, before, may) in RALLY_GRANTS {
            let mut game = granted(before);
            let view = game.observe();
            let name = executor.name();
            assert_eq!(
                headed(&view, false),
                (
                    "26July · Free Rally".into(),
                    format!("26July Rallies · {name} may also {may}")
                )
            );
            let ui = Interface::default();
            let sides: Vec<&str> = panel_rows(&view, &ui)
                .filter(|(c, _)| !c.action().starts_with("rally:"))
                .map(|(c, _)| c.label.as_str())
                .collect();
            let manage = if executor == Faction::Syndicate {
                "Manage own pieces"
            } else {
                "Remove own pieces"
            };
            assert_eq!(
                sides,
                [
                    "26July · Resource transfer".to_owned(),
                    "26July · Remove own pieces".into(),
                    format!("{name} · Resource transfer"),
                    format!("{name} · {manage}"),
                ]
            );
            assert_eq!(options_without_a_row(&view), [""; 0]);
            assert_eq!(check_panel_row_and_commit_fit(&view), [""; 0]);

            let removal = if executor == Faction::Syndicate {
                (
                    "Syndicate · Manage own pieces".to_owned(),
                    "Select a Syndicate piece on the map, or select Done".to_owned(),
                )
            } else {
                (
                    format!("{name} · Voluntary removal"),
                    "Click a marked piece, or select Done".into(),
                )
            };
            decide(&mut game, "executor:remove");
            let open = game.observe();
            assert_eq!(headed(&open, false), removal);
            let done = open.choices.iter().find(|c| c.action() == "done-removal");
            assert_eq!(
                done.unwrap().explanation,
                "Returns to 26July's free Rally. The removed pieces stay in Available."
            );
            decide(&mut game, "done-removal");
            decide(&mut game, "executor:transfer");
            assert_eq!(
                headed(&game.observe(), false),
                (
                    format!("{name} · Unshaded Event"),
                    format!("{name} composes the Resource transfer")
                )
            );
            assert_eq!(
                super::super::transfer::activity(&game.observe()),
                "Alberto Bayo"
            );
            decide(&mut game, "back");
            assert_eq!(headed(&game.observe(), false).0, "26July · Free Rally");
        }
    }

    /// While an agent decides one of the two factions, the human commits only the other's
    /// side choices and reads the agent's (#206, #737). The hint above the strip says which.
    #[test]
    fn a_human_commits_only_their_own_faction_s_side_choices_during_the_free_rally() {
        for (executor, before, may) in RALLY_GRANTS {
            let view = granted(before).observe();
            for agent in [Faction::M26, executor] {
                let mut ui = seated(&[agent]);
                assert_eq!(options_without_a_row(&view), [""; 0]);
                for choice in panel_options(&view, &ui) {
                    assert_eq!(ui.can_confirm(choice), choice.owner != agent);
                }
                let strip = super::super::seat_cards::strip(&view, &ui);
                assert_eq!(strip.is_some(), agent == Faction::M26);
                if let Some(strip) = strip {
                    assert_eq!(
                        strip_hint(&view, &ui, strip.0).unwrap(),
                        format!("26July's seat decides. You may also {may}.")
                    );
                }
                for action in ["remove", "executor:remove"] {
                    ui.choice.pinned = Some(action.into());
                    let own = (action == "remove") == (agent == executor);
                    let commit = commit(&view, &ui);
                    assert_eq!(commit.enabled, own, "{executor:?} {agent:?} {action}");
                    let strip = super::super::seat_cards::strip(&view, &ui);
                    assert_eq!(strip.is_some(), agent == Faction::M26 && !own);
                }
            }
            // Both are agents: nothing is the human's, and the hint claims nothing.
            let ui = seated(&[Faction::M26, executor]);
            let strip = super::super::seat_cards::strip(&view, &ui).unwrap();
            let hint = strip_hint(&view, &ui, strip.0);
            assert!(!hint.unwrap_or_default().contains("You may"));
        }
    }

    /// The longest list the free Rally gives in one Base space: 26July has marched 3
    /// Guerrillas into Sierra Maestra (R 3.3.2), so beside placing 0 to 4 it may replace 2
    /// with a Base (R 3.3.1), and 4 side choices follow. Turning an Active Guerrilla over
    /// would be one more, but only Reprisal brings one there, after 26July Passed, and then
    /// it stands alone. Several Base spaces list no space rows. Every option has a row, clear
    /// of what stands beneath, inside the reference window.
    #[test]
    fn the_free_rally_s_longest_list_keeps_a_row_for_every_option() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "march",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:group:3:0",
            "march:finish",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
            "rally:beneficiary:26july",
        ] {
            decide(&mut game, action);
        }
        let view = game.observe();
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "rally:sierra-maestra:base:2")
        );
        assert_eq!(view.choices.len(), 10);
        assert_eq!(options_without_a_row(&view), [""; 0]);
        for ui in [Interface::default(), seated(&[Faction::M26])] {
            let extents = panel_extents(&view, &ui);
            assert!(extents.last_row.unwrap() < extents.beneath, "{extents:?}");
            assert!(
                extents.bottom <= crate::tabletop::results::WINDOW_HEIGHT,
                "{extents:?}"
            );
        }
    }

    #[test]
    fn pending_withdrawal_follows_paid_rally_faction_regardless_of_card() {
        let ui = Interface::default();

        // 1. Carried `Faction::M26` paid Rally on card 19 with a set-aside transfer
        // request still surfaces 26July's withdrawal choice without consulting card 22.
        let mut card19 = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::CAMAGUEY_RALLY_ACTIONS {
            card19.apply(action).unwrap();
        }
        assert_eq!(card19.current_card(), 19);
        card19.paid_rally_for_test(Faction::M26);
        card19.apply("transfer").unwrap();
        card19.apply("ask:0:1").unwrap();
        card19.apply("wait").unwrap();
        let obs19 = card19.observe();
        let choice = pending_withdrawal(&obs19, &ui).expect("26July withdrawal offered on card 19");
        assert_eq!(choice.owner, Faction::M26);
        assert_eq!(choice.action(), "back-to-choice");

        // 2. During 26July's Terror too.
        let mut terror = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in ["terror", "transfer", "ask:0:1", "wait"] {
            terror.apply(action).unwrap();
        }
        let view = terror.observe();
        let choice = pending_withdrawal(&view, &ui).expect("26July withdrawal offered");
        assert_eq!(choice.owner, Faction::M26);
    }

    #[test]
    fn disabled_commit_labels_distinguish_unpaid_end_construct_from_inspection_only() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS {
            game.apply(action).unwrap();
        }
        for action in [
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
            "fangio:shaded:commit",
            "directorio:pass",
            "advance-card",
            "rally",
        ] {
            game.apply(action).unwrap();
        }
        game.finish_rally_placing_nothing();

        // 1. After Manifesto placed Syndicate Guerrillas in Havana (and The Twelve left 1),
        // March and Terror are now enabled on card 22.
        let handoff = game.observe();
        for action in ["syndicate:march", "syndicate:terror"] {
            let mut ui = Interface::default();
            ui.choice.pinned = Some(action.to_owned());
            let button = commit(&handoff, &ui);
            assert!(
                button.enabled,
                "{action} should be enabled with a Guerrilla"
            );
        }

        // 2. Unpaid Limited Construct `end-construct` says "Pay for one space first".
        game.apply("syndicate:limited-operation").unwrap();
        let unpaid = game.observe();
        let mut ui = Interface::default();
        ui.choice.pinned = Some("end-construct".to_owned());
        let unpaid_button = commit(&unpaid, &ui);
        assert!(!unpaid_button.enabled);
        assert_eq!(unpaid_button.label, "Pay for one space first");

        // 3. Once a space is paid, an `end-construct` that the rules refused would say so
        // rather than claim that no space was paid.
        game.apply("construct:havana:place").unwrap();
        let mut paid_blocked = game.observe();
        let blocked = paid_blocked
            .choices
            .iter_mut()
            .find(|c| c.action() == "end-construct")
            .unwrap();
        blocked.supported = false;
        blocked.refusal = Some(Refusal::Rules);
        let blocked_button = commit(&paid_blocked, &ui);
        assert!(!blocked_button.enabled);
        assert_eq!(blocked_button.label, "Finish Construct is unavailable");
    }

    /// Syndicate's March and Terror buttons say "No Guerrilla on the map" where Syndicate has
    /// no Guerrilla on the map (cards 17 and 18), and are enabled once it has one (cards 20
    /// and 22 after Manifesto) (#798).
    #[test]
    fn syndicate_s_march_and_terror_buttons_follow_guerrillas_on_the_map() {
        const ROWS: [&str; 2] = ["syndicate:march", "syndicate:terror"];
        let mut cards = std::collections::BTreeSet::new();
        let mut reads = |view: &Observation| {
            if !view.choices.iter().any(|c| c.action() == ROWS[0]) {
                return;
            }
            let has_guerrilla = view
                .spaces
                .iter()
                .flat_map(|s| &s.pieces)
                .any(|p| p.faction == Faction::Syndicate && p.kind == crate::Kind::Guerrilla);
            for action in ROWS {
                let mut ui = Interface::default();
                ui.choice.pinned = Some(action.to_owned());
                let button = commit(view, &ui);
                if has_guerrilla {
                    assert!(button.enabled, "card {} {action}", view.current_card);
                } else {
                    assert!(!button.enabled, "card {} {action}", view.current_card);
                    assert_eq!(button.label, "No Guerrilla on the map", "{action}");
                }
            }
            cards.insert((view.current_card, has_guerrilla));
        };
        for route in [
            crate::routes::CARDS_17_TO_22,
            crate::routes::CARD_18_ASSAULT,
        ] {
            let mut game = Game::opening_with_seed(route.seed);
            for action in route.decisions {
                game.apply(action).unwrap();
                reads(&game.observe());
            }
        }
        let mut game = Game::opening_with_seed(5);
        for action in ["pass", "directorio:pass", "government:pass"] {
            game.apply(action).unwrap();
        }
        reads(&game.observe());
        assert_eq!(
            cards.into_iter().collect::<Vec<_>>(),
            [(17, false), (18, false), (20, true), (22, true)]
        );
    }

    /// Syndicate's Rally on card 17 (#556): the panel lists each paid space under DONE,
    /// Profit mode says that Rally resumes, and the committed Profit follows the spaces.
    /// No line or subtitle names Construct.
    #[test]
    fn syndicate_card_17_rally_panel_lists_its_spaces_and_profit() {
        let mut game = Game::opening_with_seed(5);
        let mut play = |actions: &[&str]| {
            for action in actions {
                game.apply(action)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            game.observe()
        };
        let done = |view: &Observation| -> Vec<(String, String)> {
            panel_lines(view)
                .lists
                .iter()
                .filter(|l| l.kind == LineKind::DoneResult)
                .flat_map(PanelList::said_items)
                .map(|(name, _, words)| (name, words))
                .collect()
        };
        let silent_on_construct = |view: &Observation| {
            let text = panel_lines(view);
            let words = text
                .all_lines()
                .into_iter()
                .map(|(.., words)| words)
                .chain([panel_subtitle(view, Faction::Syndicate, false)])
                .collect::<Vec<_>>()
                .join(" | ");
            assert!(!words.contains("Construct"), "{words}");
            words
        };

        let open = play(&[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
        ]);
        let instruction = |view: &Observation| {
            let text = panel_lines(view);
            let line = text.lines.iter().find(|l| l.name == "rally-map-line");
            line.unwrap()
                .words
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert!(done(&open).is_empty());
        silent_on_construct(&open);
        // Finish waits for a paid space, and each Special Activity is named while Rally may
        // use it.
        assert_eq!(
            instruction(&open),
            "Choose a space on the map. You may also use Profit, Muscle or Bribe."
        );
        let paid = play(&["paid-rally:la-habana:place:1"]);
        assert_eq!(
            instruction(&paid),
            "Choose a space on the map or finish Rally. You may also use Profit, Muscle or Bribe."
        );
        let spaces = done(&paid);
        assert_eq!(spaces.len(), 1);
        assert_eq!(spaces[0].0, "rally-record:la-habana");
        assert!(spaces[0].1.starts_with("La Habana · paid 1 Resource"));

        let mode = play(&["profit"]);
        assert_eq!(done(&mode), spaces);
        assert!(silent_on_construct(&mode).contains("Rally resumes when Profit is done."));
        let committed = play(&[
            "profit:place:la-habana:syndicate:underground",
            "profit:commit",
        ]);
        let names: Vec<_> = done(&committed).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["rally-record:la-habana", "profit-record"]);
        assert!(silent_on_construct(&committed).contains("Profit used"));
        assert_eq!(
            instruction(&committed),
            "Choose a space on the map or finish Rally."
        );
        let managing = play(&["remove"]);
        silent_on_construct(&managing);
    }

    /// #559: the panel in each phase of Bribe, inside Rally and inside Construct: the space
    /// and its pieces, what the commit does with one and with two, and the DONE record.
    #[test]
    fn syndicate_card_17_panel_follows_bribe_through_each_phase() {
        for (open, name, pay, paid) in [
            (
                "syndicate:rally",
                "Rally",
                "paid-rally:havana:place:1",
                "rally-record:havana",
            ),
            (
                "syndicate:construct",
                "Construct",
                "construct:havana:place",
                "construct-record:havana",
            ),
        ] {
            let mut game = Game::opening_with_seed(5);
            let mut play = |actions: &[&str]| {
                for action in actions {
                    decide(&mut game, action);
                }
                let view = game.observe();
                let text = panel_lines(&view);
                let flat = |line: &PanelLine| {
                    let words = panel_line_content(&view, false, line);
                    (line.name.clone(), words.replace('\n', " "))
                };
                let list = |done: bool| -> Vec<(String, String)> {
                    text.lists
                        .iter()
                        .filter(|l| (l.kind == LineKind::DoneResult) == done)
                        .flat_map(PanelList::said_items)
                        .map(|(name, _, words)| (name, words))
                        .collect()
                };
                (
                    text.lines.iter().map(flat).collect::<Vec<_>>(),
                    list(false),
                    list(true),
                )
            };
            let own = |lines: &[(&str, &str)]| -> Vec<(String, String)> {
                lines
                    .iter()
                    .map(|&(name, words)| (name.to_owned(), words.to_owned()))
                    .collect()
            };
            let words = |lines: Vec<(String, String)>| -> Vec<String> {
                lines.into_iter().map(|(_, words)| words).collect()
            };
            let pause = format!("{name} resumes when Bribe is done.");

            play(&["pass", "directorio:pass", "government:pass", open]);
            let (lines, commit, done) = play(&["bribe"]);
            assert_eq!(
                lines,
                own(&[
                    ("bribe-map-line", "Bribe mode · choose a piece on the map"),
                    (
                        "bribe-unselected",
                        "Selected · none yet. In 1 space: up to 2 cubes, up to 2 Guerrillas, or 1 Base of another faction (R 4.5.4)."
                    ),
                    ("bribe-pause", &pause),
                ])
            );
            assert!(commit.is_empty() && done.is_empty());
            // A Base goes alone, so the instruction asks for no second piece.
            let (lines, commit, _) = play(&["bribe:remove:sierra-maestra:26july-base"]);
            assert_eq!(
                lines,
                own(&[
                    (
                        "bribe-map-line",
                        "Bribe mode · 1 Base chosen in Sierra Maestra"
                    ),
                    ("bribe-pause", &pause),
                ])
            );
            assert_eq!(
                words(commit),
                [
                    "Syndicate Resources 15 → 12",
                    "Sierra Maestra: 1 26July Base returns to Available",
                    "Sierra Maestra: 26July Control → none",
                    "26July 7 → 6 (margin -8 → -9)",
                    "Syndicate 3 → 3 (margin -15 → -18)",
                ]
            );
            let (lines, commit, _) =
                play(&["bribe:clear", "bribe:remove:santiago:26july-underground"]);
            assert_eq!(
                lines,
                own(&[
                    (
                        "bribe-map-line",
                        "Bribe mode · choose up to 2 pieces in Santiago de Cuba"
                    ),
                    ("bribe-pause", &pause),
                ])
            );
            assert_eq!(
                words(commit),
                [
                    "Syndicate Resources 15 → 12",
                    "Santiago de Cuba: 1 Underground 26July Guerrilla returns to Available",
                    "Syndicate 3 → 3 (margin -15 → -18)",
                ]
            );
            let (lines, commit, _) = play(&["bribe:flip:santiago:26july-underground"]);
            assert_eq!(
                lines,
                own(&[
                    (
                        "bribe-map-line",
                        "Bribe mode · 2 pieces chosen in Santiago de Cuba"
                    ),
                    ("bribe-pause", &pause),
                ])
            );
            assert_eq!(
                words(commit),
                [
                    "Syndicate Resources 15 → 12",
                    "Santiago de Cuba: 1 26July Guerrilla Underground → Active",
                    "Santiago de Cuba: 1 Underground 26July Guerrilla returns to Available",
                    "Syndicate 3 → 3 (margin -15 → -18)",
                ]
            );
            let (lines, _, done) = play(&["bribe:commit"]);
            assert!(!lines[0].1.contains("You may also use"), "{lines:?}");
            assert_eq!(
                words(done),
                [
                    "Bribe in Santiago de Cuba · paid 3 Resources",
                    "Bribe · 1 Underground 26July Guerrilla removed",
                    "Bribe · 1 Underground 26July Guerrilla flipped to Active",
                ]
            );
            let (_, _, done) = play(&[pay]);
            let names: Vec<_> = done.iter().map(|(name, _)| name.as_str()).collect();
            assert_eq!(
                names,
                [paid, "bribe-record", "bribe-record:2", "bribe-record:3"]
            );
        }
    }

    /// #558: the panel in each phase of Muscle, inside Rally and inside Construct: the
    /// destination, the cubes, what the commit does, and the DONE record beside the paid
    /// space's own.
    #[test]
    fn syndicate_card_17_panel_follows_muscle_through_each_phase() {
        const POLICE_LINE: &str = "Muscle mode · choose 1 or 2 Police on the map · to Havana";
        for (open, name, pay, paid, title) in [
            (
                "syndicate:rally",
                "Rally",
                "paid-rally:havana:place:1",
                "rally-record:havana",
                "Syndicate · Rally",
            ),
            (
                "syndicate:construct",
                "Construct",
                "construct:havana:place",
                "construct-record:havana",
                "Syndicate · Construct",
            ),
        ] {
            let mut game = Game::opening_with_seed(5);
            let mut play = |actions: &[&str]| {
                for action in actions {
                    decide(&mut game, action);
                }
                let view = game.observe();
                assert_eq!(panel_title(&view), title);
                let text = panel_lines(&view);
                let flat = |line: &PanelLine| {
                    let words = panel_line_content(&view, false, line);
                    (line.name.clone(), words.replace('\n', " "))
                };
                let list = |done: bool| -> Vec<(String, String)> {
                    text.lists
                        .iter()
                        .filter(|l| (l.kind == LineKind::DoneResult) == done)
                        .flat_map(PanelList::said_items)
                        .map(|(name, _, words)| (name, words))
                        .collect()
                };
                (
                    text.lines.iter().map(flat).collect::<Vec<_>>(),
                    list(false),
                    list(true),
                )
            };
            let own = |lines: &[(&str, &str)]| -> Vec<(String, String)> {
                lines
                    .iter()
                    .map(|&(name, words)| (name.to_owned(), words.to_owned()))
                    .collect()
            };
            let pause = format!("{name} resumes when Muscle is done.");

            let (lines, ..) = play(&["pass", "directorio:pass", "government:pass", open]);
            assert!(
                lines[0]
                    .1
                    .ends_with("You may also use Profit, Muscle or Bribe."),
                "{lines:?}"
            );
            let (lines, commit, done) = play(&["muscle"]);
            assert_eq!(
                lines,
                own(&[
                    (
                        "muscle-map-line",
                        "Muscle mode · choose a destination on the map"
                    ),
                    ("muscle-pause", &pause),
                ])
            );
            assert!(commit.is_empty() && done.is_empty());
            let (lines, commit, _) = play(&["muscle:to:havana"]);
            assert_eq!(
                lines,
                own(&[
                    ("muscle-map-line", POLICE_LINE),
                    (
                        "muscle-unselected",
                        "Selected · 1 or 2 Police: none yet. They may come from one space or two (R 4.5.3)."
                    ),
                    ("muscle-pause", &pause),
                ])
            );
            assert!(commit.is_empty());
            let (lines, commit, _) =
                play(&["muscle:take:camaguey-city:1", "muscle:take:santiago:1"]);
            assert_eq!(
                lines,
                own(&[("muscle-map-line", POLICE_LINE), ("muscle-pause", &pause)])
            );
            assert_eq!(
                commit
                    .into_iter()
                    .map(|(_, words)| words)
                    .collect::<Vec<_>>(),
                [
                    "Muscle moves 1 Police from Camagüey City (2 → 1)",
                    "Muscle moves 1 Police from Santiago de Cuba (1 → 0)",
                    "Havana: Government Police 4 → 6",
                    "Santiago de Cuba: Government Control → none",
                ]
            );
            const RECORD: &str =
                "Muscle · 1 Police from Camagüey City and 1 Police from Santiago de Cuba to Havana";
            let (lines, _, done) = play(&["muscle:commit"]);
            assert_eq!(done, own(&[("muscle-record", RECORD)]));
            assert!(!lines[0].1.contains("You may also use"), "{lines:?}");
            let (_, _, done) = play(&[pay]);
            assert_eq!(
                done.iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>(),
                [paid, "muscle-record"]
            );
        }
    }

    #[test]
    fn syndicate_card_17_choose_rally_beneficiary_emits_no_construct_panel_lines() {
        // 1. Syndicate as 1st Eligible on card 17 after 3 Passes.
        let mut first = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
        ] {
            first.apply(action).unwrap();
        }
        // 2. Syndicate as replacement 2nd Eligible on card 17 after Terror+Kidnap + 2 Passes.
        let mut second = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
        ] {
            second.apply(action).unwrap();
        }

        for (label, game) in [("1st Eligible", first), ("2nd Eligible", second)] {
            let view = game.observe();
            assert_eq!(view.current_card, 17, "{label}");
            assert_eq!(view.owner, Faction::Syndicate, "{label}");
            assert_eq!(view.executing, Some(Faction::Syndicate), "{label}");
            assert_eq!(
                view.event,
                Some(crate::EventProgress::ChooseRallyBeneficiary),
                "{label}"
            );

            // Neither human nor agent-held panel emits Construct's `construct-map-line`.
            let text = panel_lines(&view);
            assert!(
                text.lines.is_empty(),
                "{label}: unexpected panel lines for Syndicate ChooseRallyBeneficiary: {:?}",
                text.lines
            );
            for agent in [false, true] {
                let subtitle = panel_subtitle(&view, Faction::Syndicate, agent);
                assert!(
                    !subtitle.contains("Construct") && !subtitle.contains("popover"),
                    "{label} (agent={agent}): unexpected Construct subtitle: {subtitle:?}"
                );
                let rendered: Vec<String> = text
                    .lines
                    .iter()
                    .map(|line| panel_line_content(&view, agent, line))
                    .collect();
                assert!(rendered.is_empty(), "{label} (agent={agent}): {rendered:?}");
            }
            assert_eq!(
                record_rows_top(&view, &Interface::default()),
                None,
                "{label}: beneficiary rows must not be shifted down by Construct text"
            );
        }
    }

    #[test]
    fn card_17_subtitle_note_occupies_line_two_above_first_row() {
        // Untouched opening has no subtitle_note, so its human subtitle keeps two lines.
        let opening = Game::opening_with_seed(5).observe();
        assert!(subtitle_note(&opening).is_none());
        assert_eq!(
            panel_subtitle(&opening, Faction::M26, false)
                .lines()
                .count(),
            2
        );

        // 1. After 26July unshaded Event -> Directorio 2nd Eligible (exact playtest screenshot).
        let mut after_unshaded = Game::opening_with_seed(5);
        for action in [
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ] {
            after_unshaded.apply(action).unwrap();
        }
        // 2. After 26July Pass -> Directorio 1st Eligible.
        let mut after_pass = Game::opening_with_seed(5);
        after_pass.apply("pass").unwrap();
        // 3. After Terror + Kidnap + 2 Passes -> Syndicate replacement 2nd Eligible.
        let mut panel3 = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:pass",
        ] {
            panel3.apply(action).unwrap();
        }

        for (label, game) in [
            ("after 26July unshaded", after_unshaded),
            ("after 26July Pass", after_pass),
            ("Syndicate Panel 3 handoff", panel3),
        ] {
            let view = game.observe();
            let note = subtitle_note(&view);
            assert!(note.is_some(), "{label}: expected a subtitle note");
            for agent in [false, true] {
                let subtitle = panel_subtitle(&view, view.owner, agent);
                let lines = subtitle.lines().count();
                assert_eq!(
                    lines, 1,
                    "{label} (agent={agent}): subtitle must stay 1 line when subtitle_note occupies line 2; got {subtitle:?} + {note:?}"
                );
                let note_bottom = fig::SUBTITLE[1] + fig::SUBTITLE_LINE * (lines + 1) as f32;
                let row0_top = panel_rows(&view, &Interface::default())
                    .next()
                    .expect("at least Pass row")
                    .1;
                assert!(
                    note_bottom + 30. <= row0_top,
                    "{label} (agent={agent}): subtitle note bottom {note_bottom} crowds row 0 top {row0_top}"
                );
            }
        }
    }

    /// #507: the card 17 Pass note states the committed balances, so a later change to
    /// the passer's live balance, such as a Resource transfer while its Pass is still
    /// the last action, leaves the historical gain as recorded (R 2.3.3).
    #[test]
    fn card_17_pass_note_keeps_the_committed_balances() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:pass",
        ] {
            game.apply(action).unwrap();
        }
        let mut view = game.observe();
        let Some(crate::CardAction {
            faction: Faction::Government,
            kind: crate::CardActionKind::Pass { from, to },
        }) = view.eligibility.card_actions.last().copied()
        else {
            panic!("Government's Pass is the last action");
        };
        assert_eq!(view.resources[Faction::Government.index()], to);
        let committed = Some(format!(
            "Government Passed · +{} ({from} → {to}) (R 2.3.3)",
            to - from
        ));
        assert_eq!(subtitle_note(&view), committed);
        view.resources[Faction::Government.index()] = to.wrapping_add(5) % 50;
        assert_eq!(subtitle_note(&view), committed);
    }

    /// #550 playtest: every Train panel row label must fit on one line inside its row
    /// (leaving clear margin before a refused row's pill) and inside the
    /// primary commit button at `COMMIT_SIZE`, even for the longest space names and
    /// multi-Cash Base exchanges.
    #[test]
    fn train_panel_rows_and_commit_buttons_never_wrap_or_overlap_a_pill() {
        let check_view = |stage: &str, view: &Observation| {
            let violations = check_panel_row_and_commit_fit(view);
            assert!(violations.is_empty(), "{stage}: {}", violations.join("; "));
        };

        // 1. PlacingCubes in Santiago de Cuba (2 Troops, 2 Police = worst-case confirm label)
        //    and CivicActionActive both funded and unfunded / blocked.
        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:santiago",
            "train:place:troops:add",
            "train:place:troops:add",
            "train:place:police:add",
            "train:place:police:add",
        ] {
            game.apply(action).unwrap();
        }
        let placing_view = game.observe();
        let placing_panel = panel_lines(&placing_view);
        assert!(
            placing_panel.lines[0].words.contains("Santiago de Cuba"),
            "PlacingCubes instruction should name the selected space: {:?}",
            placing_panel.lines[0].words
        );
        check_view("PlacingCubes(Santiago 2T+2P)", &placing_view);

        // Confirm Santiago (6 -> 4 Resources, now 4 Troops + 3 Police in Santiago).
        game.apply("train:place:confirm").unwrap();
        check_view("SelectingSpace(after Santiago)", &game.observe());

        // Spend 4 on Civic Action in Santiago (4 -> 0 Resources -> unfunded step).
        game.apply("train:followup:civic-action").unwrap();
        game.apply("train:civic:space:santiago").unwrap();
        let civic_view = game.observe();
        let civic_panel = panel_lines(&civic_view);
        assert!(
            civic_panel.lines[0].words.contains("Santiago de Cuba"),
            "CivicActionActive instruction should name the selected space: {:?}",
            civic_panel.lines[0].words
        );
        check_view("CivicActionActive(Santiago unfunded)", &civic_view);

        // 2. ChoosingBaseCubes & AssigningBaseCash with multiple Cash holders and
        //    Directorio Guerrilla Cash destination in Santiago de Cuba.
        let mut cash_game = Game::opening_with_seed(5);
        cash_game.resources[Faction::Government.index()] = 12;
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:santiago",
            "train:place:troops:add",
            "train:place:troops:add",
            "train:place:police:add",
            "train:place:police:add",
            "train:place:confirm",
        ] {
            cash_game.apply(action).unwrap();
        }
        {
            let dir_avail = cash_game
                .available
                .iter_mut()
                .find(|g| g.faction == Faction::Directorio && g.kind == crate::Kind::Guerrilla)
                .unwrap();
            dir_avail.count -= 2;
            let santiago = cash_game
                .spaces
                .iter_mut()
                .find(|s| s.id == "santiago")
                .unwrap();
            santiago.pieces.push(crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Active,
                count: 2,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                cash: 1,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                cash: 1,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: crate::State::Ordinary,
                cash: 1,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: crate::State::Ordinary,
                cash: 1,
            });
        }
        for action in ["train:followup:base", "train:base:space:santiago"] {
            cash_game.apply(action).unwrap();
        }
        let mix_view = cash_game.observe();
        let mix_panel = panel_lines(&mix_view);
        assert!(
            mix_panel.lines[0].words.contains("Santiago de Cuba"),
            "ChoosingBaseCubes instruction should name the selected space: {:?}",
            mix_panel.lines[0].words
        );
        check_view("ChoosingBaseCubes(Santiago multi-Cash)", &mix_view);

        // Pick a 2-holder mix so AssigningBaseCash lists every Cash destination + BASE_COMMIT.
        cash_game.apply("train:base:mix:1t1p:h:t1-p1").unwrap();
        let cash_view = cash_game.observe();
        let cash_panel = panel_lines(&cash_view);
        assert!(
            cash_panel.lines[0].words.contains("Santiago de Cuba"),
            "AssigningBaseCash instruction should name the selected space: {:?}",
            cash_panel.lines[0].words
        );
        check_view("AssigningBaseCash(Santiago slot 0)", &cash_view);
        cash_game.apply("train:base:cash:0:available").unwrap();
        cash_game.apply("train:base:cash:1:available").unwrap();
        check_view("AssigningBaseCash(Santiago commit)", &cash_game.observe());

        // Also check Active vs Underground Guerrillas and 1st / 2nd Cash-holding
        // destinations ("Directorio Guerrilla · Underground · 2nd Cash").
        let mut dir_cash = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:santiago",
            "train:place:confirm",
        ] {
            dir_cash.apply(action).unwrap();
        }
        {
            let dir_avail = dir_cash
                .available
                .iter_mut()
                .find(|g| g.faction == Faction::Directorio && g.kind == crate::Kind::Guerrilla)
                .unwrap();
            dir_avail.count -= 3;
            let santiago = dir_cash
                .spaces
                .iter_mut()
                .find(|s| s.id == "santiago")
                .unwrap();
            santiago.pieces.push(crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Active,
                count: 1,
            });
            santiago.pieces.push(crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                count: 2,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                cash: 2,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                cash: 1,
            });
            santiago.cash.push(crate::CashHolder {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                cash: 1,
            });
        }
        for action in [
            "train:followup:base",
            "train:base:space:santiago",
            "train:base:mix:1t1p:h:t1",
        ] {
            dir_cash.apply(action).unwrap();
        }
        let dir_view = dir_cash.observe();
        check_view("AssigningBaseCash(Directorio faces & 2nd Cash)", &dir_view);
        let active_choice = dir_view
            .choices
            .iter()
            .find(|c| c.action() == "train:base:cash:0:directorio:active")
            .expect("Active Directorio Guerrilla Cash destination");
        let under_first = dir_view
            .choices
            .iter()
            .find(|c| c.action() == "train:base:cash:0:directorio:underground:1")
            .expect("1st Underground Directorio Guerrilla Cash destination");
        let under_second = dir_view
            .choices
            .iter()
            .find(|c| c.action() == "train:base:cash:0:directorio:underground:2")
            .expect("2nd Underground Directorio Guerrilla Cash destination");
        assert!(
            active_choice.label.contains("Active"),
            "{:?}",
            active_choice.label
        );
        assert!(
            active_choice.explanation.contains("(Active)"),
            "{:?}",
            active_choice.explanation
        );
        assert!(
            under_first.label.contains("Underground"),
            "{:?}",
            under_first.label
        );
        assert!(
            !under_first.label.contains("1st") && !under_first.label.contains("#1"),
            "{:?}",
            under_first.label
        );
        assert!(
            under_first.explanation.contains("(Underground)"),
            "{:?}",
            under_first.explanation
        );
        assert!(
            under_second.label.contains("2nd"),
            "{:?}",
            under_second.label
        );
        assert_ne!(active_choice.label, under_first.label);
        assert_ne!(active_choice.explanation, under_first.explanation);

        // 3. Unsupported FOLLOWUP_BASE (no Available Bases left).
        let mut no_base = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:camaguey-city",
            "train:place:confirm",
        ] {
            no_base.apply(action).unwrap();
        }
        no_base
            .available
            .retain(|p| !(p.faction == Faction::Government && p.kind == crate::Kind::Base));
        no_base
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .pieces
            .push(crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Base,
                state: crate::State::Ordinary,
                count: 2,
            });
        check_view(
            "SelectingSpace(FOLLOWUP_BASE unsupported)",
            &no_base.observe(),
        );
    }

    #[test]
    fn garrison_panel_rows_and_commit_buttons_never_wrap_or_overlap_a_pill() {
        let check_view = |label: &str, view: &Observation| {
            let violations = check_panel_row_and_commit_fit(view);
            assert!(
                violations.is_empty(),
                "{label} panel fit violations:\n{}",
                violations.join("\n")
            );
        };
        let mut game = Game::opening_with_seed(5);
        for action in [
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            "government:garrison",
        ] {
            game.apply(action).unwrap();
        }
        check_view("Garrison PlanningOrigin (empty)", &game.observe());

        game.apply("garrison:origin:havana").unwrap();
        check_view("Garrison PlanningDestination", &game.observe());

        game.apply("garrison:destination:ec-oriente-sierra")
            .unwrap();
        check_view("Garrison PlanningQuantity (0 cubes)", &game.observe());

        game.apply("garrison:quantity:troops:add").unwrap();
        game.apply("garrison:quantity:police:add").unwrap();
        check_view("Garrison PlanningQuantity (1T 1P)", &game.observe());

        game.apply("garrison:plan-move").unwrap();
        check_view("Garrison PlanningOrigin (1 planned move)", &game.observe());

        game.apply("garrison:commit-moves").unwrap();
        check_view("Garrison Activating", &game.observe());

        game.apply("garrison:activate:ec-oriente-sierra:m26=1")
            .unwrap();
        check_view("Garrison OptionalAssault", &game.observe());

        game.apply("garrison:assault:ec-oriente-sierra:m26=1")
            .unwrap();
        check_view("Garrison AssaultDone", &game.observe());

        // Unfunded Garrison (`NEED FUNDS` pill on commit and prepayment removal).
        let mut short = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:garrison",
            "transfer",
            "give:3:5",
        ] {
            short.apply(action).unwrap();
        }
        let short_view = short.observe();
        assert_eq!(short_view.resources[Faction::Government.index()], 1);
        check_view("Garrison PlanningOrigin (unfunded NEED FUNDS)", &short_view);
    }

    #[test]
    fn sweep_panel_rows_and_commit_buttons_never_wrap_or_overlap_a_pill() {
        let check_view = |label: &str, view: &Observation| {
            let violations = check_panel_row_and_commit_fit(view);
            assert!(
                violations.is_empty(),
                "{label} panel fit violations:\n{}",
                violations.join("\n")
            );
        };
        let mut game = Game::opening_with_seed(5);
        for action in [
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            "government:sweep",
        ] {
            game.apply(action).unwrap();
        }
        check_view("Sweep Planning (empty SELECT)", &game.observe());

        game.apply("sweep:dest:add:camaguey-province").unwrap();
        check_view("Sweep Planning (1 destination)", &game.observe());

        game.apply("sweep:move:camaguey-province").unwrap();
        check_view("Sweep PlanningOrigin", &game.observe());

        game.apply("sweep:origin:las-villas").unwrap();
        check_view("Sweep PlanningQuantity (0 Troops)", &game.observe());

        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        check_view("Sweep PlanningQuantity (2 Troops)", &game.observe());

        game.apply("sweep:plan-move").unwrap();
        check_view("Sweep Planning (1 planned move)", &game.observe());

        game.apply("sweep:commit").unwrap();
        check_view("Sweep Activating", &game.observe());

        game.apply("sweep:activate:camaguey-province:directorio=1")
            .unwrap();
        check_view("Sweep Done", &game.observe());

        // Unfunded Sweep (`NEED FUNDS` pill on commit and prepayment removal), checking both
        // Back-open (1-destination and 2-destination) and Back-closed (after prepayment removal)
        // instruction lines and commit explanations.
        let mut short = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:havana",
            "transfer",
            "give:3:5",
        ] {
            short.apply(action).unwrap();
        }
        let short_view = short.observe();
        assert_eq!(short_view.resources[Faction::Government.index()], 1);
        let short_lines = panel_lines(&short_view);
        assert!(
            short_lines
                .lines
                .iter()
                .any(|line| line.words == "Request a Resource transfer or go back."),
            "{short_lines:?}"
        );
        let short_commit = short_view
            .choices
            .iter()
            .find(|c| c.action() == crate::game::sweep::COMMIT)
            .unwrap();
        assert!(
            short_commit
                .explanation
                .ends_with("Request Resources or go back."),
            "{}",
            short_commit.explanation
        );
        check_view("Sweep Planning (unfunded 1-dest, Back open)", &short_view);

        // Two destinations above a 2-Resource balance: Back open first, then closed by prepayment removal.
        let mut two = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:sweep",
            "transfer",
            "give:3:4",
            "sweep:dest:add:havana",
            "sweep:dest:add:santiago",
        ] {
            two.apply(action).unwrap();
        }
        let open_back_view = two.observe();
        let open_back_lines = panel_lines(&open_back_view);
        assert!(
            open_back_lines.lines.iter().any(|line| line
                .words
                .replace('\n', " ")
                .starts_with("Request a Resource transfer, remove a destination, or go back.")),
            "{open_back_lines:?}"
        );
        let open_commit = open_back_view
            .choices
            .iter()
            .find(|c| c.action() == crate::game::sweep::COMMIT)
            .unwrap();
        assert!(
            open_commit
                .explanation
                .ends_with("Request Resources, remove a destination, or go back."),
            "{}",
            open_commit.explanation
        );
        check_view(
            "Sweep Planning (unfunded 2-dest, Back open)",
            &open_back_view,
        );

        for action in [
            "remove",
            "remove:havana:troops:1",
            "done-removal",
            "sweep:dest:add:havana",
            "sweep:dest:add:santiago",
        ] {
            two.apply(action).unwrap();
        }
        let closed_back_view = two.observe();
        let closed_back_lines = panel_lines(&closed_back_view);
        assert!(
            closed_back_lines.lines.iter().any(|line| line
                .words
                .replace('\n', " ")
                .starts_with("Request a Resource transfer or remove a destination.")),
            "{closed_back_lines:?}"
        );
        assert!(
            !closed_back_lines
                .lines
                .iter()
                .any(|line| line.words.contains("go back")),
            "{closed_back_lines:?}"
        );
        let closed_commit = closed_back_view
            .choices
            .iter()
            .find(|c| c.action() == crate::game::sweep::COMMIT)
            .unwrap();
        assert!(
            closed_commit
                .explanation
                .ends_with("Request Resources or remove a destination."),
            "{}",
            closed_commit.explanation
        );
        assert!(
            !closed_commit.explanation.contains("go back"),
            "{}",
            closed_commit.explanation
        );
        check_view(
            "Sweep Planning (unfunded 2-dest, Back closed)",
            &closed_back_view,
        );
    }

    /// #798: Syndicate's ordinary and Limited March and Terror panels, instructions, modes,
    /// refused rows (including unfunded `march:resolve-plan` with 1 or 2 destinations and
    /// Active-only Terror), and ended panels fit cleanly and list Syndicate's committed
    /// Special Activity items.
    #[test]
    fn syndicate_march_and_terror_instructions_fit_and_ended_panel() {
        let check_view = |label: &str, view: &Observation| {
            let violations = check_panel_row_and_commit_fit(view);
            assert!(
                violations.is_empty(),
                "{label} panel fit violations:\n{}",
                violations.join("\n")
            );
        };
        let syn_start = |card: u8, guerrillas: &[(&str, crate::State, u8)]| {
            let mut start = crate::Start::standard(1);
            if start.current_card != card {
                if let Some(pos) = start.draw_deck.iter().position(|c| *c == card) {
                    start.draw_deck[pos] = start.current_card;
                }
                start.current_card = card;
            }
            for &(space_id, state, count) in guerrillas {
                start
                    .spaces
                    .iter_mut()
                    .find(|s| s.id == space_id)
                    .unwrap()
                    .pieces
                    .push(crate::Group {
                        faction: Faction::Syndicate,
                        kind: crate::Kind::Guerrilla,
                        state,
                        count,
                    });
            }
            start
        };

        // 1a. Ordinary March at 15 Resources names all three Special Activities in its instruction.
        let mut funded_march = syn_start(40, &[("la-habana", crate::State::Underground, 1)])
            .game()
            .unwrap();
        funded_march.apply("syndicate:march").unwrap();
        let funded_view = funded_march.observe();
        assert_eq!(panel_title(&funded_view), "Syndicate · March");
        let funded_inst = &panel_lines(&funded_view).lines[0].words;
        assert!(
            funded_inst.contains("Profit")
                && funded_inst.contains("Muscle")
                && funded_inst.contains("Bribe"),
            "funded ordinary March instruction should name Profit, Muscle and Bribe: {funded_inst}"
        );
        check_view("Syndicate ordinary March (funded, empty)", &funded_view);

        // 1b. Ordinary March at 0 Resources with 1 and 2 paid destinations planned:
        //     both `march:resolve-plan` ("Move before Special Activity · N Resource(s)") and
        //     `march:finish` wear `NEED FUNDS` pills and must fit without pill overlap.
        let mut march_start = syn_start(
            40,
            &[
                ("la-habana", crate::State::Underground, 1),
                ("matanzas", crate::State::Underground, 1),
            ],
        );
        march_start.resources[Faction::Syndicate.index()] = 0;
        let mut march = march_start.game().unwrap();
        march.apply("syndicate:march").unwrap();
        let empty_view = march.observe();
        assert_eq!(panel_title(&empty_view), "Syndicate · March");
        let empty_inst = &panel_lines(&empty_view).lines[0].words;
        assert!(
            empty_inst.contains("Profit") && empty_inst.contains("Muscle"),
            "unfunded ordinary March instruction should name Profit and Muscle: {empty_inst}"
        );
        check_view("Syndicate ordinary March (0 Res, empty)", &empty_view);

        for action in [
            "march:origin:la-habana",
            "march:destination:havana",
            "march:group:1:0",
        ] {
            march.apply(action).unwrap();
        }
        check_view("Syndicate ordinary March (1 dest, 0 Res)", &march.observe());

        for action in [
            "march:origin:matanzas",
            "march:destination:las-villas",
            "march:group:1:0",
        ] {
            march.apply(action).unwrap();
        }
        check_view("Syndicate ordinary March (2 dest, 0 Res)", &march.observe());

        // Profit opens on Place Cash (since La Habana can still March to an EC for 0);
        // switching to Close (+3) funds the 2 planned paid moves, then Finish records March + Profit.
        march.apply("profit").unwrap();
        check_view("Syndicate March · Profit mode (Place)", &march.observe());
        march.apply("profit:side:close").unwrap();
        check_view("Syndicate March · Profit mode (Close)", &march.observe());
        march.apply("profit:close:havana:casino:1").unwrap();
        march.apply("profit:commit").unwrap();
        check_view("Syndicate March (after Profit)", &march.observe());
        march.apply("march:finish").unwrap();
        let resolved_view = march.observe();
        let done = committed_done_for(&resolved_view, Faction::Syndicate);
        let done_parts: Vec<&str> = done.iter().map(|(part, _)| part.as_str()).collect();
        assert!(done_parts.contains(&"march-paid"), "{done_parts:?}");
        assert!(done_parts.contains(&"march-move:0"), "{done_parts:?}");
        assert!(done_parts.contains(&"profit-record"), "{done_parts:?}");
        check_view("Syndicate March (after Finish)", &resolved_view);

        // Settling ordinary March (2nd Eligible after Event on card 17): resolve wave 1 before
        // Muscle, then Muscle mode and Finish so the ended panel lists both.
        let mut settle_march = syn_start(17, &[("la-habana", crate::State::Underground, 1)])
            .game()
            .unwrap();
        for action in [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:pass",
            "syndicate:march",
            "march:origin:la-habana",
            "march:destination:havana",
            "march:group:1:0",
            "march:resolve-plan",
        ] {
            settle_march.apply(action).unwrap();
        }
        check_view(
            "Syndicate March (after resolve-plan)",
            &settle_march.observe(),
        );
        settle_march.apply("muscle").unwrap();
        check_view("Syndicate March · Muscle mode", &settle_march.observe());
        for action in [
            "muscle:to:ec-pinar-la-habana",
            "muscle:take:havana:1",
            "muscle:commit",
            "march:finish",
        ] {
            settle_march.apply(action).unwrap();
        }
        let settled_march = settle_march.observe();
        let ended_march = committed_done_for(&settled_march, Faction::Syndicate);
        assert!(
            ended_march.iter().any(|(p, _)| p == "march-move:0")
                && ended_march.iter().any(|(p, _)| p == "muscle-record"),
            "settling March ended DONE missing items: {ended_march:?}"
        );

        // 2. Ordinary Terror with Active Guerrilla only -> early Bribe instruction -> Bribe mode
        //    -> Underground EC + Province Terror -> ended panel.
        let mut terror = syn_start(17, &[("ec-pinar-la-habana", crate::State::Active, 1)])
            .game()
            .unwrap();
        for action in [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:pass",
            "syndicate:terror",
        ] {
            terror.apply(action).unwrap();
        }
        let active_terror = terror.observe();
        assert_eq!(panel_title(&active_terror), "Syndicate · Terror");
        let active_inst = &panel_lines(&active_terror).lines[0].words;
        assert!(
            active_inst.contains("Bribe"),
            "Active-only Terror instruction should name Bribe: {active_inst}"
        );
        let finish_row = active_terror
            .choices
            .iter()
            .find(|c| c.action() == "terror:finish")
            .unwrap();
        assert!(
            finish_row.remedies.is_empty(),
            "Active-only terror:finish must not claim a single-step Bribe remedy: {:?}",
            finish_row.remedies
        );
        check_view("Syndicate ordinary Terror (Active only)", &active_terror);

        terror.apply("bribe").unwrap();
        check_view("Syndicate Terror · Bribe mode", &terror.observe());
        for action in [
            "bribe:flip:ec-pinar-la-habana:syndicate-active",
            "bribe:commit",
        ] {
            terror.apply(action).unwrap();
        }
        check_view("Syndicate Terror (after early Bribe)", &terror.observe());
        terror.apply("terror:ec-pinar-la-habana").unwrap();
        check_view("Syndicate Terror (after EC resolved)", &terror.observe());
        terror.apply("terror:finish").unwrap();
        let settled_terror = terror.observe();
        let ended_terror = committed_done_for(&settled_terror, Faction::Syndicate);
        assert!(
            ended_terror
                .iter()
                .any(|(p, _)| p == "terror-done:ec-pinar-la-habana")
                && ended_terror.iter().any(|(p, _)| p == "bribe-record"),
            "settling Terror ended DONE missing items: {ended_terror:?}"
        );

        // 3. Limited March and Limited Terror.
        for (op, expected_title) in [
            ("syndicate:march", "Syndicate · Limited March"),
            ("syndicate:terror", "Syndicate · Limited Terror"),
        ] {
            let mut limited = syn_start(17, &[("la-habana", crate::State::Underground, 1)])
                .game()
                .unwrap();
            for action in [
                "rally",
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
                op,
            ] {
                limited.apply(action).unwrap();
            }
            let view = limited.observe();
            assert_eq!(panel_title(&view), expected_title);
            check_view(expected_title, &view);
        }
    }

    /// #803: worst-case 4-Cash Garrison/Sweep PlanningQuantity, Transport and Muscle panels stay
    /// cleanly above the seat cards and pass row/commit fit checks.
    #[test]
    fn cube_cash_planning_and_activity_panels_stay_above_seat_cards() {
        use crate::{CashHolder, Group, Kind, Start, State as PieceState};

        let check = |label: &str, view: &Observation| {
            let violations = check_panel_row_and_commit_fit(view);
            assert!(
                violations.is_empty(),
                "{label} panel fit violations:\n{}",
                violations.join("\n")
            );
            assert_eq!(
                over_the_seat_cards(view, &Interface::default()),
                None,
                "{label} overlapped the seat cards"
            );
        };

        // 4 Cash markers across 2 long-named ECs (worst-case Cash-transfer height) while planning
        // Garrison / Sweep quantities and Transport. Trim Havana's Troops so total stays <= 15.
        let mut g_start = Start {
            current_card: 1,
            draw_deck: vec![5],
            ..Start::standard(1)
        };
        g_start
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .pieces
            .iter_mut()
            .find(|g| g.faction == Faction::Government && g.kind == Kind::Troops)
            .unwrap()
            .count = 3;
        for (id, held) in [
            (
                "ec-pinar-la-habana",
                &[
                    (Faction::Government, Kind::Troops, PieceState::Ordinary),
                    (Faction::Government, Kind::Police, PieceState::Ordinary),
                ][..],
            ),
            (
                "ec-oriente-sierra",
                &[
                    (Faction::M26, Kind::Guerrilla, PieceState::Underground),
                    (
                        Faction::Directorio,
                        Kind::Guerrilla,
                        PieceState::Underground,
                    ),
                ][..],
            ),
        ] {
            let space = g_start.spaces.iter_mut().find(|s| s.id == id).unwrap();
            space.pieces = vec![
                Group {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: PieceState::Ordinary,
                    count: 3,
                },
                Group {
                    faction: Faction::Government,
                    kind: Kind::Police,
                    state: PieceState::Ordinary,
                    count: 3,
                },
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: PieceState::Underground,
                    count: 2,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: PieceState::Underground,
                    count: 2,
                },
            ];
            space.cash = held
                .iter()
                .map(|&(faction, kind, state)| CashHolder {
                    faction,
                    kind,
                    state,
                    cash: 1,
                })
                .collect();
        }
        // Garrison PlanningQuantity (all quantity controls live in the destination popover!).
        let mut garrison = g_start.clone().game().unwrap();
        for action in [
            "government:garrison",
            "garrison:origin:ec-pinar-la-habana",
            "garrison:destination:ec-oriente-sierra",
        ] {
            decide(&mut garrison, action);
        }
        check("Garrison PlanningQuantity (4 Cash)", &garrison.observe());

        // Sweep PlanningQuantity (all quantity controls live in the destination popover!).
        let mut sweep = g_start.clone().game().unwrap();
        for action in [
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:ec-pinar-la-habana",
        ] {
            decide(&mut sweep, action);
        }
        check("Sweep PlanningQuantity (4 Cash)", &sweep.observe());

        // Transport SelectingDestination with Cash transfers on panel.
        let mut transport = g_start.game().unwrap();
        for action in ["government:assault", "transport", "transport:origin:havana"] {
            decide(&mut transport, action);
        }
        check(
            "Transport SelectingDestination (4 Cash)",
            &transport.observe(),
        );

        // Muscle SelectingCubes with 2 selected Cash-carrying origins + Cash transfers on panel.
        let mut m_start = Start {
            current_card: 38,
            draw_deck: vec![5],
            ..Start::standard(1)
        };
        m_start.resources[Faction::Syndicate.index()] = 10;
        for (id, cash) in [("camaguey-city", 2u8), ("santiago", 1u8)] {
            m_start
                .spaces
                .iter_mut()
                .find(|s| s.id == id)
                .unwrap()
                .cash
                .push(CashHolder {
                    faction: Faction::Government,
                    kind: Kind::Police,
                    state: PieceState::Ordinary,
                    cash,
                });
        }
        let mut muscle = m_start.game().unwrap();
        for action in [
            "syndicate:rally",
            "muscle",
            "muscle:to:havana",
            "muscle:take:camaguey-city:1:cash:2",
            "muscle:take:santiago:1:cash:1",
        ] {
            decide(&mut muscle, action);
        }
        check("Muscle SelectingCubes (2 Cash origins)", &muscle.observe());

        // Muscle to all 3 long EC destinations (both supported and refused with `CHOOSE FIRST`)
        // plus widest drop row from `Pinar del Río–La Habana EC` carrying 4 Cash.
        for (dest, origin, refused_construct) in [
            ("ec-pinar-la-habana", "las-villas", true),
            ("ec-oriente-sierra", "ec-pinar-la-habana", false),
            ("ec-las-villas-camaguey", "ec-pinar-la-habana", false),
        ] {
            let mut ec_start = Start {
                current_card: 38,
                draw_deck: vec![5],
                ..Start::standard(1)
            };
            ec_start.resources[Faction::Syndicate.index()] = 10;
            for space in &mut ec_start.spaces {
                if refused_construct {
                    // Make Las Villas the sole Government/Syndicate-Controlled space (3 Gov
                    // Troops vs 1 M26 Guerrilla): moving 1 Troop still allows Muscle, while
                    // moving 2 Troops loses Control and refuses `muscle:commit` (`CHOOSE FIRST`).
                    space.pieces.clear();
                    space.cash.clear();
                    if space.id == "las-villas" {
                        space.pieces.extend([
                            Group {
                                faction: Faction::Government,
                                kind: Kind::Troops,
                                state: PieceState::Ordinary,
                                count: 3,
                            },
                            Group {
                                faction: Faction::M26,
                                kind: Kind::Guerrilla,
                                state: PieceState::Underground,
                                count: 1,
                            },
                        ]);
                        space.cash.extend([
                            CashHolder {
                                faction: Faction::Government,
                                kind: Kind::Troops,
                                state: PieceState::Ordinary,
                                cash: 2,
                            },
                            CashHolder {
                                faction: Faction::Government,
                                kind: Kind::Troops,
                                state: PieceState::Ordinary,
                                cash: 2,
                            },
                        ]);
                    }
                } else if space.id == origin {
                    space.pieces.push(Group {
                        faction: Faction::Government,
                        kind: Kind::Troops,
                        state: PieceState::Ordinary,
                        count: 2,
                    });
                    space.cash.push(CashHolder {
                        faction: Faction::Government,
                        kind: Kind::Troops,
                        state: PieceState::Ordinary,
                        cash: 2,
                    });
                    space.cash.push(CashHolder {
                        faction: Faction::Government,
                        kind: Kind::Troops,
                        state: PieceState::Ordinary,
                        cash: 2,
                    });
                } else if space.id == "havana" {
                    // Keep total Government Troops <= 15.
                    if let Some(troops) = space
                        .pieces
                        .iter_mut()
                        .find(|g| g.faction == Faction::Government && g.kind == Kind::Troops)
                    {
                        troops.count = troops.count.saturating_sub(2);
                    }
                }
            }
            let mut ec_muscle = ec_start.game().unwrap();
            let op = if refused_construct {
                "syndicate:construct"
            } else {
                "syndicate:rally"
            };
            for action in [
                op,
                "muscle",
                &format!("muscle:to:{dest}"),
                &format!("muscle:take:{origin}:2:cash:2,2"),
            ] {
                decide(&mut ec_muscle, action);
            }
            let view = ec_muscle.observe();
            let commit_choice = view
                .choices
                .iter()
                .find(|c| c.action() == "muscle:commit")
                .expect("muscle:commit offered");
            assert_eq!(
                commit_choice.supported, !refused_construct,
                "unexpected muscle:commit supported state for {dest}"
            );
            check(&format!("Muscle to {dest} from {origin}"), &view);
        }
    }

    #[test]
    fn activity_menu_briefing_matches_operation_sequence_and_terror_ahead_keeps_sa_instruction() {
        use crate::{CashHolder, Faction, Group, Kind, Start, State as PieceState};

        let seq_entry = |view: &Observation| -> String {
            let b = activity_menu_briefing(view, layout_e::SPECIAL_ACTIVITY)
                .expect("Special Activity gate briefing");
            b.entries
                .into_iter()
                .find(|e| e.label == "SEQUENCE OF PLAY")
                .expect("SEQUENCE OF PLAY entry")
                .text
        };

        let mut s = Start {
            current_card: 17,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        s.resources[Faction::Government.index()] = 15;
        s.resources[Faction::Syndicate.index()] = 15;
        s.resources[Faction::M26.index()] = 10;
        s.spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: PieceState::Ordinary,
                cash: 1,
            });
        // 1st Eligible Government Sweep (after 26July and DR Pass) -> Operation + Special Activity.
        let mut gov_first = s.clone().game().unwrap();
        for a in ["pass", "directorio:pass", "government:sweep"] {
            decide(&mut gov_first, a);
        }
        let first_seq = seq_entry(&gov_first.observe());
        assert!(
            first_seq.contains("Operation + Special Activity"),
            "must use glossary term 'Operation + Special Activity': {first_seq}"
        );
        assert!(
            !first_seq.contains("Operation & Special Activity"),
            "must not use non-glossary 'Operation & Special Activity': {first_seq}"
        );

        // 1st Eligible Government Launder -> Free Limited Sweep: must NOT claim it records a box.
        decide(&mut gov_first, "sweep:dest:add:la-habana");
        decide(&mut gov_first, "launder");
        decide(&mut gov_first, "government:sweep");
        let free_seq = seq_entry(&gov_first.observe());
        assert!(
            free_seq.contains("free Limited Operation takes no Special Activity"),
            "free Limited Op briefing must reflect R 2.3.5-6: {free_seq}"
        );

        // 2nd Eligible Government Limited Sweep (after 26July Rally Only + DR Pass): must NOT
        // claim "after the Event".
        let mut gov_lim = s.clone().game().unwrap();
        for a in [
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "directorio:pass",
            "government:sweep",
        ] {
            decide(&mut gov_lim, a);
        }
        let lim_seq = seq_entry(&gov_lim.observe());
        assert!(
            lim_seq.contains("Limited Operation takes no Special Activity"),
            "2nd-Eligible Limited Op briefing must reflect R 2.3.5: {lim_seq}"
        );

        // 2nd Eligible Syndicate after Event (card 17 shaded Event by 26July, DR Pass, Gov Pass?
        // Actually 26July Event -> DR 2nd Eligible; use DR Pass -> Gov 2nd Eligible after Event).
        let mut gov_after_event = s.clone().game().unwrap();
        for a in [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:sweep",
        ] {
            decide(&mut gov_after_event, a);
        }
        let after_seq = seq_entry(&gov_after_event.observe());
        assert!(
            after_seq.contains("Operation after the Event"),
            "2nd-Eligible after Event briefing must name Operation after the Event: {after_seq}"
        );

        // Standards #2: Paid-ahead Terror + `launder:back` keeps Bribe / Kidnap in instruction!
        let mut syn_start = s.clone();
        let matanzas = syn_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "matanzas")
            .unwrap();
        matanzas.pieces.push(Group {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            count: 2,
        });
        matanzas.cash.push(CashHolder {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            cash: 1,
        });
        let mut syn_terror = syn_start.game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:terror",
            "launder:terror:matanzas",
            "launder:back",
        ] {
            decide(&mut syn_terror, a);
        }
        let syn_instr = terror_instruction(&syn_terror.observe(), Faction::Syndicate);
        assert!(
            syn_instr.contains("Bribe"),
            "Syndicate paid-ahead Terror after launder:back must still mention Bribe: {syn_instr}"
        );

        let mut m26_start = s;
        let santiago = m26_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "santiago")
            .unwrap();
        if let Some(g) = santiago.pieces.iter_mut().find(|g| {
            g.faction == Faction::M26
                && g.kind == Kind::Guerrilla
                && g.state == PieceState::Underground
        }) {
            g.count += 2;
        } else {
            santiago.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                count: 2,
            });
        }
        santiago.cash.push(CashHolder {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            cash: 1,
        });
        let mut m26_terror = m26_start.game().unwrap();
        for a in ["terror", "launder:terror:santiago", "launder:back"] {
            decide(&mut m26_terror, a);
        }
        let m26_instr = terror_instruction(&m26_terror.observe(), Faction::M26);
        assert!(
            m26_instr.contains("Kidnap"),
            "26July paid-ahead Terror after launder:back must still mention Kidnap: {m26_instr}"
        );

        // Spec c.5: Finished March with an unmoved paid-ahead destination no longer says
        // "not resolved yet" in DONE.
        let mut march_start = Start {
            current_card: 17,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        march_start.resources[Faction::M26.index()] = 10;
        for sp in &mut march_start.spaces {
            sp.pieces.retain(|g| g.faction != Faction::M26);
            sp.cash.clear();
        }
        let oriente = march_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "oriente")
            .unwrap();
        oriente.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            count: 1,
        });
        oriente.cash.push(CashHolder {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: PieceState::Underground,
            cash: 1,
        });
        let mut unused_march = march_start.game().unwrap();
        for a in [
            "march",
            "march:origin:oriente",
            "march:destination:camaguey-province",
            "march:group:1:0:cash:1:0",
            "launder",
            "march",
            "march:origin:oriente",
            "march:destination:sierra-maestra",
            "march:group:1:0",
            "march:finish",
            "march:finish",
        ] {
            decide(&mut unused_march, a);
        }
        let ended_done: Vec<String> = unused_march
            .observe()
            .committed_steps
            .iter()
            .map(|step| step.done(&unused_march.observe().spaces).text)
            .collect();
        assert!(
            ended_done
                .iter()
                .any(|t| t.contains("Camagüey Province") && t.contains("no Guerrilla moved in")),
            "finished March with unmoved paid-ahead space must report 'no Guerrilla moved in': {ended_done:?}"
        );
        assert!(
            !ended_done.iter().any(|t| t.contains("not resolved yet")),
            "finished March must not keep saying 'not resolved yet': {ended_done:?}"
        );
    }

    /// Asserts that `panel_lines(view)` has a single instruction named `expected_name`, every
    /// wrapped line fits `MAP_LINE.width`, Layout E rows clear the seat cards, and returns the
    /// flattened human and agent-held instruction strings.
    fn assert_instruction_fits(view: &Observation, expected_name: &str) -> (String, String) {
        let text = panel_lines(view);
        let [line] = text.lines.as_slice() else {
            panic!("expected single instruction line named {expected_name:?}: {text:?}");
        };
        assert_eq!(line.name, expected_name);
        assert_eq!(line.kind, LineKind::Instruction);
        for drawn in line.words.lines() {
            assert!(
                MAP_LINE.width(drawn, &[false; 4]) <= MAP_LINE.width,
                "{expected_name} wrapped line exceeds MAP_LINE.width: {drawn:?}"
            );
        }
        let agent_rendered = panel_line_content(view, true, line);
        for drawn in agent_rendered.lines() {
            assert!(
                MAP_LINE.width(drawn, &[false; 4]) <= MAP_LINE.width,
                "{expected_name} agent line exceeds MAP_LINE.width: {drawn:?}"
            );
        }
        assert!(
            over_the_seat_cards(view, &Interface::default()).is_none(),
            "{expected_name} crowded over seat cards: {:?}",
            over_the_seat_cards(view, &Interface::default())
        );
        (
            panel_line_content(view, false, line).replace('\n', " "),
            agent_rendered.replace('\n', " "),
        )
    }

    /// #898: Free Limited Train panel instructions never claim the popover pays Resources or call
    /// the free Train space paid, while preserving agent-held reading text and paid Train wording.
    #[test]
    fn free_limited_train_panel_instructions_match_free_operation_and_follow_ups() {
        use crate::{CashHolder, Start, State as PieceState};

        let mut start = Start::prepared(5);
        start.resources[Faction::Government.index()] = 15;
        start.resources[Faction::M26.index()] = 5;
        start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .support = 1;
        let mut with_cash = start.clone();
        with_cash
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: PieceState::Ordinary,
                cash: 1,
            });

        // 1. Free Limited Train (SelectingSpace, empty) inside Train.
        let mut free_train = with_cash.clone().game().unwrap();
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:las-villas",
            "launder",
            "government:train",
        ] {
            decide(&mut free_train, action);
        }
        let view = free_train.observe();
        assert_eq!(view.operation_cost, 0);
        assert_eq!(view.laundering_within(), Some(crate::Operation::Train));
        let (human, agent) = assert_instruction_fits(&view, "train-map-line");
        assert_eq!(
            human,
            "Choose 1 space on the map; its popover resolves the free Train."
        );
        assert_eq!(agent, super::super::execution::MAP_LINE_READING);

        // 2. SelectingSpace after 1 free space with a legal follow-up (Las Villas -> Base).
        let mut with_followup = free_train.clone();
        decide(&mut with_followup, "train:select:las-villas");
        let (human, _) = assert_instruction_fits(&with_followup.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose a follow-up in the free Train space, or Finish Train to go on with Train."
        );

        // 3. ChoosingBaseSpace inside Free Limited Train.
        decide(&mut with_followup, "train:followup:base");
        let (human, _) = assert_instruction_fits(&with_followup.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose the free Train space on the map to replace 2 cubes with 1 Government Base."
        );

        // 4. SelectingSpace after 1 free space with no legal follow-up (La Habana).
        let mut no_followup = free_train.clone();
        decide(&mut no_followup, "train:select:la-habana");
        let no_followup_view = no_followup.observe();
        assert!(!no_followup_view.choices.iter().any(|c| {
            c.supported
                && matches!(
                    c.action(),
                    "train:followup:base" | "train:followup:civic-action"
                )
        }));
        let (human, _) = assert_instruction_fits(&no_followup_view, "train-map-line");
        assert_eq!(human, "Finish Train to go on with Train.");

        // 5. ChoosingCivicSpace inside Free Limited Train (Civic Action still costs 4 per step).
        let mut civic = free_train.clone();
        for action in [
            "train:select:havana",
            "train:place:troops:add",
            "train:place:confirm",
            "train:followup:civic-action",
        ] {
            decide(&mut civic, action);
        }
        let (human, _) = assert_instruction_fits(&civic.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose the free Train space on the map for Civic Action (4 Resources per step)."
        );

        // 6. Longest outer operation name (Garrison) fits width and layout bounds.
        let mut inside_garrison = with_cash.game().unwrap();
        for action in [
            "pass",
            "directorio:pass",
            "government:garrison",
            "launder",
            "government:train",
            "train:select:las-villas",
        ] {
            decide(&mut inside_garrison, action);
        }
        let (human, _) = assert_instruction_fits(&inside_garrison.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose a follow-up in the free Train space, or Finish Train to go on with Garrison."
        );

        // 7. Regression controls: normal paid Train and Paid Limited Train keep existing wording.
        let mut paid_train = start.clone().game().unwrap();
        for action in ["pass", "directorio:pass", "government:train"] {
            decide(&mut paid_train, action);
        }
        let (human, agent) = assert_instruction_fits(&paid_train.observe(), "train-map-line");
        assert_eq!(
            human,
            format!(
                "{} You may also use Transport.",
                super::super::execution::MAP_LINE
            )
        );
        assert_eq!(
            agent,
            format!(
                "{} You may also use Transport.",
                super::super::execution::MAP_LINE_READING
            )
        );

        let mut paid_base = paid_train.clone();
        for action in ["train:select:las-villas", "train:followup:base"] {
            decide(&mut paid_base, action);
        }
        let (human, _) = assert_instruction_fits(&paid_base.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose a paid Train space on the map to replace 2 cubes with 1 Government Base."
        );

        let mut paid_civic = paid_train;
        for action in [
            "train:select:havana",
            "train:place:troops:add",
            "train:place:confirm",
            "train:followup:civic-action",
        ] {
            decide(&mut paid_civic, action);
        }
        let (human, _) = assert_instruction_fits(&paid_civic.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose a paid Train space on the map for Civic Action (4 Resources per step)."
        );

        let mut paid_limited = start.game().unwrap();
        for action in [
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "directorio:pass",
            "government:train",
            "train:select:las-villas",
        ] {
            decide(&mut paid_limited, action);
        }
        let (human, _) = assert_instruction_fits(&paid_limited.observe(), "train-map-line");
        assert_eq!(
            human,
            "Choose a follow-up in one paid space, or Finish Train."
        );
    }

    /// #898: Free Limited Assault does not claim its popover pays Resources, and both Free
    /// Limited Assault and Paid Limited Assault prompt to Finish Assault after their one space.
    #[test]
    fn free_and_paid_limited_assault_panel_instructions_match_free_and_finish_states() {
        use crate::{CashHolder, Start, State as PieceState};

        let mut start = Start::prepared(5);
        start.resources[Faction::Government.index()] = 15;
        start.resources[Faction::M26.index()] = 5;
        let mut with_cash = start.clone();
        with_cash
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: PieceState::Ordinary,
                cash: 1,
            });

        // 1. Free Limited Assault before and after its 1 free space.
        let mut free_assault = with_cash.clone().game().unwrap();
        for action in [
            "pass",
            "directorio:pass",
            "government:train",
            "train:select:las-villas",
            "launder",
            "government:assault",
        ] {
            decide(&mut free_assault, action);
        }
        let before_view = free_assault.observe();
        assert_eq!(before_view.operation_cost, 0);
        assert_eq!(
            before_view.laundering_within(),
            Some(crate::Operation::Train)
        );
        let (human, agent) = assert_instruction_fits(&before_view, "assault-map-line");
        assert_eq!(
            human,
            "Choose 1 space on the map; its popover resolves the free Assault."
        );
        assert_eq!(agent, super::super::execution::MAP_LINE_READING);

        let first_plan = before_view
            .choices
            .iter()
            .find(|c| c.supported && c.space().is_some())
            .expect("supported Assault plan")
            .action()
            .to_owned();
        decide(&mut free_assault, &first_plan);
        let (human, _) = assert_instruction_fits(&free_assault.observe(), "assault-map-line");
        assert_eq!(human, "Finish Assault to go on with Train.");

        // 2. Paid Limited Assault (2nd Eligible after 26July Rally) before and after its 1 space.
        let mut paid_limited = start.clone().game().unwrap();
        for action in [
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "directorio:pass",
            "government:assault",
        ] {
            decide(&mut paid_limited, action);
        }
        let lim_before = paid_limited.observe();
        let (human, agent) = assert_instruction_fits(&lim_before, "assault-map-line");
        assert_eq!(human, super::super::execution::MAP_LINE);
        assert_eq!(agent, super::super::execution::MAP_LINE_READING);

        let lim_plan = lim_before
            .choices
            .iter()
            .find(|c| c.supported && c.space().is_some())
            .expect("supported Limited Assault plan")
            .action()
            .to_owned();
        decide(&mut paid_limited, &lim_plan);
        let (human, _) = assert_instruction_fits(&paid_limited.observe(), "assault-map-line");
        assert_eq!(
            human,
            "One space paid. Finish Assault to record the Limited Operation."
        );

        // 3. Ordinary paid Assault keeps MAP_LINE + Special Activity parity and assault_ahead.
        let mut ordinary = with_cash.game().unwrap();
        for action in ["pass", "directorio:pass", "government:assault"] {
            decide(&mut ordinary, action);
        }
        let (human, agent) = assert_instruction_fits(&ordinary.observe(), "assault-map-line");
        assert_eq!(
            human,
            format!(
                "{} You may also use Transport, Air Strike or Reprisal.",
                super::super::execution::MAP_LINE
            )
        );
        assert_eq!(
            agent,
            format!(
                "{} You may also use Transport, Air Strike or Reprisal.",
                super::super::execution::MAP_LINE_READING
            )
        );

        for action in ["launder:assault:havana", "launder:back"] {
            decide(&mut ordinary, action);
        }
        let (human, _) = assert_instruction_fits(&ordinary.observe(), "assault-map-line");
        assert_eq!(
            human,
            "Assault Havana on the map. It is paid for. You may also use Transport, Air Strike or Reprisal."
        );
    }

    /// #898: Free Limited Attack after selecting its 1 free space (before rolling) does not say
    /// "<Space> is paid", while paid Attack keeps its existing pre-roll wording.
    #[test]
    fn free_limited_attack_pre_roll_instruction_does_not_claim_space_is_paid() {
        use crate::{CashHolder, Start, State as PieceState};

        let mut start = Start::prepared(5);
        start.resources[Faction::M26.index()] = 5;
        start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "santiago")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                cash: 1,
            });

        // 1. Free Limited Attack inside Rally: before space, before roll, and after roll.
        let mut free_attack = start.clone().game().unwrap();
        for action in [
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "launder",
            "attack",
        ] {
            decide(&mut free_attack, action);
        }
        let (human, _) = assert_instruction_fits(&free_attack.observe(), "attack instruction");
        assert_eq!(human, "Choose 1 Attack space on the map (free).");

        decide(&mut free_attack, "attack:santiago");
        let pre_roll = free_attack.observe();
        assert_eq!(
            pre_roll.attack.as_ref().unwrap().open_space().unwrap().paid,
            0
        );
        let (human, _) = assert_instruction_fits(&pre_roll, "attack instruction");
        assert_eq!(human, "Roll for the free Attack in Santiago de Cuba.");

        decide(&mut free_attack, "attack:roll");
        let (human, _) = assert_instruction_fits(&free_attack.observe(), "attack instruction");
        assert_eq!(human, "Finish Attack to go on with Rally.");

        // 2. Regression control: paid Attack keeps "<Space> is paid. Roll for Attack or choose Ambush."
        let mut paid_attack = start.game().unwrap();
        for action in ["attack", "attack:santiago"] {
            decide(&mut paid_attack, action);
        }
        let (human, _) = assert_instruction_fits(&paid_attack.observe(), "attack instruction");
        assert_eq!(
            human,
            "Santiago de Cuba is paid. Roll for Attack or choose Ambush."
        );
    }

    /// #900: While a Laundered free Limited Terror, March, or Attack sits on top of a paused
    /// outer Paid Rally, map popovers, panel titles/subtitles, `subtitle_note`,
    /// `open_operation_name`, and `panel_lines` describe the inner Operation rather than Rally;
    /// Rally -> Launder -> free Limited Rally keeps Rally's panel and PaidRally popover.
    #[test]
    fn laundering_from_rally_into_other_operations_shows_inner_panel_and_popover() {
        use super::super::popover;
        use crate::{CashHolder, Group, Start, State as PieceState};

        let mut start = Start::prepared(5);
        start.resources[Faction::M26.index()] = 5;
        start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "santiago")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                cash: 1,
            });

        let mut base = start.clone().game().unwrap();
        for action in ["rally", "paid-rally:sierra-maestra:place:1", "launder"] {
            decide(&mut base, action);
        }

        let ui = Interface::default();
        let assert_inner_op = |view: &Observation,
                               faction: Faction,
                               space: &str,
                               row_prefix: &str,
                               expected_title: &str,
                               expected_subtitle: Option<&str>,
                               expected_open_op: &str| {
            let card = popover::content(view, space, None)
                .expect("inner free Operation popover must open over paused outer Rally");
            assert_eq!(card.kind, popover::CardKind::Space);
            assert!(!card.rows.is_empty());
            assert!(
                card.rows.iter().all(|row| {
                    row.choice
                        .as_deref()
                        .and_then(|id| id.split_once(':').map(|(_, action)| action))
                        .is_some_and(|action| action.starts_with(row_prefix))
                }),
                "expected {row_prefix} popover rows: {:?}",
                card.rows
            );
            assert_eq!(panel_title(view), expected_title);
            let subtitle = panel_subtitle(view, faction, false);
            match expected_subtitle {
                Some(exact) => assert_eq!(subtitle, exact),
                None => assert!(
                    !subtitle.contains("Rally"),
                    "inner subtitle must not mention Rally: {subtitle}"
                ),
            }
            assert_eq!(open_operation_name(view), expected_open_op);
            assert_eq!(over_the_seat_cards(view, &ui), None);
        };

        // 1. 26July Rally -> Launder -> Terror (before space, after space, and during removal).
        let mut terror = base.clone();
        decide(&mut terror, "terror");
        let t_before = terror.observe();
        assert_inner_op(
            &t_before,
            Faction::M26,
            "santiago",
            "terror:",
            "26July · Free Limited Terror",
            Some(
                "1st Eligible on card 17 · 26July has 4 Resources\nHover or focus an option for its briefing · click to pin it",
            ),
            "Terror",
        );

        let t_act = t_before
            .choices
            .iter()
            .find(|c| c.supported && c.space() == Some("santiago"))
            .unwrap()
            .action()
            .to_owned();
        decide(&mut terror, &t_act);
        let t_after = terror.observe();
        assert_eq!(panel_title(&t_after), "26July · Free Limited Terror");
        assert!(!panel_subtitle(&t_after, Faction::M26, false).contains("Rally"));
        assert_eq!(open_operation_name(&t_after), "Terror");
        assert_eq!(over_the_seat_cards(&t_after, &ui), None);

        decide(&mut terror, "remove");
        let t_rem = terror.observe();
        assert_eq!(panel_title(&t_rem), "26July · Voluntary removal");
        assert_eq!(
            panel_subtitle(&t_rem, Faction::M26, false),
            "1st Eligible on card 17 · 26July has 4 Resources\nClick a marked piece, or select Done"
        );

        // 2. 26July Rally -> Launder -> March (popover, title, subtitle, open_op, and transfer
        // panel_lines with an outer place:0 note).
        let mut march = base.clone();
        decide(&mut march, "march");
        assert_inner_op(
            &march.observe(),
            Faction::M26,
            "santiago",
            "march:",
            "26July · Free Limited March",
            Some("1st Eligible on card 17 · 26July has 4 Resources"),
            "March",
        );

        let mut march_tx = start.clone().game().unwrap();
        for action in [
            "rally",
            "paid-rally:sierra-maestra:place:0",
            "launder",
            "march",
            "transfer",
        ] {
            decide(&mut march_tx, action);
        }
        let m_tx_lines = panel_lines(&march_tx.observe());
        assert!(
            m_tx_lines
                .lines
                .iter()
                .all(|l| !l.name.starts_with("rally-none:")),
            "outer Rally notes must not leak into March transfer panel_lines: {m_tx_lines:?}"
        );
        assert!(
            m_tx_lines.lists.is_empty(),
            "outer Rally DONE list must not leak into March transfer panel_lines: {m_tx_lines:?}"
        );

        // 3. 26July Rally -> Launder -> Attack (popover, title, subtitle, open_op).
        let mut attack = base.clone();
        decide(&mut attack, "attack");
        assert_inner_op(
            &attack.observe(),
            Faction::M26,
            "santiago",
            "attack:",
            "26July · Free Limited Attack",
            Some("1st Eligible on card 17 · 26July has 4 Resources"),
            "Attack",
        );

        // 4. Regression control: Rally -> Launder -> free Limited Rally keeps Rally's heading,
        // subtitle, `open_operation_name`, and PaidRally popover.
        let mut free_rally = base;
        decide(&mut free_rally, "rally");
        let r_view = free_rally.observe();
        let r_card = popover::content(&r_view, "oriente", None)
            .expect("free Limited Rally popover must still open");
        assert_eq!(r_card.kind, popover::CardKind::PaidRally);
        assert_eq!(panel_title(&r_view), "26July · Free Limited Rally");
        assert_eq!(
            panel_subtitle(&r_view, Faction::M26, false),
            "Free Limited Rally · 0 Resources · 4 Resources left"
        );
        assert_eq!(open_operation_name(&r_view), "Rally");

        // 5. Genuine 2nd Eligible Directorio (after 26July records Operation Only) executing
        // Limited Rally -> Launder -> Terror preserves `subtitle_note` during voluntary removal.
        let mut dir_start = Start::prepared(5);
        dir_start.resources[Faction::M26.index()] = 5;
        dir_start.resources[Faction::Directorio.index()] = 5;
        dir_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                cash: 1,
            });
        let mut dir = dir_start.game().unwrap();
        for action in [
            "terror",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "launder",
            "directorio:terror",
        ] {
            decide(&mut dir, action);
        }
        let dir_before = dir.observe();
        let dir_space = dir_before
            .choices
            .iter()
            .find_map(|c| c.supported.then(|| c.space()).flatten())
            .expect("Directorio Terror space");
        assert_inner_op(
            &dir_before,
            Faction::Directorio,
            dir_space,
            "terror:",
            "Directorio · Free Limited Terror",
            None,
            "Terror",
        );

        let dir_act = dir_before
            .choices
            .iter()
            .find(|c| c.supported && c.space() == Some(dir_space))
            .unwrap()
            .action()
            .to_owned();
        decide(&mut dir, &dir_act);
        let note_before = subtitle_note(&dir.observe());
        assert_eq!(
            note_before.as_deref(),
            Some("26July recorded Operation Only (R 2.3.4)")
        );
        decide(&mut dir, "remove");
        let dir_rem = dir.observe();
        assert_eq!(panel_title(&dir_rem), "Directorio · Voluntary removal");
        assert_eq!(subtitle_note(&dir_rem), note_before);

        // 6. Syndicate (1st Eligible after three Passes) Rally -> Launder -> Terror (including
        // Manage own pieces) and March.
        let mut syn_start = Start::prepared(5);
        syn_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .pieces
            .push(Group {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                count: 2,
            });
        syn_start
            .spaces
            .iter_mut()
            .find(|sp| sp.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state: PieceState::Underground,
                cash: 1,
            });
        let mut syn_base = syn_start.game().unwrap();
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
            "paid-rally:camaguey-province:place:1",
            "launder",
        ] {
            decide(&mut syn_base, action);
        }

        let mut syn_terror = syn_base.clone();
        decide(&mut syn_terror, "syndicate:terror");
        assert_inner_op(
            &syn_terror.observe(),
            Faction::Syndicate,
            "havana",
            "terror:",
            "Syndicate · Free Limited Terror",
            None,
            "Terror",
        );

        decide(&mut syn_terror, "terror:havana");
        decide(&mut syn_terror, "remove");
        let st_rem = syn_terror.observe();
        assert_eq!(panel_title(&st_rem), "Syndicate · Manage own pieces");
        assert!(
            !panel_subtitle(&st_rem, Faction::Syndicate, false).contains("Rally"),
            "Syndicate removal subtitle during Laundered Terror must not name Rally: {}",
            panel_subtitle(&st_rem, Faction::Syndicate, false)
        );

        let mut syn_march = syn_base;
        decide(&mut syn_march, "syndicate:march");
        assert_inner_op(
            &syn_march.observe(),
            Faction::Syndicate,
            "havana",
            "march:",
            "Syndicate · Free Limited March",
            None,
            "March",
        );
    }

    /// #904, #917: While `view.operation_decision()` is `Some(OperationDecision::Launder(_))`
    /// (`ChoosingCash` or `ChoosingOperation`), `panel_subtitle` uses the same Launder menu
    /// subtitle across Paid Rally (ordinary, pay-ahead, and 2nd-Eligible Limited), Attack, March,
    /// Terror, Construct, Train, Garrison, Sweep, and Assault — 2 lines (`executing_line` +
    /// hover/focus hint) when `!agent` and `subtitle_note` is `None`, collapsing to 1 line when
    /// `agent` or `subtitle_note` is `Some` so `subtitle_note` clears `launder-line` — while
    /// leaving non-Launder Paid Rally, Attack, and March controls unchanged.
    #[test]
    fn launder_menu_subtitle_matches_across_paid_rally_attack_march_and_other_operations() {
        use crate::{CashHolder, Group, LaunderPhase, Start, State as PieceState};

        let hint = "Hover or focus an option for its briefing · click to pin it";
        let add_cash =
            |start: &mut Start, space: &str, faction: Faction, kind: Kind, state: PieceState| {
                let sp = start.spaces.iter_mut().find(|sp| sp.id == space).unwrap();
                if !sp.pieces.iter().any(|g| {
                    g.faction == faction && g.kind == kind && g.state == state && g.count > 0
                }) {
                    sp.pieces.push(Group {
                        faction,
                        kind,
                        state,
                        count: 1,
                    });
                }
                sp.cash.push(CashHolder {
                    faction,
                    kind,
                    state,
                    cash: 1,
                });
            };

        struct Expected {
            faction: Faction,
            phase: LaunderPhase,
            role: &'static str,
            card: u8,
            resources: u8,
            note: bool,
        }

        let decide_first = |g: &mut Game, prefix: &str| {
            let action = g
                .observe()
                .choices
                .iter()
                .find(|c| c.supported && c.action().starts_with(prefix))
                .unwrap_or_else(|| panic!("expected supported choice starting with {prefix:?}"))
                .action()
                .to_owned();
            decide(g, &action);
        };

        let assert_launder_menu = |label: &str, view: &Observation, expected: Expected| {
            let Some(OperationDecision::Launder(menu)) = view.operation_decision() else {
                panic!(
                    "{label}: expected OperationDecision::Launder, got {:?}",
                    view.operation_decision()
                );
            };
            assert_eq!(menu.faction(), expected.faction, "{label}");
            let expected_phase = match menu {
                LaunderMenu::ChoosingCash { .. } => LaunderPhase::ChoosingCash,
                LaunderMenu::Asking { .. } => LaunderPhase::Asking,
                LaunderMenu::ChoosingOperation { .. } => LaunderPhase::ChoosingOperation,
            };
            assert_eq!(expected_phase, expected.phase, "{label}");
            assert_eq!(
                view.launder.as_ref().map(|l| l.phase),
                Some(expected.phase),
                "{label}"
            );
            assert_eq!(view.active_operation(), None, "{label}");
            assert_eq!(
                panel_title(view),
                format!("{} · Launder", expected.faction.name()),
                "{label}"
            );
            let note = subtitle_note(view);
            assert_eq!(note.is_some(), expected.note, "{label}: note={note:?}");

            let line1 = format!(
                "{} on card {} · {} has {}",
                expected.role,
                expected.card,
                expected.faction.name(),
                resources(expected.resources)
            );
            let expected_human = if expected.note {
                line1.clone()
            } else {
                format!("{line1}\n{hint}")
            };
            let human = panel_subtitle(view, expected.faction, false);
            let agent = panel_subtitle(view, expected.faction, true);
            assert_eq!(human, expected_human, "{label} (human)");
            assert_eq!(agent, line1, "{label} (agent)");

            // Verify subtitle + optional subtitle_note clears launder-line and panel clears seat cards.
            let text = panel_lines(view);
            let first_text = text
                .lines
                .iter()
                .map(|l| l.top)
                .chain(text.lists.iter().map(|l| l.top))
                .reduce(f32::min);
            for (is_agent, sub) in [(false, &human), (true, &agent)] {
                let mut ui = Interface::default();
                if is_agent {
                    ui.seats[view.owner.index()] = crate::faction_seats::SeatState::Thinking;
                }
                let below = first_text
                    .into_iter()
                    .chain(first_row_top(view, &ui))
                    .reduce(f32::min)
                    .expect("launder menu draws lines or rows");
                let total_lines =
                    sub.lines().count() + note.as_ref().map_or(0, |t| t.lines().count());
                let bottom = fig::SUBTITLE[1] + fig::SUBTITLE_LINE * total_lines as f32;
                assert!(
                    bottom <= below + 0.01,
                    "{label} (agent={is_agent}): subtitle bottom {bottom} overlaps {below}"
                );
                assert_eq!(
                    over_the_seat_cards(view, &ui),
                    None,
                    "{label} (agent={is_agent})"
                );
            }
        };

        let mut base_start = Start::prepared(5);
        for f in Faction::ALL {
            base_start.resources[f.index()] = 15;
        }
        let mut s_m26_1 = base_start.clone();
        add_cash(
            &mut s_m26_1,
            "santiago",
            Faction::M26,
            Kind::Guerrilla,
            PieceState::Underground,
        );
        let mut s_m26_2 = s_m26_1.clone();
        add_cash(
            &mut s_m26_2,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            PieceState::Underground,
        );
        let mut s_dir = base_start.clone();
        add_cash(
            &mut s_dir,
            "havana",
            Faction::Directorio,
            Kind::Guerrilla,
            PieceState::Underground,
        );
        let mut s_syn = base_start.clone();
        add_cash(
            &mut s_syn,
            "havana",
            Faction::Syndicate,
            Kind::Guerrilla,
            PieceState::Underground,
        );
        add_cash(
            &mut s_syn,
            "las-villas",
            Faction::Syndicate,
            Kind::Guerrilla,
            PieceState::Underground,
        );

        // 1. Paid Rally -> Launder menu: ChoosingOperation, pay-ahead, ChoosingCash, 2nd Eligible, Syndicate.
        let mut g = s_m26_1.clone().game().unwrap();
        for a in ["rally", "paid-rally:sierra-maestra:place:1", "launder"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-rally-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_m26_1.clone().game().unwrap();
        for a in ["rally", "launder:rally:sierra-maestra"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-rally-pay-ahead-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_m26_2.clone().game().unwrap();
        for a in ["rally", "paid-rally:sierra-maestra:place:1", "launder"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-rally-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_dir.clone().game().unwrap();
        for a in [
            "terror",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "launder",
        ] {
            decide(&mut g, a);
        }
        let dir_rally_view = g.observe();
        assert_eq!(
            subtitle_note(&dir_rally_view).as_deref(),
            Some("26July recorded Operation Only (R 2.3.4)")
        );
        assert_launder_menu(
            "dir-2nd-rally-choose-op",
            &dir_rally_view,
            Expected {
                faction: Faction::Directorio,
                phase: LaunderPhase::ChoosingOperation,
                role: "2nd Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );

        let mut g = s_syn.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
            "paid-rally:camaguey-province:place:1",
            "launder",
        ] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "syn-rally-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::Syndicate,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );
        decide_first(&mut g, "launder:cash:");
        assert_launder_menu(
            "syn-rally-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::Syndicate,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );

        // 2. Attack -> Launder menu parity (ChoosingOperation, ChoosingCash, and noted).
        let mut g = s_m26_1.clone().game().unwrap();
        for a in ["attack", "attack:santiago", "launder"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-attack-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_m26_2.clone().game().unwrap();
        for a in ["attack", "attack:santiago", "launder"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-attack-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_dir.clone().game().unwrap();
        for a in ["pass", "directorio:attack", "attack:havana", "launder"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "dir-attack-with-note",
            &g.observe(),
            Expected {
                faction: Faction::Directorio,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );

        // 3. March -> Launder menu parity (ChoosingOperation, ChoosingCash, Directorio, Syndicate).
        let mut g = s_m26_1.clone().game().unwrap();
        for a in [
            "march",
            "march:origin:oriente",
            "march:destination:camaguey-province",
            "march:group:1:0",
            "launder",
        ] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-march-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_m26_2.clone().game().unwrap();
        for a in [
            "march",
            "march:origin:oriente",
            "march:destination:camaguey-province",
        ] {
            decide(&mut g, a);
        }
        decide_first(&mut g, "march:group:");
        decide(&mut g, "launder");
        assert_launder_menu(
            "m26-march-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_dir.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:march",
            "march:origin:havana",
            "march:destination:la-habana",
        ] {
            decide(&mut g, a);
        }
        decide_first(&mut g, "march:group:");
        decide(&mut g, "launder");
        assert_launder_menu(
            "dir-march-with-note",
            &g.observe(),
            Expected {
                faction: Faction::Directorio,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );

        let mut g = s_syn.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:march",
            "march:origin:havana",
            "march:destination:la-habana",
        ] {
            decide(&mut g, a);
        }
        decide_first(&mut g, "march:group:");
        decide(&mut g, "launder");
        assert_launder_menu(
            "syn-march-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::Syndicate,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: true,
            },
        );

        // 4. Other outer Operations controls while Launder governs: Terror, Construct,
        // Train, Garrison, Sweep, Assault.
        let mut g = s_m26_1.clone().game().unwrap();
        for a in ["terror", "launder:terror:santiago"] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "m26-terror-choose-op",
            &g.observe(),
            Expected {
                faction: Faction::M26,
                phase: LaunderPhase::ChoosingOperation,
                role: "1st Eligible",
                card: 17,
                resources: 14,
                note: false,
            },
        );

        let mut g = s_syn.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:construct",
            "launder:construct:havana",
        ] {
            decide(&mut g, a);
        }
        assert_launder_menu(
            "syn-construct-choose-cash",
            &g.observe(),
            Expected {
                faction: Faction::Syndicate,
                phase: LaunderPhase::ChoosingCash,
                role: "1st Eligible",
                card: 17,
                resources: 10,
                note: true,
            },
        );

        let mut s_gov = Start {
            current_card: 6,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        s_gov.resources[Faction::Government.index()] = 15;
        add_cash(
            &mut s_gov,
            "havana",
            Faction::Government,
            Kind::Troops,
            PieceState::Ordinary,
        );
        add_cash(
            &mut s_gov,
            "havana",
            Faction::Government,
            Kind::Police,
            PieceState::Ordinary,
        );
        for (label, route) in [
            (
                "gov-train-choose-cash",
                &["government:train", "train:select:las-villas", "launder"][..],
            ),
            (
                "gov-garrison-choose-cash",
                &["government:garrison", "launder"][..],
            ),
            (
                "gov-sweep-choose-cash",
                &["government:sweep", "sweep:dest:add:la-habana", "launder"][..],
            ),
            (
                "gov-assault-choose-cash",
                &["government:assault", "launder:assault:havana"][..],
            ),
        ] {
            let mut g = s_gov.clone().game().unwrap();
            for a in route {
                decide(&mut g, a);
            }
            assert_launder_menu(
                label,
                &g.observe(),
                Expected {
                    faction: Faction::Government,
                    phase: LaunderPhase::ChoosingCash,
                    role: "1st Eligible",
                    card: 6,
                    resources: 13,
                    note: false,
                },
            );
        }

        // 5. Non-Launder controls: ordinary Paid Rally (plus Special Activity, transfer, removal),
        // Laundered Free Limited Rally, and ordinary / Laundered Free Limited Attack and March.
        let mut g = s_m26_1.clone().game().unwrap();
        decide(&mut g, "rally");
        assert_eq!(
            panel_subtitle(&g.observe(), Faction::M26, false),
            "1 Resource per Rally space · 15 Resources left"
        );
        let mut g_sa = g.clone();
        for a in ["infiltrate", "infiltrate:santiago:replace"] {
            decide(&mut g_sa, a);
        }
        assert_eq!(
            panel_subtitle(&g_sa.observe(), Faction::M26, false),
            "Infiltrate used · 15 Resources left"
        );
        let mut g_tx = g.clone();
        for a in ["transfer", "ask:3:1"] {
            decide(&mut g_tx, a);
        }
        assert_eq!(
            panel_subtitle(&g_tx.observe(), Faction::M26, false),
            "Syndicate decides the Resource transfer"
        );
        let mut g_rem = g.clone();
        decide(&mut g_rem, "remove");
        assert_eq!(
            panel_subtitle(&g_rem.observe(), Faction::M26, false),
            "Choose a 26July piece to remove."
        );

        let mut g_syn_rem = s_syn.game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
            "remove",
        ] {
            decide(&mut g_syn_rem, a);
        }
        assert_eq!(
            panel_subtitle(&g_syn_rem.observe(), Faction::Syndicate, false),
            "Select a Syndicate piece on the map.\nChoose Done to return to Rally."
        );

        // Laundered Free Limited Rally, Attack, and March keep their own subtitles.
        decide(&mut g, "paid-rally:sierra-maestra:place:1");
        decide(&mut g, "launder");
        let mut g_free_rally = g.clone();
        decide(&mut g_free_rally, "rally");
        assert_eq!(
            panel_subtitle(&g_free_rally.observe(), Faction::M26, false),
            "Free Limited Rally · 0 Resources · 14 Resources left"
        );
        let mut g_free_attack = g.clone();
        decide(&mut g_free_attack, "attack");
        assert_eq!(
            panel_subtitle(&g_free_attack.observe(), Faction::M26, false),
            "1st Eligible on card 17 · 26July has 14 Resources"
        );
        let mut g_free_march = g;
        decide(&mut g_free_march, "march");
        assert_eq!(
            panel_subtitle(&g_free_march.observe(), Faction::M26, false),
            "1st Eligible on card 17 · 26July has 14 Resources"
        );

        // Ordinary Attack and March keep their 1-line executing_line subtitle.
        let mut g_ord_attack = s_m26_1.clone().game().unwrap();
        decide(&mut g_ord_attack, "attack");
        assert_eq!(
            panel_subtitle(&g_ord_attack.observe(), Faction::M26, false),
            "1st Eligible on card 17 · 26July has 15 Resources"
        );
        let mut g_ord_march = s_m26_1.game().unwrap();
        decide(&mut g_ord_march, "march");
        assert_eq!(
            panel_subtitle(&g_ord_march.observe(), Faction::M26, false),
            "1st Eligible on card 17 · 26July has 15 Resources"
        );
    }
}
