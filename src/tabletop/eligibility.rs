//! Sequence of Play and Card Action Record in the owner-selected **refined C** design
//! (PR #499, #502): a two-part panel over the sea west of the island.
//!
//! - **Upper roster:** printed faction order, starting Eligibility and live role ribbons
//!   (`1st`, `2nd`). At settlement it names the preview card and spells out `Eligible`
//!   or `Ineligible` for each faction.
//! - **Lower chronological record:** starts with empty row space (a brief empty-state
//!   message before the first completed action) and appends one row per completed faction
//!   action in chronological order, growing downward from the same top-left anchor.
//!   Pointer hover and keyboard focus (`Tab`) highlight the inspected row with the
//!   authored `inspected-row.png` plate and open its detail tag beside the panel,
//!   disclosing the full Sequence of Play category, rule citation and what it allowed
//!   the following faction to do.
//!
//! Layout authority (foundation 4): `art/atlas/card-action-record/card-action-record.figcraft`
//! owns the geometry, text sizes and `Atlas` colour variables (`paper`, `ink`,
//! `ink-secondary`, `frame-rule`). The constants in [`fig`] are that file's 3840×2160
//! display units (where one reference pixel is `1.6875` units, matching
//! `atlas-main-view.figcraft`). Reused graphics come from `eligibility.sha256`,
//! `victory.sha256` and `status.sha256`; the inspected-row plate comes from
//! `card-action-record.sha256`.
//!
//! The rules observation owns authoritative Eligibility, faction order, and committed
//! card actions (hovering or focusing never mutates match state); this module formats
//! row labels, Pass income notes, and next-faction rule disclosures from that
//! observation.
use super::lettering::{self, Face};
use super::palette::{FRAME_RULE, INK, PAPER, QUIET};
use super::*;
use crate::{
    CardAction, CardActionKind, CardEndEligibility, EventText, Observation, Operation, SequenceBox,
    SpecialActivity, resources,
};
use bevy::text::{Justify, LetterSpacing, LineHeight};

/// Node coordinates in `art/atlas/card-action-record/card-action-record.figcraft`,
/// authored 1:1 for the owner's 3840×2160 display (`1.6875` units per reference pixel).
/// Everything but [`PANEL`](fig::PANEL) is relative to the panel's top-left corner.
mod fig {
    /// Display units per reference pixel (`2160 / 1280`).
    pub const UNIT_PER_REF: f32 = 1.6875;
    /// Panel top-left in the 3840×2160 main view (`atlas-main-view.layout.json` places
    /// `sequence-of-play` at `101.25, 300.0`; `card-action-record.figcraft` places it at
    /// `101.0, 300.0`).
    pub const PANEL: [f32; 2] = [101.25, 300.];
    pub const WIDTH: f32 = 392.;
    pub const PANEL_BORDER: f32 = 2.;
    pub const PANEL_CORNER: f32 = 2.;
    pub const PANEL_BOTTOM_PAD: f32 = 17.;
    /// The reserved height of `area:sequence-of-play` (`atlas-main-view.layout.json`),
    /// used by `reserved_plate()` so controls below it keep their authored anchor.
    pub const RESERVED_WIDTH: f32 = 391.5;
    pub const RESERVED_HEIGHT: f32 = 647.94;
    /// The ruled header graphic and its centred title. Positioned within 0.81 px of
    /// `atlas-main-view.layout.json` and within 1.75 px of `card-action-record.figcraft`.
    pub const HEADER: [f32; 4] = [18.5, 15., 357., 50.5];
    pub const TITLE: [f32; 3] = [19., 30.8, 354.];
    pub const TITLE_SIZE: f32 = 16.;
    pub const TITLE_SPACING: f32 = 1.5;
    /// Upper roster plate (`Roster plate`).
    pub const ROSTER: [f32; 4] = [17., 76., 357., 244.];
    pub const INNER_BORDER: f32 = 1.;
    /// Section headings (`CARD ORDER · STARTING ELIGIBILITY`, `CARD 17 · ACTION RECORD`).
    pub const CAPS_SIZE: f32 = 14.;
    pub const CAPS_SPACING: f32 = 1.;
    pub const ROSTER_LABEL: [f32; 3] = [30., 88., 333.];
    pub const RECORD_LABEL: [f32; 3] = [20., 334., 353.];
    /// Upper roster rows: first emblem top, row step, and element coordinates.
    pub const ROSTER_FIRST_EMBLEM_Y: f32 = 117.;
    pub const ROSTER_STEP: f32 = 52.;
    pub const NUMBER_X: f32 = 31.;
    pub const NUMBER_W: f32 = 20.;
    pub const NUMBER_SIZE: f32 = 17.;
    pub const NUMBER_DY: f32 = -10.;
    pub const EMBLEM_X: f32 = 55.;
    pub const EMBLEM_SIZE: f32 = 33.;
    pub const NAME_X: f32 = 99.;
    pub const NAME_W: f32 = 170.;
    pub const NAME_SETTLED_W: f32 = 132.;
    pub const NAME_SIZE: f32 = 20.;
    pub const NAME_DY: f32 = -12.;
    pub const RIBBON_X: f32 = 265.;
    pub const RIBBON_W: f32 = 60.;
    pub const RIBBON_H: f32 = 25.;
    pub const RIBBON_DY: f32 = -11.5;
    pub const STATUS_X: f32 = 233.;
    pub const STATUS_W: f32 = 91.;
    pub const STATUS_SIZE: f32 = 17.;
    pub const STATUS_DY: f32 = -10.;
    pub const MARK_X: f32 = 338.;
    pub const MARK_SIZE: f32 = 23.;
    pub const MARK_DY: f32 = -11.5;
    /// Lower action record box (`Card actions · earliest first`).
    pub const ACTION_BOX_X: f32 = 17.;
    pub const ACTION_BOX_Y: f32 = 361.;
    pub const ACTION_BOX_W: f32 = 357.;
    pub const ACTION_EMPTY_H: f32 = 52.;
    pub const ACTION_TOP_PAD: f32 = 8.;
    pub const ACTION_BOTTOM_PAD: f32 = 7.;
    pub const ACTION_GAP: f32 = 5.;
    pub const ACTION_SINGLE_H: f32 = 37.;
    pub const ACTION_SUB_EXTRA_H: f32 = 17.;
    pub const ACTION_WRAP_LINE_H: f32 = 22.;
    /// Inside each action row, relative to panel left and row top.
    pub const ROW_FIELD_X: f32 = 21.;
    pub const ROW_FIELD_W: f32 = 347.;
    pub const ROW_EMBLEM_X: f32 = 30.;
    pub const ROW_EMBLEM_DY: f32 = 4.;
    pub const ROW_EMBLEM_SIZE: f32 = 27.;
    pub const ROW_FACTION_X: f32 = 67.;
    pub const ROW_FACTION_W: f32 = 113.;
    pub const ROW_TEXT_DY: f32 = 7.;
    pub const ROW_TEXT_SIZE: f32 = 18.;
    pub const ROW_LABEL_X: f32 = 183.;
    pub const ROW_LABEL_W: f32 = 184.;
    pub const ROW_SUB_DY: f32 = 29.;
    pub const ROW_SUB_W: f32 = 176.;
    pub const ROW_SUB_SIZE: f32 = 15.;
    /// Brief empty-state message inside the empty action box.
    pub const EMPTY_X: f32 = 31.;
    pub const EMPTY_DY: f32 = 16.;
    pub const EMPTY_W: f32 = 329.;
    pub const EMPTY_SIZE: f32 = 16.;
    /// Inspection leader and detail card (`Action detail · hover or keyboard focus`).
    pub const LEADER_X: f32 = 392.;
    pub const LEADER_DY: f32 = 13.;
    pub const LEADER_W: f32 = 14.;
    pub const LEADER_H: f32 = 4.;
    pub const TAG_X: f32 = 404.;
    pub const TAG_ABOVE_ROW: f32 = 61.;
    pub const TAG_W: f32 = 480.;
    pub const TAG_PAD: [f32; 4] = [14., 23., 18., 23.];
    pub const TAG_TITLE_SIZE: f32 = 25.;
    pub const TAG_TITLE_LINE: f32 = 32.;
    pub const TAG_CAT_TOP: f32 = 8.;
    pub const TAG_CAT_SIZE: f32 = 20.;
    pub const TAG_CAT_LINE: f32 = 26.;
    pub const TAG_RULE_SIZE: f32 = 16.;
    pub const TAG_RULE_TOP: f32 = 3.;
    pub const TAG_BODY_TOP: f32 = 9.;
    pub const TAG_BODY_SIZE: f32 = 20.;
    pub const TAG_BODY_LINE: f32 = 26.;
}

/// The admitted exports this module draws, besides the faction emblems and status leader.
mod key {
    pub const HEADER: &str = "atlas-eligibility-header.png";
    pub const FIRST: &str = "atlas-eligibility-tag-1st.png";
    pub const SECOND: &str = "atlas-eligibility-tag-2nd.png";
    pub const ELIGIBLE: &str = "atlas-eligibility-eligible.png";
    pub const INELIGIBLE: &str = "atlas-eligibility-ineligible.png";
    pub const INSPECTED_ROW: &str = "card-action-record/inspected-row.png";
}

/// A completed action row in the chronological card action record, identified by its
/// 0-based index and serialized by its seat name (`"eligibility:action:<n>"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ActionRef(pub usize);

impl ActionRef {
    pub(super) fn name(self) -> String {
        format!("eligibility:action:{}", self.0)
    }

    pub(super) fn parse(name: &str) -> Option<Self> {
        name.strip_prefix("eligibility:action:")
            .and_then(|rest| rest.parse::<usize>().ok())
            .map(Self)
    }
}

impl serde::Serialize for ActionRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.name())
    }
}

/// Active decision role ribbon shown in the upper roster while the card is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) enum Role {
    #[serde(rename = "1st")]
    First,
    #[serde(rename = "2nd")]
    Second,
}

impl Role {
    fn slug(self) -> &'static str {
        match self {
            Self::First => "1st",
            Self::Second => "2nd",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::First => key::FIRST,
            Self::Second => key::SECOND,
        }
    }
}

/// One faction's row in the upper roster, as drawn.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct Row {
    pub faction: Faction,
    pub eligible: bool,
    /// `1st` or `2nd` Eligible while this faction holds that active decision role.
    pub role: Option<Role>,
    /// Whether this faction has already completed an action on the current card.
    pub acted: bool,
}

/// One completed faction action in the lower chronological record.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct ActionRow {
    pub index: usize,
    pub control: String,
    pub faction: Faction,
    /// Concrete action name (e.g. `"Pass"`, `"Terror"`, `"Terror with Kidnap"`,
    /// `"Alberto Bayo"`).
    pub label: String,
    /// Optional second line (e.g. `"Unshaded Event"`, `"Shaded Event"`, `"Event"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sublabel: Option<String>,
    /// Full Sequence of Play category (`"Pass"`, `"Operation Only"`,
    /// `"Operation + Special Activity"`, `"Limited Operation"`, `"Event"`).
    pub category: &'static str,
    /// Controlling Living Rules citation.
    pub rule: &'static str,
    /// Detail heading shown when hovering or focusing this row.
    pub heading: String,
    /// Factual consequence and rule explanation shown on hover or focus.
    pub detail: String,
}

/// What the Sequence of Play panel shows, formatted from the observation alone.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct Track {
    /// The factions in printed card order (or preview card order once adjusted).
    pub rows: Vec<Row>,
    /// The cylinders now govern the preview card under R 2.3.7.
    pub adjusted: bool,
    /// Chronological completed actions on the current card (earliest first).
    pub actions: Vec<ActionRow>,
    /// Factions currently Ineligible in the upper roster.
    pub ineligible: Vec<Faction>,
}

/// What an inspected row's detail tag displays.
#[derive(Component, Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct Shown {
    pub index: usize,
    pub control: String,
    pub faction: Faction,
    pub heading: String,
    pub category: &'static str,
    pub rule: &'static str,
    pub body: String,
}

/// R 2.3.7 adjusts Eligibility only after the card, so nobody becomes Ineligible here.
pub(super) const AFTER_THE_CARD: &str =
    "Nobody becomes Ineligible during this card: Eligibility is adjusted after it (R 2.3.7).";

fn carry_forward(later_pass: bool) -> &'static str {
    if later_pass {
        " Each Pass carried those choices forward."
    } else {
        ""
    }
}

fn push_action(
    rows: &mut Vec<ActionRow>,
    faction: Faction,
    label: impl Into<String>,
    sublabel: Option<&'static str>,
    sequence_box: SequenceBox,
    detail: impl Into<String>,
) {
    let index = rows.len();
    let label = label.into();
    let heading = format!("{} · {label}", faction.name());
    rows.push(ActionRow {
        index,
        control: ActionRef(index).name(),
        faction,
        label,
        sublabel: sublabel.map(str::to_owned),
        category: sequence_box.name(),
        rule: sequence_box.rule(),
        heading,
        detail: detail.into(),
    });
}

/// A committed Pass's income as the record shows it, from the engine's balances
/// (R 1.8, 2.3.3): "+1 Resource, 3 → 4", "+0 Resources, 49 → 49".
fn pass_gain_text(from: u8, to: u8) -> String {
    format!("+{}, {from} → {to}", resources(to.saturating_sub(from)))
}

/// The Event side's title and word.
fn event_side(text: Option<EventText>) -> (&'static str, &'static str) {
    match text {
        Some(EventText::Unshaded) => ("Unshaded Event", "unshaded"),
        Some(EventText::Shaded) => ("Shaded Event", "shaded"),
        None => ("Event", ""),
    }
}

/// What an action on any card but 18 to 22 did and allowed next (R 2.3.3–2.3.4, 2.3.7).
fn turned_card_detail(view: &Observation, actions: &[CardAction], index: usize) -> String {
    let action = actions[index];
    let earlier_non_pass = actions[..index].iter().find(|a| !a.kind.is_pass());
    let later_pass = actions[index + 1..].iter().any(|a| a.kind.is_pass());
    // Who had the card next: whoever acted next, or on an open card whoever it now waits for.
    // Nobody once this action settled it.
    let open = &view.eligibility;
    let card = view.current_card;
    let settled_by = |rules: &str| match view.preview_card {
        Some(next) => {
            format!("Card {card} settled and Eligibility adjusted for card {next} ({rules}).")
        }
        None => format!("Card {card} settled, and the game ended."),
    };
    let settled = settled_by("R 2.3.7");
    let completed = match view.preview_card {
        Some(next) => {
            format!("completed card {card} and adjusted Eligibility for card {next} (R 2.3.7).")
        }
        None => format!("completed card {card}, and the game ended."),
    };
    let next = match actions.get(index + 1) {
        Some(later) => Some(later.faction),
        None if open.next_card.is_some() => None,
        None if action.kind.is_pass() && earlier_non_pass.is_none() => Some(open.first),
        None => open.second,
    };
    match action.kind {
        CardActionKind::Pass { from, to } => {
            let gain = pass_gain_text(from, to);
            if let Some(first_act) = earlier_non_pass {
                let allowed = match first_act.kind.sequence_box() {
                    SequenceBox::OperationWithSpecialActivity => {
                        "Pass, a Limited Operation, or the Event"
                    }
                    SequenceBox::Event => {
                        "Pass or an Operation (with or without a Special Activity)"
                    }
                    _ => "Pass or a Limited Operation",
                };
                if let Some(next) = next {
                    format!(
                        "{} Passed as 2nd Eligible ({gain}) and stayed Eligible. {} became 2nd Eligible with {allowed}.",
                        action.faction.name(),
                        next.name(),
                    )
                } else {
                    format!(
                        "{} Passed as the last Eligible faction ({gain}) and stayed Eligible. {settled}",
                        action.faction.name(),
                    )
                }
            } else if let Some(next) = next {
                format!(
                    "{} Passed as 1st Eligible ({gain}) and stayed Eligible. {} became 1st Eligible with Pass, an Operation (with or without a Special Activity), or the Event.",
                    action.faction.name(),
                    next.name(),
                )
            } else {
                let settled = match view.preview_card {
                    Some(next) => format!(
                        "Card {card} settled with no Event; all four factions are Eligible for card {next} (R 2.3.7)."
                    ),
                    None => format!("Card {card} settled with no Event, and the game ended."),
                };
                format!(
                    "{} Passed as the last Eligible faction ({gain}). {settled}",
                    action.faction.name(),
                )
            }
        }
        CardActionKind::Event(text) => {
            let (_, side_word) = event_side(text);
            let shaded_note = match view.preview_card {
                Some(next) if text == Some(EventText::Shaded) => {
                    format!(" Shaded also keeps 26July Ineligible through card {next}.")
                }
                _ => String::new(),
            };
            if earlier_non_pass.is_none() && next.is_some() {
                let carry = carry_forward(later_pass);
                format!(
                    "Executing the {side_word} Event allowed the 2nd Eligible faction to Pass or take an Operation (with or without a Special Activity); a second Event is excluded.{carry}{shaded_note}"
                )
            } else {
                format!("Executing the {side_word} Event {completed}{shaded_note}")
            }
        }
        // A 2nd Eligible Operation completes card 17 (#443 review E7, #524): Limited
        // after the 1st Eligible's Operation, in the Operation + Special Activity box
        // after its Event.
        CardActionKind::LimitedOperation(operation) => format!(
            "Executing Limited {} as 2nd Eligible {completed}",
            operation.name()
        ),
        CardActionKind::OperationWithSpecialActivity {
            operation,
            special_activity: None,
        } if let Some(first) = earlier_non_pass => format!(
            "{} executed {} without a Special Activity as 2nd Eligible after {}'s Event, recorded in Operation + Special Activity (local policy). {settled}",
            action.faction.name(),
            operation.name(),
            first.faction.name()
        ),
        // #548: Subvert accompanies a 2nd Eligible Operation after the Event (R 2.3.4);
        // the box is the same local policy, and the finish settles card 17 (R 2.3.7).
        CardActionKind::OperationWithSpecialActivity {
            operation,
            special_activity: Some(activity),
        } if let Some(first) = earlier_non_pass => format!(
            "{} executed {} with {} as 2nd Eligible after {}'s Event, recorded in Operation + Special Activity (local policy). {}",
            action.faction.name(),
            operation.name(),
            activity.name(),
            first.faction.name(),
            settled_by("R 2.3.4, 2.3.7")
        ),
        // The Operation of the last Eligible faction opens no 2nd Eligible turn (#525, #556).
        kind if earlier_non_pass.is_none()
            && next.is_none()
            && let Some(operation) = kind.operation_label() =>
        {
            format!(
                "{} executed {operation} as the last Eligible faction. {settled}",
                action.faction.name()
            )
        }
        kind if let Some(
            activity @ (SpecialActivity::Kidnap
            | SpecialActivity::Ambush
            | SpecialActivity::Assassinate
            | SpecialActivity::Infiltrate
            | SpecialActivity::Subvert
            | SpecialActivity::Transport
            | SpecialActivity::AirStrike
            | SpecialActivity::Reprisal
            | SpecialActivity::Muscle
            | SpecialActivity::Bribe),
        ) = kind.special_activity() =>
        {
            let carry = carry_forward(later_pass);
            format!(
                "Using {} made the Event available to the 2nd Eligible faction, alongside Pass and a Limited Operation.{carry}",
                activity.name()
            )
        }
        _ => {
            let carry = carry_forward(later_pass);
            format!(
                "Acting without a Special Activity limited the 2nd Eligible faction to Pass or a Limited Operation (Event excluded).{carry}"
            )
        }
    }
}

/// What an action on cards 18–22 did and allowed next (R 2.3.3–2.3.4, 2.3.7).
fn later_card_detail(view: &Observation, actions: &[CardAction], index: usize) -> String {
    let action = actions[index];
    let second = actions[..index].iter().any(|a| !a.kind.is_pass());
    let later_pass = actions[index + 1..].iter().any(|a| a.kind.is_pass());
    let card = view.current_card;
    let name = action.faction.name();
    match (card, action.kind) {
        (_, CardActionKind::Pass { from, to }) => {
            let gain = pass_gain_text(from, to);
            let role = if second { "2nd" } else { "1st" };
            let then = match (card, action.faction) {
                (18, Faction::Syndicate) => {
                    "Card 18 settled and Eligibility adjusted for card 19 (R 2.3.7).".to_owned()
                }
                (20, Faction::Syndicate) => "Government became 2nd Eligible with Pass or an Operation (with or without a Special Activity).".to_owned(),
                (21, Faction::Directorio) => {
                    "Card 21 settled and Eligibility adjusted for card 22 (R 2.3.7).".to_owned()
                }
                (22, Faction::Syndicate) if view.eligibility.next_card.is_some() => {
                    "Card 22 settled and Eligibility adjusted for card 23 (R 2.3.7).".to_owned()
                }
                (22, Faction::Syndicate) => {
                    "Directorio became 2nd Eligible with Pass or a Limited Operation.".to_owned()
                }
                _ => "Syndicate became 1st Eligible with Pass, an Operation (with or without a Special Activity), or the Event.".to_owned(),
            };
            format!("{name} Passed as {role} Eligible ({gain}) and stayed Eligible. {then}")
        }
        (19, CardActionKind::Event(_)) => "Executing Sierra Maestra Manifesto allowed Directorio as 2nd Eligible to Pass or take an Operation (with or without a Special Activity); a second Event is excluded.".into(),
        (_, CardActionKind::Event(text)) => {
            let (_, word) = event_side(text);
            // The 2nd Eligible faction when the Event executed: whoever acted next, or
            // the faction still holding that role.
            let next = actions
                .get(index + 1)
                .map(|a| a.faction)
                .or(view.eligibility.second)
                .map_or("the 2nd Eligible faction", Faction::name);
            format!(
                "Executing the {word} Event allowed {next} as 2nd Eligible to Pass or take an Operation (with or without a Special Activity); a second Event is excluded."
            )
        }
        (18, CardActionKind::OperationOnly(Operation::Assault)) => {
            // The 2nd Eligible faction after the Assault: whoever acted next, or the
            // faction still holding that role (#443 review E7).
            let next = actions
                .get(index + 1)
                .map(|a| a.faction)
                .or(view.eligibility.second)
                .map_or("the 2nd Eligible faction", Faction::name);
            format!(
                "Executing Assault without a Special Activity limited {next} as 2nd Eligible to Pass or a Limited Operation (Event excluded)."
            )
        }
        (22, CardActionKind::OperationOnly(Operation::Rally)) => {
            let carry = carry_forward(later_pass);
            format!(
                "Executing Rally without a Special Activity limited the 2nd Eligible faction to Pass or a Limited Operation (Event excluded).{carry}"
            )
        }
        (20, kind @ CardActionKind::OperationWithSpecialActivity { .. }) => {
            let activity = match kind.special_activity() {
                Some(activity) => format!("with {}", activity.name()),
                None => "without a Special Activity".into(),
            };
            format!(
                "Syndicate executed Construct {activity} as 2nd Eligible after 26July's Event, recorded in Operation + Special Activity (local policy). Card {card} settled and Eligibility adjusted for card {} (R 2.3.7).",
                card + 1
            )
        }
        (_, kind) => {
            let label = kind.operation_label().unwrap_or_default();
            let role = if second { " as 2nd Eligible" } else { "" };
            format!(
                "Executing {label}{role} completed card {card} and adjusted Eligibility for card {} (R 2.3.7).",
                card + 1
            )
        }
    }
}

/// Chronological completed actions on the current card, formatted from the rules
/// observation's action record. Empty before any faction completes an action, and empty
/// upon advancing to a new card.
fn card_actions(view: &Observation) -> Vec<ActionRow> {
    let actions = &view.eligibility.card_actions;
    let mut rows = Vec::with_capacity(actions.len());
    for (index, action) in actions.iter().enumerate() {
        let (label, sublabel) = match action.kind {
            CardActionKind::Pass { .. } => ("Pass".to_owned(), None),
            CardActionKind::Event(text) => (
                view.cards.current.title.to_owned(),
                Some(event_side(text).0),
            ),
            kind => (kind.operation_label().unwrap_or_default(), None),
        };
        let detail = if view.is_turned_card() {
            turned_card_detail(view, actions, index)
        } else {
            later_card_detail(view, actions, index)
        };
        push_action(
            &mut rows,
            action.faction,
            label,
            sublabel,
            action.kind.sequence_box(),
            detail,
        );
    }
    rows
}

/// The heading over the upper roster: this card's Eligibility, or the next one's once this
/// card's end has adjusted it (R 2.3.7).
fn roster_heading(preview: Option<u8>, adjusted: bool) -> String {
    match preview {
        Some(next) if adjusted => format!("CARD {next} · STARTING ELIGIBILITY"),
        None if adjusted => "THE GAME HAS ENDED · ELIGIBILITY".to_owned(),
        _ => "CARD ORDER · STARTING ELIGIBILITY".to_owned(),
    }
}

pub(super) fn track(view: &Observation) -> Track {
    let e = &view.eligibility;
    let adjusted = e.next_card.is_some();
    let actions = card_actions(view);
    let order = match &view.cards.preview {
        Some(next) if adjusted => next.order,
        _ => e.order,
    };
    let rows = order
        .iter()
        .map(|&faction| {
            let acted = !adjusted && actions.iter().any(|a| a.faction == faction);
            // The role ribbon marks the active decision (mixed-actions.png): once a
            // faction has completed its action on this card, its ribbon clears.
            let role = if adjusted || acted {
                None
            } else if faction == e.first {
                Some(Role::First)
            } else if Some(faction) == e.second {
                Some(Role::Second)
            } else {
                None
            };
            Row {
                faction,
                eligible: e.eligible[faction.index()],
                role,
                acted,
            }
        })
        .collect();
    Track {
        rows,
        adjusted,
        actions,
        ineligible: order
            .iter()
            .copied()
            .filter(|f| !e.eligible[f.index()])
            .collect(),
    }
}

/// The card's four adjustments for `card` as the ended panel's DONE items (spec #353,
/// #365), one per faction in the authority's words ([`CardEndEligibility::item`]),
/// each with its part name `eligibility-record:<faction>`. A Finish or Pass briefing
/// lists the same items ON COMMIT, from `Preview::on_commit`. None where no card follows.
pub(super) fn done(
    card: Option<u8>,
    results: [CardEndEligibility; 4],
) -> impl Iterator<Item = (String, String)> {
    let items = move |card| {
        results.into_iter().map(move |r| {
            (
                format!("eligibility-record:{}", r.faction.slug()),
                r.item(card).text,
            )
        })
    };
    card.into_iter().flat_map(items)
}

/// Detail tag content for completed action `index`, if present.
pub(super) fn content(view: &Observation, index: usize) -> Option<Shown> {
    let row = track(view).actions.into_iter().nth(index)?;
    Some(Shown {
        index: row.index,
        control: row.control,
        faction: row.faction,
        heading: row.heading,
        category: row.category,
        rule: row.rule,
        body: row.detail,
    })
}

/// Tab stops contributed by the chronological action record, earliest first.
pub(super) fn focusable(view: &Observation) -> Vec<(String, Action)> {
    track(view)
        .actions
        .into_iter()
        .map(|row| (row.control, Action::Sequence(ActionRef(row.index))))
        .collect()
}

/// The completed action row that currently has keyboard focus, if still valid on this card.
/// Parses the focus key before calling `game.observe()`, so non-focused frames pay nothing.
pub(super) fn focused(game: Option<&crate::Game>, ui: &Interface) -> Option<ActionRef> {
    let action_ref = ActionRef::parse(ui.choice.focus.as_deref()?)?;
    let view = game?.observe();
    (action_ref.0 < card_actions(&view).len()).then_some(action_ref)
}

/// Names a drawn part of the Sequence of Play panel for the development seat.
#[derive(Component)]
pub(super) struct Part(pub String);

/// Dynamic hover/focus entities (inspected-row highlight, leader, detail tag), redrawn by [`draw`].
#[derive(Component)]
pub(super) struct Tag;

/// The indicator as drawn, for the seat.
#[derive(Component, Clone)]
pub(super) struct Drawn(pub Track);

/// A display unit in reference pixels.
fn to_ref(v: f32) -> f32 {
    v / fig::UNIT_PER_REF
}

/// A rectangle relative to the panel, in reference pixels.
fn rect(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [
        to_ref(fig::PANEL[0] + x),
        to_ref(fig::PANEL[1] + y),
        to_ref(w),
        to_ref(h),
    ]
}

/// The plate's reserved rectangle in reference pixels, matching `area:sequence-of-play`
/// in `atlas-main-view.layout.json` so controls anchored beneath it stay aligned.
pub(super) fn reserved_plate() -> [f32; 4] {
    rect(0., 0., fig::RESERVED_WIDTH, fig::RESERVED_HEIGHT)
}

/// Measured vertical geometry of every completed action row and its enclosing box, in
/// 3840×2160 display units relative to the panel.
struct ActionLayout {
    box_height: f32,
    panel_height: f32,
    /// For each action row: `(top_y, height, wrapped_label_lines)`.
    rows: Vec<(f32, f32, Vec<String>)>,
}

fn action_layout(actions: &[ActionRow]) -> ActionLayout {
    if actions.is_empty() {
        let box_height = fig::ACTION_EMPTY_H;
        return ActionLayout {
            box_height,
            panel_height: fig::ACTION_BOX_Y + box_height + fig::PANEL_BOTTOM_PAD,
            rows: vec![],
        };
    }
    let mut y = fig::ACTION_BOX_Y + fig::ACTION_TOP_PAD;
    let mut rows = Vec::with_capacity(actions.len());
    for (i, row) in actions.iter().enumerate() {
        if i > 0 {
            y += fig::ACTION_GAP;
        }
        // Break at spaces without gluing multi-word card titles, so narrow-column
        // titles like "Sierra Maestra Manifesto" wrap cleanly above their Event sublabel.
        let lines = lettering::broken_plain(
            Face::Regular,
            fig::ROW_TEXT_SIZE,
            fig::ROW_LABEL_W,
            &row.label,
        );
        let extra_wrap = lines.len().saturating_sub(1) as f32 * fig::ACTION_WRAP_LINE_H;
        let sub_extra = if row.sublabel.is_some() {
            fig::ACTION_SUB_EXTRA_H
        } else {
            0.
        };
        let height = fig::ACTION_SINGLE_H + extra_wrap + sub_extra;
        rows.push((y, height, lines));
        y += height;
    }
    let box_height = (y - fig::ACTION_BOX_Y) + fig::ACTION_BOTTOM_PAD;
    let panel_height = fig::ACTION_BOX_Y + box_height + fig::PANEL_BOTTOM_PAD;
    ActionLayout {
        box_height,
        panel_height,
        rows,
    }
}

#[derive(Clone, Copy)]
struct LabelStyle {
    size: f32,
    spacing: f32,
    ink: Color,
    face: Face,
}

impl LabelStyle {
    const fn plain(size: f32, ink: Color, face: Face) -> Self {
        Self {
            size,
            spacing: 0.,
            ink,
            face,
        }
    }
}

#[derive(Clone, Copy)]
struct PanelScale {
    s: f32,
    o: Vec2,
}

/// A label placed relative to the panel in 3840×2160 display units.
fn label(
    commands: &mut Commands,
    art: &Art,
    words: &str,
    at: [f32; 3],
    style: LabelStyle,
    scale: PanelScale,
    z: i32,
) -> Entity {
    let entity = text(
        commands,
        art,
        Prose::named(words),
        to_ref(fig::PANEL[0] + at[0]),
        to_ref(fig::PANEL[1] + at[1]),
        to_ref(at[2]),
        to_ref(style.size),
        scale.s,
        scale.o,
        z,
    );
    let mut e = commands.entity(entity);
    e.insert(TextColor(style.ink));
    if style.face != Face::Regular {
        let font = match style.face {
            Face::Bold => art.bold.clone(),
            Face::Italic => art.italic.clone(),
            Face::Regular => unreachable!(),
        };
        e.insert(TextFont {
            font: font.into(),
            font_size: (to_ref(style.size) * scale.s).into(),
            ..default()
        });
    }
    if style.spacing > 0. {
        e.insert(LetterSpacing::Px(to_ref(style.spacing) * scale.s));
    }
    entity
}

/// Draws a solid paper rectangle with a hairline or frame border, using `Atlas` variables.
fn frame_box(
    commands: &mut Commands,
    area: [f32; 4],
    border: f32,
    corner: f32,
    border_color: Color,
    scale: PanelScale,
    z: i32,
) -> Entity {
    let u = scale.s / fig::UNIT_PER_REF;
    let [x, y, w, h] = area;
    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(scale.o.x + x * scale.s),
                top: px(scale.o.y + y * scale.s),
                width: px(w * scale.s),
                height: px(h * scale.s),
                border: UiRect::all(px(border * u)),
                border_radius: if corner > 0. {
                    BorderRadius::all(px(corner * u))
                } else {
                    BorderRadius::default()
                },
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(border_color),
            GlobalZIndex(z),
            Pickable::IGNORE,
        ))
        .id()
}

/// Draws the Sequence of Play and Card Action Record panel in the map's western margin.
pub(super) fn indicator(commands: &mut Commands, art: &Art, view: &Observation, s: f32, o: Vec2) {
    let scale = PanelScale { s, o };
    let u = s / fig::UNIT_PER_REF;
    let track = track(view);
    let actions = action_layout(&track.actions);
    let part = |commands: &mut Commands, entity: Entity, name: String| {
        commands.entity(entity).insert(Part(name));
    };

    // Outer panel frame (paper fill, 2 px ink-secondary stroke, 2 px corner radius).
    let plate = frame_box(
        commands,
        rect(0., 0., fig::WIDTH, actions.panel_height),
        fig::PANEL_BORDER,
        fig::PANEL_CORNER,
        QUIET,
        scale,
        2,
    );
    commands.entity(plate).insert(Drawn(track.clone()));
    part(commands, plate, "eligibility-panel".into());

    // Inner Roster plate (paper fill, 1 px frame-rule stroke).
    let [rx, ry, rw, rh] = fig::ROSTER;
    let roster_plate = frame_box(
        commands,
        rect(rx, ry, rw, rh),
        fig::INNER_BORDER,
        0.,
        FRAME_RULE,
        scale,
        2,
    );
    part(commands, roster_plate, "eligibility-roster-plate".into());

    // Inner Card actions box (paper fill, 1 px frame-rule stroke).
    let record_plate = frame_box(
        commands,
        rect(
            fig::ACTION_BOX_X,
            fig::ACTION_BOX_Y,
            fig::ACTION_BOX_W,
            actions.box_height,
        ),
        fig::INNER_BORDER,
        0.,
        FRAME_RULE,
        scale,
        2,
    );
    part(commands, record_plate, "eligibility-record-plate".into());

    // Ruled header graphic and title.
    let [hx, hy, hw, hh] = fig::HEADER;
    let header = picture(commands, art, key::HEADER, rect(hx, hy, hw, hh), s, o, 4);
    part(commands, header, "eligibility-header".into());
    let title = label(
        commands,
        art,
        &format!("CARD {} · SEQUENCE OF PLAY", view.current_card),
        fig::TITLE,
        LabelStyle {
            size: fig::TITLE_SIZE,
            spacing: fig::TITLE_SPACING,
            ink: INK,
            face: Face::Bold,
        },
        scale,
        4,
    );
    commands
        .entity(title)
        .insert(TextLayout::justify(Justify::Center));
    part(commands, title, "eligibility-title".into());

    // Upper roster heading.
    let caps_style = LabelStyle {
        size: fig::CAPS_SIZE,
        spacing: fig::CAPS_SPACING,
        ink: INK,
        face: Face::Bold,
    };
    let eligible_label = label(
        commands,
        art,
        &roster_heading(view.preview_card, track.adjusted),
        fig::ROSTER_LABEL,
        caps_style,
        scale,
        4,
    );
    part(
        commands,
        eligible_label,
        "eligibility-label:eligible".into(),
    );

    // Upper roster faction rows.
    for (index, row) in track.rows.iter().enumerate() {
        let key_name = row.faction.slug();
        let emblem_y = fig::ROSTER_FIRST_EMBLEM_Y + index as f32 * fig::ROSTER_STEP;
        let center = emblem_y + fig::EMBLEM_SIZE / 2.;
        let number = label(
            commands,
            art,
            &(index + 1).to_string(),
            [fig::NUMBER_X, center + fig::NUMBER_DY, fig::NUMBER_W],
            LabelStyle::plain(fig::NUMBER_SIZE, INK, Face::Regular),
            scale,
            4,
        );
        part(
            commands,
            number,
            format!("eligibility-row:{key_name}:number"),
        );
        let emblem = picture(
            commands,
            art,
            &emblems::image(row.faction),
            rect(fig::EMBLEM_X, emblem_y, fig::EMBLEM_SIZE, fig::EMBLEM_SIZE),
            s,
            o,
            4,
        );
        part(
            commands,
            emblem,
            format!("eligibility-row:{key_name}:emblem"),
        );
        let name = label(
            commands,
            art,
            row.faction.name(),
            [
                fig::NAME_X,
                center + fig::NAME_DY,
                if track.adjusted {
                    fig::NAME_SETTLED_W
                } else {
                    fig::NAME_W
                },
            ],
            LabelStyle::plain(
                fig::NAME_SIZE,
                INK,
                if row.role.is_some() {
                    Face::Bold
                } else {
                    Face::Regular
                },
            ),
            scale,
            4,
        );
        part(commands, name, format!("eligibility-row:{key_name}:name"));
        if track.adjusted {
            let status_text = if row.eligible {
                "Eligible"
            } else {
                "Ineligible"
            };
            let status = label(
                commands,
                art,
                status_text,
                [fig::STATUS_X, center + fig::STATUS_DY, fig::STATUS_W],
                LabelStyle::plain(
                    fig::STATUS_SIZE,
                    if row.eligible { QUIET } else { INK },
                    if row.eligible {
                        Face::Regular
                    } else {
                        Face::Bold
                    },
                ),
                scale,
                4,
            );
            commands
                .entity(status)
                .insert(TextLayout::justify(Justify::Right));
            part(
                commands,
                status,
                format!("eligibility-row:{key_name}:status"),
            );
        } else if let Some(role) = row.role {
            let ribbon = picture(
                commands,
                art,
                role.key(),
                rect(
                    fig::RIBBON_X,
                    center + fig::RIBBON_DY,
                    fig::RIBBON_W,
                    fig::RIBBON_H,
                ),
                s,
                o,
                4,
            );
            part(
                commands,
                ribbon,
                format!("eligibility-row:{key_name}:{}", role.slug()),
            );
        }
        let mark = picture(
            commands,
            art,
            if row.eligible {
                key::ELIGIBLE
            } else {
                key::INELIGIBLE
            },
            rect(
                fig::MARK_X,
                center + fig::MARK_DY,
                fig::MARK_SIZE,
                fig::MARK_SIZE,
            ),
            s,
            o,
            4,
        );
        part(
            commands,
            mark,
            format!(
                "eligibility-row:{key_name}:{}",
                if row.eligible {
                    "eligible"
                } else {
                    "ineligible"
                }
            ),
        );
    }

    // Lower section heading.
    let recorded = label(
        commands,
        art,
        &format!("CARD {} · ACTION RECORD", view.current_card),
        fig::RECORD_LABEL,
        caps_style,
        scale,
        4,
    );
    part(commands, recorded, "eligibility-label:recorded".into());

    // Lower chronological action rows (or brief empty-state message before the first action).
    if track.actions.is_empty() {
        let empty = label(
            commands,
            art,
            "No completed actions yet.",
            [
                fig::EMPTY_X,
                fig::ACTION_BOX_Y + fig::EMPTY_DY,
                fig::EMPTY_W,
            ],
            LabelStyle::plain(fig::EMPTY_SIZE, QUIET, Face::Italic),
            scale,
            4,
        );
        part(commands, empty, "eligibility-record-empty".into());
        return;
    }

    for (row, (row_top, row_h, wrapped_lines)) in track.actions.iter().zip(&actions.rows) {
        let i = row.index;
        let emblem = picture(
            commands,
            art,
            &emblems::image(row.faction),
            rect(
                fig::ROW_EMBLEM_X,
                row_top + fig::ROW_EMBLEM_DY,
                fig::ROW_EMBLEM_SIZE,
                fig::ROW_EMBLEM_SIZE,
            ),
            s,
            o,
            4,
        );
        part(commands, emblem, format!("eligibility-action:{i}:emblem"));
        let faction_label = label(
            commands,
            art,
            row.faction.name(),
            [
                fig::ROW_FACTION_X,
                row_top + fig::ROW_TEXT_DY,
                fig::ROW_FACTION_W,
            ],
            LabelStyle::plain(fig::ROW_TEXT_SIZE, INK, Face::Bold),
            scale,
            4,
        );
        part(
            commands,
            faction_label,
            format!("eligibility-action:{i}:faction"),
        );
        let action_text = wrapped_lines.join("\n");
        let action_label = label(
            commands,
            art,
            &action_text,
            [
                fig::ROW_LABEL_X,
                row_top + fig::ROW_TEXT_DY,
                fig::ROW_LABEL_W,
            ],
            LabelStyle::plain(fig::ROW_TEXT_SIZE, INK, Face::Regular),
            scale,
            4,
        );
        commands.entity(action_label).insert((
            LineHeight::Px(fig::ACTION_WRAP_LINE_H * u),
            TextLayout::no_wrap(),
        ));
        part(
            commands,
            action_label,
            format!("eligibility-action:{i}:label"),
        );
        if let Some(sub) = &row.sublabel {
            let sub_y = row_top
                + fig::ROW_SUB_DY
                + wrapped_lines.len().saturating_sub(1) as f32 * fig::ACTION_WRAP_LINE_H;
            let sub_node = label(
                commands,
                art,
                sub,
                [fig::ROW_LABEL_X, sub_y, fig::ROW_SUB_W],
                LabelStyle::plain(fig::ROW_SUB_SIZE, QUIET, Face::Regular),
                scale,
                4,
            );
            part(
                commands,
                sub_node,
                format!("eligibility-action:{i}:sublabel"),
            );
        }
        // Interactive hover/focus hitbox for the row; clicking changes nothing.
        let [fx, fy, fw, fh] = rect(fig::ROW_FIELD_X, *row_top, fig::ROW_FIELD_W, *row_h);
        let target = commands
            .spawn((
                UiRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + fx * s),
                    top: px(o.y + fy * s),
                    width: px(fw * s),
                    height: px(fh * s),
                    ..default()
                },
                GlobalZIndex(5),
                Control {
                    name: row.control.clone(),
                    choice: false,
                    action: Action::Sequence(ActionRef(i)),
                },
                Part(row.control.clone()),
            ))
            .id();
        commands.entity(target).observe(super::click);
    }
}

/// What [`draw`] last drew: revision, highlighted row, visible tag row, and window size.
type Drawing = (u64, Option<usize>, Option<usize>, [u32; 2]);

/// Draws the inspected row's highlight plate (`inspected-row.png`) and, when the shared
/// dwell opens it (by pointer hover or keyboard focus), the detail tag beside the panel.
#[allow(clippy::too_many_arguments)] // Shared hover/focus, layout and drawn entities.
pub(super) fn draw(
    mut commands: Commands,
    play: Res<Play>,
    ui: Res<Interface>,
    art: Res<Art>,
    window: Single<&Window, With<PrimaryWindow>>,
    roots: Query<Entity, (With<Tag>, Without<ChildOf>)>,
    mut previous: Local<Option<Drawing>>,
) {
    let Some(game) = play.session.as_ref().map(Session::game) else {
        return;
    };
    let tag_row = ui.hover.visible().and_then(|t| match t {
        Target::Sequence(action_ref) => Some(action_ref.0),
        _ => None,
    });
    let highlighted_row =
        tag_row.or_else(|| ActionRef::parse(ui.choice.focus.as_deref()?).map(|r| r.0));
    let draw_key = (
        game.revision,
        highlighted_row,
        tag_row,
        [window.width().to_bits(), window.height().to_bits()],
    );
    if previous.as_ref() == Some(&draw_key) {
        return;
    }
    *previous = Some(draw_key);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(active_index) = highlighted_row else {
        return;
    };
    let view = game.observe();
    let track = track(&view);
    let layout = action_layout(&track.actions);
    let Some(&(row_top, row_h, _)) = layout.rows.get(active_index) else {
        return;
    };
    let s = reference_pixel(&window);
    let u = s / fig::UNIT_PER_REF;
    let at = |x: f32, y: f32| Vec2::new(fig::PANEL[0] + x, fig::PANEL[1] + y) * u;
    let k = |v: f32| v * u;

    // Highlight the inspected action row behind its emblem and text with the authored
    // 2× VectorCraft plate (`inspected-row.png`, 696×74), nine-sliced so 2-line Event
    // rows keep crisp corners and the ink left accent bar.
    let field_at = at(fig::ROW_FIELD_X, row_top);
    commands.spawn((
        Tag,
        layers::Beneath,
        Part("eligibility-inspected-row".into()),
        ImageNode::new(art.images[key::INSPECTED_ROW].clone()).with_mode(NodeImageMode::Sliced(
            TextureSlicer {
                border: BorderRect::axes(16., 10.),
                max_corner_scale: u / 2.,
                sides_scale_mode: SliceScaleMode::Stretch,
                center_scale_mode: SliceScaleMode::Stretch,
            },
        )),
        Node {
            position_type: PositionType::Absolute,
            left: px(field_at.x),
            top: px(field_at.y),
            width: px(k(fig::ROW_FIELD_W)),
            height: px(k(row_h)),
            ..default()
        },
        GlobalZIndex(3),
        Pickable::IGNORE,
    ));

    let Some(tag_index) = tag_row else {
        return;
    };
    let Some(shown) = content(&view, tag_index) else {
        return;
    };
    let Some(&(tag_row_top, _, _)) = layout.rows.get(tag_index) else {
        return;
    };

    // Leader connecting the panel's right edge to the detail tag.
    let leader_at = at(fig::LEADER_X, tag_row_top + fig::LEADER_DY);
    commands.spawn((
        Tag,
        layers::Beneath,
        Part("eligibility-leader".into()),
        ImageNode::new(art.images["atlas-status-leader.png"].clone())
            .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            left: px(leader_at.x),
            top: px(leader_at.y),
            width: px(k(fig::LEADER_W)),
            height: px(k(fig::LEADER_H)),
            ..default()
        },
        GlobalZIndex(5),
        Pickable::IGNORE,
    ));

    // Action detail card (`Action detail · hover or keyboard focus`), one GlobalZIndex(7) layer.
    let tag_at = at(fig::TAG_X, (tag_row_top - fig::TAG_ABOVE_ROW).max(0.));
    let [pt, pr, pb, pl] = fig::TAG_PAD;
    let tag = commands
        .spawn((
            Tag,
            Part("eligibility-tag".into()),
            Node {
                position_type: PositionType::Absolute,
                left: px(tag_at.x),
                top: px(tag_at.y),
                width: px(k(fig::TAG_W)),
                border: UiRect::all(px(k(fig::INNER_BORDER))),
                flex_direction: FlexDirection::Column,
                padding: UiRect {
                    left: px(k(pl)),
                    right: px(k(pr)),
                    top: px(k(pt)),
                    bottom: px(k(pb)),
                },
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(QUIET),
            GlobalZIndex(7),
            Pickable::IGNORE,
            shown.clone(),
        ))
        .id();

    let spawn_text = |commands: &mut Commands,
                      parent: Entity,
                      words: &str,
                      size: f32,
                      line: Option<f32>,
                      ink: Color,
                      face: Face,
                      margin_top: f32,
                      name: &str| {
        let mut entity = commands.spawn((
            Tag,
            Part(name.into()),
            Text::new(words),
            emblems::Plain(words.to_owned()),
            TextFont {
                font: match face {
                    Face::Bold => art.bold.clone().into(),
                    Face::Italic => art.italic.clone().into(),
                    Face::Regular => art.font.clone().into(),
                },
                font_size: k(size).into(),
                ..default()
            },
            TextColor(ink),
            Node {
                margin: if margin_top > 0. {
                    UiRect::top(px(k(margin_top)))
                } else {
                    UiRect::default()
                },
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
        if let Some(lh) = line {
            entity.insert(LineHeight::Px(k(lh)));
        }
        entity.id()
    };

    // Heading: "<Faction> · <Concrete action>"
    spawn_text(
        &mut commands,
        tag,
        &shown.heading,
        fig::TAG_TITLE_SIZE,
        Some(fig::TAG_TITLE_LINE),
        INK,
        Face::Bold,
        0.,
        "eligibility-tag-title",
    );

    // Category + rule reference row.
    let meta = commands
        .spawn((
            Tag,
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(px(k(fig::TAG_CAT_TOP))),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(tag),
        ))
        .id();
    spawn_text(
        &mut commands,
        meta,
        shown.category,
        fig::TAG_CAT_SIZE,
        Some(fig::TAG_CAT_LINE),
        INK,
        Face::Bold,
        0.,
        "eligibility-tag-category",
    );
    let rule_node = spawn_text(
        &mut commands,
        meta,
        shown.rule,
        fig::TAG_RULE_SIZE,
        None,
        QUIET,
        Face::Regular,
        fig::TAG_RULE_TOP,
        "eligibility-tag-rule-ref",
    );
    commands
        .entity(rule_node)
        .insert(TextLayout::justify(Justify::Right));

    // Consequence and rule explanation body.
    spawn_text(
        &mut commands,
        tag,
        &shown.body,
        fig::TAG_BODY_SIZE,
        Some(fig::TAG_BODY_LINE),
        QUIET,
        Face::Regular,
        fig::TAG_BODY_TOP,
        "eligibility-tag-body",
    );
}

/// The indicator and its detail tag as the seat reads them: the drawn track, the shown
/// tag and every named part's bounds in logical pixels.
pub(super) fn observe(world: &mut World) -> serde_json::Value {
    let track = world
        .query::<&Drawn>()
        .iter(world)
        .next()
        .map(|d| d.0.clone());
    let tag = world.query::<&Shown>().iter(world).next().cloned();
    let mut parts = world
        .query::<(
            &Part,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&emblems::Plain>,
        )>()
        .iter(world)
        .map(|(part, node, at, text)| {
            let center = at.translation * node.inverse_scale_factor;
            let half = node.size() * node.inverse_scale_factor / 2.;
            (
                part.0.clone(),
                serde_json::json!({
                    "part": part.0,
                    "text": text.map(|t| &t.0),
                    "bounds": [
                        center.x - half.x,
                        center.y - half.y,
                        center.x + half.x,
                        center.y + half.y
                    ],
                }),
            )
        })
        .collect::<Vec<_>>();
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    serde_json::json!({
        "track": track,
        "tag": tag,
        "parts": parts.into_iter().map(|(_, p)| p).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    fn submit(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
    }

    /// The record names whoever had the card next, from the Eligibility this game started with:
    /// Government after 26July's Pass where Directorio is Ineligible, and nobody where 26July is
    /// Eligible alone (R 2.3.2–2.3.4). After Passes alone nobody is Ineligible on the next card,
    /// and a faction that sat this one out becomes Eligible (R 2.3.3, 2.3.7).
    #[test]
    fn card_17_records_name_whoever_the_start_lets_follow() {
        let details = |eligible: [bool; 4], actions: &[&str]| {
            let mut start = crate::Start::prepared(5);
            start.eligible = eligible;
            start.resources[Faction::M26.index()] = 2;
            let mut game = start.game().unwrap();
            for action in actions {
                submit(&mut game, action);
            }
            let rows = track(&game.observe()).actions;
            rows.into_iter().map(|row| row.detail).collect::<Vec<_>>()
        };
        let without_directorio = [true, true, false, true];
        assert_eq!(
            details(without_directorio, &["pass"]),
            [
                "26July Passed as 1st Eligible (+1 Resource, 2 → 3) and stayed Eligible. Government became 1st Eligible with Pass, an Operation (with or without a Special Activity), or the Event."
            ]
        );
        assert_eq!(
            details(
                without_directorio,
                &["terror", "terror:oriente", "end-terror", "government:pass"]
            )[1],
            "Government Passed as 2nd Eligible (+3 Resources, 6 → 9) and stayed Eligible. Syndicate became 2nd Eligible with Pass or a Limited Operation."
        );
        let alone = [false, true, false, false];
        let passed = "26July Passed as the last Eligible faction (+1 Resource, 2 → 3). Card 17 settled with no Event; all four factions are Eligible for card 18 (R 2.3.7).";
        assert_eq!(details(alone, &["pass"]), [passed]);
        assert_eq!(
            details(alone, &["terror", "terror:oriente", "end-terror"]),
            [
                "26July executed Terror as the last Eligible faction. Card 17 settled and Eligibility adjusted for card 18 (R 2.3.7)."
            ]
        );
    }

    /// The last card's records and heading say that the game ended, and name no next card,
    /// whether it settles on a Pass, an Event or an Operation.
    #[test]
    fn the_last_card_s_records_say_that_the_game_ended() {
        let rows = |actions: &[&str]| {
            let mut game = crate::Start {
                current_card: 17,
                draw_deck: vec![],
                ..crate::Start::standard(1)
            }
            .game()
            .unwrap();
            let open = game.observe();
            assert_eq!(
                roster_heading(open.preview_card, track(&open).adjusted),
                "CARD ORDER · STARTING ELIGIBILITY"
            );
            for action in actions {
                submit(&mut game, action);
            }
            let view = game.observe();
            let track = track(&view);
            assert_eq!(
                roster_heading(view.preview_card, track.adjusted),
                "THE GAME HAS ENDED · ELIGIBILITY"
            );
            // The roster stays in card 17's order.
            assert_eq!(track.rows[0].faction, Faction::M26);
            track.actions.into_iter().next_back().unwrap().detail
        };
        let passes = ["pass", "directorio:pass", "government:pass"];
        assert_eq!(
            rows(&[&passes[..], &["syndicate:pass"]].concat()),
            "Syndicate Passed as the last Eligible faction (+1 Resource, 15 → 16). Card 17 settled with no Event, and the game ended."
        );
        let event = [&passes[..], &["event:shaded", "resolve-shaded"]].concat();
        assert!(rows(&event).contains("the game ended"), "{}", rows(&event));
        let rally = [
            &passes[..],
            &[
                "syndicate:rally",
                "paid-rally:havana:place:1",
                "paid-rally:finish",
            ],
        ]
        .concat();
        assert!(rows(&rally).contains("the game ended"), "{}", rows(&rally));
    }

    /// Government's Assault on card 17 records what its role allowed (#443 review E7,
    /// #524): as 1st Eligible it limits the 2nd Eligible faction; as 2nd Eligible a
    /// Limited Assault or, after the Event, the Operation + Special Activity box
    /// completes the card.
    #[test]
    fn card_17_assault_records_its_role() {
        let detail = |actions: &[&str]| {
            let mut game = Game::opening();
            for action in actions {
                submit(&mut game, action);
            }
            submit(&mut game, "government:assault");
            // Finish waits for a paid space (#563).
            {
                let plan = game
                    .observe()
                    .choices
                    .into_iter()
                    .find(|c| c.supported && c.space().is_some())
                    .expect("a payable plan");
                submit(&mut game, plan.action());
            }
            submit(&mut game, "end-assault");
            let track = track(&game.observe());
            let last = track.actions.last().expect("Government's Assault").clone();
            assert_eq!(last.faction, Faction::Government);
            assert!(last.label.ends_with("Assault"), "{}", last.label);
            last.detail
        };
        assert_eq!(
            detail(&["pass", "directorio:pass"]),
            "Acting without a Special Activity limited the 2nd Eligible faction to Pass or a Limited Operation (Event excluded)."
        );
        assert_eq!(
            detail(&[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente",
                "end-terror",
                "directorio:pass"
            ]),
            "Executing Limited Assault as 2nd Eligible completed card 17 and adjusted Eligibility for card 18 (R 2.3.7)."
        );
        assert_eq!(
            detail(&["event:shaded", "resolve-shaded", "directorio:pass"]),
            "Government executed Assault without a Special Activity as 2nd Eligible after 26July's Event, recorded in Operation + Special Activity (local policy). Card 17 settled and Eligibility adjusted for card 18 (R 2.3.7)."
        );
    }

    /// Directorio's Rally with Subvert (#548): as 1st Eligible it opens the Event to
    /// Government; as 2nd Eligible after 26July's Event it settles card 17, and Finish
    /// says the local-policy box records it with Subvert.
    #[test]
    fn directorio_subvert_records_what_its_role_allowed() {
        let detail = |lead: &[&str]| {
            let mut game = Game::opening();
            for action in lead.iter().chain(&[
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
            ]) {
                submit(&mut game, action);
            }
            let finish = game
                .observe()
                .choices
                .into_iter()
                .find(|c| c.action() == "paid-rally:finish")
                .unwrap();
            submit(&mut game, "paid-rally:finish");
            let track = track(&game.observe());
            let last = track.actions.last().expect("Directorio's Rally").clone();
            assert_eq!(last.faction, Faction::Directorio);
            (finish.explanation, last.detail)
        };
        let (_, first) = detail(&["pass", "directorio:rally"]);
        assert!(
            first.starts_with("Using Subvert made the Event available to the 2nd Eligible faction"),
            "{first}"
        );
        let (finish, second) = detail(&[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "directorio:rally",
        ]);
        assert!(
            finish.ends_with(
                "Records the Operation + Special Activity box, with Subvert (local policy, #548)."
            ),
            "{finish}"
        );
        assert_eq!(
            second,
            "Directorio executed Rally with Subvert as 2nd Eligible after 26July's Event, recorded in Operation + Special Activity (local policy). Card 17 settled and Eligibility adjusted for card 18 (R 2.3.4, 2.3.7)."
        );
    }

    /// Opening and in-progress Terror before End Terror: printed order, all four
    /// Eligible, 26July 1st and Directorio 2nd, empty chronological record.
    #[test]
    fn opening_and_in_progress_terror_have_empty_action_record() {
        let opening = track(&Game::opening().observe());
        let mut terror = Game::opening();
        submit(&mut terror, "terror");
        submit(&mut terror, "kidnap");
        submit(&mut terror, "kidnap:roll");
        for track in [opening, track(&terror.observe())] {
            let names: Vec<_> = track.rows.iter().map(|r| r.faction.name()).collect();
            assert_eq!(names, ["26July", "Directorio", "Government", "Syndicate"]);
            assert!(track.rows.iter().all(|r| r.eligible && !r.acted));
            let roles: Vec<_> = track.rows.iter().map(|r| r.role).collect();
            assert_eq!(roles, [Some(Role::First), Some(Role::Second), None, None]);
            assert!(track.actions.is_empty());
            assert!(track.ineligible.is_empty());
            assert!(!track.adjusted);
        }
    }

    /// Opening Passes append one row per Pass in chronological order, promote 1st/2nd
    /// ribbons, and settle after all four Pass with card 18 order and all four Eligible.
    #[test]
    fn opening_passes_append_chronologically_and_settle_after_four() {
        let mut game = Game::opening();
        submit(&mut game, "pass");
        let after_one = track(&game.observe());
        assert_eq!(after_one.actions.len(), 1);
        assert_eq!(after_one.actions[0].faction, Faction::M26);
        assert_eq!(after_one.actions[0].label, "Pass");
        assert_eq!(after_one.actions[0].category, "Pass");
        assert_eq!(after_one.actions[0].rule, "R 2.3.3");
        assert!(after_one.actions[0].detail.contains("+1 Resource, 0 → 1"));
        assert!(
            after_one.actions[0]
                .detail
                .contains("Directorio became 1st Eligible")
        );
        let roles: Vec<_> = after_one.rows.iter().map(|r| r.role).collect();
        assert_eq!(roles, [None, Some(Role::First), Some(Role::Second), None]);

        submit(&mut game, "directorio:pass");
        submit(&mut game, "government:pass");
        submit(&mut game, "syndicate:pass");
        let settled = track(&game.observe());
        assert!(settled.adjusted);
        assert!(settled.ineligible.is_empty());
        assert!(settled.rows.iter().all(|r| r.eligible && r.role.is_none()));
        let order: Vec<_> = settled
            .actions
            .iter()
            .map(|a| (a.faction, a.label.as_str()))
            .collect();
        assert_eq!(
            order,
            [
                (Faction::M26, "Pass"),
                (Faction::Directorio, "Pass"),
                (Faction::Government, "Pass"),
                (Faction::Syndicate, "Pass"),
            ]
        );
        assert!(settled.actions[2].detail.contains("+3 Resources, 6 → 9"));
        assert!(
            settled.actions[3]
                .detail
                .contains("Card 17 settled with no Event")
        );
    }

    /// Operation Only vs Terror with Kidnap + consecutive Passes + Event settlement,
    /// followed by advancing to Pact of Caracas with an empty action record.
    #[test]
    fn terror_passes_event_and_advance_to_empty_pact() {
        let mut only = Game::opening();
        // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
        for step in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente",
            "end-terror",
        ] {
            submit(&mut only, step);
        }
        let only_track = track(&only.observe());
        assert_eq!(only_track.actions.len(), 1);
        assert_eq!(only_track.actions[0].label, "Terror");
        assert_eq!(only_track.actions[0].category, "Operation Only");
        assert!(only_track.actions[0].detail.contains("Limited Operation"));
        assert!(only_track.actions[0].detail.contains("Event excluded"));
        assert_eq!(
            only_track.rows.iter().map(|r| r.role).collect::<Vec<_>>(),
            [None, Some(Role::Second), None, None]
        );

        let mut kidnap = Game::opening();
        for step in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
        ] {
            submit(&mut kidnap, step);
        }
        let mut passes = kidnap.clone();
        submit(&mut passes, "directorio:pass");
        submit(&mut passes, "government:pass");
        let pass_track = track(&passes.observe());
        assert_eq!(
            pass_track
                .actions
                .iter()
                .map(|a| (a.faction, a.label.as_str()))
                .collect::<Vec<_>>(),
            [
                (Faction::M26, "Terror with Kidnap"),
                (Faction::Directorio, "Pass"),
                (Faction::Government, "Pass"),
            ]
        );
        assert_eq!(
            pass_track.rows.iter().map(|r| r.role).collect::<Vec<_>>(),
            [None, None, None, Some(Role::Second)]
        );
        assert_eq!(
            pass_track.actions[0].detail,
            "Using Kidnap made the Event available to the 2nd Eligible faction, alongside Pass and a Limited Operation. Each Pass carried those choices forward."
        );
        assert!(
            pass_track.actions[1]
                .detail
                .contains("Government became 2nd Eligible")
        );
        assert!(
            pass_track.actions[2]
                .detail
                .contains("Syndicate became 2nd Eligible")
        );

        // Directorio's shaded Event settles card 17 and keeps the record until advance.
        submit(&mut kidnap, "event:shaded");
        // Pending Event execution stays in execution panel; only 26July's completed action is listed.
        assert_eq!(track(&kidnap.observe()).actions.len(), 1);
        submit(&mut kidnap, "resolve-shaded");
        let settled = track(&kidnap.observe());
        assert!(settled.adjusted);
        assert_eq!(settled.actions.len(), 2);
        assert_eq!(settled.actions[1].faction, Faction::Directorio);
        assert_eq!(settled.actions[1].label, "Alberto Bayo");
        assert_eq!(settled.actions[1].sublabel.as_deref(), Some("Shaded Event"));
        assert_eq!(settled.actions[1].category, "Event");
        assert_eq!(settled.ineligible, [Faction::M26, Faction::Directorio]);

        // Advancing to Pact of Caracas starts card 18's record empty.
        submit(&mut kidnap, "advance-card");
        let pact = track(&kidnap.observe());
        assert!(!pact.adjusted);
        assert!(pact.actions.is_empty());
        assert_eq!(
            pact.rows.iter().map(|r| r.role).collect::<Vec<_>>(),
            [None, None, Some(Role::First), Some(Role::Second)]
        );
    }

    /// Card 20 chronological record: 26July's The Twelve Event + Syndicate's Pass or Construct.
    #[test]
    fn card_20_records_event_then_syndicate_action() {
        let decision = || {
            let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
            for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            ]) {
                submit(&mut game, action);
            }
            game
        };
        let mut pass = decision();
        submit(&mut pass, "syndicate:pass");
        let passed = track(&pass.observe());
        assert_eq!(passed.actions.len(), 2);
        assert_eq!(passed.actions[0].faction, Faction::M26);
        assert_eq!(passed.actions[0].label, "The Twelve");
        assert_eq!(passed.actions[0].sublabel.as_deref(), Some("Shaded Event"));
        assert_eq!(passed.actions[1].faction, Faction::Syndicate);
        assert_eq!(passed.actions[1].label, "Pass");
        assert!(
            passed.actions[1]
                .detail
                .contains("Syndicate Passed as 2nd Eligible (+1 Resource, 16 → 17)")
        );

        let mut profit = decision();
        for action in [
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "end-construct",
        ] {
            submit(&mut profit, action);
        }
        let ended = track(&profit.observe());
        assert!(ended.adjusted);
        assert_eq!(ended.actions.len(), 2);
        assert_eq!(ended.actions[1].label, "Construct with Profit");
        assert_eq!(ended.actions[1].category, "Operation + Special Activity");
    }

    /// Card 22 chronological record: 26July's Rally + Syndicate's Pass.
    #[test]
    fn card_22_records_rally_then_syndicate_pass() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
            "directorio:pass",
            "advance-card",
            "rally",
            // Finish needs a paid space (#563): Government funds a Sierra Maestra space
            // that places nothing.
            "transfer",
            "ask:0:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:0",
            "paid-rally:finish",
            "syndicate:pass",
        ]) {
            submit(&mut game, action);
        }
        let seen = game.observe();
        let handoff = track(&seen);
        assert!(!handoff.adjusted);
        assert_eq!(
            handoff
                .actions
                .iter()
                .map(|a| (a.faction, a.label.as_str(), a.category))
                .collect::<Vec<_>>(),
            [
                (Faction::M26, "Rally", "Operation Only"),
                (Faction::Syndicate, "Pass", "Pass"),
            ]
        );
        assert!(
            handoff.actions[1]
                .detail
                .contains("Directorio became 2nd Eligible")
        );
    }

    /// #507: 26July's Pass on Raúl shows the engine's committed balances from the action
    /// record, including the 49-Resource cap, with no income rate of the panel's own
    /// (R 1.8, 2.3.3).
    #[test]
    fn raul_pass_row_shows_the_committed_balances() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS.iter().chain(&[
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct",
            "construct:las-villas:place",
            "end-construct",
            "advance-card",
            "event:unshaded",
            "fangio:shift:havana",
            "directorio:pass",
            "advance-card",
        ]) {
            submit(&mut game, action);
        }
        let opened = game.observe();
        assert!(track(&opened).actions.is_empty());
        let from = opened.resources[Faction::M26.index()];
        submit(&mut game, "pass");
        let mut passed = game.observe();
        let row = &track(&passed).actions[0];
        assert_eq!((row.faction, row.label.as_str()), (Faction::M26, "Pass"));
        assert!(row.detail.starts_with(&format!(
            "26July Passed as 1st Eligible (+1 Resource, {from} → {}) and stayed Eligible.",
            from + 1
        )));

        // At the cap the record carries 49 → 49; the row reads it rather than an income
        // rate, even with the recorded Resources list emptied.
        passed.eligibility.card_actions[0].kind = CardActionKind::Pass { from: 49, to: 49 };
        passed.recorded_resources.clear();
        let capped = &track(&passed).actions[0].detail;
        assert!(capped.contains("(+0 Resources, 49 → 49)"), "{capped}");
        assert!(!capped.contains("+1 Resource"), "{capped}");
    }

    /// Layout heights match `art/atlas/card-action-record/card-action-record.figcraft`
    /// (`mixed-actions.png` panels: 392×430, 392×514 and 392×573 at 3840×2160).
    #[test]
    fn refined_c_heights_match_figcraft_panels() {
        let mut only = Game::opening();
        // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
        for step in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente",
            "end-terror",
        ] {
            submit(&mut only, step);
        }
        let one = action_layout(&track(&only.observe()).actions);
        assert_eq!((one.box_height, one.panel_height), (52., 430.));

        let mut three_game = Game::opening();
        for step in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
            "directorio:pass",
            "government:pass",
        ] {
            submit(&mut three_game, step);
        }
        let three = action_layout(&track(&three_game.observe()).actions);
        assert_eq!((three.box_height, three.panel_height), (136., 514.));

        // Panel 3 of mixed-actions.png: 3 single-line rows + 1 two-line Event row = 195 / 573.
        let mut four_actions = track(&three_game.observe()).actions;
        push_action(
            &mut four_actions,
            Faction::Syndicate,
            "Alberto Bayo",
            Some("Shaded Event"),
            SequenceBox::Event,
            "",
        );
        let four = action_layout(&four_actions);
        assert_eq!((four.box_height, four.panel_height), (195., 573.));
    }

    /// Long multi-word Event titles (such as card 19 "Sierra Maestra Manifesto") break at
    /// spaces instead of gluing into one unbreakable unit, shifting the Event sublabel
    /// cleanly below line 2 with zero vertical overlap, while single-line labels keep their
    /// exact refined C heights.
    #[test]
    fn long_event_title_wraps_above_sublabel_without_overlap() {
        let mut actions = Vec::new();
        push_action(
            &mut actions,
            Faction::M26,
            "Sierra Maestra Manifesto",
            Some("Event"),
            SequenceBox::Event,
            "",
        );
        push_action(
            &mut actions,
            Faction::Directorio,
            "Rally",
            None,
            SequenceBox::OperationOnly,
            "",
        );
        let layout = action_layout(&actions);
        let (row_top, row_h, ref lines) = layout.rows[0];
        assert_eq!(lines, &["Sierra Maestra", "Manifesto"]);
        assert_eq!(
            row_h,
            fig::ACTION_SINGLE_H + fig::ACTION_WRAP_LINE_H + fig::ACTION_SUB_EXTRA_H
        );
        let label_bottom =
            row_top + fig::ROW_TEXT_DY + lines.len() as f32 * fig::ACTION_WRAP_LINE_H;
        let sub_y = row_top
            + fig::ROW_SUB_DY
            + lines.len().saturating_sub(1) as f32 * fig::ACTION_WRAP_LINE_H;
        assert!(
            label_bottom <= sub_y,
            "label bottom {label_bottom} overlaps sublabel top {sub_y}"
        );
        assert!(
            sub_y + fig::ROW_SUB_SIZE <= row_top + row_h,
            "sublabel overflows row bottom {}",
            row_top + row_h
        );
        // Row 1 starts cleanly below row 0 plus gap.
        let (second_top, second_h, ref second_lines) = layout.rows[1];
        assert_eq!(second_lines, &["Rally"]);
        assert_eq!(second_top, row_top + row_h + fig::ACTION_GAP);
        assert_eq!(second_h, fig::ACTION_SINGLE_H);

        // All single-line action labels remain on 1 line with zero extra wrap height.
        for short in [
            "Pass",
            "Terror",
            "Terror with Kidnap",
            "Alberto Bayo",
            "Assault",
            "Construct",
            "Limited Construct",
            "Rally",
            "The Twelve",
            "Construct with Profit",
            "Construct with Muscle",
            "Rally with Muscle",
            "Construct with Bribe",
            "Rally with Bribe",
            "Fangio",
        ] {
            let mut one = Vec::new();
            push_action(&mut one, Faction::M26, short, None, SequenceBox::Pass, "");
            let measured = action_layout(&one);
            assert_eq!(measured.rows[0].2, &[short], "{short} wrapped unexpectedly");
            assert_eq!(measured.rows[0].1, fig::ACTION_SINGLE_H);
        }
    }

    /// Detail tags state facts and never recommend a move.
    #[test]
    fn no_detail_tag_recommends_a_move() {
        let mut games = vec![];
        let mut pass = Game::opening();
        submit(&mut pass, "pass");
        games.push(pass.clone());
        submit(&mut pass, "directorio:pass");
        submit(&mut pass, "government:pass");
        submit(&mut pass, "syndicate:pass");
        games.push(pass);

        let mut only = Game::opening();
        // End Terror follows a resolved space (#563): Syndicate funds Oriente's.
        for step in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente",
            "end-terror",
        ] {
            submit(&mut only, step);
        }
        games.push(only);

        let mut kidnap = Game::opening();
        for step in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
        ] {
            submit(&mut kidnap, step);
        }
        games.push(kidnap.clone());
        submit(&mut kidnap, "event:shaded");
        submit(&mut kidnap, "resolve-shaded");
        games.push(kidnap);

        for game in games {
            let view = game.observe();
            for row in track(&view).actions {
                let lower = row.detail.to_lowercase();
                for advice in [
                    "should",
                    "recommend",
                    "best",
                    "better",
                    "consider",
                    "suggest",
                    "you ",
                ] {
                    assert!(!lower.contains(advice), "{advice}: {lower}");
                }
            }
        }
    }

    #[test]
    fn action_ref_names_round_trip() {
        for i in 0..4 {
            let r = ActionRef(i);
            assert_eq!(r.name(), format!("eligibility:action:{i}"));
            assert_eq!(ActionRef::parse(&r.name()), Some(r));
            assert_eq!(
                serde_json::to_value(r).unwrap(),
                serde_json::json!(format!("eligibility:action:{i}"))
            );
        }
        assert_eq!(ActionRef::parse("eligibility:pass"), None);
    }
}
