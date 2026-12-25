//! Action choices in the selected AC-B design, "Briefing tag" (#68, built in
//! #69): a fixed list of every option, a briefing tag beside the panel that opens on
//! hover or keyboard focus and stays pinned when clicked, a commit at the panel's foot
//! for the pinned option, and during Terror a BRIEFING ribbon that reopens the Terror
//! and Kidnap briefings.
//!
//! Layout authority (foundation 4): `art/atlas/atlas-action-choice.figcraft` owns the
//! structure, placement and sizes. The constants in [`fig`] are that file's 16:9 frame
//! coordinates (6144×3456, the 1920×1280 reference ×2.7), copied from its nodes, and
//! `atlas-action-choice.layout.json` records the same nodes for the native comparison.
//! Every drawn plate is an admitted FigCraft or VectorCraft export (`choice.sha256`);
//! the runtime only places them and the text.
//!
//! The game owns every fact. Pinning, focus and the ribbon are presentation state: they
//! change nothing in the match and are not saved. Only the commit submits a decision,
//! through the same checked seam as every other control.
use super::briefing::{self, Briefing};
use super::emblems::{self, Naming};
use super::highlights::Targeting;
use super::lettering::{self, Column, Italic};
use super::palette::{INK, PAPER, QUIET};
use super::popover::Popover;
use super::results::{self, LineKind, OnCommit};
use super::*;
use crate::game::manifesto::ManifestoOutcome;
use crate::{ActionChoice, Choice, EventProgress, Observation, Transfer, resources};
use bevy::text::{Justify, LetterSpacing, LineHeight};

/// Node coordinates in the FigCraft 16:9 frame, `art/atlas/atlas-action-choice.figcraft`.
/// EX-A's execution panel (`execution.rs`) shares the panel place, rows and tag.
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
    pub const LABEL_LINE: f32 = 54.;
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
    pub const TAB_H: f32 = 70.2;
    pub const TAB_GAP: f32 = 16.2;
    pub const TAB_TEXT: [f32; 2] = [29.7, 14.1];
    pub const TAB_SIZE: f32 = 35.1;
    /// The tabs, left to right: option, label, width.
    pub const TABS: [(&str, &str, f32); 2] = [
        ("terror:kidnap", "Kidnap", 170.4),
        ("terror", "Terror", 154.4),
    ];
    /// The BRIEFING ribbon, relative to the panel.
    pub const RIBBON: [f32; 4] = [1188., 0., 97.2, 302.4];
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
    /// The rule in the executing faction's colour, at the rows' left, beside the items.
    pub const LIST_RULE_W: f32 = 5.4;
    /// ON COMMIT's rule repeats one period of its authored dash: a 10.8-unit dash and
    /// an 8.1-unit gap, exported at 10 pixels per frame unit (CHOICE.md).
    pub const DASH_PERIOD: f32 = 18.9;
    pub const DASH_EXPORT: f32 = 10.;
    /// The gap from the last line above the rows to the first row (16 reference px).
    pub const ROWS_GAP: f32 = 43.2;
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
    /// The pinned option, such as "pass", or during Terror the pinned step, such as
    /// "end-terror" (#84): its tag stays open and the commit reads it.
    pub pinned: Option<String>,
    /// The human did not make the pin: the decision that opened the step drew its tag
    /// pinned.
    drawn: bool,
    /// The control that has keyboard focus, by its seat name.
    pub focus: Option<String>,
    /// The briefing tag is open from the BRIEFING ribbon during Terror.
    pub ribbon: bool,
    /// The ribbon's open tab: "terror" (the default) or "terror:kidnap".
    pub tab: Option<String>,
}
impl State {
    /// A decision committed: the pin and focus no longer apply. A step that the
    /// decision opened (Kidnap or the transfer) holds the panel, and its tag opens
    /// pinned (EX-A). Removal mode's tag stays closed until its row is hovered or
    /// pinned: the pieces it removes are on the map's east, which the tag covers.
    pub fn decided(&mut self, view: &Observation) {
        self.pinned = super::execution::held(view)
            .filter(|step| *step != crate::game::actions::REMOVE)
            .map(str::to_owned);
        self.drawn = self.pinned.is_some();
        self.focus = None;
    }
    /// An agent's decision committed: what the human pinned and focused stays (#197,
    /// correction 2), a step of the agent's too. A tag that only its open step kept pinned
    /// goes with the step.
    pub fn agent_decided(&mut self, after: &Observation) {
        if self.drawn && self.pinned.as_deref() != super::execution::held(after) {
            self.pinned = None;
        }
    }
    fn tab(&self) -> &str {
        self.tab.as_deref().unwrap_or("terror")
    }
    /// Closes the ribbon's tag and, during Terror, the pinned step's tag. A space
    /// popover opened on the map wins over either tag (owner's clash rule, #58,
    /// extended to step tags in #83's selection); the tag reopens from the ribbon or
    /// from its step's row. Only called during Terror.
    pub fn close(&mut self) {
        self.ribbon = false;
        self.pinned = None;
    }
}

/// Names a drawn part by its node name in `atlas-action-choice.figcraft`, so the seat
/// can compare native placement with the layout record.
#[derive(Component)]
pub(super) struct Part(pub String);

/// The briefing tag's and the active row's entities, redrawn by [`draw`].
#[derive(Component)]
pub(super) struct Tag;

/// What the briefing tag shows, as the development seat reads it.
#[derive(Component, Clone, Debug, serde::Serialize, PartialEq)]
pub(super) struct Shown {
    #[serde(flatten)]
    pub briefing: Briefing,
    pub pinned: bool,
    /// The tabs shown during Terror, empty at the action choice.
    pub tabs: Vec<String>,
}

/// How the panel lists one option: its label, and its value or status pill.
fn listing(action: &str) -> (&'static str, Option<&'static str>) {
    match action {
        "pass" => ("Pass", None),
        "event:unshaded" => ("Event · unshaded", None),
        "event:shaded" => ("Event · shaded", None),
        "rally" => ("Rally · Operation", None),
        "rally:infiltrate" => ("Infiltrate · with Rally", Some("DURING RALLY")),
        "march" => ("March · Operation", None),
        "march:infiltrate" => ("Infiltrate · with March", Some("DURING MARCH")),
        "attack" => ("Attack · Operation", None),
        "attack:ambush" => ("Ambush · with Attack", Some("DURING ATTACK")),
        "terror" => ("Terror · Operation", None),
        "terror:kidnap" => (
            "Kidnap · with Terror",
            Some("OFFERED ONCE TERROR IS CHOSEN"),
        ),
        _ => ("", None),
    }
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
                "rally" if view.current_card == 17 => "Choose Rally".into(),
                "march" => "Choose March".into(),
                "event:shaded" => "Choose shaded Event".into(),
                "event:unshaded" => "Choose unshaded Event".into(),
                crate::game::MANIFESTO_EVENT => "Choose Event".into(),
                act if act.starts_with("march:undo:")
                    || act.starts_with("garrison:undo:")
                    || act.starts_with("sweep:undo:") =>
                {
                    "Remove plan".into()
                }
                act if crate::game::cash_transfer::is_transfer(act) => "Transfer the Cash".into(),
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
            let label = if c.part(crate::Gist::NoGuerrilla).is_some() {
                "No Guerrilla on the map".into()
            } else if c.action() == "end-construct" && view.construct_paid.is_empty() {
                "Pay for one space first".into()
            } else if c.action() == "profit:commit" {
                match view.profit.as_ref().and_then(|profit| profit.side) {
                    Some(crate::ProfitSide::Close) => "Choose a +3 tag on the map first".into(),
                    _ => "Choose a holder on the map first".into(),
                }
            } else if c.action() == crate::game::muscle::COMMIT {
                match &view.muscle {
                    Some(muscle) if muscle.from.is_empty() => {
                        "Choose cubes on the map first".into()
                    }
                    _ => "Choose other cubes first".into(),
                }
            } else if c.action() == crate::game::bribe::COMMIT {
                "Choose a second piece first".into()
            } else if c.action() == crate::game::fangio_shaded::COMMIT {
                if view
                    .fangio_shaded
                    .as_ref()
                    .is_some_and(|f| !f.obsolete.is_empty())
                {
                    "Replace or remove obsolete selection".into()
                } else {
                    match view.fangio_shaded.as_ref().map(|f| f.max_effects) {
                        Some(1) => "Choose a Casino space first".into(),
                        _ => "Choose 2 Casino spaces first".into(),
                    }
                }
            } else if c.action() == "profit" {
                "Profit is unavailable now".into()
            } else if let Some(activity) = crate::game::special_activities::SPECIAL_ACTIVITIES
                .iter()
                .find(|a| a.open == Some(c.action()))
            {
                c.remedies
                    .first()
                    .cloned()
                    .unwrap_or_else(|| format!("{} is unavailable", activity.name))
            } else if crate::game::special_activities::SPECIAL_ACTIVITIES
                .iter()
                .any(|a| a.open.is_some() && a.menu == c.action())
                && !c.remedies.is_empty()
            {
                "Choose an Operation first".into()
            } else if view.march.is_some() {
                c.remedies.first().cloned().unwrap_or_else(|| c.label.clone())
            } else if view.garrison.is_some() {
                if matches!(
                    c.action(),
                    crate::game::garrison::COMMIT_MOVES | crate::game::actions::REMOVE
                ) {
                    c.remedies
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "Not enough Resources".into())
                } else {
                    "Inspection only".into()
                }
            } else if view.sweep.is_some() {
                if c.action() == crate::game::sweep::COMMIT {
                    if view.sweep.as_ref().is_some_and(|s| s.destinations.is_empty()) {
                        "Select a space first".into()
                    } else {
                        c.remedies
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "Not enough Resources".into())
                    }
                } else if c.action() == crate::game::actions::REMOVE {
                    c.remedies
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "Not enough Resources".into())
                } else {
                    "Inspection only".into()
                }
            } else if view.current_card >= 18
                || view.directorio_terror.is_some()
                || view.train.is_some()
                || (view.current_card == 17
                    && !view.eligibility.directorio_handoff()
                    && view.owner != Faction::M26)
            {
                "Inspection only".into()
            } else if view.eligibility.directorio_handoff() {
                format!("{} is outside this task", c.label)
            } else if c.action() == "attack:ambush" {
                "Select an Attack space first".into()
            } else if c.action() == "rally:infiltrate" {
                "Choose Rally first".into()
            } else if c.action() == "march:infiltrate" {
                "Choose March first".into()
            } else if c.action() == "terror:kidnap" {
                "Kidnap is offered once Terror is chosen".into()
            } else {
                let (name, _) = listing(c.action());
                format!("{} is not in this task", name.split(" · ").next().unwrap_or(name))
            };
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
        None if view.current_card == 18 && !view.pact_plays_on => Commit {
            label: "This build stops here".into(),
            action: Action::Unsupported(format!(
                "{} is 1st Eligible on card 18. This build stops at that decision.",
                view.eligibility.first.name()
            )),
            name: "choice-commit".into(),
            enabled: false,
        },
        None => Commit {
            label: if view.current_card >= 18 || view.eligibility.directorio_handoff() {
                "Click an option to inspect it"
            } else {
                "Click an option to choose it"
            }
            .into(),
            action: Action::Unsupported(
                if view.current_card >= 18 || view.eligibility.directorio_handoff() {
                    "Hover or focus an option for its briefing. Click or press Enter to pin it."
                } else {
                    "Pin an option first: click it, or focus it with Tab and press Enter. Its briefing stays open and this button commits it."
                }
                .into(),
            ),
            name: "choice-commit".into(),
            enabled: false,
        },
    }
}

/// The panel's rows: every offered choice that is not a place. A choice that acts on
/// a map space is chosen on the map and nowhere else (foundation 2, #169), so the
/// panel lists none. A faction may transfer its own Cash while another decides (R 4.5.2),
/// so on card 17 the panel also lists the transfers of each faction the human plays
/// (#560), even while a Resource request waits for its giver; an agent's are listed only
/// while its faction decides, as its other options are.
fn panel_options<'a>(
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
        if crate::game::cash_transfer::is_transfer(choice.action()) {
            return !modal
                && (played[choice.owner.index()]
                    || (choice.owner == view.owner && view.transfer.is_none()));
        }
        choice.site.is_none()
            && view.transfer.is_none()
            && (view.removal.is_none()
                || matches!(
                    choice.action(),
                    crate::game::actions::DONE_REMOVAL | crate::game::actions::CASH_TRANSFER
                ))
            && !unselected_tag(choice)
    })
}

/// Once the giver's modal is set aside, the human requester can use an offered withdrawal.
fn pending_withdrawal<'a>(view: &'a Observation, ui: &Interface) -> Option<&'a Choice> {
    let paid_rally = view
        .paid_rally
        .as_ref()
        .is_some_and(|rally| rally.payment_open() && view.executing == Some(rally.faction));
    if !matches!(view.transfer, Some(Transfer::Authorizing { .. }))
        || !(paid_rally
            || matches!(
                view.executing,
                Some(Faction::Syndicate | Faction::Directorio)
            ))
        || super::transfer::shown(view.transfer.as_ref(), view.owner, ui)
    {
        return None;
    }
    view.choices.iter().find(|choice| {
        choice.owner != view.owner && Some(choice.owner) == view.executing && ui.can_confirm(choice)
    })
}

/// Whether Fangio's unshaded Event is open: its City is chosen on the map.
fn fangio_unshaded_open(view: &Observation) -> bool {
    view.fangio
        .as_ref()
        .is_some_and(|event| event.is_open() && event.text == crate::EventText::Unshaded)
}

/// Reading text replacing `fangio-map-line`'s imperative prompt while an agent holds
/// Government during unshaded or shaded Fangio (matching [`super::execution::MAP_LINE_READING`]).
const FANGIO_UNSHADED_READING: &str = "Cities are on the map; click one to preview.";
const FANGIO_SHADED_READING: &str = "Casino spaces are on the map; click one to inspect.";

fn launder_reading_line(operation: &str, owner: Faction) -> String {
    MAP_LINE
        .lines(
            &format!(
                "{operation} payments closed · {} decides Launder (R 2.3.6).",
                owner.name()
            ),
            &[false; 4],
        )
        .join("\n")
}

fn panel_line_content(view: &Observation, agent: bool, line: &PanelLine) -> String {
    if !agent {
        return line.words.clone();
    }
    // An instruction that opens with the map line, such as Assault's or Construct's, with
    // any Special Activity sentence after it, reads to a seat as the reading line followed
    // by the same sentence.
    if let Some(rest) = line
        .words
        .replace('\n', " ")
        .strip_prefix(super::execution::MAP_LINE)
    {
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
    match line.name.as_str() {
        "rally-launder-line" => return launder_reading_line("Rally", view.owner),
        "construct-launder-line" => return launder_reading_line("Construct", view.owner),
        "free-rally-map-line" => {
            return MAP_LINE
                .lines(
                    "Qualifying Base spaces are on the map; click one to inspect.",
                    &[false; 4],
                )
                .join("\n");
        }
        _ => {}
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

/// Government's committed Fangio Event (shaded or unshaded) as context notes retained
/// for Directorio's 2nd Eligible decision and card 21's ended panel (#359 Exception 1).
pub(super) fn fangio_context_notes(view: &Observation) -> Vec<(String, String)> {
    if let Some(fangio) = view.fangio_shaded.as_ref().filter(|e| e.committed) {
        return if fangio.record.is_empty() {
            vec![(
                "fangio-record".into(),
                "Government · Fangio · no Casino space could resolve (R 5.1.3).".into(),
            )]
        } else {
            fangio
                .record
                .iter()
                .enumerate()
                .map(|(i, line)| {
                    let name = if i == 0 {
                        "fangio-record".to_owned()
                    } else {
                        format!("fangio-record:{}", i + 1)
                    };
                    (name, format!("Government · Fangio · {line}"))
                })
                .collect()
        };
    }
    fangio_record(view).unwrap_or_default()
}

/// The committed shift of Fangio's unshaded Event and its authority-recorded standing
/// changes, as Directorio's handoff panel states them.
fn fangio_record(view: &Observation) -> Option<Vec<(String, String)>> {
    let shift = view.fangio.as_ref()?.shift.as_ref()?;
    let space = view.spaces.iter().find(|s| s.id == shift.space)?;
    let mut lines = vec![(
        "fangio-record".into(),
        if shift.from != shift.to {
            format!(
                "Government · Fangio · {} · {} → {}",
                space.name,
                crate::support_level(shift.from),
                crate::support_level(shift.to)
            )
        } else {
            format!(
                "Government · Fangio · {} · already {} (no shift)",
                space.name,
                crate::support_level(shift.from)
            )
        },
    )];
    if shift.standings.is_empty() {
        lines.push(("fangio-standing:none".into(), "Standings unchanged.".into()));
    } else {
        for standing in &shift.standings {
            let slug = match standing.faction {
                Faction::Government => "government",
                Faction::M26 => "26july",
                Faction::Directorio => "directorio",
                Faction::Syndicate => "syndicate",
            };
            lines.push((
                format!("fangio-standing:{slug}"),
                format!(
                    "{} {} → {} (margin {} → {})",
                    standing.faction.name(),
                    standing.score_from,
                    standing.score_to,
                    standing.margin_from,
                    standing.margin_to
                ),
            ));
        }
    }
    Some(lines)
}

/// Whether The Twelve's shaded Event is open: its spaces are chosen on the map.
fn twelve_open(view: &Observation) -> bool {
    view.the_twelve
        .as_ref()
        .is_some_and(|event| event.removal.is_none())
}

/// Whether the open Event has a space to act on: some Guerrilla is on the map.
fn has_twelve_target(view: &Observation) -> bool {
    view.the_twelve
        .as_ref()
        .is_some_and(|event| !event.targets.is_empty())
}

/// The committed return of The Twelve, as the panel's record states it.
fn twelve_record(view: &Observation) -> Option<String> {
    let removal = view.the_twelve.as_ref()?.removal.as_ref()?;
    let Some(space) = &removal.space else {
        return Some("26July · The Twelve · no Guerrilla on the map · none returned".into());
    };
    let space = view.spaces.iter().find(|s| &s.id == space)?;
    let groups: Vec<String> = removal
        .pieces
        .iter()
        .map(|g| {
            let face = if g.state == crate::State::Active {
                "Active"
            } else {
                "Underground"
            };
            format!("{} {} {face}", g.count, g.faction.name())
        })
        .collect();
    let groups = match groups.as_slice() {
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
        [] => "no Guerrillas".into(),
    };
    Some(format!(
        "26July · The Twelve · {} · {groups} to Available",
        space.name
    ))
}

/// The paid Rally the panel presents: any but 26July's finished Rally on card 17, whose
/// handoff the card's Sequence of Play presents as after an ended Terror (#522).
pub(super) fn shown_rally(view: &Observation) -> Option<&crate::PaidRally> {
    view.paid_rally
        .as_ref()
        .filter(|rally| view.current_card != 17 || rally.payment_open() || rally.launder_pending)
}

/// Active Attack, March or Directorio Terror, Event execution, card 18+, and card 17
/// decisions after 26July's opening use rows without section headings. Directorio's
/// Kidnap handoff keeps the menu sections until it starts an action.
/// During Assault the rows follow the map line and the record of paid spaces (#169).
fn card_17_compact_rows(view: &Observation) -> bool {
    view.current_card == 17
        && (view.cash_ask.is_some()
            || view.attack.is_some()
            || view.march.is_some()
            || view.directorio_terror.is_some()
            || view.train.is_some()
            || view.garrison.is_some()
            || view.sweep.is_some()
            || (!view.eligibility.directorio_handoff()
                && (view.owner != Faction::M26
                    || view.event.as_ref().is_some_and(EventProgress::pending))))
}

/// Whether hovering or focusing a panel option reads [`briefing::content`]
/// rather than the Terror execution panel's step tag.
pub(super) fn uses_briefing_tag(view: &Observation) -> bool {
    matches!(view.current_card, 18 | 22)
        || (view.current_card == 17
            && !view.card_complete()
            && !(view.action == ActionChoice::Terror && !view.finished))
        || view.action == ActionChoice::Open
        || view.eligibility.directorio_handoff()
        || view.event.as_ref().is_some_and(EventProgress::pending)
}

/// The lines of a label too long for one: a plan's groups, or the holder, space and
/// receiver of a Cash transfer.
fn wrapped_label(choice: &Choice) -> Option<Vec<String>> {
    (choice.action().starts_with("march:undo:")
        || choice.action().starts_with("garrison:undo:")
        || choice.action().starts_with("sweep:undo:")
        || (choice.supported && crate::game::cash_transfer::is_transfer(choice.action())))
    .then(|| {
        Column {
            size: fig::LABEL_SIZE,
            width: fig::ROW_W - 2. * fig::LABEL[0],
            naming: Naming::Names,
        }
        .lines_in(lettering::Face::Bold, &choice.label, &[false; 4])
    })
}

fn row_height(lines: Option<&[String]>) -> f32 {
    fig::ROW_H + lines.map_or(0, |lines| lines.len().saturating_sub(1)) as f32 * fig::LABEL_LINE
}

pub(super) fn panel_rows<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> impl Iterator<Item = (&'a Choice, f32)> + use<'a> {
    let tops = if view.current_card == 18
        || view.manifesto.is_some()
        || view.the_twelve.is_some()
        || view.fangio_shaded.is_some()
        || view.fangio.is_some()
        || (view.current_card == 22 && view.paid_rally.is_some())
        || (view.current_card == 17 && shown_rally(view).is_some())
        || view.event.as_ref().is_some_and(EventProgress::pending)
        || card_17_compact_rows(view)
    {
        let within_section_pitch = fig::ROWS[2] - fig::ROWS[1];
        let first = record_rows_top(view).unwrap_or(fig::ROWS[0]);
        std::array::from_fn(|i| first + i as f32 * within_section_pitch)
    } else {
        fig::ROWS
    };
    // The Manifesto has a single Event. Leave the second Event slot empty so
    // the Operations still begin at their authored position.
    let tops = tops.into_iter().enumerate().filter_map(|(i, top)| {
        (view.current_card != 19 || view.manifesto.is_some() || i != 2).then_some(top)
    });
    // The pending withdrawal stands on the first row.
    let tops = tops.skip(usize::from(pending_withdrawal(view, ui).is_some()));
    panel_options(view, ui)
        .zip(tops)
        .scan(0., |down, (choice, top)| {
            let top = top + *down;
            *down += row_height(wrapped_label(choice).as_deref()) - fig::ROW_H;
            Some((choice, top))
        })
}

/// The drawn row of `option` (frame units: left, top, width, height), or None when the
/// panel lists none for it.
fn option_row(view: &Observation, ui: &Interface, option: &str) -> Option<[f32; 4]> {
    panel_rows(view, ui)
        .find(|(choice, _)| choice.action() == option)
        .map(|(choice, top)| {
            let height = row_height(wrapped_label(choice).as_deref());
            [fig::ROW_X, top, fig::ROW_W, height]
        })
}

/// The bottom of the panel's last option row (frame units), the pending withdrawal's
/// included, or None when it draws none.
fn last_row_bottom(view: &Observation, ui: &Interface) -> Option<f32> {
    let withdrawal =
        pending_withdrawal(view, ui).map(|_| record_rows_top(view).unwrap_or(fig::ROWS[0]));
    panel_rows(view, ui)
        .map(|(choice, top)| top + row_height(wrapped_label(choice).as_deref()))
        .chain(withdrawal.map(|top| top + fig::ROW_H))
        .reduce(f32::max)
}

/// The top of the panel's first option row (frame units), the pending withdrawal's
/// included, or None when it draws none.
#[cfg(test)]
pub(super) fn first_row_top(view: &Observation, ui: &Interface) -> Option<f32> {
    let withdrawal =
        pending_withdrawal(view, ui).map(|_| record_rows_top(view).unwrap_or(fig::ROWS[0]));
    let rows = panel_rows(view, ui).map(|(_, top)| top);
    rows.chain(withdrawal).reduce(f32::min)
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
    /// The bottom of its last option row, or `None` when it draws none.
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

/// Whether the panel shows Assault's own steps: Government executes it, and neither
/// a Resource transfer nor removal mode holds the panel.
fn assault_open(view: &Observation) -> bool {
    view.government_assaults() && view.transfer.is_none() && view.removal.is_none()
}

/// A line the decision panel draws above its rows: a map instruction, a line of the
/// committed record, a result or a note. Its kind is set where it is built (#357).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PanelLine {
    /// The part's name, for example `assault-map-line` or `manifesto-record:26july`.
    pub name: String,
    pub kind: LineKind,
    /// The words; a record's are broken into the lines they draw ([`RECORD`]), a list
    /// item's into those of its column ([`list_item`]) and a note's into [`NOTE`]'s.
    pub words: String,
    /// The line's top in the FigCraft frame.
    pub top: f32,
}

/// A result list in D · Ruled headings: the heading's top, then the items, each a
/// line of the list's kind holding one of the authority's items.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PanelList {
    pub kind: LineKind,
    pub top: f32,
    pub items: Vec<PanelLine>,
    /// Each item as the authority words it, before it is broken into lines.
    pub said: Vec<String>,
    /// The factions each item's column mentioned before it, in its lists' order, so
    /// that a faction's first mention keeps its name and later ones are emblems (#60).
    pub before: Vec<[bool; 4]>,
    /// For an ON COMMIT list, the id of the offered commit whose list it is.
    pub commit: Option<String>,
}

impl PanelList {
    /// The top of the first item and the bottom of the last.
    fn items_span(&self) -> (f32, f32) {
        let first = self.top + fig::LIST_ITEMS;
        let lines: usize = self.items.iter().map(|i| i.words.lines().count()).sum();
        (first, first + fig::ASSAULT_RECORD[1] * lines as f32)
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
            lists: vec![],
            bottom: Some(bottom),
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
    pub(super) fn done(&mut self, items: impl IntoIterator<Item = (String, String)>) {
        self.list(LineKind::DoneResult, None, items);
    }

    /// Adds an offered commit's ON COMMIT list under the column ([`OnCommit`]), its
    /// items named `<part>:1`, `<part>:2`, …. An empty list draws nothing.
    pub(super) fn on_commit(&mut self, part: &str, list: OnCommit) {
        let lines: Vec<(LineKind, String)> = list.lines().collect();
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
        items: impl IntoIterator<Item = (String, String)>,
    ) {
        let bottom = self
            .bottom
            .expect("Lists are drawn in a column of D's lists");
        // The column's lists are read together: a faction named in an earlier item
        // is an emblem here (#60).
        let mut seen = [false; 4];
        for said in self.lists.iter().flat_map(|l| &l.said) {
            emblems::segments_after(said, Naming::FirstMention, false, &mut seen);
        }
        let mut list = PanelList {
            kind,
            top: bottom + fig::LIST_GAP,
            items: vec![],
            said: vec![],
            before: vec![],
            commit,
        };
        let (mut top, _) = list.items_span();
        for (name, said) in items {
            let words = list_item(kind).lines(&said, &seen).join("\n");
            list.before.push(seen);
            emblems::segments_after(&said, Naming::FirstMention, false, &mut seen);
            list.said.push(said);
            let lines = words.lines().count();
            list.items.push(PanelLine {
                name,
                kind,
                words,
                top,
            });
            top += fig::ASSAULT_RECORD[1] * lines as f32;
        }
        if !list.items.is_empty() {
            self.bottom = Some(list.items_span().1);
            self.lists.push(list);
        }
    }

    /// Every line, the lists' items included, in the order drawn.
    #[cfg(test)]
    fn all_lines(&self) -> impl Iterator<Item = &PanelLine> {
        self.lines
            .iter()
            .chain(self.lists.iter().flat_map(|l| &l.items))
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

/// Government's or Syndicate's Special Activities offered now inside the open Operation, in
/// the words its instructions use (CODING_STANDARDS.md, "Special Activity instruction
/// parity"), from [`crate::game::special_activities::SPECIAL_ACTIVITIES`]: "Transport",
/// "Transport or Air Strike", and with three "A, B or C".
fn open_special_activities(view: &Observation) -> Option<String> {
    let names: Vec<&str> = crate::game::special_activities::SPECIAL_ACTIVITIES
        .iter()
        .filter(|activity| {
            activity.open.is_some_and(|open| {
                view.choices
                    .iter()
                    .any(|c| c.action() == open && c.supported)
            })
        })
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
    let mut text = PanelText::instructed(
        "assault-map-line",
        also_special_activities(view, super::execution::MAP_LINE.into()),
    );
    text.done(
        assault_done_items(view)
            .into_iter()
            .chain(special_activity_done_item(view)),
    );
    text
}

pub(super) fn manifesto_record_words(view: &Observation, outcome: &ManifestoOutcome) -> String {
    let faction = outcome.faction();
    match outcome {
        ManifestoOutcome::Placed(placement) => {
            let space = view
                .spaces
                .iter()
                .find(|space| space.id == placement.space)
                .expect("A committed placement has a space");
            format!(
                "{} · {} · {}",
                faction.name(),
                placement.piece_description(),
                space.name
            )
        }
        ManifestoOutcome::Declined(_) => format!("{} · declined placement", faction.name()),
    }
}

/// The Twelve's line when no Guerrilla is on the map: nothing changes, so it is a rule
/// note (#359's inventory).
const TWELVE_NONE: &str =
    "No Guerrilla is on the map, so the Event removes none (local policy, #301; R 5.1.3).";

/// The lines above the action rows, all drawn as D's lists (#357, #358, #360): the
/// instruction, then DONE, then ON COMMIT, then the rule notes. The Twelve's and the
/// Manifesto's records, shown while the next faction decides, record 26July's ended
/// Event, not this decision's action, so they are rule notes (#359's Exception 1).
pub(super) fn panel_lines(view: &Observation) -> PanelText {
    if view.cash_ask.is_some() {
        let mut text = PanelText::uninstructed();
        text.notes(std::iter::once((
            "cash-ask-note".into(),
            "Each other faction holding Cash is asked once, before card 17 settles (local policy; R 4.5.2).".into(),
        )));
        return text;
    }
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
    if let Some(garrison) = &view.garrison
        && view.removal.is_none()
        && view.transfer.is_none()
    {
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
                    if garrison.moves.is_empty() {
                        "Click a space with Government cubes to plan a move, or pay now to move 0 cubes."
                            .into()
                    } else {
                        "Plan more cube moves on the map, remove a plan, or commit & pay.".into()
                    }
                } else if view.choices.iter().any(|c| {
                    c.action() == crate::game::garrison::COMMIT_MOVES
                        && c.remedies
                            .iter()
                            .any(|r| r == "Request a Resource transfer")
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
                    let to =
                        space_name(Some(plan.destination.as_str())).unwrap_or(&plan.destination);
                    format!(
                        "Choose Troops and Police to move from {from} to {to}, then plan or cancel."
                    )
                }
                None => "Choose Troops and Police to move, then plan or cancel.".into(),
            },
            GarrisonPhaseView::Activating => {
                "Choose an Economic Center on the map to Activate Underground Guerrillas.".into()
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
            GarrisonPhaseView::AssaultDone => match open_special_activities(view) {
                Some(activity) => format!(
                    "Free Assault complete. Use {activity}, or Finish Garrison to record Government's action."
                ),
                None => {
                    "Free Assault complete. Finish Garrison to record Government's action.".into()
                }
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
        text.done(
            garrison_done_items(view, garrison)
                .into_iter()
                .chain(special_activity_done_item(view)),
        );
        return text;
    }
    if let Some(sweep) = &view.sweep
        && view.removal.is_none()
        && view.transfer.is_none()
    {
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
                if sweep.destinations.is_empty() {
                    "Click a City or Province on the map to select a Sweep destination.".into()
                } else if view
                    .choices
                    .iter()
                    .any(|c| c.action() == crate::game::sweep::COMMIT && c.supported)
                {
                    let can_add_more = view.choices.iter().any(|c| {
                        c.action().starts_with(crate::game::sweep::DEST_ADD_PREFIX) && c.supported
                    });
                    if can_add_more {
                        "Select more spaces or move adjacent Troops on the map, or commit & pay."
                            .into()
                    } else {
                        "Move adjacent Troops on the map, or commit & pay.".into()
                    }
                } else if view.choices.iter().any(|c| {
                    c.action() == crate::game::sweep::COMMIT
                        && c.remedies
                            .iter()
                            .any(|r| r == "Request a Resource transfer")
                }) {
                    match (multi_dest, back_open) {
                        (true, true) => {
                            "Request a Resource transfer, remove a destination, or go back.".into()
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
                    let to =
                        space_name(Some(plan.destination.as_str())).unwrap_or(&plan.destination);
                    format!("Choose Troops to move from {from} to {to}, then plan or cancel.")
                }
                None => "Choose Troops to move, then plan or cancel.".into(),
            },
            SweepPhaseView::Activating => {
                "Choose a selected space on the map to Activate Underground Guerrillas.".into()
            }
            SweepPhaseView::Done => match open_special_activities(view) {
                Some(activity) => format!(
                    "Sweep complete. Use {activity}, or Finish Sweep to record Government's action."
                ),
                None => "Sweep complete. Finish Sweep to record Government's action.".into(),
            },
        };
        let instructions = if sweep.phase == SweepPhaseView::Done {
            instructions
        } else {
            also_special_activities(view, instructions)
        };
        let mut text = PanelText::instructed("sweep-map-line", instructions);
        text.done(
            sweep_done_items(view, sweep)
                .into_iter()
                .chain(special_activity_done_item(view)),
        );
        return text;
    }
    if let Some(train) = &view.train
        && view.removal.is_none()
        && view.transfer.is_none()
    {
        use crate::TrainPhaseView;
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
                Some(name) => format!(
                    "Choose Troops and Police to place in {name} (up to 4 Available cubes), then confirm or cancel."
                ),
                None => "Choose Troops and Police to place (up to 4 Available cubes), then confirm or cancel.".into(),
            },
            TrainPhaseView::ChoosingBaseSpace => {
                "Choose a paid Train space on the map to replace 2 cubes with 1 Government Base."
                    .into()
            }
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
            TrainPhaseView::ChoosingCivicSpace => {
                "Choose a paid Train space on the map for Civic Action (4 Resources per step)."
                    .into()
            }
            TrainPhaseView::CivicActionActive => {
                let where_phrase = space_name(train.civic_action.as_ref().map(|c| c.space.as_str()))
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
                        && c.remedies
                            .iter()
                            .any(|r| r == "Request a Resource transfer")
                }) {
                    format!(
                        "Request a Resource transfer for another Civic Action step in {where_phrase}, or Finish Train."
                    )
                } else {
                    format!(
                        "Civic Action complete in {where_phrase}. Finish Train to record Government's action."
                    )
                }
            }
            TrainPhaseView::FollowUpDone => {
                if let Some(activity) = open_special_activities(view) {
                    format!(
                        "Follow-up complete. Use {activity}, or Finish Train to record Government's action."
                    )
                } else {
                    "Follow-up complete. Finish Train to record Government's action.".into()
                }
            }
            TrainPhaseView::SelectingSpace
                if view
                    .choices
                    .iter()
                    .any(|c| c.supported && c.space().is_some()) =>
            {
                super::execution::MAP_LINE.into()
            }
            TrainPhaseView::SelectingSpace if !train.paid.is_empty() => {
                "Choose a follow-up in one paid space, or Finish Train.".into()
            }
            TrainPhaseView::SelectingSpace
                if view.choices.iter().any(|c| {
                    c.space().is_some()
                        && c.remedies
                            .iter()
                            .any(|remedy| remedy == "Request a Resource transfer")
                }) =>
            {
                "Request a Resource transfer to fund Train.".into()
            }
            TrainPhaseView::SelectingSpace => {
                "Pay for a Train space on the map before finishing.".into()
            }
        };
        let instructions = if train.phase == TrainPhaseView::FollowUpDone {
            instructions
        } else {
            also_special_activities(view, instructions)
        };
        let mut text = PanelText::instructed("train-map-line", instructions);
        text.done(
            train_done_items(view, train)
                .into_iter()
                .chain(special_activity_done_item(view)),
        );
        return text;
    }
    if let Some(resolved) = &view.directorio_terror
        && view.removal.is_none()
        && view.transfer.is_none()
    {
        use crate::game::TerrorPhase;
        let instructions = match view.directorio_terror_phase {
            Some(TerrorPhase::AssassinateSpace) => "Choose an Assassinate space on the map.",
            Some(TerrorPhase::AssassinateTarget) => "Choose one enemy piece to remove or close.",
            Some(TerrorPhase::CashOwner) => {
                "Transfer the target's Cash or remove it for Directorio."
            }
            Some(TerrorPhase::Commandeer) => {
                "Choose a Directorio Guerrilla to hold the removed Cash."
            }
            _ if view.owed_terror.is_some() => "Resolve the Terror that Assassinate owes.",
            _ if view
                .choices
                .iter()
                .any(|c| c.supported && c.space().is_some()) =>
            {
                super::execution::MAP_LINE
            }
            _ if view
                .choices
                .iter()
                .any(|c| c.supported && c.action() == "directorio:terror:finish") =>
            {
                "Finish Terror to record Directorio's action."
            }
            _ if view.choices.iter().any(|c| {
                c.space().is_some()
                    && c.remedies
                        .iter()
                        .any(|remedy| remedy == "Request a Resource transfer")
            }) =>
            {
                "Request a Resource transfer to fund Terror."
            }
            _ => "Resolve a Terror space before finishing.",
        };
        let mut text = PanelText::instructed("directorio-terror-map-line", instructions.into());
        text.done(resolved.iter().filter_map(|step| {
            let space = view.spaces.iter().find(|space| space.id == step.space)?;
            Some((
                format!("directorio-terror-done:{}", space.id),
                format!(
                    "Terror in {} · paid {} · 1 Guerrilla Activated",
                    space.name,
                    resources(step.paid)
                ),
            ))
        }));
        if let Some(outcome) = &view.assassination {
            text.done([("assassinate-done".into(), outcome.effect())]);
            if let Some(cash) = outcome.cash_effect() {
                text.done([("assassinate-cash-done".into(), cash)]);
            }
        }
        return text;
    }
    if let Some(march) = &view.march
        && view.removal.is_none()
        && view.transfer.is_none()
    {
        return PanelText::instructed("march instruction", march.instruction().into());
    }
    if let Some(attack) = view.attack {
        let site = attack.site();
        let space = site.map_or("", crate::AttackSite::name);
        let instruction = match attack {
            crate::Attack::Selecting { .. } => {
                "Choose an Attack space on the map. Pay 1 Resource per space.".into()
            }
            crate::Attack::Paid(_)
                if view
                    .choices
                    .iter()
                    .any(|c| c.action() == "attack:ambush" && c.supported) =>
            {
                format!("{space} is paid. Roll for Attack or choose Ambush.")
            }
            crate::Attack::Paid(_) => format!("{space} is paid. Roll for Attack."),
            crate::Attack::Resolved {
                face,
                strength,
                remaining,
                ..
            } => {
                if let Some(die) = face
                    && die > strength
                {
                    format!("Attack rolled {die} and failed. Finish the Operation.")
                } else {
                    match remaining {
                        2 => format!("Choose two Government cubes to remove in {space}."),
                        1 if site == Some(crate::AttackSite::CamagueyProvince) => {
                            format!("Remove the 26July Guerrilla in {space}.")
                        }
                        1 => format!("Remove the remaining Government cube in {space}."),
                        _ => "Removals are complete. Finish Attack.".into(),
                    }
                }
            }
        };
        return PanelText::instructed("attack instruction", instruction);
    }
    // Syndicate executes its own Rally on card 17 (#556), or a Construct that follows
    // another faction's recorded Rally, which keeps its own lines below. Profit mode
    // pauses either one.
    let profit_mode = view.profit.as_ref().is_some_and(|profit| profit.mode);
    if let Some(muscle) = view.muscle.as_ref().filter(|muscle| muscle.mode) {
        return muscle_lines(view, muscle);
    }
    if let Some(bribe) = view.bribe.as_ref().filter(|bribe| bribe.mode) {
        return bribe_lines(view, bribe);
    }
    if let Some(rally) = shown_rally(view)
        && (view.executing != Some(Faction::Syndicate) || rally.faction == Faction::Syndicate)
        && !view.construct_launder_pending
        && !profit_mode
    {
        if view.current_card == 22 && view.finished {
            let mut text = PanelText::uninstructed();
            let words = if view.eligibility.syndicate_box == Some(crate::SequenceBox::Pass) {
                if let Some(faction) = view.eligibility.second {
                    format!(
                        "26July recorded Operation Only. Syndicate Passed; {} is 2nd Eligible (R 2.3.3–5).",
                        faction.name()
                    )
                } else {
                    "26July recorded Operation Only. Syndicate Passed and Eligibility was adjusted (R 2.3.3, 2.3.7).".into()
                }
            } else {
                "26July recorded Operation Only. Syndicate can Pass or choose a Limited Operation."
                    .into()
            };
            text.notes(std::iter::once(("raul-rally-record".into(), words)));
            return text;
        }
        let mut text = if rally.launder_pending {
            PanelText::instructed(
                "rally-launder-line",
                "Rally payments closed · inspect Launder (R 2.3.6) or finish without it.".into(),
            )
        } else if view.transfer.is_none() && view.removal.is_none() {
            let line = if let Some(pending) = &rally.pending_exchange {
                let space_name = view
                    .spaces
                    .iter()
                    .find(|s| s.id == pending.space)
                    .map_or(pending.space.as_str(), |s| s.name.as_str());
                let has_cash_choice = view
                    .choices
                    .iter()
                    .any(|c| c.paid_rally_exchange_cash().is_some() && c.supported);
                let can_commit = view
                    .choices
                    .iter()
                    .any(|c| c.action() == crate::game::paid_rally::EXCHANGE_COMMIT && c.supported);
                let can_rechoose = view.choices.iter().any(|c| {
                    c.action() == crate::game::paid_rally::EXCHANGE_RECHOOSE && c.supported
                });
                if has_cash_choice {
                    format!("Choose Cash destination in {space_name} on the map, or cancel below.")
                } else if can_commit {
                    format!("Confirm {space_name}'s Base exchange on the map, or cancel below.")
                } else if can_rechoose {
                    format!(
                        "Pending Base exchange in {space_name} cannot commit now. Change Cash destination or cancel below."
                    )
                } else {
                    format!(
                        "Pending Base exchange in {space_name} is obsolete. Cancel the pending Base exchange below."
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
            } else if view.operation == crate::game::paid_rally::limited_status(rally.faction)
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
        return text;
    }
    if let Some(fangio) = &view.fangio_shaded {
        if fangio.committed {
            let mut text = PanelText::uninstructed();
            text.notes(fangio_context_notes(view));
            return text;
        }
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
    if let Some(record) = fangio_record(view).filter(|_| view.executing.is_none()) {
        let mut text = PanelText::uninstructed();
        text.notes(record);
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
    // Card 20's Construct keeps its own record: The Twelve's is on the Sequence of Play.
    if let Some(record) = twelve_record(view).filter(|_| view.executing.is_none()) {
        let mut text = PanelText::uninstructed();
        text.note("twelve-record", &record);
        return text;
    }
    if let Some(event) = view.the_twelve.as_ref().filter(|_| twelve_open(view)) {
        // 26July's removal mode and transfer hold the panel: no space is chosen then.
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
    if let Some(event) = view.manifesto.as_ref().filter(|event| event.complete()) {
        let mut text = PanelText::uninstructed();
        text.notes(event.outcomes().iter().map(|outcome| {
            (
                format!("manifesto-record:{}", outcome.faction().slug()),
                manifesto_record_words(view, outcome),
            )
        }));
        return text;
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
        text.done(event.outcomes().iter().filter_map(|outcome| {
            Some((
                format!("manifesto-done:{}", outcome.faction().slug()),
                outcome.done(&view.spaces)?.text,
            ))
        }));
        text.notes(event.outcomes().iter().filter_map(|outcome| {
            Some((
                format!("manifesto-declined:{}", outcome.faction().slug()),
                outcome.declined_note()?,
            ))
        }));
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
            "Choose a qualifying Base space on the map.".into(),
        );
        text.done(rally.resolutions.iter().filter_map(|step| {
            let space = view.spaces.iter().find(|s| s.id == step.space)?;
            Some((
                format!("free-rally-record:{}", step.space),
                step.free_done(&space.name, rally.beneficiary)?.text,
            ))
        }));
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
        .filter(|_| view.current_card == 17)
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
    if (!view.syndicate_constructs() && !view.construct_launder_pending && !profit_mode)
        || view.transfer.is_some()
        || view.removal.is_some()
    {
        return assault_lines(view);
    }
    if view.construct_launder_pending {
        let mut text = PanelText::instructed(
            "construct-launder-line",
            "Construct payments closed · inspect Launder (R 2.3.6) or finish without it.".into(),
        );
        text.done(construct_done(view));
        return text;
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
    let line = if view.construct_paid.is_empty() {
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
    } else if view.current_card == 22 && view.cash_available < crate::CASH_MARKERS {
        "One space paid. Finish to inspect Launder (R 2.3.6).".into()
    } else {
        "One space paid. Finish to record the Limited Operation.".into()
    };
    let mut text = PanelText::instructed("construct-map-line", also_special_activities(view, line));
    text.done(construct_done(view));
    text
}

/// Each space Construct paid for, in the order paid, with its part name: its DONE items
/// in the authority's words.
fn construct_paid(view: &Observation) -> impl Iterator<Item = (String, String)> + '_ {
    view.construct_paid.iter().map(|paid| {
        let space = view
            .spaces
            .iter()
            .find(|space| space.id == paid.space)
            .expect("A paid Construct space is on the map");
        (
            format!("construct-record:{}", paid.space),
            paid.done(&space.name).text,
        )
    })
}

/// What Construct has done, under DONE: each paid space, then what its committed Special
/// Activity did. Its Finish briefing repeats them.
pub(super) fn construct_done(view: &Observation) -> impl Iterator<Item = (String, String)> + '_ {
    construct_paid(view).chain(syndicate_activity_done(view))
}

/// What the Special Activity committed in Syndicate's Operation did, one DONE item each in
/// the authority's words: Profit's Cash placed with its holder and owner, or its Casinos
/// closed and Cash removed (R 4.5.1–4.5.2), Muscle's cubes moved (R 4.5.3), or Bribe's
/// payment and pieces (R 4.5.4). An Operation takes one (R 4.1). The first is
/// `profit-record`, `muscle-record` or `bribe-record`, the rest `<part>-record:<n>`.
fn syndicate_activity_done(view: &Observation) -> impl Iterator<Item = (String, String)> + '_ {
    let profit = view.profit.iter().filter(|profit| profit.committed);
    let muscle = view.muscle.iter().filter(|muscle| muscle.committed);
    let bribe = view.bribe.iter().filter(|bribe| bribe.committed);
    let named = |part, done| {
        std::iter::zip(1.., done).map(move |(n, item): (usize, &crate::ResultItem)| {
            let name = match n {
                1 => format!("{part}-record"),
                n => format!("{part}-record:{n}"),
            };
            (name, item.text.clone())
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

/// What a paid Rally has done, in the order paid: each space, then its Cash moves. In
/// Syndicate's Rally what its committed Special Activity did follows (#556, #558, #559), as
/// Construct lists it.
pub(super) fn rally_done(view: &Observation, rally: &crate::PaidRally) -> Vec<(String, String)> {
    let mut items = vec![];
    for step in &rally.resolutions {
        let space = view
            .spaces
            .iter()
            .find(|space| space.id == step.space)
            .expect("A committed Rally uses a map space");
        items.push((
            format!("rally-record:{}", step.space),
            step.paid_done(&space.name).text,
        ));
        for (idx, cash_item) in step.paid_cash_done().into_iter().enumerate() {
            items.push((
                format!("rally-cash:{}:{}", step.space, idx + 1),
                cash_item.text,
            ));
        }
    }
    if rally.faction == Faction::Syndicate {
        items.extend(syndicate_activity_done(view));
    }
    items
}

/// The status pill of one of Profit's refused rows, or `None` for another row.
fn profit_pill(view: &Observation, act: &str) -> Option<&'static str> {
    match act {
        PROFIT_COMMIT => Some("CHOOSE FIRST"),
        "profit" => Some("UNAVAILABLE"),
        _ => {
            crate::ProfitSide::ALL
                .iter()
                .find(|side| side.action() == act)?;
            let current = view.profit.as_ref().and_then(|p| p.side);
            Some(
                if current.map(crate::ProfitSide::action).as_deref() == Some(act) {
                    "CHOSEN"
                } else {
                    "UNAVAILABLE"
                },
            )
        }
    }
}

/// The rows follow the column of D's lists after [`fig::ROWS_GAP`] (16 reference px,
/// spec #353), or start in its place when the panel draws no column.
fn record_rows_top(view: &Observation) -> Option<f32> {
    let text = panel_lines(view);
    if text.is_empty() {
        return None;
    }
    text.bottom.map(|bottom| bottom + fig::ROWS_GAP)
}

/// Draws a result list of D · Ruled headings at the rows' left: its heading in the
/// section labels' small capitals, the rule beside its items in `faction`'s colour
/// (solid for DONE, the faction's authored dash repeated for ON COMMIT), and each item
/// in ink after its mark, which only an item's first line carries. The heading
/// carries the list for the seat ([`results::Listed`]). Returns every drawn entity,
/// for a panel that dims its lists (the execution panel's, `execution.rs`).
pub(super) fn draw_list(
    commands: &mut Commands,
    art: &Art,
    list: &PanelList,
    faction: Faction,
    s: f32,
    o: Vec2,
) -> Vec<Entity> {
    let (Some(heading), Some(slug)) = (list.kind.heading(), list.kind.slug()) else {
        return vec![];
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
            items: list.said.clone(),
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
    let mut drawn = vec![label, rule];
    let [_, _, size, height] = fig::ASSAULT_RECORD;
    let ([mx, my, mw, mh], [tx, tw]) = list_place(list.kind);
    for (item, before) in list.items.iter().zip(&list.before) {
        if let Some(mark) = list.kind.mark() {
            let at = rect(fig::ROW_X + mx, item.top + my, mw, mh);
            let mark = picture(commands, art, mark, at, s, o, 5);
            commands
                .entity(mark)
                .insert(Part(format!("results-mark:{}", item.name)));
            drawn.push(mark);
        }
        let words = text(
            commands,
            art,
            Prose::first_mention(item.words.clone(), *before),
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
            item.kind,
            Part(item.name.clone()),
            TextLayout::no_wrap(),
        ));
        style(commands, words, art, false, 0., 0., Some(rs(height) * s));
        drawn.push(words);
    }
    drawn
}

/// A result list's rule at `place` (reference pixels, as [`rect`] gives): solid in
/// `faction`'s colour for DONE, or ON COMMIT's authored dash for `faction` repeated
/// down its length at the dash's own scale (`atlas-results.vectorcraft`). The caller
/// sets its layer and part.
fn list_rule(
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

/// Card 20's subtitle once 26July's Event has resolved: Syndicate's decision, its
/// Construct, or Government's decision after Syndicate's Pass.
fn twelve_second_subtitle(view: &Observation) -> String {
    let syndicate = resources(view.resources[Faction::Syndicate.index()]);
    if let Some(Transfer::Authorizing {
        giver, recipient, ..
    }) = view.transfer
    {
        return format!(
            "{} decides the Resource transfer\n{} has {}",
            giver.name(),
            recipient.name(),
            resources(view.resources[recipient.index()])
        );
    }
    if view.executing == Some(Faction::Syndicate) {
        if view.removal.is_some() {
            return "Select a Syndicate piece on the map.\nChoose Done to return to Construct."
                .into();
        }
        let operation = if view.profit.is_some() {
            "Operation with a Special Activity"
        } else {
            // Recorded in the Operation + Special Activity box either way (local policy).
            "Operation without a Special Activity"
        };
        return format!(
            "2nd Eligible · {operation} (R 2.3.4)\n{syndicate} · Construct costs {} per space (R 3.3.5)",
            crate::CONSTRUCT_COST
        );
    }
    if syndicate_passed(view).is_some() {
        // Syndicate's Pass is its subtitle note.
        return format!(
            "Government has {}",
            resources(view.resources[Faction::Government.index()])
        );
    }
    format!("26July executed the shaded Event on card 20\nSyndicate has {syndicate}")
}

/// Syndicate's Pass on card 20 or 22, while the next 2nd Eligible faction decides after it.
fn syndicate_passed(view: &Observation) -> Option<&crate::ResourceChange> {
    let open_after_pass = (view.current_card == 22
        && view.finished
        && !view.card_complete()
        && view.eligibility.syndicate_box == Some(crate::SequenceBox::Pass))
        || view.the_twelve.as_ref().is_some_and(|event| {
            event.removal.is_some() && view.executing != Some(Faction::Syndicate)
        });
    (open_after_pass && !matches!(view.transfer, Some(Transfer::Authorizing { .. }))).then(
        || {
            view.recorded_resources
                .iter()
                .find(|change| change.faction == Faction::Syndicate)
        },
    )?
}

/// The subtitle's rule note: a previous faction's recorded action, shown while the
/// next faction decides. It is not a result of this decision's action (#359's
/// Exception 1), so it is drawn as a rule note in grey italic, its words kept.
pub(super) fn subtitle_note(view: &Observation) -> Option<String> {
    // Whom Finish asks about Cash follows Syndicate's Operation, not another faction's turn.
    if view.cash_ask.is_some() {
        return None;
    }
    if let Some(change) = syndicate_passed(view) {
        return Some(format!(
            "Syndicate Passed · +{} ({} → {}) (R 2.3.3)",
            change.to - change.from,
            change.from,
            change.to,
        ));
    }
    if view.current_card == 17
        && !view.event.as_ref().is_some_and(EventProgress::pending)
        && let Some(last) = view.eligibility.card_actions.last()
    {
        return match last.kind {
            // The committed balances, which a later transfer cannot change.
            crate::CardActionKind::Pass { from, to } => Some(format!(
                "{} Passed · +{} ({from} → {to}) (R 2.3.3)",
                last.faction.name(),
                to.saturating_sub(from),
            )),
            kind @ (crate::CardActionKind::OperationOnly(_)
            | crate::CardActionKind::LimitedOperation(_)) => Some(format!(
                "{} recorded {} (R 2.3.4)",
                last.faction.name(),
                kind.sequence_box().name()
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
            crate::CardActionKind::OperationWithSpecialActivity { .. } => None,
        };
    }
    if view.current_card != 18 || view.next.is_none() || view.manifesto.is_some() {
        return None;
    }
    if view.eligibility.government_box == Some(crate::SequenceBox::OperationOnly) {
        return Some("Government recorded Operation Only (R 2.3.4)".into());
    }
    view.recorded_resources
        .iter()
        .find(|change| change.faction == Faction::Government)
        .map(|change| {
            format!(
                "Government Passed · +{} ({} → {})",
                resources(change.to - change.from),
                change.from,
                change.to
            )
        })
}

/// Subtitle for Syndicate's Construct execution on cards 18 and 22.
fn syndicate_construct_subtitle(view: &Observation) -> String {
    if let Some(Transfer::Authorizing {
        giver, recipient, ..
    }) = view.transfer
    {
        return format!(
            "{} decides the Resource transfer\n{} has {}",
            giver.name(),
            recipient.name(),
            resources(view.resources[recipient.index()])
        );
    }
    if view.removal.is_some() {
        return "Select a Syndicate piece on the map.\nChoose Done to return to Construct.".into();
    }
    let balance = resources(view.resources[view.owner.index()]);
    let per_space = if !view.eligibility.construct_limited() {
        "per space"
    } else {
        "for one space"
    };
    format!(
        "{balance} · {} {per_space}",
        resources(crate::CONSTRUCT_COST)
    )
}

/// The panel's two lines under its heading: where the match stands, and how the human
/// works the rows, which an `agent`'s panel says above its strip instead.
pub(super) fn panel_subtitle(
    view: &Observation,
    executor: Faction,
    directorio: bool,
    agent: bool,
) -> String {
    if let Some(asked) = view.cash_ask {
        return format!(
            "Syndicate has finished its Operation.\n{}.",
            crate::game::cash_transfer::asks(asked)
        );
    }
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
    if let Some(attack) = view.attack {
        let faction = attack.faction();
        let role = if view.eligibility.first == faction {
            "1st Eligible"
        } else {
            "2nd Eligible"
        };
        let separator = if faction == Faction::Directorio {
            " · "
        } else {
            "\n"
        };
        return format!(
            "Alberto Bayo · {role}{separator}{} has {}",
            faction.name(),
            resources(view.resources[faction.index()])
        );
    }
    if view.current_card == 22 && view.construct_launder_pending {
        return format!(
            "After paid Construct · R 2.3.6 Launder\nSyndicate has {} left",
            resources(view.resources[Faction::Syndicate.index()])
        );
    }
    if view.current_card == 22 && view.executing == Some(Faction::Syndicate) {
        return syndicate_construct_subtitle(view);
    }
    if view.current_card == 22 && (view.paid_rally.is_none() || view.finished) {
        return if view.action == ActionChoice::Pass {
            format!(
                "Raúl remains open · 26July Passed and stays Eligible\n26July has {}",
                resources(view.resources[Faction::M26.index()])
            )
        } else if view.finished && view.eligibility.syndicate_box == Some(crate::SequenceBox::Pass)
        {
            format!(
                "Raúl remains open · Directorio has {}",
                resources(view.resources[Faction::Directorio.index()])
            )
        } else if view.finished {
            format!(
                "Raúl remains open · 26July finished Rally\nSyndicate has {}",
                resources(view.resources[Faction::Syndicate.index()])
            )
        } else {
            format!("Raúl · {}", resources(view.resources[view.owner.index()]))
        };
    }
    if let Some(event) = &view.the_twelve {
        if event.removal.is_some() {
            return twelve_second_subtitle(view);
        }
        let Some(quota) = event.targets.first().map(|t| t.quota) else {
            return "Shaded Event · no Guerrilla on the map\nNo space qualifies and none returns"
                .into();
        };
        return format!(
            "Shaded Event · remove half, rounded up: {quota}\nEvery faction's Guerrillas count, both faces"
        );
    }
    if let Some(rally) = shown_rally(view) {
        let faction = rally.faction;
        if rally.launder_pending {
            return format!(
                "After paid Rally · R 2.3.6 Launder\n{} has {} left",
                faction.name(),
                resources(view.resources[faction.index()])
            );
        }
        if let Some(Transfer::Authorizing { giver, .. }) = view.transfer {
            return format!("{} decides the Resource transfer", giver.name());
        }
        if view.removal.is_some() {
            return if faction == Faction::Syndicate {
                "Select a Syndicate piece on the map.\nChoose Done to return to Rally.".into()
            } else {
                format!("Choose a {} piece to remove.", faction.name())
            };
        }
        let detail = if let Some(activity) = &view.special_activity {
            format!("{activity} used")
        } else if (view.current_card == 17 && faction == Faction::M26)
            || (faction == Faction::Syndicate
                && (view.profit.is_some() || view.muscle.is_some() || view.bribe.is_some()))
        {
            "1 Resource per Rally space".into()
        } else {
            "Without a Special Activity".into()
        };
        return format!(
            "{detail} · {} left",
            resources(view.resources[faction.index()])
        );
    }
    if let Some(manifesto) = &view.manifesto {
        return if let Some(pending) = manifesto.pending() {
            let placement = pending.name();
            match &view.transfer {
                Some(Transfer::Authorizing { giver, .. }) => format!(
                    "A Resource request awaits {}.\nPlacement decision · {placement}",
                    giver.name()
                ),
                Some(Transfer::Selecting { .. }) => {
                    format!("26July chooses a Resource transfer.\nPlacement decision · {placement}")
                }
                None if view.removal.is_some() => format!(
                    "26July removes its own pieces.\n{placement} decides placement after Done."
                ),
                None => format!(
                    "{} executes the Event.\n{placement} decides whether to place.",
                    view.event_executor.expect("Manifesto executor").name(),
                ),
            }
        } else {
            "26July stays Eligible after executing the Event.".into()
        };
    }
    if view.current_card == 21 {
        if let Some(Transfer::Authorizing {
            giver, recipient, ..
        }) = view.transfer
        {
            return format!(
                "{} decides the Resource transfer\n{} has {}",
                giver.name(),
                recipient.name(),
                resources(view.resources[recipient.index()])
            );
        }
        if matches!(view.transfer, Some(Transfer::Selecting { .. })) {
            return "Government composes the Resource transfer\nFangio stays open until resolved"
                .into();
        }
        if view.removal.is_some() && agent {
            return "Removal mode is on until Done.".into();
        }
        if view.removal.is_some() {
            return "Select a marked Government piece on the map.\nChoose Done to return to Fangio."
                .into();
        }
        if let Some(fangio) = &view.fangio_shaded {
            if fangio.committed {
                return format!(
                    "Government executed Fangio's shaded Event\nDirectorio has {}",
                    resources(view.resources[Faction::Directorio.index()])
                );
            }
            return match fangio.max_effects {
                0 => "Shaded Event · no legal Casino space\nNo closed Casino or Available Cash with a holder"
                    .into(),
                1 => "Shaded Event · 1 of 2 spaces can resolve (R 5.1.3)\nOpen a closed Casino or place 1 Cash"
                    .into(),
                _ => "Shaded Event · 2 distinct Casino spaces\nOpen a closed Casino or place 1 Cash in each"
                    .into(),
            };
        }
        if let Some(event) = &view.fangio {
            if event.is_resolved() {
                let dr = resources(view.resources[Faction::Directorio.index()]);
                return format!(
                    "Government executed the {} Event on card 21\nDirectorio has {dr}",
                    match event.text {
                        crate::EventText::Unshaded => "unshaded",
                        crate::EventText::Shaded => "shaded",
                    }
                );
            }
            return "Unshaded Event · shift a City toward Active Opposition\n1 level, or 2 levels with a 26July piece (R 1.6, 5.2)".into();
        }
        let balance = resources(view.resources[Faction::Government.index()]);
        return format!(
            "1st Eligible on card 21 · {balance} · {} US Alliance\n26July and Syndicate acted on card 20 (R 2.3.7)",
            view.alliance.name()
        );
    }
    if view.current_card == 18 {
        let balance = resources(view.resources[view.owner.index()]);
        // An opening this build does not play: say where it stops (#545).
        if !view.pact_plays_on {
            return format!(
                "1st Eligible on card 18 · {balance}\nThis build stops at this decision"
            );
        }
        if let Some(next) = &view.next {
            // Government's recorded action is the subtitle note.
            return format!("{} on card 18 · {balance}", next.role);
        }
        if view.executing == Some(Faction::Syndicate) {
            return syndicate_construct_subtitle(view);
        }
        if let Some(Transfer::Authorizing {
            giver, recipient, ..
        }) = view.transfer
        {
            return format!(
                "{} decides the Resource transfer\n{} has {}",
                giver.name(),
                recipient.name(),
                resources(view.resources[recipient.index()])
            );
        }
        if view.removal.is_some() && agent {
            return "Removal mode is on until Done.".into();
        }
        if view.removal.is_some() {
            return "Select a marked piece on the map.\nChoose Done to return to Assault.".into();
        }
        if executor == Faction::Government && view.executing.is_some() {
            // The cost lines: the balance and what each space costs (R 6.3.1).
            return format!(
                "{balance} · {} US Alliance\n{} per space",
                view.alliance.name(),
                resources(view.alliance.coin_cost()),
            );
        }
        let eligibility = if view.eligibility.event_restriction.is_some() {
            "Shaded Event keeps 26July Ineligible through card 18"
        } else {
            "26July and Directorio acted on card 17 (R 2.3.7)"
        };
        return format!(
            "1st Eligible on card 18 · {balance} · {} US Alliance\n{eligibility}",
            view.alliance.name()
        );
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
        _ if directorio => format!(
            "2nd Eligible on card 17 · {} opened the Event (R 2.3.4)",
            view.eligibility
                .m26_special_activity()
                .map_or("Special Activity", |s| s.name())
        ),
        _ if view.current_card == 17 && view.owner != Faction::M26 => {
            // While Government's Assault is open no handoff is pending (#524): the
            // role is the one it holds on the track.
            let held = if view.eligibility.first == view.owner {
                "1st Eligible"
            } else {
                "2nd Eligible"
            };
            let role = view.next.as_ref().map_or(held, |n| n.role.as_str());
            format!(
                "{role} on card 17 · {} has {}",
                view.owner.name(),
                resources(view.resources[view.owner.index()])
            )
        }
        _ => format!(
            "1st Eligible on card {} · 26July has {}",
            view.current_card,
            resources(view.resources[Faction::M26.index()])
        ),
    };
    // A previous card 17 action's subtitle note occupies line 2, as on cards 18, 20 and 22,
    // and the rows begin below it. An open Resource transfer's line then stands alone, as
    // Rally's does while the giver decides: the decider's role and balance would push the
    // note into the first row.
    let noted = subtitle_note(view).is_some();
    let transfer = match &view.transfer {
        Some(Transfer::Authorizing { giver, .. }) => {
            Some(format!("{} decides the Resource transfer", giver.name()))
        }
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
        None if view.march.is_some() => return position,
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
        None => "Hover or focus an option for its briefing · click to pin it".into(),
    };
    format!("{position}\n{instruction}")
}

/// The committed Transport (#553), Air Strike (#554) or Reprisal (#555) `DONE` entry
/// shared by Government's open Operation panels and Finish briefings.
pub(super) fn special_activity_done_item(view: &Observation) -> Option<(String, String)> {
    activity_item(
        view,
        view.transport.as_ref().and_then(|t| t.outcome.as_ref()),
        view.air_strike.as_ref().and_then(|a| a.outcome.as_ref()),
        view.reprisal.as_ref().and_then(|r| r.outcome.as_ref()),
    )
}

/// The `DONE` entry of a committed Transport, Air Strike or Reprisal.
fn activity_item(
    view: &Observation,
    transport: Option<&crate::TransportOutcome>,
    air_strike: Option<&crate::AirStrikeOutcome>,
    reprisal: Option<&crate::ReprisalOutcome>,
) -> Option<(String, String)> {
    let name = |id: &str| {
        view.spaces
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.as_str())
    };
    if let Some(outcome) = reprisal {
        let destination = match &outcome.relocated {
            Some(moved) => Some(name(&moved.destination)?),
            None => None,
        };
        return Some((
            "reprisal-done".into(),
            outcome.summary(name(&outcome.space)?, destination),
        ));
    }
    if let Some(strike) = air_strike {
        let space = view.spaces.iter().find(|s| s.id == strike.space)?;
        return Some(("air-strike-done".into(), strike.summary(&space.name)));
    }
    let outcome = transport?;
    let from = view.spaces.iter().find(|s| s.id == outcome.origin)?;
    let to = view.spaces.iter().find(|s| s.id == outcome.destination)?;
    Some((
        "transport-done".into(),
        outcome.summary(&from.name, &to.name),
    ))
}

/// The committed Train `DONE` entries shared by the decision panel, the Finish briefing
/// and the ended panel: each paid space, then the Base or Civic Action, without its
/// Special Activity.
pub(super) fn train_done_items(
    view: &Observation,
    train: &crate::TrainView,
) -> Vec<(String, String)> {
    let mut done: Vec<(String, String)> = train
        .paid
        .iter()
        .filter_map(|step| {
            let space = view.spaces.iter().find(|space| space.id == step.space)?;
            Some((
                format!("train-done:{}", space.id),
                step.summary(&space.name),
            ))
        })
        .collect();
    if let Some(outcome) = &train.base_outcome
        && let Some(space) = view.spaces.iter().find(|s| s.id == outcome.space)
    {
        done.push(("train-base-done".into(), outcome.summary(&space.name)));
    }
    if let Some(outcome) = &train.civic_action
        && let Some(space) = view.spaces.iter().find(|s| s.id == outcome.space)
    {
        done.push(("train-civic-done".into(), outcome.summary(&space.name)));
    }
    done
}

/// Each space Assault paid for, in the order paid, without its Special Activity.
pub(super) fn assault_done_items(view: &Observation) -> Vec<(String, String)> {
    view.assault_paid
        .iter()
        .map(|paid| (format!("assault-record:{}", paid.space), paid.summary()))
        .collect()
}

/// Government's finished card-17 Operation as its ended panel lists it (#656): the
/// Operation's `DONE` entries, as its open panel listed them, with its Transport, Air
/// Strike or Reprisal once, after the last entry that committed before it (R 4.1).
pub(super) fn finished_operation_done(view: &Observation) -> Vec<(String, String)> {
    let Some(finished) = &view.finished_operation else {
        return vec![];
    };
    let mut done = match finished.operation {
        crate::Operation::Train => finished
            .train
            .as_ref()
            .map(|train| train_done_items(view, train)),
        crate::Operation::Garrison => finished
            .garrison
            .as_ref()
            .map(|garrison| garrison_done_items(view, garrison)),
        crate::Operation::Sweep => finished
            .sweep
            .as_ref()
            .map(|sweep| sweep_done_items(view, sweep)),
        crate::Operation::Assault => Some(assault_done_items(view)),
        _ => None,
    }
    .unwrap_or_default();
    if let Some(item) = activity_item(
        view,
        finished.transport.as_ref(),
        finished.air_strike.as_ref(),
        finished.reprisal.as_ref(),
    ) {
        let at = finished
            .activity_after
            .map_or(done.len(), |after| committed_before(&done, after));
        done.insert(at, item);
    }
    done
}

/// How many of an Operation's `DONE` entries, listed in the order they committed,
/// committed before its Special Activity, from how far the Operation had gone then
/// ([`crate::OperationProgress`]). A paid space counts against `paid`; Garrison's and
/// Sweep's payment and its moves against one payment; an Activation against
/// `activations`; and a Base, Civic Action or free Assault against `follow_up`.
fn committed_before(done: &[(String, String)], after: crate::OperationProgress) -> usize {
    let (mut paid, mut activations) = (0, 0);
    done.iter()
        .take_while(|(part, _)| {
            if part.starts_with("train-done:") || part.starts_with("assault-record:") {
                paid += 1;
                paid <= after.paid
            } else if matches!(part.as_str(), "garrison-paid" | "sweep-paid")
                || part.starts_with("garrison-move:")
                || part.starts_with("sweep-move:")
            {
                after.paid >= 1
            } else if part.starts_with("garrison-activate:") || part.starts_with("sweep-activate:")
            {
                activations += 1;
                activations <= after.activations
            } else {
                matches!(
                    part.as_str(),
                    "train-base-done" | "train-civic-done" | "garrison-assault-done"
                ) && after.follow_up
            }
        })
        .count()
}

/// The committed Garrison `DONE` entries shared by the decision panel, the Finish
/// briefing and the ended panel, in the order they committed, without its Special
/// Activity.
pub(super) fn garrison_done_items(
    view: &Observation,
    garrison: &crate::GarrisonView,
) -> Vec<(String, String)> {
    let mut done: Vec<(String, String)> = vec![];
    if let Some(paid) = garrison.paid {
        if garrison.moves.is_empty() {
            done.push((
                "garrison-paid".into(),
                format!("Paid {} · moved 0 cubes", resources(paid)),
            ));
        } else {
            done.push((
                "garrison-paid".into(),
                format!("Paid {} total", resources(paid)),
            ));
            for (index, group) in garrison.moves.iter().enumerate() {
                if let (Some(from), Some(to)) = (
                    view.spaces.iter().find(|s| s.id == group.origin),
                    view.spaces.iter().find(|s| s.id == group.destination),
                ) {
                    done.push((
                        format!("garrison-move:{index}"),
                        group.summary(&from.name, &to.name),
                    ));
                }
            }
        }
    }
    for act in &garrison.activations {
        if let Some(space) = view.spaces.iter().find(|s| s.id == act.space) {
            done.push((
                format!("garrison-activate:{}", space.id),
                act.summary(&space.name),
            ));
        }
    }
    if let Some(outcome) = &garrison.assault_outcome
        && let Some(space) = view.spaces.iter().find(|s| s.id == outcome.space)
    {
        done.push(("garrison-assault-done".into(), outcome.summary(&space.name)));
    }
    done
}

/// The committed Sweep `DONE` entries shared by the decision panel, the Finish briefing
/// and the ended panel, in the order they committed, without its Special Activity.
pub(super) fn sweep_done_items(
    view: &Observation,
    sweep: &crate::SweepView,
) -> Vec<(String, String)> {
    let mut done: Vec<(String, String)> = vec![];
    if let Some(paid) = sweep.paid {
        let dest_names: Vec<&str> = sweep
            .destinations
            .iter()
            .filter_map(|id| {
                view.spaces
                    .iter()
                    .find(|s| s.id == *id)
                    .map(|s| s.name.as_str())
            })
            .collect();
        if sweep.moves.is_empty() {
            done.push((
                "sweep-paid".into(),
                format!(
                    "Paid {} ({}) · moved 0 Troops",
                    resources(paid),
                    dest_names.join(", ")
                ),
            ));
        } else {
            done.push((
                "sweep-paid".into(),
                format!("Paid {} ({})", resources(paid), dest_names.join(", ")),
            ));
            for (index, group) in sweep.moves.iter().enumerate() {
                if let (Some(from), Some(to)) = (
                    view.spaces.iter().find(|s| s.id == group.origin),
                    view.spaces.iter().find(|s| s.id == group.destination),
                ) {
                    done.push((
                        format!("sweep-move:{index}"),
                        group.summary(&from.name, &to.name),
                    ));
                }
            }
        }
    }
    for act in &sweep.activations {
        if let Some(space) = view.spaces.iter().find(|s| s.id == act.space) {
            done.push((
                format!("sweep-activate:{}", space.id),
                act.summary(&space.name),
            ));
        }
    }
    done
}

/// The name of `faction`'s Rally or Assault in a panel heading: "Limited Rally" or
/// "Limited Assault" when it follows another faction's 1st Eligible Operation on card 17
/// (R 2.3.4–5), as Syndicate's heading names "Limited Construct". Card 17 is the only
/// card of this build with a Limited Rally or Limited Assault.
pub(super) fn operation_heading(view: &Observation, faction: Faction, operation: &str) -> String {
    if view.current_card == 17 && view.eligibility.follows_first_operation(faction) {
        format!("Limited {operation}")
    } else {
        operation.to_owned()
    }
}

/// The decision panel's heading: the faction and what it is doing. `agent` is whether an
/// agent's faction decides (#206).
pub(super) fn panel_title(view: &Observation, agent: bool) -> String {
    if let Some(asked) = view.cash_ask {
        return format!("{} · Cash", asked.name());
    }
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
    if let Some(march) = &view.march {
        let faction = march.faction();
        return format!(
            "{} · {}",
            faction.name(),
            operation_heading(view, faction, "March")
        );
    }
    if let Some(attack) = view.attack {
        let faction = attack.faction();
        return format!(
            "{} · {}",
            faction.name(),
            operation_heading(view, faction, "Attack")
        );
    }
    let directorio = view.eligibility.directorio_handoff();
    let card_18 = view.current_card == 18;
    let executor = view.executing.unwrap_or(view.owner);
    match &view.event {
        // Syndicate's Construct on card 17, 18, 20 or 22.
        _ if view.construct_launder_pending => "Syndicate · Launder".into(),
        _ if view.removal.is_some() && view.executing == Some(Faction::Syndicate) => {
            "Syndicate · Manage own pieces".into()
        }
        _ if view.syndicate_constructs() => {
            format!("Syndicate · {}", view.eligibility.construct_name())
        }
        _ if view.current_card == 20
            && view
                .the_twelve
                .as_ref()
                .is_some_and(|e| e.removal.is_some()) =>
        {
            let second = view.eligibility.second.unwrap_or(view.owner);
            format!("{} · 2nd Eligible", second.name())
        }
        _ if let Some(rally) = view
            .paid_rally
            .as_ref()
            .filter(|rally| rally.launder_pending) =>
        {
            format!("{} · Launder", rally.faction.name())
        }
        _ if view.current_card == 22 && view.finished && view.paid_rally.is_some() => {
            let second = view.eligibility.second.unwrap_or(view.owner);
            format!("{} · 2nd Eligible", second.name())
        }
        _ if let Some(rally) = shown_rally(view) => {
            format!(
                "{} · {}",
                rally.faction.name(),
                operation_heading(view, rally.faction, "Rally")
            )
        }
        _ if view.current_card == 21
            && (view.fangio_shaded.as_ref().is_some_and(|e| e.committed)
                || view
                    .fangio
                    .as_ref()
                    .is_some_and(crate::FangioView::is_resolved)) =>
        {
            let second = view.eligibility.second.unwrap_or(view.owner);
            format!("{} · 2nd Eligible", second.name())
        }
        _ if view.current_card == 21 && view.removal.is_some() => {
            "Government · Voluntary removal".into()
        }
        _ if view.current_card == 21 => "Government · Fangio".into(),
        _ if view.current_card == 22 => format!("{} · 1st Eligible", view.owner.name()),
        _ if view.current_card == 20 => "26July · The Twelve".into(),
        _ if view.manifesto.is_some() => match &view.next {
            Some(next) => format!("{} · {}", next.faction.name(), next.role),
            None => view.cards.current.title.into(),
        },
        _ if view.removal.is_some() => format!("{} · Voluntary removal", executor.name()),
        _ if view.directorio_terror.is_some() => format!(
            "Directorio · {}",
            operation_heading(view, Faction::Directorio, "Terror")
        ),
        _ if view.train.is_some() => format!(
            "Government · {}",
            operation_heading(view, Faction::Government, "Train")
        ),
        _ if view.garrison.is_some() => format!(
            "Government · {}",
            operation_heading(view, Faction::Government, "Garrison")
        ),
        _ if view.sweep.is_some() => format!(
            "Government · {}",
            operation_heading(view, Faction::Government, "Sweep")
        ),
        _ if view.government_assaults() => format!(
            "Government · {}",
            operation_heading(view, Faction::Government, "Assault")
        ),
        _ if card_18 => format!("{}'s decision", view.owner.name()),
        Some(EventProgress::ExecuteShaded) => {
            format!("{} · Shaded Event", executor.name())
        }
        Some(EventProgress::ChooseRallyBeneficiary) => "Choose who Rallies".into(),
        // The Event's executor removes pieces or transfers during the free Rally.
        Some(EventProgress::Rally(rally)) if executor != rally.beneficiary => {
            format!("{} · Unshaded Event", executor.name())
        }
        Some(EventProgress::Rally(rally)) => format!("{} · Free Rally", rally.beneficiary.name()),
        _ if directorio => "Directorio's options".into(),
        _ if view.current_card == 17 && view.owner != Faction::M26 => {
            let role = view
                .next
                .as_ref()
                .map_or("1st Eligible", |n| n.role.as_str());
            format!("{} · {role}", view.owner.name())
        }
        _ if agent => "26July's options".into(),
        _ => "Choose 26July's action".into(),
    }
}

/// The displayed row label and optional status pill (`INSPECT`, `PAY FIRST`, etc.)
/// for one option row in [`panel`]. Shared with [`check_panel_row_and_commit_fit`] so
/// automated width checks measure the exact text and pill bounds drawn on screen (#550 retro).
fn row_presentation<'a>(view: &Observation, choice: &'a Choice) -> (&'a str, Option<&'static str>) {
    let act = choice.action();
    let card_18 = view.current_card == 18;
    let directorio = view.eligibility.directorio_handoff();
    let event_pending = view.event.as_ref().is_some_and(EventProgress::pending);
    if crate::game::cash_transfer::commits(act) {
        (
            choice.label.as_str(),
            (!choice.supported).then_some("INSPECT"),
        )
    } else if act == "government:pass" {
        // Card 20 offers Government's Pass for inspection only (#344).
        ("Pass", (!choice.supported).then_some("INSPECT"))
    } else if card_18 {
        let pill = if act == "end-construct" {
            "PAY FIRST"
        } else {
            "INSPECT"
        };
        (choice.label.as_str(), (!choice.supported).then_some(pill))
    } else if view.current_card == 22 {
        let label = if act == "pass" { "Pass" } else { &choice.label };
        let pill = if act == "end-construct" && view.construct_paid.is_empty() {
            "PAY FIRST"
        } else {
            "INSPECT"
        };
        (label, (!choice.supported).then_some(pill))
    } else if view.current_card == 21 {
        let status = if act == crate::game::fangio_shaded::COMMIT {
            if view
                .fangio_shaded
                .as_ref()
                .is_some_and(|f| !f.obsolete.is_empty())
            {
                "UPDATE FIRST"
            } else {
                "CHOOSE FIRST"
            }
        } else if choice.accompanies.is_some() {
            "CONDITIONAL"
        } else {
            "INSPECT"
        };
        (choice.label.as_str(), (!choice.supported).then_some(status))
    } else if view.current_card == 20 {
        let status = match act {
            "end-construct" => "PAY FIRST",
            _ if let Some(pill) = profit_pill(view, act) => pill,
            _ if choice.accompanies.is_some() => "CONDITIONAL",
            _ => "INSPECT",
        };
        (choice.label.as_str(), (!choice.supported).then_some(status))
    } else if view.current_card == 19 {
        let (label, _) = listing(act);
        let label = if label.is_empty() {
            &choice.label
        } else {
            label
        };
        (label, (!choice.supported).then_some("INSPECT"))
    } else if view.march.is_some() {
        (choice.label.as_str(), None)
    } else if view.garrison.is_some() {
        let status = match act {
            crate::game::garrison::COMMIT_MOVES | crate::game::actions::REMOVE => {
                (!choice.supported).then_some("NEED FUNDS")
            }
            crate::game::transport::OPEN
            | crate::game::air_strike::OPEN
            | crate::game::reprisal::OPEN => special_activity_disabled_pill(choice),
            _ => (!choice.supported).then_some("INSPECT"),
        };
        (choice.label.as_str(), status)
    } else if view.sweep.is_some() {
        let status = match act {
            crate::game::sweep::COMMIT => {
                if choice.supported {
                    None
                } else if view
                    .sweep
                    .as_ref()
                    .is_some_and(|s| s.destinations.is_empty())
                {
                    Some("SELECT")
                } else {
                    Some("NEED FUNDS")
                }
            }
            crate::game::actions::REMOVE => (!choice.supported).then_some("NEED FUNDS"),
            crate::game::transport::OPEN
            | crate::game::air_strike::OPEN
            | crate::game::reprisal::OPEN => special_activity_disabled_pill(choice),
            _ => (!choice.supported).then_some("INSPECT"),
        };
        (choice.label.as_str(), status)
    } else if (directorio || event_pending) && view.directorio_terror.is_none() {
        let label = if act == "directorio:pass" {
            "Pass"
        } else {
            choice.label.as_str()
        };
        let status = if act == "directorio:ambush" && choice.accompanies.is_some() {
            Some("WITH ATTACK")
        } else {
            (!choice.supported).then_some("NOT IN THIS TASK")
        };
        (label, status)
    } else if view.current_card == 17 && view.owner != Faction::M26 {
        let label = if Faction::from_pass_action(act).is_some() {
            "Pass"
        } else {
            choice.label.as_str()
        };
        let status = if act == "directorio:ambush" && choice.accompanies.is_some() {
            Some("WITH ATTACK")
        } else if act == crate::game::transport::OPEN
            || act == crate::game::air_strike::OPEN
            || act == crate::game::reprisal::OPEN
            || act == crate::game::muscle::USE
            || act == crate::game::bribe::USE
        {
            special_activity_disabled_pill(choice)
        } else if matches!(
            act,
            crate::game::muscle::COMMIT | crate::game::bribe::COMMIT
        ) {
            (!choice.supported).then_some("CHOOSE FIRST")
        } else {
            (!choice.supported).then(|| profit_pill(view, act).unwrap_or("INSPECT"))
        };
        (label, status)
    } else if view.current_card == 17 && (view.attack.is_some() || shown_rally(view).is_some()) {
        // 26July's paid Rally lists its procedure rows by their own labels, as on
        // Raúl (#522).
        (
            choice.label.as_str(),
            (!choice.supported).then_some("INSPECT"),
        )
    } else {
        listing(act)
    }
}

/// Status pill for a disabled `transport`, `air-strike` or `reprisal` row inside an open
/// Government Operation, or `muscle` or `bribe` inside Syndicate's.
fn special_activity_disabled_pill(choice: &Choice) -> Option<&'static str> {
    (!choice.supported).then_some(if choice.remedies.is_empty() {
        "UNAVAILABLE"
    } else {
        "NEED FUNDS"
    })
}

/// The options for which the panel has no row left, with every faction the human's.
#[cfg(test)]
pub(super) fn options_without_a_row(view: &Observation) -> Vec<&str> {
    let ui = Interface::default();
    let rows = panel_rows(view, &ui).count();
    let options = panel_options(view, &ui).skip(rows);
    options.map(Choice::action).collect()
}

/// Checks that every non-multiline option row on `view`'s decision panel fits on one
/// line inside its row (leaving clear margin before any status pill) and that every
/// supported option's pinned commit button fits on one line at `COMMIT_SIZE` (#550 retro).
#[cfg(test)]
pub(super) fn check_panel_row_and_commit_fit(view: &Observation) -> Vec<String> {
    let mut violations = vec![];
    let seen = [false; 4];
    let mut ui = Interface::default();
    let commit_max = fig::COMMIT[2] - fig::LABEL[0] * 2.;
    for choice in panel_options(view, &Interface::default()) {
        if wrapped_label(choice).is_some() {
            continue;
        }
        let act = choice.action();
        let (label, pill) = row_presentation(view, choice);
        let offered = ui.can_confirm(choice);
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
        let wide_pill = act == "terror:kidnap" && !matches!(view.current_card, 20 | 22);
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
        if offered {
            ui.choice.pinned = Some(act.to_owned());
            let button = commit(view, &ui);
            let commit_col = Column {
                size: fig::COMMIT_SIZE,
                width: commit_max,
                naming: Naming::Names,
            };
            let commit_w = commit_col.width_in(lettering::Face::Bold, &button.label, &seen);
            if commit_w > commit_max {
                violations.push(format!(
                    "commit `{act}` ({:?}) measures {commit_w:.1} > {commit_max:.1}",
                    button.label
                ));
            }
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
    ("rally", "Rally", Some(false)),
    ("march", "March", Some(false)),
    ("attack", "Attack", Some(false)),
    ("terror", "Terror", Some(false)),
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
fn named_operation_spec(
    view: &Observation,
    action: &str,
) -> Option<(&'static str, &'static str, Option<bool>)> {
    // Card 22 uses `directorio:limited-operation` as an unexpanded generic placeholder
    // ("Limited Operation"); on card 17 it is Directorio's playable Limited Rally.
    if view.current_card == 22 && action == "directorio:limited-operation" {
        return None;
    }
    NAMED_OPERATION_SPECS
        .iter()
        .copied()
        .find(|&(id, _, _)| id == action)
}

/// Non-Operation choices permitted on an action-choice menu alongside named Operations:
/// Pass, Event, voluntary Cash transfer, Special Activities, and the four unexpanded
/// generic category placeholders on cards 19, 20, and 22 (#649).
#[cfg(test)]
fn is_known_non_operation_menu_choice(view: &Observation, choice: &Choice) -> bool {
    let act = choice.action();
    Faction::from_pass_action(act).is_some()
        || act.starts_with("event:")
        || matches!(act, "m26:event" | "government:event" | "syndicate:event")
        || act == crate::game::actions::CASH_TRANSFER
        || choice.accompanies.is_some()
        || choice.label.ends_with(" · Special Activity")
        || matches!(
            act,
            "directorio:operation" | "government:operation" | "government:operation-special"
        )
        || (view.current_card == 22 && act == "directorio:limited-operation")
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
    let uses_tag = uses_briefing_tag(view);
    for choice in &view.choices {
        let act = choice.action();
        let Some((id, name, fixed_limited)) = named_operation_spec(view, act) else {
            if is_action_menu && !is_known_non_operation_menu_choice(view, choice) {
                violations.push(format!(
                    "unclassified action-menu choice `{act}` ({:?}) — add to NAMED_OPERATION_SPECS or non-Operation menu list",
                    choice.label
                ));
            }
            continue;
        };
        seen.push(id);
        let limited = first_non_pass.is_some_and(|first| {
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
        if uses_tag
            && let Some(content) = super::briefing::content(view, act)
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
    let directorio = view.eligibility.directorio_handoff();
    let event_pending = view.event.as_ref().is_some_and(EventProgress::pending);
    let card_18 = view.current_card == 18;
    let executor = view.cash_ask.or(view.executing).unwrap_or(view.owner);
    let emblem_faction = if view.manifesto.is_some() && view.paid_rally.is_none() {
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
    let title = panel_title(view, agent);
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
    let subtitle_words = panel_subtitle(view, executor, directorio, agent);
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
    for (name, top, words) in fig::SECTIONS.into_iter().filter(|_| {
        !event_pending
            && !card_18
            && !card_17_compact_rows(view)
            && !(view.current_card == 22 && view.paid_rally.is_some())
            && !(view.current_card == 17 && shown_rally(view).is_some())
            && view.manifesto.is_none()
            && view.the_twelve.is_none()
            && view.fangio_shaded.is_none()
            && view.fangio.is_none()
    }) {
        let words = match name {
            "section:event" => format!(
                "{words} · CARD {}, {}",
                view.current_card,
                view.cards.current.title.to_uppercase(),
            ),
            "section:operations" if directorio => "OPERATIONS".into(),
            _ => words.into(),
        };
        let label = text(
            commands,
            art,
            Prose::named(words),
            rx(fig::ROW_X),
            ry(top),
            rs(fig::ROW_W),
            rs(fig::CAPS_SIZE),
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
            rs(fig::CAPS_SIZE) * s,
            rs(fig::CAPS_SPACING) * s,
            None,
        );
        part(commands, label, name);
    }
    let column = panel_lines(view);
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
    let withdrawal = pending_withdrawal(view, ui);
    let withdrawal_top = record_rows_top(view).unwrap_or(fig::ROWS[0]);
    for (choice, top) in panel_rows(view, ui).chain(withdrawal.map(|c| (c, withdrawal_top))) {
        let act = choice.action();
        let name = format!("option:{act}");
        let (label, pill) = row_presentation(view, choice);
        let label_lines = wrapped_label(choice);
        let row = rect(
            fig::ROW_X,
            top,
            fig::ROW_W,
            row_height(label_lines.as_deref()),
        );
        // A playable option has the paper plate; the others only a pickable area, and so
        // does an agent's, which the human may read (#206).
        let offered = ui.can_confirm(choice);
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
        let control = if withdrawal.is_some_and(|withdraw| withdraw.id == choice.id) {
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
        commands
            .entity(node)
            .insert((control, Part(name.clone())))
            .observe(super::click);
        let accompanies = choice.accompanies.is_some();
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
        let wide_pill = act == "terror:kidnap" && !matches!(view.current_card, 20 | 22);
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
        let wrapped = label_lines.as_ref().map(|lines| lines.join("\n"));
        let words = text(
            commands,
            art,
            Prose::named(wrapped.as_deref().unwrap_or(label)),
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
            .insert(TextColor(if choice.supported { INK } else { QUIET }));
        if wrapped.is_some() {
            commands.entity(words).insert(TextLayout::no_wrap());
        }
        style(
            commands,
            words,
            art,
            offered,
            rs(size) * s,
            0.,
            wrapped.map(|_| rs(fig::LABEL_LINE) * s),
        );
        part(commands, words, &format!("{name}-label"));
        if let Some(pill) = pill {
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
            part(commands, plate, &format!("pill:{act}"));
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
            part(commands, words, &format!("pill:{act}-label"));
        } else if matches!(act, "pass" | "government:pass" | "terror")
            || (view.current_card == 17 && Faction::from_pass_action(act).is_some())
        {
            // Pass shows its gain from the game's own label; Terror its unit cost.
            let value = if Faction::from_pass_action(act).is_some() {
                choice
                    .label
                    .split_once(" · ")
                    .map_or(String::new(), |(_, v)| v.to_owned())
            } else {
                format!("{} per space", resources(crate::TERROR_COST))
            };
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
            part(commands, words, &format!("{name}-value"));
        }
    }
    if let Some(strip) = super::seat_cards::strip(view, ui) {
        let hint = strip_hint(view, ui, strip);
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
fn strip_hint(
    view: &Observation,
    ui: &Interface,
    (faction, state): (Faction, crate::faction_seats::SeatState),
) -> Option<String> {
    let mut options = panel_options(view, ui).peekable();
    options.peek()?;
    let own_cash = |choice: &Choice| {
        crate::game::cash_transfer::is_transfer(choice.action()) && ui.can_confirm(choice)
    };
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
    } else if matches!(view.current_card, 20..=22)
        && state == crate::faction_seats::SeatState::BuildEnds
    {
        "Hover or focus an option for its briefing.".to_owned()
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

/// The full-width primary action at the panel's foot (FigCraft `choice-commit`): the
/// action choice's commit, and Continue Terror on the presented Kidnap die (#74, the
/// die-presented frame). Its parts are `part_name` and `part_name-label`. `down` moves
/// it below its authored place when the panel grows ([`panel_growth`], in frame units).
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
    primary_with(
        commands,
        art,
        control,
        Prose::named(label),
        enabled,
        if enabled {
            "atlas-choice-commit.png"
        } else {
            "atlas-choice-commit-disabled.png"
        },
        part_name,
        down,
        s,
        o,
    );
}

/// The primary action with its plate and words given: EX-A's commit uses AC-B's
/// plates, or TM-B's giver-coloured primary for a pending request (#84).
#[allow(clippy::too_many_arguments)]
pub(super) fn primary_with(
    commands: &mut Commands,
    art: &Art,
    control: Control,
    label: Prose,
    enabled: bool,
    plate: &str,
    part_name: &str,
    down: f32,
    s: f32,
    o: Vec2,
) {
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
        label,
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

/// The BRIEFING ribbon hanging from the panel's top edge while 26July executes Terror.
pub(super) fn ribbon(commands: &mut Commands, art: &Art, s: f32, o: Vec2) {
    let [x, y, w, h] = fig::RIBBON;
    let node = picture(
        commands,
        art,
        "atlas-briefing-ribbon.png",
        rect(fig::PANEL[0] + x, fig::PANEL[1] + y, w, h),
        s,
        o,
        4,
    );
    commands
        .entity(node)
        .remove::<Pickable>()
        .insert((
            Control {
                name: "briefing-ribbon".into(),
                choice: false,
                action: Action::Ribbon,
            },
            Part("briefing-ribbon".into()),
        ))
        .observe(super::click);
}

/// A click on an option row, the ribbon or a tab. None of them changes the match.
pub(super) fn activate(ui: &mut Interface, action: &Action) {
    match action {
        Action::Pin(option) => {
            ui.choice.pinned = if ui.choice.pinned.as_deref() == Some(option) {
                None
            } else {
                Some(option.clone())
            };
            ui.choice.drawn = false;
            // A step pinned during Terror takes the tag's place from the ribbon's tag.
            ui.choice.ribbon = false;
        }
        Action::Ribbon => ui.choice.ribbon = !ui.choice.ribbon,
        Action::Tab(option) => ui.choice.tab = Some(option.clone()),
        _ => {}
    }
    ui.dirty = true;
}

/// The controls Tab moves through, in order, by their seat names, each with what
/// Enter does to it: the panel's; the spaces the map offers (#168); the marker supply
/// (#173) and the Available Forces ledger's four rows above the panel, whose tags
/// focus opens as hover does (#160); Draft dispatch when available; the current and preview card (#139) and
/// the two piles (#144), whose tags it opens too; the card's editions (#208); the seat
/// controls (#206); and last Save · quit, whose tag focus opens too and which Enter
/// activates (#174).
fn focusable(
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
    controls
        .extend(super::cards::Slot::ALL.map(|slot| (slot.name().to_owned(), Action::Card(slot))));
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
fn panel_focusable(view: &Observation, ui: &Interface) -> Vec<(String, Action)> {
    if let Some(advance) = view.choices.iter().find(|c| c.action() == "advance-card") {
        return vec![(
            advance.id.clone(),
            Action::Decision(advance.owner, view.revision),
        )];
    }
    match view.action {
        _ if matches!(view.current_card, 18 | 22)
            || (view.current_card == 17
                && !view.card_complete()
                && !(view.action == ActionChoice::Terror && !view.finished))
            || view.action == ActionChoice::Open
            || view.eligibility.directorio_handoff()
            || view.event.as_ref().is_some_and(EventProgress::pending) =>
        {
            let withdrawal = pending_withdrawal(view, ui)
                .map(|c| (c.id.clone(), Action::Decision(c.owner, view.revision)));
            let options = || {
                panel_options(view, ui).map(|c| {
                    (
                        format!("option:{}", c.action()),
                        Action::Pin(c.action().into()),
                    )
                })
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
        ActionChoice::Terror if view.executing.is_some() => {
            let mut controls = super::execution::focusable(view, ui);
            controls.push(("briefing-ribbon".to_owned(), Action::Ribbon));
            if ui.choice.ribbon {
                controls.extend(
                    fig::TABS.map(|(option, ..)| (tab_name(option), Action::Tab(option.into()))),
                );
            }
            controls
        }
        _ => super::seat_cards::strip_focusable(view, ui)
            .into_iter()
            .collect(),
    }
}

fn tab_name(option: &str) -> String {
    format!("briefing-tab:{}", option.trim_start_matches("terror:"))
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

/// Keyboard reach: Tab and Shift+Tab move focus through the options, the commit, the
/// ribbon and its tabs, the spaces the map offers and an open space popover's rows and
/// button; Enter or Space activates the focused one as a click would; Escape unpins
/// the briefing or closes the ribbon's tag, and closes an open space or piece popover,
/// leaving focus on a closed space popover's space (#168).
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
    let activation_keys = [KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space];
    let tab = keys.just_pressed(KeyCode::Tab);
    let enter = keys.any_just_pressed(activation_keys);
    let escape = keys.just_pressed(KeyCode::Escape);
    if !(tab || enter || escape) || play.session.is_none() {
        return;
    }
    // The transfer modal takes the keyboard while it is shown (`transfer::keys`), and so
    // does a presented Kidnap die: Space or Enter skips it, then continues (#74).
    let game = play.game();
    if super::transfer::shown(game.transfer.as_ref(), game.owner(), &ui)
        || super::die::presented(game.revision, game.kidnap.as_ref(), game.attack, &roll).is_some()
    {
        return;
    }
    let view = play.game().observe();
    if escape {
        // An open card tag closes first, and alone (#139).
        if super::cards::escape(&mut ui) {
            ui.dirty = true;
            return;
        }
        // Then the sheet with a seat's line, and alone (#206).
        if ui.line.take().is_some() {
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
        if ui.choice.pinned.is_some() {
            ui.choice.pinned = None;
        } else {
            ui.choice.ribbon = false;
        }
        ui.dirty = true;
        return;
    }
    let flying = advance.in_the_air(&view, time.elapsed_secs_f64());
    let dispatch = proclamation_composer::entry_available(&view, &ui, &roll, flying);
    let order = focusable(&view, &ui, &targeting, &popover, dispatch);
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
    for key in activation_keys {
        keys.clear_just_pressed(key);
    }
    match action {
        Action::ComposeProclamation(proclamation_composer::Press::Open) => {
            proclamation_composer::open(&play, &mut ui);
        }
        Action::Pin(_) | Action::Ribbon | Action::Tab(_) => {
            activate(&mut ui, &action);
            // Whichever opened last wins (orchestrator implementation judgement, #58):
            // the ribbon's tag, or a step's tag pinned from its row (#84).
            let step = matches!(action, Action::Pin(_)) && view.action == ActionChoice::Terror;
            if (ui.choice.ribbon && matches!(action, Action::Ribbon))
                || (step && ui.choice.pinned.is_some())
            {
                popover.close_all();
            }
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
        // takes the pressed one's place on the card.
        Action::Seat(press) => {
            ui.presses.push(press);
            if focused.starts_with("seat:")
                && let Some(next) = super::seat_cards::focus_after(press)
            {
                ui.choice.focus = Some(next);
            }
        }
        _ => {}
    }
}

/// What the tag shows now: at the action choice, the hovered option, else the
/// focused one, else the pinned one; during Terror, the ribbon's open tab, else the
/// hovered, focused or pinned step (#84). A space or piece popover wins over a step's
/// tag (the owner's clash rule, extended to step tags), and the transfer modal hides
/// it. Returns the option or step, whether it is pinned, and whether it is the
/// ribbon's tag.
fn wanted(game: &Game, ui: &Interface, popover: bool) -> Option<(String, bool, bool)> {
    let (prefix, tag) = kept(game, ui, popover)?;
    if tag.as_ref().is_some_and(|(_, ribbon)| *ribbon) {
        return tag.map(|(option, ribbon)| (option, true, ribbon));
    }
    let hovered = match ui.hover.visible() {
        Some(Target::Choice(name)) => name.strip_prefix(prefix).map(str::to_owned),
        _ => None,
    };
    let focused = ui
        .choice
        .focus
        .as_deref()
        .and_then(|f| f.strip_prefix(prefix))
        .map(str::to_owned);
    let pinned = tag.map(|(option, _)| option);
    let option = hovered.or(focused).or_else(|| pinned.clone())?;
    let pinned = pinned.as_ref() == Some(&option);
    Some((option, pinned, false))
}

/// Whether the human keeps a briefing open: the ribbon's tag, or a pinned option or step.
/// A tag that a step's opening drew pinned is not theirs.
pub(super) fn opened(game: &Game, ui: &Interface, popover: bool) -> bool {
    kept(game, ui, popover)
        .and_then(|(_, tag)| tag)
        .is_some_and(|(_, ribbon)| ribbon || !ui.choice.drawn)
}

/// The prefix of the options a tag may show now, and the tag that stays open without a
/// hover or focus: its option, and whether it is the ribbon's. `None` while no tag shows.
fn kept(
    game: &Game,
    ui: &Interface,
    popover: bool,
) -> Option<(&'static str, Option<(String, bool)>)> {
    let (prefix, ribbon) = match game.action {
        _ if game.current_card() >= 18 => ("option:", false),
        _ if game.card_17_settled() => return None,
        ActionChoice::Open => ("option:", false),
        ActionChoice::Pass => ("option:", false),
        ActionChoice::Terror if game.m26_action_ended => ("option:", false),
        _ if game.event.as_ref().is_some_and(EventProgress::pending) => ("option:", false),
        ActionChoice::Terror if ui.choice.ribbon => {
            return Some(("step:", Some((ui.choice.tab().to_owned(), true))));
        }
        ActionChoice::Terror => ("step:", true),
    };
    if (ribbon
        || game.current_card() >= 18
        || game.event.as_ref().is_some_and(EventProgress::pending))
        && (popover || super::transfer::shown(game.transfer.as_ref(), game.owner(), ui))
    {
        return None;
    }
    Some((
        prefix,
        ui.choice.pinned.clone().map(|pinned| (pinned, false)),
    ))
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

/// What [`draw`] last drew: the revision, the shown option (pinned, with tabs), the
/// open tab, the factions the human plays, on which the rows' places depend, and the
/// window size.
type Drawn = (
    u64,
    Option<(String, bool, bool)>,
    String,
    [bool; 4],
    [u32; 2],
);

/// A row of remedy chips in the tag, HF-A's chip plate hugging each remedy.
fn chips(commands: &mut Commands, art: &Art, chips: &[String], at: Vec2, s: f32) -> Entity {
    use super::execution::fig as ex;
    let row = commands
        .spawn((
            Tag,
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x),
                top: px(at.y),
                flex_direction: FlexDirection::Row,
                column_gap: px(rs(ex::CHIP_GAP) * s),
                ..default()
            },
            GlobalZIndex(6),
            Pickable::IGNORE,
        ))
        .id();
    for chip in chips {
        let plate = commands
            .spawn((
                Node {
                    height: px(rs(ex::CHIP_H) * s),
                    padding: UiRect::horizontal(px(rs(ex::CHIP_PAD) * s)),
                    align_items: AlignItems::Center,
                    flex_shrink: 0.,
                    ..default()
                },
                Part(format!("briefing-chip:{chip}")),
                Pickable::IGNORE,
            ))
            .id();
        let backdrop = commands
            .spawn(super::execution::backdrop(
                art,
                "atlas-popover-chip.png",
                6.,
                s,
            ))
            .id();
        commands.entity(plate).add_child(backdrop);
        let words = commands
            .spawn((
                Tag,
                Text::new(chip.clone()),
                emblems::Plain(chip.clone()),
                TextFont {
                    font: art.font.clone().into(),
                    font_size: (rs(ex::CHIP_SIZE) * s).into(),
                    ..default()
                },
                TextColor(INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(plate).add_child(words);
        commands.entity(row).add_child(plate);
    }
    row
}

/// The state [`draw`] draws from: it draws again when this changes.
fn drawn(
    revision: u64,
    wanted: Option<&(String, bool, bool)>,
    ui: &Interface,
    size: [f32; 2],
) -> Drawn {
    let tab = if wanted.is_some_and(|w| w.2) {
        ui.choice.tab().to_owned()
    } else {
        String::new()
    };
    let size = size.map(f32::to_bits);
    (revision, wanted.cloned(), tab, ui.played(), size)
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
    let Some((option, pinned, tabs)) = wanted else {
        return;
    };
    let view = game.observe();
    let choosing = uses_briefing_tag(&view);
    let content = if tabs || choosing {
        briefing::content(&view, &option)
    } else {
        super::execution::tag(&view, &ui, &option)
    };
    let Some(briefing) = content else {
        return;
    };
    let s = reference_pixel(&window);
    let o = Vec2::new(window.width() - WIDTH * s, 0.);
    let at = |x: f32, y: f32| o + Vec2::new(rx(x), ry(y)) * s;
    // The active row's outline: an option at the action choice, or a step during
    // Terror (the step a mode holds open is outlined by the panel itself).
    let row = if choosing {
        option_row(&view, &ui, &option)
    } else if super::execution::held(&view) == Some(option.as_str()) {
        None
    } else {
        super::execution::row(&view, &option)
    };
    if !tabs && let Some([x, y, w, h]) = row {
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
    // The tag's plate, text, tabs and pin on one layer, so nothing draws between them
    // (#354); the active row's outline stays on the panel's.
    let layer = layers::layer(&mut commands, 7, Tag);
    let tag_x = fig::PANEL[0] - fig::TAG_GAP - fig::TAG_W;
    let left_x = tag_x + fig::PAD[3];
    let width = fig::TAG_W - fig::PAD[1] - fig::PAD[3];
    let mut y = fig::PANEL[1] + fig::PAD[0];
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
    if tabs {
        let mut x = left_x;
        for (tab, label, w) in fig::TABS {
            let active = tab == option;
            let key = format!(
                "atlas-briefing-tab-{}{}.png",
                label.to_lowercase(),
                if active { "-active" } else { "" }
            );
            let plate = picture(
                &mut commands,
                &art,
                &key,
                rect(x, y, w, fig::TAB_H),
                s,
                o,
                6,
            );
            let name = tab_name(tab);
            layers::onto(&mut commands, layer, plate, 6);
            commands
                .entity(plate)
                .remove::<(UiRoot, Pickable)>()
                .insert((
                    Tag,
                    Control {
                        name: name.clone(),
                        choice: false,
                        action: Action::Tab(tab.into()),
                    },
                    Part(name),
                ))
                .observe(super::click);
            let label = words(
                &mut commands,
                label,
                x + fig::TAB_TEXT[0],
                y + fig::TAB_TEXT[1],
                w - fig::TAB_TEXT[0],
                fig::TAB_SIZE,
                if active { PAPER } else { INK },
                true,
                0.,
            );
            commands.entity(label).insert(ZIndex(7));
            x += w + fig::TAB_GAP;
        }
        y += fig::TAB_H + fig::GAP;
    }
    // The title ends a gap before the reference and wraps below it (#355).
    let column = title_column(briefing.rule);
    let lines = column.lines(&briefing.title, &[false; 4]);
    let title = words(
        &mut commands,
        &lines.join("\n"),
        left_x,
        y,
        column.width,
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
    y += fig::TITLE_LINE * lines.len() as f32 + fig::GAP;
    let separator = picture(
        &mut commands,
        &art,
        "atlas-briefing-rule.png",
        rect(left_x, y, width, fig::SEPARATOR),
        s,
        o,
        6,
    );
    layers::onto(&mut commands, layer, separator, 6);
    spawned.push((separator, "briefing-separator".into()));
    y += fig::SEPARATOR + fig::GAP;
    let mut seen = [false; 4];
    let faction = if choosing { view.owner } else { Faction::M26 };
    // Items are numbered across the tag's lists: DONE's, then ON COMMIT's.
    let mut n = 0;
    for entry in &briefing.entries {
        let label = words(
            &mut commands,
            &entry.label,
            left_x,
            y,
            width,
            fig::CAPS_SIZE,
            QUIET,
            true,
            fig::CAPS_SPACING,
        );
        y += fig::ENTRY_VALUE_TOP;
        if let (kind, Some(slug)) = (entry.kind, entry.kind.slug()) {
            // A result list (spec #353): its rule at the column's left, beside the
            // plate's faction bar, and each item after its mark.
            let name = format!("briefing-results-label:{slug}");
            commands.entity(label).insert(results::Listed {
                part: name.clone(),
                kind,
                items: entry.items.clone(),
            });
            spawned.push((label, name));
            let top = y;
            let [mx, my, mw, mh] = fig::TAG_COMMIT_MARK;
            let [tx, tw] = fig::TAG_COMMIT_TEXT;
            for item in &entry.items {
                n += 1;
                if let Some(mark) = kind.mark() {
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
                    spawned.push((mark, format!("briefing-results-mark:{n}")));
                }
                let lines = TAG_ITEM.lines(item, &seen);
                let p = at(left_x + tx, y);
                let value = run(
                    &mut commands,
                    &art,
                    &lines.join("\n"),
                    &mut seen,
                    [p.x, p.y, rs(tw) * s],
                    rs(fig::VALUE_TEXT_SIZE) * s,
                    rs(fig::VALUE_LINE) * s,
                    6,
                );
                commands.entity(value).insert(kind);
                layers::onto(&mut commands, layer, value, 6);
                spawned.push((value, format!("briefing-result:{n}")));
                y += fig::VALUE_LINE * lines.len() as f32;
            }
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
            y += fig::GAP;
            continue;
        }
        spawned.push((label, format!("briefing-label:{}", entry.label)));
        if !entry.text.is_empty() {
            // A labelled rule note follows the lists in grey italic; an instruction
            // stays in ink (spec #353).
            let note = entry.kind == results::LineKind::RuleNote;
            let lines = if note {
                VALUE_NOTES.lines(&entry.text, &seen)
            } else {
                VALUES.lines(&entry.text, &seen)
            };
            let p = at(left_x, y);
            let value = run_in(
                &mut commands,
                &art,
                &lines.join("\n"),
                &mut seen,
                [p.x, p.y, rs(width) * s],
                [rs(fig::VALUE_TEXT_SIZE) * s, rs(fig::VALUE_LINE) * s],
                6,
                note,
            );
            layers::onto(&mut commands, layer, value, 6);
            commands.entity(value).insert(entry.kind);
            spawned.push((value, format!("briefing-value:{}", entry.label)));
            y += fig::VALUE_LINE * lines.len() as f32;
        }
        if !entry.chips.is_empty() {
            let row = chips(&mut commands, &art, &entry.chips, at(left_x, y), s);
            layers::onto(&mut commands, layer, row, 6);
            spawned.push((row, format!("briefing-chips:{}", entry.label)));
            y += super::execution::fig::CHIP_H;
        }
        y += fig::GAP;
    }
    let list_last = briefing
        .entries
        .last()
        .is_some_and(|entry| entry.kind.heading().is_some());
    if briefing.rules.is_empty() && list_last {
        // A result list keeps the gap below it, as the frame "Briefing · Profit Close,
        // ON COMMIT (#358)" draws the plate 75.6 units below its last item.
        y += fig::PAD[2];
    } else if briefing.rules.is_empty() {
        y += fig::PAD[2] - fig::GAP;
    } else {
        // The rules line is the tag's rule note, in grey Lato Italic (spec #353).
        let lines = RULES.lines(&briefing.rules, &[false; 4]);
        let p = at(left_x, y);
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
        y += fig::RULES_LINE * lines.len() as f32 + fig::PAD[2];
    }
    let height = y - fig::PANEL[1];
    let plate = picture(
        &mut commands,
        &art,
        &format!("atlas-victory-tag-{}.png", faction.slug()),
        rect(tag_x, fig::PANEL[1], fig::TAG_W, height),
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
        Shown {
            briefing,
            pinned,
            tabs: if tabs {
                fig::TABS.iter().map(|(o, ..)| (*o).to_owned()).collect()
            } else {
                vec![]
            },
        },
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
        "ribbon": ui.choice.ribbon,
        "tab": ui.choice.tab(),
    })
}

#[cfg(test)]
mod tests {
    /// #656: a Special Activity follows the `DONE` entries that committed before it. The
    /// played routes in `execution::tests` reach no Special Activity between two
    /// Activations, after a free Assault or inside a Civic Action; these entries stand in.
    #[test]
    fn a_special_activity_follows_the_entries_committed_before_it() {
        use crate::OperationProgress;
        let entries = |parts: &[&str]| -> Vec<(String, String)> {
            parts
                .iter()
                .map(|part| ((*part).to_owned(), String::new()))
                .collect()
        };
        let at = |parts: &[&str], paid, activations, follow_up| {
            super::committed_before(
                &entries(parts),
                OperationProgress {
                    paid,
                    activations,
                    follow_up,
                },
            )
        };
        let garrison = [
            "garrison-paid",
            "garrison-move:0",
            "garrison-move:1",
            "garrison-activate:ec-oriente-sierra",
            "garrison-activate:ec-havana-matanzas",
            "garrison-assault-done",
        ];
        assert_eq!(at(&garrison, 0, 0, false), 0, "before Garrison pays");
        assert_eq!(at(&garrison, 1, 0, false), 3, "after its moves");
        assert_eq!(at(&garrison, 1, 1, false), 4, "between its Activations");
        assert_eq!(at(&garrison, 1, 2, false), 5, "before its free Assault");
        assert_eq!(at(&garrison, 1, 2, true), 6, "after its free Assault");
        let train = [
            "train-done:havana",
            "train-done:camaguey-province",
            "train-civic-done",
        ];
        assert_eq!(at(&train, 1, 0, false), 1, "between paid spaces");
        assert_eq!(at(&train, 2, 0, false), 2, "before the Civic Action");
        // A Civic Action that had begun is one entry, listed before the Special Activity.
        assert_eq!(
            at(&train, 2, 0, true),
            3,
            "inside or after the Civic Action"
        );
        let assault = ["assault-record:havana", "assault-record:santiago"];
        assert_eq!(at(&assault, 0, 0, false), 0, "before Assault pays");
        assert_eq!(at(&assault, 1, 0, false), 1, "between its spaces");
        assert_eq!(at(&assault, 2, 0, false), 2, "after its spaces");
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
            panel_title(&game.observe(), false)
        };
        assert_eq!(
            title(&[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente",
                "end-terror",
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
                "terror:oriente",
                "end-terror",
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
            let (label, pill) = listing(choice.action());
            assert!(!label.is_empty(), "{}", choice.id);
            assert_eq!(pill.is_none(), choice.supported, "{}", choice.id);
        }
    }

    /// The commit follows the pinned option: Pass and Terror commit their choice;
    /// an option not in this task is refused with the game's own explanation.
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
        let ribbon = order.iter().position(|n| n == "briefing-ribbon").unwrap();
        assert_eq!(
            order[ribbon..ribbon + 4],
            [
                "briefing-ribbon",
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
        // Removal and End Terror follow the Resource Terror's first space needs (#563).
        for steps in [
            &["kidnap"][..],
            &["transfer"],
            &["transfer", "ask:3:1", "authorize:1", "remove"],
            &[
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente",
                "end-terror",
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
        // During Terror (#84): every listed step, the commit, then the ribbon, then
        // the spaces the map offers (#168), which are Terror's only targets (#171).
        let mut game = Game::opening();
        game.submit(Faction::M26, 0, "0:terror").unwrap();
        let mut ui = Interface::default();
        assert_eq!(
            names(&game.observe(), &ui),
            [
                "step:kidnap",
                "step:transfer",
                "step:remove",
                "step:end-terror",
                "step:back-to-choice",
                "execution-commit",
                "briefing-ribbon",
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
        ui.choice.ribbon = true;
        let order = names(&game.observe(), &ui);
        assert_eq!(
            order[order.len() - 19..],
            [
                "briefing-ribbon",
                "briefing-tab:kidnap",
                "briefing-tab:terror",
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

    /// The row of an agent's own open step that the human pins holds the agent's choice,
    /// and its commit leaves the pin; the tag a step of the human's own opened pinned does
    /// neither (#197's review).
    #[test]
    fn a_step_the_human_pins_is_theirs_whoever_opened_it() {
        for (step, then) in [
            ("kidnap", "kidnap:cancel"),
            ("transfer", "back"),
            ("remove", "done-removal"),
        ] {
            let mut game = crate::terror_chosen(Game::opening());
            // A removal waits for the Resource Terror's first space needs (#563).
            for action in ["transfer", "ask:3:1", "authorize:1"] {
                decide(&mut game, action);
            }
            decide(&mut game, step);
            let open = game.observe();
            let mut closed = game.clone();
            decide(&mut closed, then);
            let closed = closed.observe();

            let mut ui = Interface::default();
            ui.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
            ui.choice.agent_decided(&open);
            assert!(!opened(&game, &ui, false), "{step} draws nothing pinned");
            activate(&mut ui, &Action::Pin(step.into()));
            assert!(opened(&game, &ui, false), "{step} is pinned by hand");
            ui.choice.agent_decided(&closed);
            assert_eq!(ui.choice.pinned.as_deref(), Some(step));
            activate(&mut ui, &Action::Pin(step.into()));
            assert!(!opened(&game, &ui, false), "{step} is put away");

            // Handed over with the step open: what the decision drew is no one's pin.
            let mut ui = Interface::default();
            ui.choice.decided(&open);
            ui.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
            assert!(!opened(&game, &ui, false), "{step} is only open");
            let drawn = ui.choice.pinned.clone();
            assert_eq!(drawn.is_some(), step != "remove");
            if drawn.is_some() {
                // Closed and pinned again, it is the human's.
                let mut pressed = Interface {
                    seats: ui.seats,
                    ..default()
                };
                pressed.choice.decided(&open);
                for _ in 0..2 {
                    activate(&mut pressed, &Action::Pin(step.into()));
                }
                assert!(opened(&game, &pressed, false), "{step}");
            }
            ui.choice.agent_decided(&closed);
            assert_eq!(ui.choice.pinned, None, "{step} goes with its step");
        }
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
            "terror:santiago",
            "end-terror",
            "event:unshaded",
            "",
        ] {
            let view = game.observe();
            for pinned in [
                None,
                Some("terror"),
                Some("end-terror"),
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
            "step:end-terror",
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
        actions.push("terror:santiago".into());
        if give > 0 {
            actions.extend(["transfer".to_owned(), format!("give:0:{give}")]);
        }
        actions.extend(
            [
                "end-terror",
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
        // 6 − 5 (Kidnap) + 4 (given) = 5, and a space costs 2 at Firm (R 6.3.1).
        assert_eq!(
            panel_subtitle(&view, Faction::Government, false, false),
            "5 Resources · Firm US Alliance\n2 Resources per space"
        );
        let rows = |view: &Observation| -> Vec<(String, f32)> {
            panel_rows(view, &Interface::default())
                .map(|(c, top)| (c.action().to_owned(), top))
                .collect()
        };
        let pitch = fig::ROWS[2] - fig::ROWS[1];
        // The map line is one line: the rows follow it after the gap.
        let map_line = fig::ASSAULT_MAP_LINE[0];
        let top = map_line + fig::SUBTITLE_LINE + fig::ROWS_GAP;
        assert_eq!(
            rows(&view),
            [
                ("end-assault".to_owned(), top),
                ("transfer".to_owned(), top + pitch),
                ("remove".to_owned(), top + 2. * pitch),
                // Before its first effect an Assault may go back (local policy, #563).
                ("back-to-choice".to_owned(), top + 3. * pitch),
            ]
        );
        let text = assault_lines(&view);
        assert_eq!(
            text.lines,
            [PanelLine {
                name: "assault-map-line".into(),
                kind: LineKind::Instruction,
                words: "Choose a space on the map; its popover pays and resolves.".into(),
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
        let heading = map_line + fig::SUBTITLE_LINE + fig::LIST_GAP;
        assert_eq!(list.top, heading);
        let [_, line, ..] = fig::ASSAULT_RECORD;
        let first = heading + fig::LIST_ITEMS;
        assert_eq!(
            list.items
                .iter()
                .map(|l| (l.name.as_str(), l.kind, l.words.as_str(), l.top))
                .collect::<Vec<_>>(),
            [
                (
                    "assault-record:santiago",
                    LineKind::DoneResult,
                    "Santiago de Cuba · paid 2 Resources · returned 2 26July Guerrillas",
                    first
                ),
                (
                    "assault-record:havana",
                    LineKind::DoneResult,
                    "Havana · paid 2 Resources · closed 1 Casino",
                    first + line
                ),
            ]
        );
        // The items are the authority's summaries, one per paid space.
        assert_eq!(
            list.said,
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
            let rows: Vec<&str> = panel_rows(&view, &Interface::default())
                .map(|(c, _)| c.id.as_str())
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
    /// frame "AC-B panel · Construct, DONE (#357)": the heading at 1077.2, the items at
    /// 1116.6 and 1165.6, the first row at 1257.8. Card 20 is the played Havana tie of
    /// #349's photographs; card 18 is Syndicate's Operation Only after Government's Pass.
    #[test]
    fn construct_lists_each_paid_space_under_done_above_the_rows() {
        let lines = |text: &PanelText| -> Vec<(String, LineKind, String)> {
            text.all_lines()
                .map(|l| (l.name.clone(), l.kind, l.words.clone()))
                .collect()
        };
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
                "syndicate:construct-profit",
            ])
        {
            decide(&mut card_20, action);
        }
        // Nothing paid: the instruction alone, which names Profit on a second line (#703),
        // and the rows 16 px under it.
        let open = card_20.observe();
        let text = panel_lines(&open);
        assert_eq!(
            lines(&text),
            [(
                "construct-map-line".to_owned(),
                LineKind::Instruction,
                format!(
                    "{} You may also\nuse Profit.",
                    super::super::execution::MAP_LINE
                )
            )]
        );
        near(first_row(&open), 1013.6 + 2. * 42. + 43.2);

        let mut card_18 = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:construct",
        ] {
            decide(&mut card_18, action);
        }
        // Card 20's Construct may still use Profit, so its instruction names it (#703).
        for (mut game, paid, profit) in [
            (
                card_20,
                [
                    ("santiago", "Santiago de Cuba"),
                    ("pinar-del-rio", "Pinar del Río"),
                ],
                " You may also use Profit.",
            ),
            (
                card_18,
                [("camaguey-city", "Camagüey City"), ("havana", "Havana")],
                "",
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
                        format!("Choose another space or finish Construct.{profit}")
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
            near(list.top, 1077.2);
            near(list.items[0].top, 1116.6);
            near(list.items[1].top, 1165.6);
            near(first_row(&view), 1257.8);
            // One paid space per item (corrections item 12), each drawn on one line
            // with no doubled punctuation.
            for item in &list.items {
                assert!(!item.words.contains('\n') && !item.words.contains(".."));
            }
            assert_eq!(list.said, [placed(paid[0].1), placed(paid[1].1)]);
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
                "syndicate:construct-profit",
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
        // Measured in the item column, the record fits on one line.
        assert_eq!(list.items[1].words.lines().count(), 1);
        assert_eq!(
            list.items
                .iter()
                .map(|i| (i.name.as_str(), i.kind, i.words.replace('\n', " ")))
                .collect::<Vec<_>>(),
            [
                (
                    "construct-record:las-villas",
                    LineKind::DoneResult,
                    "Las Villas · paid 5 Resources · placed 1 closed Casino".to_owned()
                ),
                (
                    "profit-record",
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
                .zip(&list.said)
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
        let lines = |text: &PanelText| -> Vec<(String, LineKind, String)> {
            text.lines
                .iter()
                .take(1)
                .chain(text.lists.iter().flat_map(|l| &l.items))
                .chain(text.lines.iter().skip(1))
                .map(|l| (l.name.clone(), l.kind, l.words.replace('\n', " ")))
                .collect()
        };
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
            commit.said,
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
        text.done((0..13).map(|i| (format!("assault-record:{i}"), "Havana".to_owned())));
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
            order[..18],
            [
                "option:end-assault",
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
        assert_eq!(order[18], "marker-supply");
        // With Government short of the cost, Havana and Santiago are blocked and still
        // come before the no-effect spaces.
        let short = assault(0).observe();
        let order = stops(&short, &ui, &aim(&short), &Popover::default());
        assert_eq!(
            order[5..8],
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
            .map(|e| (e.label, e.kind, e.text, e.items))
            .collect()
    }

    /// Each kinded line of a column in the order drawn, lists' items included.
    fn kinds(text: &PanelText) -> Vec<(String, LineKind, String)> {
        let mut lines: Vec<&PanelLine> = text.all_lines().collect();
        lines.sort_by(|a, b| a.top.total_cmp(&b.top));
        lines
            .into_iter()
            .map(|l| (l.name.clone(), l.kind, l.words.replace('\n', " ")))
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
    /// Guerrillas, in map order. 26July's box was recorded at End Terror, so the Event
    /// records no box of its own here (the 0577 review's item 6).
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
        // Eligibility R 2.3.7 adjusts for card 18 (26July executed Terror and
        // Directorio the Event, so both are Ineligible; Government and Syndicate took
        // no Operation or Event, so both are Eligible), then the card's own "26July
        // Ineligible through next card".
        let mut on_resolve = expected.clone();
        on_resolve.extend(
            [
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
        assert!(!panel_subtitle(&pending, Faction::Directorio, true, false).contains("Pending"),);
        let text = panel_lines(&pending);
        let [list] = text.lists.as_slice() else {
            panic!("one ON COMMIT list: {text:?}");
        };
        assert_eq!(list.kind, LineKind::ON_COMMIT);
        assert_eq!(list.said, on_resolve);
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

    /// #545: after four Passes, Pact of Caracas opens at 26July's decision, which this
    /// build does not play. The panel says so in its subtitle and on its disabled
    /// commit, rather than inviting a click on options that are not there; card 18
    /// reached by the one route that plays on keeps its usual subtitle.
    #[test]
    fn a_stopping_card_18_opening_says_where_the_build_stops() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:pass",
            "advance-card",
        ] {
            decide(&mut game, action);
        }
        let view = game.observe();
        assert_eq!((view.current_card, view.owner), (18, Faction::M26));
        assert!(view.choices.is_empty());
        assert!(!view.pact_plays_on);
        let subtitle = panel_subtitle(&view, Faction::M26, false, false);
        assert_eq!(
            subtitle,
            format!(
                "1st Eligible on card 18 · {}\nThis build stops at this decision",
                resources(view.resources[Faction::M26.index()])
            )
        );
        let stop = commit(&view, &Interface::default());
        assert_eq!(stop.label, "This build stops here");
        assert!(!stop.enabled);
        assert!(matches!(
            &stop.action,
            Action::Unsupported(why)
                if why == "26July is 1st Eligible on card 18. This build stops at that decision."
        ));

        // The play-on route (Terror with Kidnap, then Directorio's Event).
        let view = played(9).observe();
        assert_eq!(view.current_card, 18);
        assert!(view.pact_plays_on);
        let subtitle = panel_subtitle(&view, view.owner, false, false);
        assert!(!subtitle.contains("stops"), "{subtitle}");

        // Card 18 settled on that route, Syndicate having Passed: card 19's Eligibility
        // is shown, but the opening still played on and the advance is offered.
        let view = played(10).observe();
        assert_eq!(view.current_card, 18);
        assert!(view.eligibility.next_card.is_some());
        assert!(view.pact_plays_on);
        assert_eq!(
            view.choices.iter().map(Choice::action).collect::<Vec<_>>(),
            ["advance-card"]
        );
        let subtitle = panel_subtitle(&view, view.owner, false, false);
        assert!(!subtitle.contains("stops"), "{subtitle}");
        let turn = commit(&view, &Interface::default());
        assert_ne!(turn.label, "This build stops here");
    }

    /// #753: the Rally panel names the Special Activity its own Rally has used. After
    /// 26July's Terror with Kidnap, Directorio's Limited Rally still takes none (R 2.3.5).
    #[test]
    fn a_rally_panel_names_only_the_special_activity_its_rally_used() {
        let funded = ["rally", "transfer", "ask:3:1", "authorize:1"];
        let after_kidnap = ["terror", "kidnap", "kidnap:roll", "terror:santiago"];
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
                "Without a Special Activity",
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
                    &["end-terror", "directorio:limited-operation"],
                ]
                .concat(),
                Faction::Directorio,
                "Without a Special Activity",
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
                panel_subtitle(&view, faction, false, false),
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
                    "Government Passed · +3 Resources ({} → {government})",
                    government - 3
                )
                .as_str()
            )
        );
        let subtitle = panel_subtitle(&view, Faction::Syndicate, false, false);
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

    /// #360, #359's Exception 1: once the Manifesto is complete, Directorio decides.
    /// The four outcomes record 26July's ended Event, not Directorio's action, so they
    /// are rule notes in the order decided (R 5.1, card 19's order), words kept, and
    /// the panel draws no list.
    #[test]
    fn the_manifesto_s_records_are_rule_notes_while_directorio_decides() {
        let view = played(16).observe();
        assert_eq!(view.owner, Faction::Directorio);
        let text = panel_lines(&view);
        assert!(text.lists.is_empty());
        let lines = kinds(&text);
        assert_eq!(lines.len(), 4);
        for (name, kind, _) in &lines {
            assert!(name.starts_with("manifesto-record:"), "{name}");
            assert_eq!(*kind, LineKind::RuleNote);
        }
        let words: Vec<&str> = lines.iter().map(|l| l.2.as_str()).collect();
        assert!(words[0].ends_with("· declined placement"), "{words:?}");
        assert!(words[1].ends_with("· Camagüey Province"), "{words:?}");
        assert!(words[2].ends_with("· Havana"), "{words:?}");
        assert!(words[3].ends_with("· declined placement"), "{words:?}");
        // The first note stands at the map line's place; the rows follow the last.
        assert_eq!(text.lines[0].top, fig::ASSAULT_MAP_LINE[0]);
        let first_row = panel_rows(&view, &Interface::default()).next().unwrap().1;
        assert_eq!(first_row, text.bottom.unwrap() + fig::ROWS_GAP);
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
                "m26:event",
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
            list.said,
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
        assert_eq!(list.said, ["Camagüey Province · paid 1 Resource"]);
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
                    "Choose a space on the map or finish Rally.".to_owned()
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
                "Government · Eligible for card 20 · took no Operation or Event",
                "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible",
                "Directorio · Ineligible for card 20 · executed Rally",
                "Syndicate · Eligible for card 20 · took no Operation or Event",
            ]
        );
    }

    /// #360 on card 20 (#349's played position): Syndicate's Pass lists its commit
    /// under ON COMMIT; once Syndicate has Passed, Government decides, and Syndicate's
    /// Pass and The Twelve's return are rule notes (#359's Exception 1).
    #[test]
    fn card_20_s_pass_lists_its_commit_and_the_records_become_notes() {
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
        let subtitle = panel_subtitle(&view, Faction::Government, false, false);
        assert!(subtitle.starts_with("Government has "), "{subtitle}");
        let text = panel_lines(&view);
        assert_eq!(
            kinds(&text),
            [(
                "twelve-record".to_owned(),
                LineKind::RuleNote,
                "26July · The Twelve · Havana · 1 Directorio Underground and 1 Syndicate Underground to Available".to_owned()
            )]
        );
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
                "Santiago de Cuba · returned 2 26July Guerrillas".to_owned(),
            ),
            (
                "b".to_owned(),
                "Oriente · returned 1 26July Guerrilla".to_owned(),
            ),
        ]);
        text.list(
            LineKind::ON_COMMIT,
            None,
            [(
                "c".to_owned(),
                "Government becomes Ineligible for card 19".to_owned(),
            )],
        );
        let m26 = Faction::M26.index();
        let government = Faction::Government.index();
        let done = &text.lists[0].before;
        assert!(!done[0][m26]);
        assert!(done[1][m26]);
        let commit = &text.lists[1].before;
        assert!(commit[0][m26] && !commit[0][government]);
        // The second mention is an emblem, the first its name and emblem.
        let second = emblems::segments_after(
            &text.lists[0].items[1].words,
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

    /// #703: card 20's Construct names Profit in each phase that offers **Use Profit**
    /// (R 4.1), and in none once Profit is refused or used. It is the panel test
    /// that docs/agents/special-activities.md, "Later cards", asks for.
    #[test]
    fn card_20_construct_names_profit_while_it_is_offered() {
        const NAMED: &str = " You may also use Profit.";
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

        for (then, line, reading) in [
            (
                &[][..],
                super::super::execution::MAP_LINE,
                super::super::execution::MAP_LINE_READING,
            ),
            (
                &[first, second],
                "Choose another space or finish Construct.",
                "Choose another space or finish Construct.",
            ),
            // 1 Resource is left, so no space can be paid for, but closing Casinos is free.
            (
                &[first, second, third],
                "Finish to record it in the Operation + Special Activity box (local policy).",
                "Finish to record it in the Operation + Special Activity box (local policy).",
            ),
        ] {
            assert_eq!(
                read(then),
                (
                    Some(true),
                    format!("{line}{NAMED}"),
                    format!("{reading}{NAMED}")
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
        let profit = refused.choices.iter_mut().find(|c| c.action() == "profit");
        profit.unwrap().supported = false;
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
                "Records Operation + Special Activity (R 2.3.4)",
                "Government · Eligible for card 21 · took no Operation or Event",
                "26July · Ineligible for card 21 · executed the Event",
                "Directorio · Eligible for card 21 · took no Operation or Event",
                "Syndicate · Ineligible for card 21 · executed Construct",
            ]
        );
        // The 2nd Eligible's box on card 20 is the local policy's, which the note says.
        let rules = briefing::content(&view, "end-construct").unwrap().rules;
        assert!(
            rules.contains("with or without Profit (local policy"),
            "{rules}"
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

    fn row_actions<'a>(view: &'a Observation, ui: &Interface) -> Vec<&'a str> {
        panel_rows(view, ui).map(|(c, _)| c.action()).collect()
    }

    /// Government's Cash, while Syndicate decides (#560, R 4.5.2): its transfers are rows
    /// wherever the human plays Government, with a commit of their own even while an
    /// agent decides, and no rows while an agent plays Government.
    #[test]
    fn a_cash_owner_the_human_plays_has_its_transfers_while_another_faction_decides() {
        let view = card_17_cash().observe();
        assert_eq!(view.owner, Faction::Syndicate);
        for (agents, listed) in [
            (&[][..], true),
            (&[Faction::Syndicate], true),
            (&[Faction::Government], false),
            (&[Faction::Government, Faction::Syndicate], false),
        ] {
            let mut ui = seated(agents);
            let rows = row_actions(&view, &ui);
            assert!(rows.contains(&"end-construct"), "{agents:?}");
            for act in [TO_TROOPS, TO_DIRECTORIO] {
                assert_eq!(rows.contains(&act), listed, "{agents:?}: {rows:?}");
                let stop = format!("option:{act}");
                let stops = panel_focusable(&view, &ui);
                assert_eq!(stops.iter().any(|(name, _)| *name == stop), listed);
            }
            if let Some(strip) = super::super::seat_cards::strip(&view, &ui) {
                assert_eq!(
                    strip_hint(&view, &ui, strip).unwrap(),
                    if listed {
                        "Syndicate's seat decides. You may transfer your own Cash."
                    } else {
                        "Hover an option for its briefing. Only Syndicate's seat can choose."
                    }
                );
            }
            if !listed {
                continue;
            }
            ui.choice.pinned = Some(TO_TROOPS.into());
            assert!(super::super::seat_cards::strip(&view, &ui).is_none());
            let button = commit(&view, &ui);
            assert_eq!(button.label, "Transfer the Cash");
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

    /// Each transfer's row states the holder's faction, the space and the receiver, on
    /// two lines, and the panel grows with them; the briefing states the move, the owner
    /// and the rule.
    #[test]
    fn a_cash_transfer_s_row_and_briefing_state_the_move() {
        let view = card_17_cash().observe();
        let ui = Interface::default();
        let rows: Vec<_> = panel_rows(&view, &ui).collect();
        let at = rows.iter().position(|(c, _)| c.action() == TO_DIRECTORIO);
        let (choice, top) = rows[at.unwrap()];
        assert_eq!(
            wrapped_label(choice).unwrap(),
            [
                "Transfer Government's Cash in Havana to",
                "Directorio Guerrilla · Underground"
            ]
        );
        let (before, above) = rows[at.unwrap() - 1];
        assert!(crate::game::cash_transfer::is_transfer(before.action()));
        let pitch = fig::ROWS[2] - fig::ROWS[1];
        assert!((top - above - (pitch + fig::LABEL_LINE)).abs() < 1e-3);
        let briefing = super::super::briefing::content(&view, TO_DIRECTORIO).unwrap();
        assert_eq!(briefing.title, choice.label);
        assert_eq!(briefing.rule, "R 1.5.1, 4.5.2");
        let said: Vec<&String> = briefing.entries.iter().flat_map(|e| &e.items).collect();
        assert_eq!(
            said,
            [
                "Havana: 1 Cash goes from Government's Police to Directorio's Guerrilla (Underground), Directorio owns it"
            ]
        );
        assert_eq!(check_panel_row_and_commit_fit(&view), [""; 0]);
    }

    /// A Resource request that waits for its giver does not stop the Cash owner (R 4.5.2
    /// "at any time"): the rows stand below the withdrawal, and are out of reach only
    /// under the human's own open transfer window.
    #[test]
    fn cash_transfers_stay_in_the_panel_while_a_resource_request_waits() {
        let mut game = card_17_cash_in(["syndicate:rally", "paid-rally:havana:place:1"]);
        const TO_SYNDICATE: &str =
            "cash-transfer:havana:government:police:1:to:syndicate:underground";
        let all = [TO_TROOPS, TO_DIRECTORIO, TO_SYNDICATE];
        decide(&mut game, "transfer");
        let selecting = game.observe();
        assert!(row_actions(&selecting, &Interface::default()).is_empty());
        let agent_selects = seated(&[Faction::Syndicate]);
        assert_eq!(row_actions(&selecting, &agent_selects), all);
        // Each listed row has an outline, at its own place. `draw` passes the interface.
        for (choice, top) in panel_rows(&selecting, &agent_selects) {
            let outline = option_row(&selecting, &agent_selects, choice.action());
            assert_eq!(outline.map(|row| row[1]), Some(top), "{}", choice.action());
        }

        decide(&mut game, &format!("ask:{}:1", Faction::Directorio.index()));
        let asked = game.observe();
        assert_eq!(asked.owner, Faction::Directorio);
        assert!(row_actions(&asked, &Interface::default()).is_empty());
        let ui = seated(&[Faction::Directorio]);
        assert_eq!(row_actions(&asked, &ui), all);
        let withdrawal = pending_withdrawal(&asked, &ui).expect("Syndicate may withdraw");
        let first = record_rows_top(&asked).unwrap_or(fig::ROWS[0]);
        assert!(panel_rows(&asked, &ui).next().unwrap().1 >= first + fig::ROW_H);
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
        assert_eq!(row_actions(&aside, &ui), all);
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
    /// the transfer moves down, with no new decision: the outline must be drawn again.
    #[test]
    fn taking_a_seat_back_draws_a_moved_row_s_outline_again() {
        let mut game = card_17_cash_in(["syndicate:rally", "paid-rally:havana:place:1"]);
        decide(&mut game, "transfer");
        decide(&mut game, &format!("ask:{}:1", Faction::Directorio.index()));
        let view = game.observe();
        let mut agents = seated(&[Faction::Syndicate, Faction::Directorio]);
        let mut taken = seated(&[Faction::Directorio]);
        for ui in [&mut agents, &mut taken] {
            ui.choice.pinned = Some(TO_TROOPS.into());
        }
        let top = |ui: &Interface| option_row(&view, ui, TO_TROOPS).unwrap()[1];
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
            panel_subtitle(&view, Faction::Syndicate, false, false),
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
            strip_hint(&view, &ui, strip).unwrap(),
            "Hover an option for its briefing. Directorio decides placement."
        );
    }

    /// Syndicate's Finish asks Government: the panel names it, lists its transfers and
    /// Keep the Cash, and nothing of Syndicate's, and says it is asked once.
    #[test]
    fn the_question_at_finish_is_the_asked_faction_s_panel() {
        let mut game = card_17_cash();
        decide(&mut game, "end-construct");
        let view = game.observe();
        assert_eq!(view.cash_ask, Some(Faction::Government));
        assert_eq!(panel_title(&view, false), "Government · Cash");
        assert_eq!(
            panel_subtitle(&view, Faction::Government, false, false),
            "Syndicate has finished its Operation.\nGovernment transfers its Cash or keeps it."
        );
        let text = panel_lines(&view);
        assert!(text.lists.is_empty());
        assert!(text.lines.iter().all(|l| l.kind == LineKind::RuleNote));
        let words: Vec<String> = (text.lines.iter())
            .map(|line| line.words.replace('\n', " "))
            .collect();
        assert_eq!(
            words.join(" "),
            "Each other faction holding Cash is asked once, before card 17 settles (local policy; R 4.5.2)."
        );
        let mut ui = Interface::default();
        assert_eq!(
            row_actions(&view, &ui),
            [TO_TROOPS, TO_DIRECTORIO, "keep-cash"]
        );
        ui.choice.pinned = Some("keep-cash".into());
        assert_eq!(commit(&view, &ui).label, "Keep the Cash");
        let briefing = super::super::briefing::content(&view, "keep-cash").unwrap();
        let said: Vec<&String> = briefing.entries.iter().flat_map(|e| &e.items).collect();
        assert_eq!(said[0], "Government keeps its Cash");
        assert_eq!(check_panel_row_and_commit_fit(&view), [""; 0]);
        // While an agent holds Government the human reads the same rows and confirms none.
        ui = seated(&[Faction::Government]);
        assert_eq!(row_actions(&view, &ui).len(), 3);
        ui.choice.pinned = Some("keep-cash".into());
        assert!(!commit(&view, &ui).enabled);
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

    /// The panel's title and its subtitle's second line.
    fn headed(view: &Observation, agent: bool) -> (String, String) {
        let executor = view.executing.unwrap();
        let subtitle = panel_subtitle(view, executor, false, agent);
        let second = subtitle.lines().nth(1).unwrap_or_default().to_owned();
        (panel_title(view, agent), second)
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
                        strip_hint(&view, &ui, strip).unwrap(),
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
            let hint = strip_hint(&view, &ui, strip);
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
        const WINDOW_HEIGHT: f32 = 1280.;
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
            assert!(extents.bottom <= WINDOW_HEIGHT, "{extents:?}");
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

        // 2. Absent paid Rally (card 17 Terror with set-aside transfer request):
        // `pending_withdrawal` stays `None` for non-Rally 26July execution.
        let mut terror = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in ["terror", "transfer", "ask:0:1", "wait"] {
            terror.apply(action).unwrap();
        }
        assert!(pending_withdrawal(&terror.observe(), &ui).is_none());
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
            "syndicate:construct-profit",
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

        // 1. Syndicate 2nd Eligible inspection-only options use "Inspection only".
        let handoff = game.observe();
        for action in [
            "syndicate:rally",
            "syndicate:march",
            "syndicate:terror",
            "cash-transfer",
        ] {
            let mut ui = Interface::default();
            ui.choice.pinned = Some(action.to_owned());
            let button = commit(&handoff, &ui);
            assert!(!button.enabled, "{action} should stay disabled");
            assert_eq!(button.label, "Inspection only", "{action}");
        }

        // 2. Unpaid Limited Construct `end-construct` says "Pay for one space first".
        game.apply("syndicate:limited-operation").unwrap();
        let unpaid = game.observe();
        let mut ui = Interface::default();
        ui.choice.pinned = Some("end-construct".to_owned());
        let unpaid_button = commit(&unpaid, &ui);
        assert!(!unpaid_button.enabled);
        assert_eq!(unpaid_button.label, "Pay for one space first");

        // 3. Once a space is paid, an unsupported `end-construct` falls through to
        // "Inspection only" rather than claiming no space was paid.
        game.apply("construct:havana:place").unwrap();
        let mut paid_blocked = game.observe();
        paid_blocked
            .choices
            .iter_mut()
            .find(|c| c.action() == "end-construct")
            .unwrap()
            .supported = false;
        let blocked_button = commit(&paid_blocked, &ui);
        assert!(!blocked_button.enabled);
        assert_eq!(blocked_button.label, "Inspection only");

        // 4. Pending Construct Launder inspection options use "Inspection only".
        game.apply("end-construct").unwrap();
        let launder = game.observe();
        for action in [
            "construct:launder:own",
            "construct:launder:other",
            "cash-transfer",
        ] {
            let mut ui = Interface::default();
            ui.choice.pinned = Some(action.to_owned());
            let button = commit(&launder, &ui);
            assert!(!button.enabled, "{action} should stay disabled");
            assert_eq!(button.label, "Inspection only", "{action}");
        }
    }

    /// #557: on card 17 the confirmation button for Syndicate's March and Terror names the
    /// Guerrilla it lacks, on one line. The label follows the pieces: in a fixture that puts
    /// a Syndicate Guerrilla on the map, which no card-17 route does before Syndicate acts,
    /// the refusal is this build's again. Cards 18, 20 and 22 keep "Inspection only" along
    /// the two named routes.
    #[test]
    fn syndicate_s_march_and_terror_buttons_name_the_missing_guerrilla_on_card_17() {
        const ROWS: [&str; 2] = ["syndicate:march", "syndicate:terror"];
        let label = |view: &Observation, action: &str| {
            let mut ui = Interface::default();
            ui.choice.pinned = Some(action.to_owned());
            let button = commit(view, &ui);
            assert!(!button.enabled, "{action}");
            button.label
        };
        let mut game = Game::opening_with_seed(5);
        for action in ["pass", "directorio:pass", "government:pass"] {
            game.apply(action).unwrap();
        }
        let column = Column {
            size: fig::COMMIT_SIZE,
            width: fig::COMMIT[2] - fig::LABEL[0] * 2.,
            naming: Naming::Names,
        };
        for action in ROWS {
            let label = label(&game.observe(), action);
            assert_eq!(label, "No Guerrilla on the map", "{action}");
            let width = column.width_in(lettering::Face::Bold, &label, &[false; 4]);
            assert!(width <= column.width, "{width} > {}", column.width);
        }

        for state in [crate::State::Underground, crate::State::Active] {
            let mut fixture = game.clone();
            fixture
                .available
                .iter_mut()
                .find(|p| p.faction == Faction::Syndicate && p.kind == Kind::Guerrilla)
                .unwrap()
                .count -= 1;
            let havana = fixture.spaces.iter_mut().find(|s| s.id == "havana");
            havana.unwrap().pieces.push(crate::Group {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state,
                count: 1,
            });
            let view = fixture.observe();
            for action in ROWS {
                let row = view.choices.iter().find(|c| c.action() == action).unwrap();
                assert!(!row.supported, "{action}");
                assert!(
                    row.explanation
                        .ends_with("This build offers inspection only."),
                    "{action}: {}",
                    row.explanation
                );
                assert_eq!(label(&view, action), "Inspection only", "{action}");
            }
        }

        let mut later = std::collections::BTreeSet::new();
        for route in [
            crate::routes::CARDS_17_TO_22,
            crate::routes::CARD_18_ASSAULT,
        ] {
            let mut game = Game::opening_with_seed(route.seed);
            for action in route.decisions {
                game.apply(action).unwrap();
                let view = game.observe();
                if view.current_card == 17 || !view.choices.iter().any(|c| c.action() == ROWS[0]) {
                    continue;
                }
                for action in ROWS {
                    assert_eq!(label(&view, action), "Inspection only", "{action}");
                }
                later.insert(view.current_card);
            }
        }
        assert_eq!(later.into_iter().collect::<Vec<_>>(), [18, 20, 22]);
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
                .flat_map(|l| &l.items)
                .map(|l| (l.name.clone(), l.words.replace('\n', " ")))
                .collect()
        };
        let silent_on_construct = |view: &Observation| {
            let text = panel_lines(view);
            let words = text
                .lines
                .iter()
                .chain(text.lists.iter().flat_map(|l| &l.items))
                .map(|l| l.words.clone())
                .chain([panel_subtitle(view, Faction::Syndicate, false, false)])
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
    /// and its pieces, why one is not enough, what the commit does, and the DONE record.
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
                        .flat_map(|l| &l.items)
                        .filter(|l| (l.kind == LineKind::DoneResult) == done)
                        .map(flat)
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
                lines[0],
                own(&[(
                    "bribe-map-line",
                    "Bribe mode · choose up to 2 pieces in Santiago de Cuba"
                )])[0]
            );
            assert_eq!(lines[1].0, "bribe-unselected");
            assert!(
                lines[1]
                    .1
                    .contains("26July has another Guerrilla in Santiago de Cuba"),
                "{lines:?}"
            );
            assert!(commit.is_empty());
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
                assert_eq!(panel_title(&view, false), title);
                let text = panel_lines(&view);
                let flat = |line: &PanelLine| {
                    let words = panel_line_content(&view, false, line);
                    (line.name.clone(), words.replace('\n', " "))
                };
                let list = |done: bool| -> Vec<(String, String)> {
                    text.lists
                        .iter()
                        .flat_map(|l| &l.items)
                        .filter(|l| (l.kind == LineKind::DoneResult) == done)
                        .map(flat)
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
            "terror:santiago",
            "end-terror",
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
                let subtitle = panel_subtitle(&view, Faction::Syndicate, false, agent);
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
                record_rows_top(&view),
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
            panel_subtitle(&opening, Faction::M26, false, false)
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
            "terror:santiago",
            "end-terror",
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
                let subtitle = panel_subtitle(&view, view.owner, false, agent);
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
            "terror:santiago",
            "end-terror",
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
    /// (leaving clear margin before the `INSPECT` pill when unsupported) and inside the
    /// primary commit button at `COMMIT_SIZE`, even for the longest space names and
    /// multi-Cash Base exchanges.
    #[test]
    fn train_panel_rows_and_commit_buttons_never_wrap_or_overlap_inspect() {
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

        // Spend 4 on Civic Action in Santiago (4 -> 0 Resources -> unfunded step with INSPECT pill).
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

        // 3. Unsupported FOLLOWUP_BASE (no Available Bases left -> INSPECT pill).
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
    fn garrison_panel_rows_and_commit_buttons_never_wrap_or_overlap_inspect() {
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
    fn sweep_panel_rows_and_commit_buttons_never_wrap_or_overlap_inspect() {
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
}
