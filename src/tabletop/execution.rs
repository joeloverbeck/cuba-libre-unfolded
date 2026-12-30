//! The operation panel in the selected designs: AC-B at the action choice
//! (`choice.rs`), and during Terror the selected EX-A design, "Pinned step tag" (#83's
//! round, recorded on #58; built in #84). EX-A carries AC-B's grammar into execution:
//! a fixed list of steps in AC-B's option rows, each with its state as a pill or a
//! note; hovering or focusing a step opens its preview on the AC-B tag, a click pins
//! it, and the full-width action at the panel's foot commits only the pinned step.
//! Terror's targets are map spaces, so they are no steps (#171): the first section
//! sends the player to the map and lists each resolved Terror with what it paid.
//! After Pass or Operation Only, the panel states what was recorded and what
//! the next Eligible faction may do. Kidnap hands the panel back to the action choices.
//!
//! Layout authority (foundation 4): `art/atlas/atlas-execution.figcraft` owns the
//! structure, placement and sizes. The constants in [`fig`] are that file's 16:9
//! frame coordinates (the ended panels are translated to the 16:9 panel), and
//! `atlas-execution.layout.json` records the same nodes.
//! Every drawn plate is an admitted export: the pills in `execution.sha256`; AC-B's
//! rows, pill, commit and tag plate in `choice.sha256` and `victory.sha256`; HF-A's
//! Cancel and remedy chip in `popover.sha256`; TM-B's giver-coloured primary in
//! `transfer.sha256`. The runtime places them and the text, and dims steps that wait.
//!
//! The game owns every fact. A step's preview is the rules authority's own preview
//! of that choice, or its explanation and in-task remedies; this module only words
//! and places them. Pinning is presentation state. Only the commit, and Kidnap's
//! Cancel, submit a decision, through the same checked seam as every other control.
use super::briefing::{self, Briefing, Entry, entry};
use super::choice::{self, Part, fig as acb, rect, rs, rx, ry, style};
use super::emblems::{self, Naming, Prose};
use super::lettering::{Column, Italic};
use super::palette::{INK, PAPER, PRIMARY, QUIET};
use super::results::{LineKind, OnCommit};
use super::*;
use crate::game::actions::WITHDRAW;
use crate::{
    ActionChoice, Choice, NoteKind, Observation, Preview, ResultItem, SequenceBox, Transfer,
    resources,
};
use bevy::text::{Justify, LetterSpacing};
use bevy::ui::widget::NodeImageMode;

/// Node coordinates in the FigCraft 16:9 frame, `art/atlas/atlas-execution.figcraft`
/// (the same frame units and panel place as AC-B's, [`acb`]).
pub(super) mod fig {
    use super::acb;

    /// The header's heading: AC-B's left and top, and the width it may take on its one line,
    /// which ends 12 reference px inside the panel's right edge. AC-B's column ends 24 inside
    /// it, too soon for the longest headings of the ended panel. No frame draws this width:
    /// the owner let those headings run into the margin (#832).
    pub const HEADING: [f32; 3] = [acb::HEADING[0], acb::HEADING[1], 1171.8];
    /// The section labels: name, words and top.
    pub const SECTIONS: [(&str, &str, f32); 3] = [
        (
            "section:targets",
            "TERROR · 1 RESOURCE PER SPACE · R 3.3.4",
            1013.6,
        ),
        (
            "section:during",
            "WHILE 26JULY EXECUTES · R 1.5.1, 1.4.1",
            1450.8,
        ),
        ("section:end", "END THE OPERATION · R 2.3.4", 1690.),
    ];
    /// Each step's row top and section, in the panel's fixed order
    /// ([`StepId::ALL`](super::StepId::ALL)), in the frame's state: two DONE items
    /// above Kidnap's row. The rows and the later sections follow the first section's
    /// column after [`acb::ROWS_GAP`](super::acb::ROWS_GAP) (spec #353), so they move
    /// with it by [`shift`](super::shift).
    pub const ROWS: [(f32, usize); 5] = [
        (1353.6, 0),
        (1495.6, 1),
        (1592.8, 1),
        (1734.8, 2),
        (1832., 2),
    ];
    /// The first section's instruction where the two target rows were (#171), at the
    /// section label's left: the line that sends the player to the map, in a step
    /// note's quiet type (top, size and the height of its one line). The DONE list
    /// follows it as in the decision panel (D · Ruled headings, spec #353:
    /// [`acb::LIST_GAP`](super::acb::LIST_GAP) and the record's item type).
    pub const MAP_LINE: [f32; 3] = [1058.4, 36.45, 44.];
    /// A step offered now: bold label, left and top inside its row.
    pub const LABEL: [f32; 2] = [40.5, 17.2];
    /// A step not offered now: quiet label.
    pub const QUIET_LABEL: [f32; 2] = [37.8, 18.7];
    /// Kidnap's label starts after its connector: quiet, then bold.
    pub const SA_LABEL_X: [f32; 2] = [86.4, 90.45];
    pub const CONNECTOR: [f32; 4] = [37.8, 41.85, 27., 2.7];
    /// A pill's right edge inside its row; an active row's stroke moves it in.
    pub const PILL_RIGHT: f32 = 1193.4;
    pub const PILL_RIGHT_ACTIVE: f32 = 1189.35;
    /// The pill's text starts this far inside its plate (padding and stroke).
    pub const PILL_PAD: f32 = 21.6;
    /// A note's right edge and top inside its row.
    pub const NOTE: [f32; 2] = [1190.7, 21.2];
    pub const NOTE_SIZE: f32 = 36.45;
    /// Kidnap's Cancel above the commit (HF-A's outlined secondary).
    pub const CANCEL: [f32; 4] = [4750.8, 2235.6, 1220.4, 108.];
    pub const CANCEL_TOP: f32 = 28.;
    pub const CANCEL_SIZE: f32 = 43.2;
    /// A remedy chip in the tag: its height, gap, padding and type.
    pub const CHIP_H: f32 = 65.6;
    pub const CHIP_GAP: f32 = 16.2;
    pub const CHIP_PAD: f32 = 21.6;
    pub const CHIP_SIZE: f32 = 36.45;
    /// The opacity of a step that waits on an open step.
    pub const DIM: f32 = 0.4;
}

/// The panel's steps during Terror, in its fixed order: one table for each step's
/// action, row, name and rule. A Terror target is a map space, so it is no step: it
/// is chosen on the map and committed by its space's popover (foundation 2, "Engine
/// authority"; #171).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StepId {
    Kidnap,
    Transfer,
    Remove,
    EndTerror,
    BackToChoice,
}
impl StepId {
    pub const ALL: [Self; 5] = [
        Self::Kidnap,
        Self::Transfer,
        Self::Remove,
        Self::EndTerror,
        Self::BackToChoice,
    ];
    /// The step for the authority's action, such as `terror:finish`. Back's row also carries the
    /// withdrawal of a waiting request ([`Self::listed_action`]).
    pub fn of(action: &str) -> Option<Self> {
        if action == WITHDRAW {
            return Some(Self::BackToChoice);
        }
        Self::ALL.into_iter().find(|s| s.action() == action)
    }
    /// The authority's action the step lists in `view`: its own, but Back's row carries the
    /// withdrawal while a request waits and Back is no longer offered (#757).
    pub fn listed_action(self, view: &Observation) -> &'static str {
        if self == Self::BackToChoice && listed(view, WITHDRAW).is_some() {
            WITHDRAW
        } else {
            self.action()
        }
    }
    /// The authority's action the step is named for.
    pub fn action(self) -> &'static str {
        match self {
            Self::Kidnap => "kidnap",
            Self::Transfer => "transfer",
            Self::Remove => "remove",
            Self::EndTerror => "terror:finish",
            Self::BackToChoice => "back-to-choice",
        }
    }
    /// The row's authored top and section in the frame.
    pub fn row(self) -> (f32, usize) {
        fig::ROWS[self as usize]
    }
    /// The step's name as its row lists it.
    fn label(self) -> &'static str {
        match self {
            Self::Kidnap => "Kidnap · Santiago · Special Activity",
            Self::Transfer => "Resource transfer",
            Self::Remove => "Remove own pieces",
            Self::EndTerror => "Finish Terror",
            Self::BackToChoice => "Back to the action choice",
        }
    }
    /// The name of the step that lists `action`: the withdrawal's is the authority's.
    fn name(self, view: &Observation, action: &str) -> String {
        listed(view, action)
            .filter(|_| action == WITHDRAW)
            .map_or_else(|| self.label().into(), |choice| choice.label.clone())
    }
}

/// The line under the first section's label that sends the player to the map, where
/// each target space's popover holds the one button that pays and resolves its Terror.
pub(super) const MAP_LINE: &str = "Choose a space on the map; its popover pays and resolves.";
/// The same line while an agent's faction decides (#206).
pub(super) const MAP_LINE_READING: &str =
    "The spaces are on the map; click one to see what it would do.";

/// What 26July's Terror has done, as the DONE list's items in the authority's words
/// (spec #353): the Operation's spaces, each resolved Terror with what it paid and did,
/// in the order resolved, then its Special Activity, the rolled Kidnap. The match does
/// not record whether Kidnap rolled before or after a Terror, so the Special Activity
/// is listed last whatever its time. Each is `(part name, item)`.
fn done(view: &Observation) -> impl Iterator<Item = (String, ResultItem)> + '_ {
    let resolved = view.resolved.iter().filter_map(|r| {
        let space = view.spaces.iter().find(|s| s.id == r.space)?;
        Some((format!("terror-record:{}", r.space), r.done(space)))
    });
    let kidnap = view.kidnap.iter().map(|k| {
        (
            "kidnap-record".to_owned(),
            k.done(space_name(view, crate::KIDNAP_SPACE)),
        )
    });
    resolved.chain(kidnap)
}

/// The first section's lines under its label (#171): the line that sends the player
/// to the map, then each DONE item ([`done`]). Each is `(part name, words)`.
#[cfg(test)]
pub(super) fn lines(view: &Observation) -> Vec<(String, String)> {
    std::iter::once(("terror-map-line".to_owned(), MAP_LINE.to_owned()))
        .chain(done(view).map(|(part, item)| (part, item.text)))
        .collect()
}

/// The first section's column in D · Ruled headings (spec #353): the map line, an
/// instruction, then DONE with each item, drawn as the decision panel draws its lists.
pub(super) fn column(view: &Observation) -> choice::PanelText {
    let [top, _, height] = fig::MAP_LINE;
    let mut text = choice::PanelText {
        lines: vec![choice::PanelLine {
            name: "terror-map-line".into(),
            kind: LineKind::Instruction,
            words: MAP_LINE.into(),
            top,
        }],
        bottom: Some(top + height),
        ..default()
    };
    text.done(done(view));
    text
}

/// How far the steps and the later sections sit below their authored places: the
/// first row follows the first section's column after the rows' gap (spec #353).
pub(super) fn shift(view: &Observation) -> f32 {
    let bottom = column(view).bottom.expect("The column is D's lists");
    bottom + acb::ROWS_GAP - fig::ROWS[0].0
}

/// Whether the first section's lines wait, dimmed with the steps, as the two target
/// rows did: while removal mode or a transfer holds the panel. Kidnap's section stays
/// lit while Kidnap is open.
pub(super) fn lines_wait(mode: Mode) -> bool {
    matches!(mode, Mode::Removal | Mode::Transfer)
}

/// What the panel is doing during Terror: listing the steps, or holding one open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Steps,
    /// Kidnap is opened: Roll or Cancel at the foot; the other steps wait.
    Kidnap,
    /// Removal mode: the map's pieces decide; Done at the foot.
    Removal,
    /// The transfer modal, or a Transfer request pending after Wait.
    Transfer,
}
pub(super) fn mode(view: &Observation) -> Mode {
    if view.kidnap_open {
        Mode::Kidnap
    } else if view.removal.is_some() {
        Mode::Removal
    } else if view.transfer.is_some() {
        Mode::Transfer
    } else {
        Mode::Steps
    }
}

/// The step a mode holds open. Its row is active, and its tag opens pinned when the
/// mode starts.
pub(super) fn held(view: &Observation) -> Option<&'static str> {
    if view.finished || view.executing.is_none() {
        return None;
    }
    match mode(view) {
        Mode::Steps => None,
        Mode::Kidnap => Some(StepId::Kidnap.action()),
        Mode::Removal => Some(StepId::Remove.action()),
        Mode::Transfer => Some(StepId::Transfer.action()),
    }
}

/// A step's state pill, in the four EX-A styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pill {
    /// Selectable and owed, or the open step (red outline).
    Owed,
    /// Blocked, with an in-task remedy (dashed red outline).
    NotYet,
    /// Done: kept as history (ink fill).
    Done,
    /// Not offered: no longer, or until the open step ends (rule outline).
    Unavailable,
}
impl Pill {
    fn plate(self) -> &'static str {
        match self {
            Pill::Owed => "atlas-execution-pill-owed.png",
            Pill::NotYet => "atlas-execution-pill-not-yet.png",
            Pill::Done => "atlas-execution-pill-done.png",
            Pill::Unavailable => "atlas-choice-pill.png",
        }
    }
    fn ink(self) -> Color {
        match self {
            Pill::Owed | Pill::NotYet => PRIMARY,
            Pill::Done => PAPER,
            Pill::Unavailable => QUIET,
        }
    }
}

/// A step's state at its row's right: a pill, or a note (red while it is open).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Status {
    Pill(Pill, String),
    Note(String, bool),
}

/// One row of the panel.
#[derive(Clone, Debug)]
pub(super) struct Step {
    pub id: StepId,
    pub action: &'static str,
    pub label: String,
    pub status: Status,
    /// Offered and possible now, or the open step: a bold label (on a plate unless
    /// the row is active).
    pub bold: bool,
    /// Pinnable: offered now, or the open step.
    pub interactive: bool,
    /// Waits on the open step.
    pub dim: bool,
    /// The open step.
    pub held: bool,
}

fn listed<'a>(view: &'a Observation, action: &str) -> Option<&'a Choice> {
    view.choices.iter().find(|c| c.action() == action)
}

fn space_name<'a>(view: &'a Observation, id: &'a str) -> &'a str {
    view.spaces
        .iter()
        .find(|s| s.id == id)
        .map_or(id, |s| s.name.as_str())
}

/// What a step that is not offered now waits for, by mode.
fn waits(mode: Mode) -> &'static str {
    match mode {
        Mode::Steps => "UNAVAILABLE",
        Mode::Kidnap => "AFTER ROLL OR CANCEL",
        Mode::Removal => "AFTER DONE",
        Mode::Transfer => "AFTER THE TRANSFER",
    }
}

/// Every step of the panel during Terror, in its fixed order, with its state now.
pub(super) fn steps(view: &Observation) -> Vec<Step> {
    let mode = mode(view);
    let open = held(view);
    let owed = view.owed_terror.as_deref();
    StepId::ALL
        .into_iter()
        .map(|id| {
            let action = id.listed_action(view);
            let choice = listed(view, action);
            let is_held = open == Some(action);
            let note = |words: &str| Status::Note(words.into(), false);
            // A listed step the authority refuses: its pill says whether something in
            // this task can make it available.
            let refused_pill = |c: &Choice| {
                if c.remedies.is_empty() {
                    Status::Pill(Pill::Unavailable, "UNAVAILABLE".into())
                } else {
                    Status::Pill(Pill::NotYet, "NOT YET".into())
                }
            };
            let status = match id {
                StepId::Kidnap => match (&view.kidnap, choice) {
                    (Some(roll), _) => Status::Pill(Pill::Done, format!("ROLLED {}", roll.die)),
                    _ if is_held => Status::Pill(Pill::Owed, "OPEN · NOTHING ROLLED".into()),
                    (None, Some(c)) if c.supported => note("opens its stakes"),
                    (None, Some(c)) => refused_pill(c),
                    (None, None) => Status::Pill(Pill::Unavailable, waits(mode).into()),
                },
                StepId::Transfer => match &view.transfer {
                    Some(Transfer::Authorizing { giver, .. }) => {
                        Status::Note(format!("pending · {} decides", giver.name()), true)
                    }
                    Some(Transfer::Selecting { .. }) => Status::Note("open".into(), true),
                    None => note("opens the transfer"),
                },
                StepId::Remove if is_held => Status::Note("removal mode · on".into(), true),
                StepId::Remove => note("removal mode on the map"),
                StepId::EndTerror => match choice {
                    Some(c) if c.supported && mode == Mode::Transfer => {
                        note("withdraws the request")
                    }
                    Some(c) if c.supported => match c.preview.as_ref().and_then(|p| p.records) {
                        Some(record) => note(&format!("records {}", record.name())),
                        None => note("ends the Operation"),
                    },
                    _ if owed.is_some() => {
                        Status::Pill(Pill::NotYet, "NOT YET · SANTIAGO OWED".into())
                    }
                    Some(c) => refused_pill(c),
                    None => Status::Pill(Pill::Unavailable, waits(mode).into()),
                },
                StepId::BackToChoice => match choice {
                    Some(c) if c.supported && mode == Mode::Transfer => {
                        note("withdraws the request")
                    }
                    Some(c) if c.supported => note("until the first effect"),
                    Some(c) => refused_pill(c),
                    None if view.effected => {
                        Status::Pill(Pill::Unavailable, "NO LONGER OFFERED".into())
                    }
                    None => Status::Pill(Pill::Unavailable, waits(mode).into()),
                },
            };
            // Resource transfer and removal are offered whenever no step is open, so
            // their plates stay while they wait.
            let always = matches!(id, StepId::Transfer | StepId::Remove);
            let bold = choice.is_some_and(|c| c.supported) || is_held || always;
            let interactive = choice.is_some() || is_held;
            let dim = mode != Mode::Steps && !interactive;
            Step {
                id,
                action,
                label: id.name(view, action),
                status,
                bold,
                interactive,
                dim,
                held: is_held,
            }
        })
        .collect()
}

/// The space between an offered step's bold label and its note, in frame units, for the step
/// that lists `action`; negative when they overlap.
#[cfg(test)]
pub(super) fn label_to_note(view: &Observation, action: &str) -> Option<f32> {
    let step = steps(view).into_iter().find(|step| step.action == action)?;
    let Status::Note(note, _) = &step.status else {
        return None;
    };
    let width = |face, words: &str, size| {
        let naming = Naming::Names;
        let column = Column {
            size,
            width: acb::ROW_W,
            naming,
        };
        column.width_in(face, words, &[false; 4])
    };
    let label = width(super::lettering::Face::Bold, &step.label, acb::LABEL_SIZE);
    let note = width(super::lettering::Face::Regular, note, fig::NOTE_SIZE);
    Some(fig::NOTE[0] - note - fig::LABEL[0] - label)
}

/// A step row's rectangle in frame units, for the tag's active outline.
pub(super) fn row(view: &Observation, action: &str) -> Option<[f32; 4]> {
    StepId::of(action).map(|id| [acb::ROW_X, id.row().0 + shift(view), acb::ROW_W, acb::ROW_H])
}

/// The commit at the panel's foot during Terror: what it reads and does.
pub(super) struct Commit {
    pub label: String,
    pub action: Action,
    pub name: String,
    pub enabled: bool,
    pub plate: String,
}

/// What a disabled step's activation reports: its reason and in-task remedies.
pub(super) fn refusal(choice: &Choice) -> String {
    if choice.remedies.is_empty() {
        choice.explanation.clone()
    } else {
        format!(
            "{} In this task: {}.",
            choice.explanation,
            choice.remedies.join(" · ")
        )
    }
}

fn confirm(choice: &Choice, label: String, view: &Observation, ui: &Interface) -> Commit {
    if !ui.can_confirm(choice) {
        let (label, reason) = choice::held_confirmation(choice.owner);
        return disabled(label, reason);
    }
    Commit {
        label,
        action: Action::Commit(choice.owner, view.revision),
        name: choice.id.clone(),
        enabled: true,
        plate: "atlas-choice-commit.png".into(),
    }
}

fn disabled(label: impl Into<String>, reason: impl Into<String>) -> Commit {
    Commit {
        label: label.into(),
        action: Action::Unsupported(reason.into()),
        name: "execution-commit".into(),
        enabled: false,
        plate: "atlas-choice-commit-disabled.png".into(),
    }
}

/// The disabled commit for a pinned step the authority refuses: its name, and the
/// authority's reason and in-task remedies.
fn refused(id: StepId, choice: &Choice) -> Commit {
    let what = match id {
        StepId::Kidnap => "Kidnap",
        _ => id.label(),
    };
    disabled(format!("{what} is not available yet"), refusal(choice))
}

/// The commit for the open step, or for the pinned step when none is open.
pub(super) fn commit(view: &Observation, pinned: Option<&str>, ui: &Interface) -> Commit {
    let mode = mode(view);
    let fixed = |action: &str| {
        listed(view, action).map(|c| {
            if c.supported {
                confirm(c, c.label.clone(), view, ui)
            } else {
                disabled(format!("{} is not available yet", c.label), refusal(c))
            }
        })
    };
    let none = || {
        disabled(
            "Click a step to choose it",
            "Pin a step first: click it, or focus it with Tab and press Enter. Its preview stays open and this button commits it.",
        )
    };
    match mode {
        Mode::Kidnap => fixed("kidnap:roll").unwrap_or_else(none),
        Mode::Removal => fixed("done-removal").unwrap_or_else(none),
        Mode::Transfer => {
            // Only the steps that withdraw the request are steps while it is pending: End
            // Terror, and Back or the withdrawal that takes its row.
            if let Some((id, c)) = pinned
                .and_then(StepId::of)
                .filter(|id| matches!(id, StepId::EndTerror | StepId::BackToChoice))
                .and_then(|id| Some((id, listed(view, id.listed_action(view))?)))
            {
                return if c.supported {
                    confirm(c, c.label.clone(), view, ui)
                } else {
                    refused(id, c)
                };
            }
            match (listed(view, "reopen"), &view.transfer) {
                // TM-B's pending tab already carries the choice by its id, so this
                // commit is the component `execution-commit` and submits it by id.
                (Some(c), Some(Transfer::Authorizing { giver, .. })) if ui.can_confirm(c) => {
                    Commit {
                        label: format!("Open the request · {} decides", giver.name()),
                        action: Action::Submit(c.owner, view.revision, c.id.clone()),
                        name: "execution-commit".into(),
                        enabled: true,
                        plate: format!("atlas-transfer-primary-{}.png", giver.slug()),
                    }
                }
                _ => disabled(
                    "The Resource transfer is open",
                    "The transfer decides first: give, ask, authorize, decline, Wait or Cancel.",
                ),
            }
        }
        Mode::Steps => {
            let Some((id, c)) = pinned
                .and_then(StepId::of)
                .and_then(|id| Some((id, listed(view, id.action())?)))
            else {
                return none();
            };
            if !c.supported {
                return refused(id, c);
            }
            let words = match id {
                StepId::Kidnap => "Open Kidnap · nothing rolled yet".into(),
                StepId::Transfer => "Open the Resource transfer".into(),
                StepId::Remove => "Remove own pieces · removal mode".into(),
                StepId::EndTerror => match c.preview.as_ref().and_then(|p| p.records) {
                    Some(SequenceBox::OperationWithSpecialActivity) => {
                        "Finish Terror · Operation + Special Activity".into()
                    }
                    Some(record) => format!("Finish Terror · records {}", record.name()),
                    None => "Finish Terror".into(),
                },
                StepId::BackToChoice => id.label().into(),
            };
            confirm(c, words, view, ui)
        }
    }
}

/// Kidnap's Cancel above the commit while Kidnap is open.
fn cancel<'a>(view: &'a Observation, ui: &Interface) -> Option<&'a Choice> {
    (mode(view) == Mode::Kidnap)
        .then(|| listed(view, "kidnap:cancel"))
        .flatten()
        .filter(|c| ui.can_confirm(c))
}

/// The controls Tab moves through during Terror, in order: the steps that can be
/// pinned, Kidnap's Cancel, then the commit. Each with what Enter does.
/// While the strip stands in the commit's place (#206), its control instead of them.
pub(super) fn focusable(view: &Observation, ui: &Interface) -> Vec<(String, Action)> {
    let mut controls: Vec<(String, Action)> = steps(view)
        .into_iter()
        .filter(|s| s.interactive)
        .map(|s| (format!("step:{}", s.action), Action::Pin(s.action.into())))
        .collect();
    if super::seat_cards::strip(view, ui).is_some() {
        controls.extend(super::seat_cards::strip_focusable(view, ui));
        return controls;
    }
    if let Some(c) = cancel(view, ui) {
        controls.push((c.id.clone(), Action::Commit(c.owner, view.revision)));
    }
    let commit = commit(view, ui.choice.pinned.as_deref(), ui);
    controls.push((commit.name, commit.action));
    controls
}

/// Applies a dimmed step's opacity to a drawn plate or text.
fn fade(commands: &mut Commands, entity: Entity, color: Color, dim: bool, text: bool) {
    let color = if dim {
        color.with_alpha(fig::DIM)
    } else {
        color
    };
    if text {
        commands.entity(entity).insert(TextColor(color));
    } else {
        commands
            .entity(entity)
            .entry::<ImageNode>()
            .and_modify(move |mut image| image.color = color);
    }
}

/// Dims a drawn list part to a waiting step's opacity: its words, mark or rule.
fn dim(commands: &mut Commands, entity: Entity) {
    let faded = |color: Color| color.with_alpha(color.alpha() * fig::DIM);
    let mut entity = commands.entity(entity);
    entity
        .entry::<TextColor>()
        .and_modify(move |mut c| c.0 = faded(c.0));
    entity
        .entry::<ImageNode>()
        .and_modify(move |mut image| image.color = faded(image.color));
    entity
        .entry::<BackgroundColor>()
        .and_modify(move |mut c| c.0 = faded(c.0));
}

/// A text in frame units: content, left, top, width and size.
#[allow(clippy::too_many_arguments)]
fn words(
    commands: &mut Commands,
    art: &Art,
    content: impl Into<Prose>,
    at: [f32; 4],
    ink: Color,
    bold: bool,
    spacing: f32,
    s: f32,
    o: Vec2,
    z: i32,
) -> Entity {
    let [x, y, w, size] = at;
    let entity = text(
        commands,
        art,
        content,
        rx(x),
        ry(y),
        rs(w),
        rs(size),
        s,
        o,
        z,
    );
    commands.entity(entity).insert(TextColor(ink));
    style(
        commands,
        entity,
        art,
        bold,
        rs(size) * s,
        rs(spacing) * s,
        None,
    );
    entity
}

/// A plate drawn behind a node's content, over the node's whole box: the node hugs
/// its words, and the plate is nine-sliced so its corners keep their reference size
/// (`corner` reference pixels; the exports are 3x) and its dashes their length. A
/// pill's corner stops just short of half its height (9 of 20 reference pixels), so
/// its straight middle rows exist in the source and its ends stay whole.
pub(super) fn backdrop(art: &Art, key: &str, corner: f32, s: f32) -> impl Bundle {
    (
        ImageNode::new(art.images[key].clone()).with_mode(NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(corner * 3.),
            max_corner_scale: s / 3.,
            sides_scale_mode: SliceScaleMode::Tile { stretch_value: 1. },
            center_scale_mode: SliceScaleMode::Tile { stretch_value: 1. },
        })),
        Node {
            position_type: PositionType::Absolute,
            left: px(0.),
            top: px(0.),
            right: px(0.),
            bottom: px(0.),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// A pill hugging its words, its right edge at `right` (frame units): the plate is
/// nine-sliced so its rounded ends keep their reference size.
#[allow(clippy::too_many_arguments)]
fn pill(
    commands: &mut Commands,
    art: &Art,
    kind: Pill,
    content: &str,
    [right, top]: [f32; 2],
    name: &str,
    dim: bool,
    s: f32,
    o: Vec2,
) {
    let alpha = if dim { fig::DIM } else { 1. };
    // A zero-width anchor at the right edge: the pill overflows to its left.
    let anchor = commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + rx(right) * s),
                top: px(o.y + ry(top) * s),
                width: px(0.),
                height: px(rs(acb::PILL_H) * s),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            GlobalZIndex(5),
            Pickable::IGNORE,
        ))
        .id();
    let plate = commands
        .spawn((
            Node {
                height: px(rs(acb::PILL_H) * s),
                padding: UiRect::horizontal(px(rs(fig::PILL_PAD) * s)),
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
            Part(name.into()),
            Pickable::IGNORE,
        ))
        .id();
    let backdrop = commands.spawn(backdrop(art, kind.plate(), 9., s)).id();
    fade(commands, backdrop, Color::WHITE, dim, false);
    commands.entity(plate).add_child(backdrop);
    let label = commands
        .spawn((
            Text::new(content),
            emblems::Plain(content.into()),
            TextFont {
                font: art.bold.clone().into(),
                font_size: (rs(acb::PILL_SIZE) * s).into(),
                ..default()
            },
            TextColor(kind.ink().with_alpha(alpha)),
            LetterSpacing::Px(rs(acb::PILL_SPACING) * s),
            Part(format!("{name}-label")),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plate).add_child(label);
    commands.entity(anchor).add_child(plate);
}

/// The panel's header: the acting faction's emblem, heading and two subtitle lines.
fn header(
    commands: &mut Commands,
    art: &Art,
    faction: Faction,
    heading: &str,
    subtitle: &str,
    s: f32,
    o: Vec2,
) {
    let [x, y, w, h] = acb::EMBLEM;
    let emblem = picture(
        commands,
        art,
        &emblems::image(faction),
        rect(x, y, w, h),
        s,
        o,
        3,
    );
    commands
        .entity(emblem)
        .insert(Part("execution-heading-emblem".into()));
    let [x, y, w] = fig::HEADING;
    let title = words(
        commands,
        art,
        Prose::named(heading),
        [x, y, w, acb::HEADING_SIZE],
        INK,
        false,
        0.,
        s,
        o,
        5,
    );
    commands
        .entity(title)
        .insert(Part("execution-heading".into()));
    let [x, y, w] = acb::SUBTITLE;
    let sub = words(
        commands,
        art,
        Prose::named(subtitle),
        [x, y, w, acb::SUBTITLE_SIZE],
        QUIET,
        false,
        0.,
        s,
        o,
        5,
    );
    style(
        commands,
        sub,
        art,
        false,
        0.,
        0.,
        Some(rs(acb::SUBTITLE_LINE) * s),
    );
    commands
        .entity(sub)
        .insert(Part("execution-subtitle".into()));
}

/// Whether the operation panel draws the decision panel (AC-B), whose plate grows with
/// its rows, rather than the execution or ended panel.
pub(super) fn decision_panel(view: &Observation) -> bool {
    !view.card_complete()
        && (!(view.action == ActionChoice::Terror && !view.finished) || view.event_pending)
}

/// The operation panel: AC-B at the action choice, EX-A during Terror, and the ended
/// panel once the Operation is recorded. `offset` is the right-anchored letterbox
/// offset, so wide windows keep the panel at the right edge.
pub(super) fn panel(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    s: f32,
    o: Vec2,
) {
    let decision = decision_panel(view);
    // The plate grows with the decision panel's rows or the ended panel's lines.
    let [x, y, w, h] = PANEL;
    let growth = if decision {
        choice::panel_growth(view, ui)
    } else {
        ended_growth(view, ui)
    };
    let plate = [x, y, w, h + growth];
    picture(commands, art, "atlas-panel.png", plate, s, o, 2);
    if decision {
        return choice::panel(commands, art, view, ui, s, o);
    }
    if view.card_complete() || view.finished {
        return ended(commands, art, view, ui, growth, s, o);
    }
    match view.action {
        // An open action choice is `decision` above; the arm keeps the match whole.
        ActionChoice::Open => choice::panel(commands, art, view, ui, s, o),
        ActionChoice::Terror => terror(commands, art, view, ui, s, o),
        ActionChoice::Pass => ended(commands, art, view, ui, growth, s, o),
    }
}

/// The EX-A panel while 26July executes Terror.
fn terror(commands: &mut Commands, art: &Art, view: &Observation, ui: &Interface, s: f32, o: Vec2) {
    choice::ribbon(commands, art, s, o);
    let m26 = view.resources[Faction::M26.index()];
    let mode = mode(view);
    // While an agent's faction decides, the panel is inert (#206): no plates but the
    // human's own steps', and the strip in the commit's place.
    let agent = super::seat_cards::deciding(view, ui);
    let reads = if agent.is_some() {
        ""
    } else {
        " · hover a step for its preview, click to pin it"
    };
    let (heading, subtitle) = match mode {
        Mode::Kidnap => (
            "26July · Kidnap opened".to_owned(),
            "Kidnap (Special Activity, R 4.1, 4.3.3). Nothing is rolled yet.\nRoll or Cancel first; the other steps wait".to_owned(),
        ),
        Mode::Removal => (
            "26July · Voluntary removal".to_owned(),
            format!(
                "Resource transfers open: 26July is executing Terror (R 1.5.1)\n26July has {} · removal mode stays on until Done",
                resources(m26)
            ),
        ),
        Mode::Steps | Mode::Transfer => (
            "26July · executing Terror".to_owned(),
            format!(
                "Resource transfers open: 26July is executing Terror (R 1.5.1)\n26July has {}{reads}",
                resources(m26)
            ),
        ),
    };
    header(commands, art, Faction::M26, &heading, &subtitle, s, o);
    let steps = steps(view);
    let pinned = ui.choice.pinned.as_deref();
    let column = column(view);
    let shift = shift(view);
    for (i, (name, caps, top)) in fig::SECTIONS.iter().enumerate() {
        // The first section's label heads its column; the others follow the rows.
        let top = if i == 0 { *top } else { top + shift };
        let dim = steps
            .iter()
            .filter(|step| step.id.row().1 == i)
            .all(|step| step.dim);
        let label = words(
            commands,
            art,
            Prose::named(*caps),
            [acb::ROW_X, top, acb::ROW_W, acb::CAPS_SIZE],
            QUIET,
            true,
            acb::CAPS_SPACING,
            s,
            o,
            5,
        );
        fade(commands, label, QUIET, dim, true);
        commands.entity(label).insert(Part((*name).into()));
    }
    // The first section's column: the map line in a note's quiet type, then the DONE
    // list in 26July's colour. It waits with the other steps while removal mode or a
    // transfer holds the panel.
    let wait = lines_wait(mode);
    let [_, map_size, _] = fig::MAP_LINE;
    for line in &column.lines {
        let content = if agent.is_some() {
            MAP_LINE_READING.to_owned()
        } else {
            line.words.clone()
        };
        let drawn = words(
            commands,
            art,
            Prose::named(content),
            [acb::ROW_X, line.top, acb::ROW_W, map_size],
            QUIET,
            false,
            0.,
            s,
            o,
            5,
        );
        fade(commands, drawn, QUIET, wait, true);
        commands
            .entity(drawn)
            .insert((line.kind, Part(line.name.clone())));
    }
    for list in &column.lists {
        for drawn in choice::draw_list(commands, art, list, Faction::M26, s, o) {
            if wait {
                dim(commands, drawn);
            }
        }
    }
    for step in &steps {
        let top = step.id.row().0 + shift;
        let name = format!("step:{}", step.action);
        let choice = listed(view, step.action).filter(|c| c.supported);
        let offered = choice.map_or(step.bold && agent.is_none(), |c| ui.can_confirm(c));
        let seat_note = choice
            .filter(|c| !offered && c.owner != view.owner)
            .map(|c| Status::Note(format!("{}'s seat", c.owner.name()), false));
        let area = rect(acb::ROW_X, top, acb::ROW_W, acb::ROW_H);
        // The open step is outlined; an offered step has the paper plate; the others
        // only their words.
        let node = if step.held {
            picture(commands, art, "atlas-choice-row-active.png", area, s, o, 4)
        } else if offered {
            let plate = picture(commands, art, "atlas-choice-row.png", area, s, o, 3);
            fade(commands, plate, Color::WHITE, step.dim, false);
            plate
        } else {
            commands
                .spawn((
                    UiRoot,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(o.x + area[0] * s),
                        top: px(o.y + area[1] * s),
                        width: px(area[2] * s),
                        height: px(area[3] * s),
                        ..default()
                    },
                    GlobalZIndex(3),
                    Pickable::IGNORE,
                ))
                .id()
        };
        commands.entity(node).insert(Part(name.clone()));
        if step.interactive {
            commands
                .entity(node)
                .remove::<Pickable>()
                .insert(Control {
                    name: name.clone(),
                    choice: false,
                    action: Action::Pin(step.action.into()),
                })
                .observe(super::click);
        }
        let kidnap = step.id == StepId::Kidnap;
        let (lx, ly, size) = match (kidnap, offered) {
            (true, b) => (
                fig::SA_LABEL_X[usize::from(b)],
                if b {
                    fig::LABEL[1]
                } else {
                    fig::QUIET_LABEL[1]
                },
                if b { acb::LABEL_SIZE } else { acb::QUIET_SIZE },
            ),
            (false, true) => (fig::LABEL[0], fig::LABEL[1], acb::LABEL_SIZE),
            (false, false) => (fig::QUIET_LABEL[0], fig::QUIET_LABEL[1], acb::QUIET_SIZE),
        };
        if kidnap {
            let [cx, cy, cw, ch] = fig::CONNECTOR;
            let line = picture(
                commands,
                art,
                "atlas-briefing-rule.png",
                rect(acb::ROW_X + cx, top + cy, cw, ch),
                s,
                o,
                5,
            );
            fade(commands, line, Color::WHITE, step.dim, false);
            commands
                .entity(line)
                .insert(Part(format!("{name}-connector")));
        }
        let ink = if step.bold { INK } else { QUIET };
        let label = words(
            commands,
            art,
            Prose::named(&step.label),
            [acb::ROW_X + lx, top + ly, acb::ROW_W - lx, size],
            ink,
            offered,
            0.,
            s,
            o,
            5,
        );
        fade(commands, label, ink, step.dim, true);
        commands.entity(label).insert(Part(format!("{name}-label")));
        match seat_note.as_ref().unwrap_or(&step.status) {
            Status::Pill(kind, content) => {
                let active = step.held || pinned == Some(step.action);
                let right = acb::ROW_X
                    + if active {
                        fig::PILL_RIGHT_ACTIVE
                    } else {
                        fig::PILL_RIGHT
                    };
                pill(
                    commands,
                    art,
                    *kind,
                    content,
                    [right, top + acb::PILL_TOP],
                    &format!("{name}-pill"),
                    step.dim,
                    s,
                    o,
                );
            }
            Status::Note(content, red) => {
                let ink = if *red { PRIMARY } else { QUIET };
                let note = text(
                    commands,
                    art,
                    content.clone(),
                    rx(acb::ROW_X),
                    ry(top + fig::NOTE[1]),
                    rs(fig::NOTE[0]),
                    rs(fig::NOTE_SIZE),
                    s,
                    o,
                    5,
                );
                commands
                    .entity(note)
                    .insert(TextLayout::justify(Justify::Right));
                fade(commands, note, ink, step.dim, true);
                commands.entity(note).insert(Part(format!("{name}-note")));
            }
        }
    }
    if let Some(strip) = super::seat_cards::strip(view, ui) {
        let hint = strip_hint(view, ui, strip.0);
        return super::seat_cards::panel_strip(commands, art, strip, Some(&hint), 0., s, o);
    }
    if let Some(c) = cancel(view, ui) {
        let [x, y, w, h] = fig::CANCEL;
        let plate = commands
            .spawn((
                UiRoot,
                ImageNode::new(art.images["atlas-popover-cancel.png"].clone()).with_mode(
                    NodeImageMode::Sliced(TextureSlicer {
                        border: BorderRect::all(18.),
                        max_corner_scale: s / 3.,
                        ..default()
                    }),
                ),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + rx(x) * s),
                    top: px(o.y + ry(y) * s),
                    width: px(rs(w) * s),
                    height: px(rs(h) * s),
                    ..default()
                },
                GlobalZIndex(3),
                Control {
                    name: c.id.clone(),
                    choice: true,
                    action: Action::Commit(c.owner, view.revision),
                },
                Part("execution-cancel".into()),
            ))
            .observe(super::click)
            .id();
        let _ = plate;
        let label = words(
            commands,
            art,
            c.label.clone(),
            [x, y + fig::CANCEL_TOP, w, fig::CANCEL_SIZE],
            INK,
            false,
            0.,
            s,
            o,
            5,
        );
        commands.entity(label).insert((
            TextLayout::justify(Justify::Center),
            Part("execution-cancel-label".into()),
        ));
    }
    let commit = commit(view, pinned, ui);
    // 26July keeps its name on the red commit (#60's rule, accepted in #68); a giver's
    // colour keeps its name too, so its emblem does not vanish on its own colour.
    let content = if commit.plate.starts_with("atlas-transfer-primary-") {
        Prose::named(commit.label.clone())
    } else {
        Prose::from(commit.label.clone()).on_red()
    };
    choice::primary_with(
        commands,
        art,
        Control {
            name: commit.name,
            // A commit named apart from its choice (`Submit`) is a component.
            choice: commit.enabled && matches!(commit.action, Action::Commit(..)),
            action: commit.action,
        },
        content,
        commit.enabled,
        &commit.plate,
        "execution-commit",
        0.,
        s,
        o,
    );
}

/// The steps that withdraw 26July's pending request now, to be pinned. The authority always
/// offers the asker one withdrawal (#757). Finish Terror is another once it is supported; until
/// then its own row and tag say what it waits for.
fn withdrawing_steps(view: &Observation) -> String {
    let back = StepId::BackToChoice;
    let mut steps = vec![match back.listed_action(view) {
        WITHDRAW => "Withdraw request",
        _ => back.label(),
    }];
    let end = StepId::EndTerror;
    if listed(view, end.action()).is_some_and(|c| c.supported) {
        steps.push(end.label());
    }
    steps.join(" or ")
}

/// The line above the strip during Terror: 26July's withdrawal while another giver
/// answers is the human's own, if they play 26July.
fn strip_hint(view: &Observation, ui: &Interface, faction: Faction) -> String {
    if view.owner != Faction::M26 && ui.plays(Faction::M26) {
        format!(
            "Only {} can answer. Pin {}.",
            faction.name(),
            withdrawing_steps(view)
        )
    } else {
        super::seat_cards::hint(faction)
    }
}

fn event_heading(faction: Faction) -> String {
    format!("EVENT FOR {}", faction.name().to_uppercase())
}

/// An ended panel in D · Ruled headings (spec #353, #365): the heading and subtitle,
/// which the interface words, the faction whose action ended (its emblem and the DONE
/// rule's colour), and the column at the steps' place: DONE with what the action
/// committed, then the rule notes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ended {
    pub heading: String,
    pub subtitle: String,
    pub faction: Faction,
    pub column: choice::PanelText,
}

impl Ended {
    /// A panel whose DONE list holds `done` and whose rule notes are `notes`, each
    /// `(part name, words)`. The list stands where the steps start.
    fn new(
        heading: impl Into<String>,
        subtitle: impl Into<String>,
        faction: Faction,
        done: impl IntoIterator<Item = (String, ResultItem)>,
        notes: Vec<(String, String)>,
    ) -> Self {
        let mut column = choice::PanelText::uninstructed();
        column.done(done);
        column.notes_in(ENDED_NOTE, notes);
        Self {
            heading: heading.into(),
            subtitle: subtitle.into(),
            faction,
            column,
        }
    }
}

/// An ended panel's rule note, in the decision panel's note type across the rows'
/// width and broken where its drawn line is full. It is running text: every faction
/// name draws as its emblem, as the ended panel's values did before D.
const ENDED_NOTE: Italic = Italic(Column {
    size: acb::NOTE[0],
    width: acb::ROW_W,
    naming: Naming::Emblems,
});

/// A rule note of an ended panel, as `(part name, words)`.
fn note(slug: &str, words: impl Into<String>) -> (String, String) {
    (format!("ended-note:{slug}"), words.into())
}

fn paid_rally_ended(
    view: &Observation,
    rally: &crate::PaidRallyView,
    card: Option<u8>,
    next_card: [crate::CardEndEligibility; 4],
    record: Option<SequenceBox>,
    subtitle: impl Into<String>,
    extra_notes: impl IntoIterator<Item = (String, String)>,
) -> Ended {
    let faction = rally.faction;
    let done = choice::rally_done(view, rally)
        .into_iter()
        .chain(record.map(|record| ("box-record".to_owned(), record.recorded())))
        .chain(super::eligibility::done(card, next_card));
    let mut notes = vec![];
    // A paid space whose Rally moved nothing (OPS-4 resume, item 7).
    for step in &rally.resolutions {
        if let Some(words) = step.paid_note(space_name(view, &step.space), faction) {
            notes.push(note(&format!("rally-none:{}", step.space), words));
        }
    }
    notes.push(note(
        "left",
        format!(
            "{} has {} left.",
            faction.name(),
            resources(view.resources[faction.index()])
        ),
    ));
    notes.extend(extra_notes);
    Ended::new(
        format!(
            "{} · {} finished",
            faction.name(),
            choice::operation_heading(view, faction, "Rally")
        ),
        subtitle,
        faction,
        done,
        notes,
    )
}

/// What `action`, the 1st Eligible's, was, as a record of an earlier action (#359's
/// Exception 1): "26July executed Terror with Kidnap (R 2.3.4)." or "26July executed the
/// shaded Event (R 2.3.4)."
fn earlier_action_words(action: crate::CardAction) -> String {
    let what = action.kind.operation_label().unwrap_or_else(|| {
        let text = match action.kind {
            crate::CardActionKind::Event(Some(crate::EventText::Shaded)) => "shaded ",
            crate::CardActionKind::Event(Some(crate::EventText::Unshaded)) => "unshaded ",
            _ => "",
        };
        format!("the {text}Event")
    });
    format!("{} executed {what} (R 2.3.4).", action.faction.name())
}

/// The subtitle of every panel that ends a card: the card in preview, or
/// that the game has ended with this one.
fn card_complete(view: &Observation) -> String {
    let card = view.current_card;
    match view.preview_card {
        Some(next) => format!(
            "Card {card} complete · Eligibility adjusted (R 2.3.7)\nCard {next} remains the preview"
        ),
        None => format!(
            "Card {card} complete · The game has ended\nNo card is left to play. This build names no winner."
        ),
    }
}

/// The Resources that recording `faction`'s own action moved, as DONE items. Another faction's
/// are a record of an earlier action (#359, Exception 1).
fn recorded_resources(
    view: &Observation,
    faction: Faction,
) -> impl Iterator<Item = (String, ResultItem)> + '_ {
    let own = move |recorded: &&crate::ResourceChange| recorded.faction == faction;
    view.recorded_resources.iter().filter(own).map(|recorded| {
        (
            format!("resources-record:{}", recorded.faction.slug()),
            recorded.item(),
        )
    })
}

/// Why `faction`'s Pass gained nothing, where it did not.
fn pass_at_the_cap(view: &Observation, faction: Faction) -> Option<(String, String)> {
    let mut recorded = view.recorded_resources.iter();
    recorded
        .any(|recorded| recorded.faction == faction && recorded.from == recorded.to)
        .then(|| {
            note(
                "resource-cap",
                format!(
                    "{} is at the 49-Resource cap, so Pass adds 0 Resources (R 1.8).",
                    faction.name()
                ),
            )
        })
}

/// The panel of a card that `last` settled, whichever faction, role and action that is:
/// what the action did, the box it was recorded in and the Eligibility it left, then the 1st
/// Eligible's action before it as a rule note.
fn settled_by(
    view: &Observation,
    last: crate::CardAction,
    results: [crate::CardEndEligibility; 4],
) -> Ended {
    let e = &view.eligibility;
    let card = view.preview_card;
    let faction = last.faction;
    let name = faction.name();
    let first = e.card_actions.iter().find(|action| !action.kind.is_pass());
    let mut notes = vec![];
    notes.extend(pass_at_the_cap(view, faction));
    match first {
        Some(first) if first.faction != faction => {
            notes.push(note("earlier-action", earlier_action_words(*first)));
        }
        Some(_) => {}
        None => {
            let passes = match e.card_actions.len() {
                1 => "one Pass",
                2 => "two Passes",
                3 => "three Passes",
                _ => "four Passes",
            };
            let eligible = view.cards.preview.as_ref().map_or(String::new(), |next| {
                format!("; all four factions are Eligible for {}", next.title)
            });
            notes.push(note(
                "no-event",
                format!(
                    "Card {} settled without an Event after {passes}{eligible}.",
                    view.current_card
                ),
            ));
        }
    }
    let record = e.recorded_box(faction);
    if let Some(rally) = view.paid_rally.as_ref()
        && last.kind.operation() == Some(crate::Operation::Rally)
    {
        let complete = card_complete(view);
        return paid_rally_ended(view, rally, card, results, record, complete, notes);
    }
    let left = || {
        note(
            "left",
            format!(
                "{name} has {} left.",
                resources(view.resources[faction.index()])
            ),
        )
    };
    let (heading, effects) = match (last.kind, last.kind.operation()) {
        (crate::CardActionKind::Event(_), _) => {
            let (effects, said) = event_effects(view);
            notes.splice(0..0, said);
            (format!("{name} · Event complete"), effects)
        }
        (_, Some(crate::Operation::Construct)) => {
            notes.insert(0, left());
            (
                format!("{name} · {}", e.construct_name()),
                choice::construct_done(view).collect(),
            )
        }
        (_, Some(crate::Operation::Terror)) if faction == Faction::M26 => {
            (format!("{name} · Terror ended"), done(view).collect())
        }
        (_, Some(_)) => (
            format!(
                "{name} · {} ended",
                last.kind.operation_label().unwrap_or_default()
            ),
            if faction == Faction::Government {
                choice::finished_operation_done(view)
            } else {
                choice::committed_done(view)
            },
        ),
        (_, None) => (format!("{name} · passed"), vec![]),
    };
    let standings = view.recorded_standings.iter();
    // The standing that a Pass changed through its Resources, as its ON COMMIT list said.
    let standings = standings
        .filter(|s| last.kind.is_pass() && s.faction == faction)
        .map(|s| (format!("standing-record:{}", s.faction.slug()), s.item()));
    let restriction = e
        .event_restriction
        .filter(|_| matches!(last.kind, crate::CardActionKind::Event(_)))
        .map(|restriction| {
            (
                "restriction-record".to_owned(),
                restriction.item(view.current_card),
            )
        });
    Ended::new(
        heading,
        card_complete(view),
        faction,
        effects
            .into_iter()
            .chain(recorded_resources(view, faction))
            .chain(standings)
            .chain(record.map(|record| ("box-record".to_owned(), record.recorded())))
            .chain(super::eligibility::done(card, results))
            .chain(restriction),
        notes,
    )
}

/// The DONE items `lines`, each a part of its own.
fn named(part: &str, lines: Vec<ResultItem>) -> choice::Results {
    let parts = (1..).map(|n| format!("{part}:{n}"));
    parts.zip(lines).collect()
}

/// What the resolved Event did, as DONE items, and its rule notes.
fn event_effects(view: &Observation) -> (choice::Results, choice::Named) {
    let mut notes = vec![];
    if let Some(manifesto) = &view.manifesto {
        return choice::manifesto_outcomes(view, manifesto);
    }
    if let Some(removal) = view
        .the_twelve
        .as_ref()
        .and_then(|event| event.removal.as_ref())
    {
        if removal.space.is_none() {
            notes.push(note(
                "twelve-none",
                "No Guerrilla was on the map, so the Event removed none (R 5.1.3).",
            ));
        }
        return (named("twelve-record", removal.items(&view.spaces)), notes);
    }
    if let Some(shift) = view.fangio.as_ref().and_then(|event| event.shift.as_ref()) {
        if shift.from == shift.to {
            notes.push(note(
                "fangio-none",
                format!(
                    "{} was already at Active Opposition, so the Event shifted nothing (R 1.6.1, 5.1.3).",
                    space_name(view, &shift.space)
                ),
            ));
        }
        return (named("fangio-record", shift.items(&view.spaces)), notes);
    }
    if let Some(event) = &view.fangio_shaded {
        if event.record.is_empty() {
            notes.push(note(
                "fangio-none",
                "No Casino space could open a closed Casino or take Available Cash (R 5.1.3).",
            ));
        }
        return (named("fangio-record", event.record.clone()), notes);
    }
    let effects = match view.event.as_ref().and_then(crate::EventProgress::outcome) {
        None => vec![],
        Some(crate::EventOutcome::Shaded { flips }) => {
            if flips.is_empty() {
                notes.push(note(
                    "activations",
                    "No Underground 26July Guerrillas remain.",
                ));
            }
            flips
                .iter()
                .enumerate()
                .map(|(i, flip)| {
                    (
                        format!("shaded-activation:{}", i + 1),
                        flip.item(space_name(view, &flip.space)),
                    )
                })
                .collect()
        }
        Some(crate::EventOutcome::Unshaded(rally)) => {
            notes.push(note(
                "free-rally",
                format!(
                    "{}'s free Rally costs 0 Resources and adds no eligibility penalty (R 5.5).",
                    rally.beneficiary.name()
                ),
            ));
            if rally.resolutions.is_empty() {
                notes.push(note(
                    "no-rally",
                    "No qualifying Base spaces. No Rally effect (R 5.1.3).",
                ));
            }
            // A space where the free Rally changed nothing is a rule note (W3).
            for step in &rally.resolutions {
                if let Some(words) =
                    step.free_note(space_name(view, &step.space), rally.beneficiary)
                {
                    notes.push(note(&format!("rally-none:{}", step.space), words));
                }
            }
            rally
                .resolutions
                .iter()
                .filter_map(|step| {
                    Some((
                        format!("rally-record:{}", step.space),
                        step.free_done(space_name(view, &step.space), rally.beneficiary)?,
                    ))
                })
                .collect()
        }
    };
    (effects, notes)
}

/// The ended panel: what the action committed under DONE, in the rules authority's
/// words (spec #353, #365), in the order it happened: each paid space or step, the
/// Resources the recording moved, the box recorded, then Eligibility for the next card
/// and any Event restriction. Status lines ("N left") and rule sentences follow as rule
/// notes. `None` while a faction still has a decision on the card.
pub(super) fn ending(view: &Observation) -> Option<Ended> {
    let e = &view.eligibility;
    let (&last, results) = (e.card_actions.last()?, e.next_card?);
    Some(settled_by(view, last, results))
}

/// The ended panel as drawn: a DONE list too long for the panel to end above the seat cards
/// shows one page (#822).
pub(super) fn ended_shown(view: &Observation, ui: &Interface) -> Option<Ended> {
    let mut ended = ending(view)?;
    let lowest = choice::lowest_last(beneath_ended(view, ui), super::pages::SEAT_CARDS);
    ended.column = ended.column.paged(lowest, ui.choice.done);
    Some(ended)
}

/// The authored top and bottom of what stands beneath the ended panel's lines, in reference px:
/// the card's advance or the inert strip.
fn beneath_ended(view: &Observation, ui: &Interface) -> (f32, f32) {
    if super::seat_cards::strip(view, ui).is_some() {
        (
            super::seat_cards::strip_top(),
            super::seat_cards::strip_bottom(),
        )
    } else {
        let [_, top, _, height] = acb::COMMIT;
        (ry(top), ry(top + height))
    }
}

/// How far the ended panel grows below its authored foot, in reference px, so that a long
/// list stays above what is drawn beneath it, the card's advance or the inert strip, as the
/// decision panel's rows do ([`choice::panel_growth`]; the owner's choice for #813,
/// 2026-12-27). A panel whose lines fit does not grow, nor does 26July's open Terror, which
/// is no ended panel.
fn ended_growth(view: &Observation, ui: &Interface) -> f32 {
    let Some(last) = ended_shown(view, ui).and_then(|ended| ended.column.bottom) else {
        return 0.;
    };
    choice::growth_past(last, beneath_ended(view, ui).0)
}

/// Where the ended panel ends, in reference px from the window's top, or None where the
/// decision panel stands.
#[cfg(test)]
pub(super) fn ended_bottom(view: &Observation, ui: &Interface) -> Option<f32> {
    ended_shown(view, ui)?;
    let [_, top, _, height] = super::PANEL;
    Some((top + height).max(beneath_ended(view, ui).1) + ended_growth(view, ui))
}

/// The ended panel: the header, then the column of D's lists, the seat strip and the
/// card's advance, which stand lower by `growth` ([`ended_growth`]).
fn ended(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    ui: &Interface,
    growth: f32,
    s: f32,
    o: Vec2,
) {
    let Some(ended) = ended_shown(view, ui) else {
        return;
    };
    header(
        commands,
        art,
        ended.faction,
        &ended.heading,
        &ended.subtitle,
        s,
        o,
    );
    // The rule notes in grey italic, as the decision panel draws them, each broken
    // where its drawn line is full, so Bevy decides no break.
    let [size, height] = acb::NOTE;
    for line in &ended.column.lines {
        let place = [rx(acb::ROW_X), ry(line.top), rs(acb::ROW_W), rs(size)];
        let words = styled(
            commands,
            art,
            // Running text: every faction name is its emblem, as the ended panel
            // drew its values before D (`ENDED_NOTE`).
            line.words.clone(),
            &art.italic,
            QUIET,
            place,
            s,
            o,
            5,
        );
        commands.entity(words).insert((
            TextColor(QUIET),
            line.kind,
            TextLayout::no_wrap(),
            Part(line.name.clone()),
        ));
        style(commands, words, art, false, 0., 0., Some(rs(height) * s));
    }
    for list in &ended.column.lists {
        choice::draw_list(commands, art, list, ended.faction, s, o);
    }
    if let Some(strip) = super::seat_cards::strip(view, ui) {
        super::seat_cards::panel_strip(commands, art, strip, None, growth, s, o);
    }
    if let Some(advance) = view
        .choices
        .iter()
        .find(|choice| choice.action() == "advance-card")
    {
        choice::primary(
            commands,
            art,
            Control {
                name: advance.id.clone(),
                choice: true,
                action: Action::Decision(advance.owner, view.revision),
            },
            &advance.label,
            true,
            "advance-card",
            growth * acb::SCALE,
            s,
            o,
        );
    } else if view.ended {
        // In the advance's place, as the panel of a decision this build stops at says so.
        choice::primary(
            commands,
            art,
            Control {
                name: "choice-commit".into(),
                choice: false,
                action: Action::Unsupported(
                    "No card is left to play. This build names no winner.".into(),
                ),
            },
            "The game has ended",
            false,
            "choice-commit",
            growth * acb::SCALE,
            s,
            o,
        );
    }
}

/// A choice's explanation without the rule it opens with, which the tag's title cites.
fn reason(choice: &Choice) -> String {
    choice.words()
}

/// A previewed choice's entries in D · Ruled headings (spec #353): the commit's ON
/// COMMIT list ([`OnCommit`]), then the rule notes under their labels:
/// the Kidnap stakes' context, the next decision, what becomes unavailable and the
/// authority's notes. Notes that cite a rule's procedure become the tag's rules line.
/// The card 17 Event briefings use it too (`briefing.rs`).
pub(super) fn previewed(
    view: &Observation,
    choice: &Choice,
    preview: &Preview,
) -> (Vec<Entry>, Vec<String>) {
    let mut entries: Vec<Entry> = briefing::on_commit(OnCommit::of(choice))
        .into_iter()
        .collect();
    let mut rules = vec![];
    if let Some(stakes) = &preview.kidnap {
        entries.push(entry(
            "TARGET",
            format!(
                "{} in {}, which has {}",
                stakes.target.name(),
                space_name(view, &stakes.space),
                resources(stakes.government)
            ),
        ));
        // Opening commits nothing: what the roll could take is its context. The roll
        // lists its proceeds among its own items.
        if preview.on_commit.is_empty() {
            entries.push(entry(
                "POSSIBLE PROCEEDS",
                format!("{} · guaranteed minimum {}", stakes.range(), stakes.minimum),
            ));
        }
    }
    if let Some(next) = &preview.next {
        entries.push(entry(
            "NEXT",
            format!(
                "{}, {}, may: {}",
                next.faction.name(),
                next.role,
                next.options.join(" · ")
            ),
        ));
    }
    // Kidnap's notes already say what its roll makes unavailable.
    if preview.kidnap.is_none() && !preview.unavailable.is_empty() {
        entries.push(entry(
            "THEN UNAVAILABLE",
            preview
                .unavailable
                .iter()
                .map(|u| u.label.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
        ));
    }
    // Each note is placed by the kind the authority gave it (#508).
    for note in &preview.notes {
        let label = match note.kind {
            NoteKind::Rule | NoteKind::Procedure | NoteKind::CarriedCash => {
                rules.push(note.text.clone());
                continue;
            }
            NoteKind::NoEvent => "NO EVENT",
            NoteKind::Event => {
                let faction = preview
                    .next
                    .as_ref()
                    .map(|n| n.faction)
                    .or(view.eligibility.second)
                    .expect("card 17 has a 2nd Eligible faction");
                entries.push(entry(event_heading(faction), note.text.clone()));
                continue;
            }
            NoteKind::OwesTerror => "OWES SANTIAGO'S TERROR",
            NoteKind::PendingRequest => "PENDING REQUEST",
        };
        entries.push(entry(label, note.text.clone()));
    }
    (entries, rules)
}

/// A step's tag: the rules authority's preview of the step, or its explanation and
/// in-task remedies when it cannot be taken now. An open step's tag says what the
/// open step does and how it ends. An agent's giver has no Open in the top band (#206).
pub(super) fn tag(view: &Observation, ui: &Interface, action: &str) -> Option<Briefing> {
    if view.finished || view.action != ActionChoice::Terror {
        return None;
    }
    let id = StepId::of(action)?;
    let mode = mode(view);
    let held = held(view) == Some(action);
    let title = id.name(view, action);
    // The tag cites the rule of its step's choice, or while the step is open, the
    // rule of the choices it holds (#508).
    let rule = listed(view, action)
        .or_else(|| match (mode, held) {
            (Mode::Kidnap, true) => listed(view, "kidnap:roll"),
            (Mode::Removal, true) => listed(view, "done-removal"),
            (Mode::Transfer, true) => listed(view, "back").or_else(|| listed(view, "decline")),
            _ => None,
        })?
        .rule;
    let briefing = |title: String, entries: Vec<Entry>, rules: String| Briefing {
        option: action.into(),
        title,
        rule,
        entries,
        rules,
    };
    match (mode, held) {
        (Mode::Kidnap, true) => {
            let roll = listed(view, "kidnap:roll")?;
            let Some(preview) = &roll.preview else {
                return Some(briefing(
                    "Kidnap · Santiago de Cuba".into(),
                    vec![entry("NOT YET", reason(roll))],
                    String::new(),
                ));
            };
            let (entries, rules) = previewed(view, roll, preview);
            return Some(briefing(
                "Kidnap · Santiago de Cuba".into(),
                entries,
                rules.join(" "),
            ));
        }
        (Mode::Removal, true) => {
            let mut entries = vec![entry(
                "ON THE MAP",
                "Look for corners around removable 26July pieces. Click a piece with corners to see what removing it changes, choose how many from a stack, then Remove or Cancel.",
            )];
            if view.owed_terror.is_some() {
                entries.push(entry(
                    "OWED",
                    "Santiago Terror is owed: its last Underground Guerrilla carries the ink lock and stays (accepted commitment policy, local).",
                ));
            }
            if let Some(done) = listed(view, "done-removal") {
                entries.push(entry("DONE", done.explanation.clone()));
            }
            return Some(briefing(
                "Voluntary removal".into(),
                entries,
                "Removal stays open for more pieces until Done. Earlier Terror markers, support shifts and Kidnap results stay (R 1.4.1).".into(),
            ));
        }
        (Mode::Transfer, true) => {
            return Some(match &view.transfer {
                Some(Transfer::Authorizing {
                    giver,
                    amount,
                    waited,
                    ..
                }) => {
                    let g = giver.name();
                    let withdraw = format!(
                        "26July may withdraw the request, which has moved nothing: pin {}.",
                        withdrawing_steps(view)
                    );
                    let open = if ui.plays(*giver) {
                        "; Open in the top band shows its decision"
                    } else {
                        ""
                    };
                    briefing(
                        "Transfer request pending".into(),
                        vec![
                            entry(
                                "REQUEST",
                                format!(
                                    "26July asked {g} for {amount}. Nothing moves until {g} authorizes{open}."
                                ),
                            ),
                            entry("WITHDRAW", withdraw),
                        ],
                        if *waited {
                            format!(
                                "Waiting for {g}. The request stays pending; Save · quit keeps it."
                            )
                        } else {
                            format!("{g} decides the actual amount, from 0 to its limit (R 1.5.1).")
                        },
                    )
                }
                _ => briefing(
                    "Resource transfer".into(),
                    vec![entry(
                        "OPEN",
                        "Give 26July's Resources to a faction, or ask one for Resources, which it decides. A request is not a Resource transfer.",
                    )],
                    "Cancel closes the transfer without moving anything (R 1.5.1).".into(),
                ),
            });
        }
        _ => {}
    }
    let choice = listed(view, action)?;
    if !choice.supported {
        let mut entries = vec![entry(
            if choice.remedies.is_empty() {
                "UNAVAILABLE"
            } else {
                "NOT YET"
            },
            reason(choice),
        )];
        let rules = if choice.remedies.is_empty() {
            "Nothing in this task can make it available.".into()
        } else {
            entries.push(Entry {
                chips: choice.remedies.clone(),
                ..entry("IN THIS TASK", "")
            });
            "Only remedies possible in this task are offered.".into()
        };
        return Some(briefing(title, entries, rules));
    }
    match &choice.preview {
        Some(preview) => {
            let (entries, rules) = previewed(view, choice, preview);
            let rules = if rules.is_empty() {
                choice.explanation.clone()
            } else {
                rules.join(" ")
            };
            Some(briefing(title, entries, rules))
        }
        None => {
            let mut entries = vec![entry("WHAT IT DOES", reason(choice))];
            if action == "remove"
                && let Some(owed) = &view.owed_terror
            {
                entries.push(entry(
                    "OWED",
                    format!(
                        "{} Terror is owed: its last Underground Guerrilla stays (accepted commitment policy, local).",
                        name_of(view, owed)
                    ),
                ));
            }
            Some(briefing(title, entries, String::new()))
        }
    }
}

fn name_of(view: &Observation, id: &str) -> String {
    space_name(view, id)
        .split(' ')
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::super::lettering::{Face, line_width};
    use super::super::results::said;
    use super::*;

    #[test]
    fn card_17_attack_after_event_owns_the_ended_panel() {
        let mut game = Game::opening();
        for action in [
            "event:shaded",
            "resolve-shaded",
            "directorio:attack",
            "attack:havana",
            "attack:ambush",
            "attack:remove:government:police",
            "attack:remove:government:troops",
            "attack:finish",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let ended = ending(&view).expect("Attack settled card 17");
        assert_eq!(ended.heading, "Directorio · Attack with Ambush ended");
        assert_eq!(ended.faction, Faction::Directorio);
        assert!(ended.subtitle.contains("Eligibility adjusted"));
        let (done, notes) = read(&ended);
        // What it did in each space, then the box it took.
        assert_eq!(
            done[..2],
            [
                (
                    "attack-done:havana",
                    "Havana · paid 1 · Ambush · 1 Activated · removed 1 Government Police cube \
                     and 1 Government Troop · placed 1 Guerrilla"
                ),
                (
                    "box-record",
                    "Took the Operation after the Event box (R 2.3.4)"
                ),
            ]
            .map(|(id, text)| (id.to_owned(), text.to_owned()))
        );
        assert_eq!(done.len(), 6);
        assert!(done.iter().any(|(id, text)| {
            id == "eligibility-record:directorio"
                && text == "Directorio · Ineligible for card 18 · executed Attack"
        }));
        assert!(notes.iter().any(|(id, text)| {
            id == "ended-note:earlier-action" && text.contains("26July executed the shaded Event")
        }));
    }

    fn tag_of(game: &Game, action: &str) -> Briefing {
        tag(&game.observe(), &Interface::default(), action)
            .unwrap_or_else(|| panic!("no tag for {action}"))
    }
    fn words(b: &Briefing) -> String {
        let mut all: Vec<String> = b
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{}: {}{} {}",
                    e.label,
                    e.text,
                    said(&e.items).join("; "),
                    e.chips.join(" · ")
                )
            })
            .collect();
        all.push(b.rules.clone());
        all.join(" | ")
    }
    fn step<'a>(steps: &'a [Step], action: &str) -> &'a Step {
        steps.iter().find(|s| s.action == action).unwrap()
    }

    /// The layout's 16:9 frame (revision 14 of #75's run): Oriente's Terror resolved,
    /// then Kidnap rolled 4 before Santiago's Terror. The first section lists both under
    /// DONE in the authority's words, the Terror item on two lines, and the rows sit at
    /// their authored places, 43.2 below the list (spec #353).
    #[test]
    fn the_frame_state_lists_both_results_under_done() {
        let mut game = crate::terror_chosen(Game::opening());
        for (owner, n, id) in [
            (Faction::M26, 1, "1:transfer"),
            (Faction::M26, 2, "2:ask:3:1"),
            (Faction::Syndicate, 3, "3:authorize:1"),
            (Faction::M26, 4, "4:terror:oriente:opposition"),
            (Faction::M26, 5, "5:kidnap"),
            (Faction::M26, 6, "6:kidnap:roll"),
        ] {
            game.submit(owner, n, id).unwrap();
        }
        let view = game.observe();
        let column = column(&view);
        assert_eq!(column.lines.len(), 1);
        assert_eq!(column.lines[0].kind, LineKind::Instruction);
        let [list] = &column.lists[..] else {
            panic!("one list: {column:?}")
        };
        assert_eq!(list.kind, LineKind::DoneResult);
        assert_eq!(
            list.said(),
            [
                "Terror in Oriente · paid 1 Resource · 1 Guerrilla Activated · Terror marker placed · now Active Opposition",
                "Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources",
            ]
        );
        assert_eq!(
            list.items
                .iter()
                .map(|i| i.name.as_str())
                .collect::<Vec<_>>(),
            ["terror-record:oriente", "kidnap-record"]
        );
        // The Terror item breaks onto two lines, the Kidnap item fits one.
        assert_eq!(list.items[0].words().lines().count(), 2);
        assert_eq!(list.items[1].words().lines().count(), 1);
        assert!(shift(&view).abs() < 0.01, "{}", shift(&view));
        assert_eq!(
            row(&view, "kidnap"),
            Some([acb::ROW_X, fig::ROWS[0].0, acb::ROW_W, acb::ROW_H])
        );
    }

    /// The layout's sections and rows follow the authored pitch: rows 97.2 frame
    /// units apart within a section (36 px at the reference), and every row sits
    /// between the header and Kidnap's Cancel.
    #[test]
    fn rows_follow_the_authored_pitch() {
        for pair in fig::ROWS.windows(2) {
            let ((a, sa), (b, sb)) = (pair[0], pair[1]);
            if sa == sb {
                assert!((b - a - 97.2).abs() < 0.01, "{a} {b}");
            }
        }
        const { assert!(fig::ROWS[0].0 > acb::SUBTITLE[1]) };
        const { assert!(fig::ROWS[4].0 + acb::ROW_H < fig::CANCEL[1]) };
        assert!(fig::MAP_LINE[0] > fig::SECTIONS[0].2);
        const { assert!(fig::CANCEL[1] + fig::CANCEL[3] < acb::COMMIT[1]) };
    }

    /// Terror chosen at 0 Resources (EX-A state 1): the fixed list has no step for
    /// either target (#171); the first section sends the player to the map and lists
    /// nothing resolved; Kidnap and Back are offered, nothing is pinned and the commit
    /// asks for a step.
    #[test]
    fn terror_chosen_at_zero_lists_every_step() {
        let view = crate::terror_chosen(Game::opening()).observe();
        let steps = steps(&view);
        assert_eq!(
            steps.iter().map(|s| s.action).collect::<Vec<_>>(),
            [
                "kidnap",
                "transfer",
                "remove",
                "terror:finish",
                "back-to-choice"
            ]
        );
        // Both targets are still offered, on the map only.
        for target in ["terror:santiago:opposition", "terror:oriente:opposition"] {
            assert!(listed(&view, target).is_some(), "{target}");
            assert_eq!(StepId::of(target), None, "{target}");
            assert!(
                tag(&view, &Interface::default(), target).is_none(),
                "{target}"
            );
        }
        assert_eq!(
            lines(&view),
            [("terror-map-line".to_owned(), MAP_LINE.to_owned())]
        );
        assert!(!lines_wait(mode(&view)));
        assert_eq!(
            step(&steps, "kidnap").status,
            Status::Note("opens its stakes".into(), false)
        );
        assert_eq!(
            step(&steps, "back-to-choice").status,
            Status::Note("until the first effect".into(), false)
        );
        assert!(steps.iter().all(|s| !s.dim && !s.held));
        let none = commit(&view, None, &Interface::default());
        assert!(!none.enabled);
        assert_eq!(none.name, "execution-commit");
        assert_eq!(none.label, "Click a step to choose it");
        let order: Vec<String> = focusable(&view, &Interface::default())
            .into_iter()
            .map(|c| c.0)
            .collect();
        assert_eq!(
            order,
            [
                "step:kidnap",
                "step:transfer",
                "step:remove",
                "step:terror:finish",
                "step:back-to-choice",
                "execution-commit"
            ]
        );
    }

    /// The panel's commit acts only on the steps that remain (#171): a Terror target
    /// pinned by name commits nothing and asks for a step, even where the authority
    /// supports it. Its space's popover holds its one button, and a blocked target's
    /// popover states the authority's reason and remedies (#62's honest hints).
    #[test]
    fn a_terror_is_committed_only_by_its_space_s_popover() {
        let game = crate::terror_chosen(Game::opening());
        let view = game.observe();
        let blocked = commit(
            &view,
            Some("terror:santiago:opposition"),
            &Interface::default(),
        );
        assert!(!blocked.enabled);
        assert_eq!(blocked.label, "Click a step to choose it");
        let card = super::super::popover::content(&view, "santiago", None).unwrap();
        let terror = card.rows.iter().find(|r| r.head == "Terror").unwrap();
        assert_eq!(terror.mark, super::super::popover::Mark::NotYet);
        assert!(terror.button.is_none());
        assert!(
            terror.lines[0]
                .1
                .text
                .contains("Cost: 1 Resource per space (26July has 0)"),
            "{:?}",
            terror.lines
        );
        assert_eq!(
            terror.remedies,
            ["Kidnap here first", "Request a Resource transfer"]
        );

        let mut game = crate::terror_chosen(Game::opening());
        game.submit(Faction::M26, 1, "1:transfer").unwrap();
        game.submit(Faction::M26, 2, "2:ask:2:1").unwrap();
        game.submit(Faction::Directorio, 3, "3:authorize:1")
            .unwrap();
        let view = game.observe();
        assert!(
            listed(&view, "terror:oriente:opposition")
                .unwrap()
                .supported
        );
        for pinned in [Some("terror:oriente:opposition"), None] {
            let panel = commit(&view, pinned, &Interface::default());
            assert!(!panel.enabled, "{pinned:?}");
            assert_eq!(panel.label, "Click a step to choose it");
        }
        assert!(
            focusable(&view, &Interface::default())
                .iter()
                .all(|(name, _)| !name.contains("terror:"))
        );
        let card = super::super::popover::content(&view, "oriente", None).unwrap();
        let terror = card.rows.iter().find(|r| r.head == "Terror").unwrap();
        assert!(terror.chosen);
        assert_eq!(
            terror.choice.as_deref(),
            Some("4:terror:oriente:opposition")
        );
        assert_eq!(
            terror.button.as_deref(),
            Some("Terror in Oriente · pay 1 Resource")
        );
    }

    /// #75: while Santiago's Terror is owed, Finish Terror's tag names resolving it, the
    /// authority's remedy, and never says nothing in this task can help.
    #[test]
    fn the_owed_end_terror_tag_names_resolving_santiago() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(19));
        game.submit(Faction::M26, 1, "1:kidnap").unwrap();
        game.submit(Faction::M26, 2, "2:kidnap:roll").unwrap();
        let b = tag_of(&game, "terror:finish");
        assert!(
            words(&b).contains("Santiago Terror is owed"),
            "{}",
            words(&b)
        );
        assert_eq!(b.entries[1].chips, ["Resolve Santiago's Terror"]);
        assert!(!words(&b).contains("Nothing in this task"));
        let steps = steps(&game.observe());
        assert_eq!(
            step(&steps, "terror:finish").status,
            Status::Pill(Pill::NotYet, "NOT YET · SANTIAGO OWED".into())
        );
        // The owed Terror is named on Santiago's popover, whose button pays it.
        let card = super::super::popover::content(&game.observe(), "santiago", None).unwrap();
        assert!(
            card.subtitle.ends_with("Santiago de Cuba Terror is owed"),
            "{}",
            card.subtitle
        );
        let terror = card.rows.iter().find(|r| r.head == "Terror").unwrap();
        assert_eq!(
            terror.button.as_deref(),
            Some("Terror in Santiago de Cuba · pay 1 Resource")
        );
        let roll = game.observe().kidnap.unwrap();
        assert_eq!(
            step(&steps, "kidnap").status,
            Status::Pill(Pill::Done, format!("ROLLED {}", roll.die))
        );
        assert_eq!(
            step(&steps, "back-to-choice").status,
            Status::Pill(Pill::Unavailable, "NO LONGER OFFERED".into())
        );
    }

    /// Finish Terror before anything happened (EX-A state 2): refused until Terror has
    /// resolved a space (R 2.3.4, 3.1, 4.1; #563), with paying for one as its remedy;
    /// no zero-space warning remains.
    #[test]
    fn end_terror_before_a_resolved_space_is_refused_with_its_remedy() {
        let game = crate::terror_chosen(Game::opening());
        let view = game.observe();
        let end = view
            .choices
            .iter()
            .find(|c| c.action() == "terror:finish")
            .unwrap();
        assert!(!end.supported);
        assert_eq!(end.rule, "R 2.3.4, 3.1, 4.1");
        assert_eq!(end.remedies, ["Resolve Terror in one space"]);
        let b = tag_of(&game, "terror:finish");
        let all = words(&b);
        assert!(
            all.contains(
                "Resolve Terror in a space before ending Terror (developer clarification, #563)."
            ),
            "{all}"
        );
        assert!(!all.contains("ZERO SPACES"), "{all}");
        assert!(!all.contains("no Pass income"), "{all}");
    }

    /// Kidnap opened (EX-A state 3): the stakes stay on the held Kidnap step; Roll
    /// commits at the foot and Cancel sits above it; the steps that wait are dimmed.
    #[test]
    fn an_opened_kidnap_holds_its_stakes_and_roll() {
        let mut game = crate::terror_chosen(Game::opening());
        game.submit(Faction::M26, 1, "1:kidnap").unwrap();
        let view = game.observe();
        assert_eq!(held(&view), Some("kidnap"));
        let b = tag_of(&game, "kidnap");
        assert_eq!(b.rule, "R 4.1, 4.3.3");
        let all = words(&b);
        for fact in [
            "TARGET: Government in Santiago de Cuba, which has 6 Resources",
            "ON COMMIT: 26July takes 1–6 Resources from Government by the die, at least 1; 1 Resource and Santiago's last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)",
            "OWES SANTIAGO'S TERROR: Rolling before Santiago's Terror owes it",
            "EVENT FOR DIRECTORIO",
            "R 4.3.3: roll a die",
        ] {
            assert!(all.contains(fact), "{fact}: {all}");
        }
        assert!(!all.contains("No Resources"), "{all}");
        // The roll's result is previewed under ON COMMIT (spec #353); what the die can
        // take is no longer a separate context entry.
        let lists: Vec<_> = b
            .entries
            .iter()
            .filter(|e| e.kind.heading().is_some())
            .collect();
        assert_eq!(lists.len(), 1);
        // Rule notes follow the list (spec #353, "Placement"): the list comes first and
        // TARGET, a rule note, after it.
        assert_eq!(b.entries[0].kind, LineKind::ON_COMMIT);
        assert_eq!(b.entries[1].label, "TARGET");
        assert_eq!(lists[0].kind, LineKind::ON_COMMIT);
        assert_eq!(lists[0].label, "ON COMMIT");
        assert!(!all.contains("POSSIBLE PROCEEDS"), "{all}");
        // Before Kidnap opens, its step previews the opening, which commits nothing:
        // the stakes are context and no list is drawn.
        let before = tag_of(&crate::terror_chosen(Game::opening()), "kidnap");
        assert!(
            words(&before).contains("POSSIBLE PROCEEDS: 1–6 Resources · guaranteed minimum 1"),
            "{}",
            words(&before)
        );
        assert!(before.entries.iter().all(|e| e.kind.heading().is_none()));
        let commit = commit(&view, None, &Interface::default());
        assert_eq!(
            (commit.name.as_str(), commit.label.as_str()),
            ("2:kidnap:roll", "Roll the Kidnap die · commits the result")
        );
        assert_eq!(
            cancel(&view, &Interface::default()).unwrap().id,
            "2:kidnap:cancel"
        );
        let steps = steps(&view);
        assert!(step(&steps, "kidnap").held);
        for waiting in ["transfer", "remove", "terror:finish", "back-to-choice"] {
            assert!(step(&steps, waiting).dim, "{waiting}");
            assert!(!step(&steps, waiting).interactive, "{waiting}");
        }
        assert_eq!(
            step(&steps, "back-to-choice").status,
            Status::Pill(Pill::Unavailable, "AFTER ROLL OR CANCEL".into())
        );
        let order: Vec<String> = focusable(&view, &Interface::default())
            .into_iter()
            .map(|c| c.0)
            .collect();
        assert_eq!(order, ["step:kidnap", "2:kidnap:cancel", "2:kidnap:roll"]);
    }

    /// GLOSSARY.md: "Voluntary removal" and "Resource transfer", never "donation",
    /// "gift" or "voluntary own removal", in the panel, its tags and the offered
    /// choices.
    #[test]
    fn transfer_and_removal_steps_use_the_glossary_terms() {
        let mut game = crate::terror_chosen(Game::opening());
        // A removal waits for the Resource Terror's first space needs (#563).
        game.submit(Faction::M26, 1, "1:transfer").unwrap();
        game.submit(Faction::M26, 2, "2:ask:3:1").unwrap();
        game.submit(Faction::Syndicate, 3, "3:authorize:1").unwrap();
        game.submit(Faction::M26, 4, "4:remove").unwrap();
        let view = game.observe();
        assert_eq!(held(&view), Some("remove"));
        let mut state = choice::State::default();
        state.decided(&view);
        assert_eq!(state.pinned, None, "removal's tag would cover the pieces");
        let b = tag_of(&game, "remove");
        assert_eq!(b.title, "Voluntary removal");
        assert_eq!(
            commit(&view, None, &Interface::default()).label,
            "Done · leave removal mode"
        );
        let mut game = crate::terror_chosen(Game::opening());
        game.submit(Faction::M26, 1, "1:transfer").unwrap();
        let text = words(&tag_of(&game, "transfer")).to_lowercase();
        assert!(
            text.contains("a request is not a resource transfer"),
            "{text}"
        );
        for words in [text].into_iter().chain(
            game.observe()
                .choices
                .iter()
                .map(|c| format!("{} {}", c.label, c.explanation).to_lowercase()),
        ) {
            assert!(
                !words.contains("gift") && !words.contains("donat"),
                "{words}"
            );
        }
    }

    /// While an agent's faction answers 26July's request (#757), the line above the strip fits
    /// on one line for every giver, before an effect and after one.
    #[test]
    fn the_line_above_the_strip_fits_for_every_giver() {
        for giver in [Faction::Government, Faction::Directorio, Faction::Syndicate] {
            let ask = format!("ask:{}:1", giver.index());
            for (seed, before) in [
                (5, vec![]),
                (19, vec!["kidnap", "kidnap:roll"]),
                (
                    5,
                    vec![
                        "transfer",
                        "ask:3:1",
                        "authorize:1",
                        "terror:oriente:opposition",
                    ],
                ),
            ] {
                let mut game = crate::terror_chosen(Game::opening_with_seed(seed));
                for action in before.into_iter().chain(["transfer", &ask]) {
                    game.apply(action)
                        .unwrap_or_else(|e| panic!("{action}: {e}"));
                }
                let line = strip_hint(&game.observe(), &Interface::default(), giver);
                let (width, room) = super::super::seat_cards::hint_width(&line);
                assert!(width <= room, "{width:.0} of {room}: {line}");
            }
        }
    }

    /// A pending request after Wait (EX-A state 5): the transfer step holds it, End
    /// Terror and Back withdraw it, and the commit opens it in the giver's colour.
    #[test]
    fn a_pending_request_holds_the_transfer_step() {
        let mut game = crate::terror_chosen(Game::opening());
        game.submit(Faction::M26, 1, "1:transfer").unwrap();
        game.submit(Faction::M26, 2, "2:ask:3:3").unwrap();
        game.submit(Faction::Syndicate, 3, "3:wait").unwrap();
        let view = game.observe();
        let steps = steps(&view);
        assert!(step(&steps, "transfer").held);
        assert_eq!(
            step(&steps, "transfer").status,
            Status::Note("pending · Syndicate decides".into(), true)
        );
        assert_eq!(
            step(&steps, "back-to-choice").status,
            Status::Note("withdraws the request".into(), false)
        );
        assert!(step(&steps, "back-to-choice").interactive);
        // Before a resolved space Finish Terror is refused (#563), so it withdraws nothing;
        // resolving a space once Syndicate has decided is its remedy.
        assert_eq!(
            step(&steps, "terror:finish").status,
            Status::Pill(Pill::NotYet, "NOT YET".into())
        );
        let open = commit(&view, None, &Interface::default());
        assert_eq!(open.label, "Open the request · Syndicate decides");
        assert_eq!(open.plate, "atlas-transfer-primary-syndicate.png");
        assert_eq!(open.name, "execution-commit");
        assert!(matches!(open.action, Action::Submit(_, 4, ref id) if id == "4:reopen"));
        let b = tag_of(&game, "transfer");
        assert!(
            words(&b).contains("26July asked Syndicate for 3"),
            "{}",
            words(&b)
        );
        assert!(b.rules.starts_with("Waiting for Syndicate"));
        // The line above the seat strip names the same steps as the tag, and no refused one.
        assert_eq!(
            strip_hint(&view, &Interface::default(), Faction::Syndicate),
            "Only Syndicate can answer. Pin Back to the action choice."
        );
        // After Oriente's Terror, Finish Terror withdraws the request too: an item under ON
        // COMMIT, and what does not move a rule note (spec #353).
        let mut game = crate::terror_chosen(Game::opening());
        for action in [
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "transfer",
            "ask:3:3",
            "wait",
        ] {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = view
                .choices
                .iter()
                .find(|c| c.id == id)
                .map_or(view.owner, |c| c.owner);
            game.submit(owner, view.revision, &id).unwrap();
        }
        let view = game.observe();
        let rows = super::steps(&view);
        assert_eq!(
            step(&rows, "terror:finish").status,
            Status::Note("withdraws the request".into(), false)
        );
        assert!(step(&rows, "terror:finish").interactive);
        // Oriente's Terror was an effect, so Back is gone (R 2.3.3 · local policy), and its
        // row carries the withdrawal until the request closes (#757): no row is added.
        assert_eq!(rows.len(), StepId::ALL.len());
        let row = rows.last().unwrap();
        assert_eq!(
            (row.id, row.action),
            (StepId::BackToChoice, "withdraw-request")
        );
        assert_eq!(row.label, "Withdraw request · continue Terror");
        assert_eq!(
            row.status,
            Status::Note("withdraws the request".into(), false)
        );
        assert!(row.bold && row.interactive && !row.dim);
        let withdraw = commit(&view, Some("withdraw-request"), &Interface::default());
        assert_eq!(withdraw.name, format!("{}:withdraw-request", view.revision));
        assert_eq!(withdraw.label, row.label);
        assert_eq!(tag_of(&game, "withdraw-request").title, row.label);
        assert_eq!(
            strip_hint(&view, &Interface::default(), Faction::Syndicate),
            "Only Syndicate can answer. Pin Withdraw request or Finish Terror."
        );
        let pending = words(&tag_of(&game, "transfer"));
        assert!(
            pending.contains("pin Withdraw request or Finish Terror."),
            "{pending}"
        );
        let mut withdrawn = game.clone();
        withdrawn.apply("withdraw-request").unwrap();
        let rows = super::steps(&withdrawn.observe());
        assert_eq!(
            step(&rows, "back-to-choice").status,
            Status::Pill(Pill::Unavailable, "NO LONGER OFFERED".into())
        );
        let end = commit(&view, Some("terror:finish"), &Interface::default());
        assert_eq!(end.name, format!("{}:terror:finish", view.revision));
        let end = tag_of(&game, "terror:finish");
        let list = end
            .entries
            .iter()
            .find(|e| e.kind.heading().is_some())
            .unwrap();
        assert_eq!(list.kind, LineKind::ON_COMMIT);
        assert!(
            said(&list.items)
                .contains(&"The pending Transfer request is withdrawn (local policy, #58)".into()),
            "{:?}",
            list.items
        );
        assert!(
            words(&end).contains(
                "PENDING REQUEST: Nothing moves: the withdrawn request transfers no Resources."
            ),
            "{}",
            words(&end)
        );
    }

    /// A drawn line's part name and words.
    type Named = (String, String);

    /// An ended panel's DONE items and rule notes, each `(part, words)`. Checks the
    /// kinds and the order: one DONE list where the steps start, its items all done
    /// results, then the rule notes below it (spec #353, #365).
    fn read(ended: &Ended) -> (Vec<Named>, Vec<Named>) {
        let [list] = ended.column.lists.as_slice() else {
            panic!("one DONE list: {:?}", ended.column);
        };
        assert_eq!(list.kind, LineKind::DoneResult);
        assert_eq!(list.top, fig::SECTIONS[0].2);
        assert!(
            ended
                .column
                .lines
                .iter()
                .all(|l| l.kind == LineKind::RuleNote)
        );
        if let (Some(item), Some(note)) = (list.items.last(), ended.column.lines.first()) {
            let bottom = item.top + acb::ASSAULT_RECORD[1] * item.drawn.rows() as f32;
            assert_eq!(note.top, bottom + acb::NOTE_GAP);
        }
        let done = list.said_items().into_iter();
        let done = done.map(|(name, _, said)| (name, said)).collect();
        let notes = ended
            .column
            .lines
            .iter()
            .map(|l| (l.name.clone(), l.words.replace('\n', " ")))
            .collect();
        (done, notes)
    }

    fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
        expected
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    }

    fn names(notes: &[(String, String)]) -> Vec<&str> {
        notes.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// The played route to card 20 (#349's Havana tie), its first `n` decisions.
    fn played(n: usize) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in &crate::game::the_twelve::HAVANA_TIE_ACTIONS[..n] {
            game.apply(action).unwrap();
        }
        game
    }

    /// #365 on card 17's played ended panels: the Event's effects, then the four
    /// Eligibility adjustments for card 18 (R 2.3.7) and, after the shaded text, its
    /// restriction (R 5.1), all DONE in Directorio's list.
    #[test]
    fn card_17_s_ended_panel_lists_the_event_eligibility_and_restriction() {
        // The shaded text, "All 26July Guerrillas Active." (`CARD_17_SHADED`), flips
        // every Underground 26July Guerrilla the position holds before it resolves, in
        // map order: read from the position, not from the preview (the final review's
        // G3).
        assert!(crate::CARD_17_SHADED.starts_with("All 26July Guerrillas Active."));
        let before = played(6).observe();
        let mut expected: Vec<(String, String)> = before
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
            .enumerate()
            .map(|(i, item)| (format!("shaded-activation:{}", i + 1), item))
            .collect();
        assert!(!expected.is_empty());
        let eligibility = pairs(&[
            (
                "eligibility-record:government",
                "Government · Eligible for card 18 · took no Operation or Event",
            ),
            (
                "eligibility-record:26july",
                "26July · Ineligible for card 18 · executed Terror",
            ),
            (
                "eligibility-record:directorio",
                "Directorio · Ineligible for card 18 · executed the Event",
            ),
            (
                "eligibility-record:syndicate",
                "Syndicate · Eligible for card 18 · took no Operation or Event",
            ),
        ]);
        // The board's one box for the 2nd Eligible after an Operation with a Special Activity.
        let taken = pairs(&[(
            "box-record",
            "Took the Limited Operation or Event box (R 2.3.4)",
        )]);
        let earlier = pairs(&[(
            "ended-note:earlier-action",
            "26July executed Terror with Kidnap (R 2.3.4).",
        )]);
        let ended_with = [taken, eligibility].concat();
        expected.extend(ended_with.clone());
        expected.extend(pairs(&[(
            "restriction-record",
            "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas",
        )]));
        let ended = ending(&played(7).observe()).unwrap();
        assert_eq!(ended.heading, "Directorio · Event complete");
        assert_eq!(ended.faction, Faction::Directorio);
        assert_eq!(
            ended.subtitle,
            "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
        );
        let (done, notes) = read(&ended);
        assert_eq!(done, expected);
        assert_eq!(notes, earlier);

        // The unshaded free Rally for 26July, placing none in Sierra Maestra: nothing
        // changed there, so the step is a rule note, not DONE (the final review's W3),
        // as are its cost and penalty (R 5.5); no restriction.
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:0",
        ] {
            game.apply(action).unwrap();
        }
        let (done, notes) = read(&ending(&game.observe()).unwrap());
        assert_eq!(done, ended_with);
        assert_eq!(
            notes,
            pairs(&[
                (
                    "ended-note:free-rally",
                    "26July's free Rally costs 0 Resources and adds no eligibility penalty (R 5.5)."
                ),
                (
                    "ended-note:rally-none:sierra-maestra",
                    "Sierra Maestra: 26July chose to place 0 Guerrillas, so no piece moved."
                ),
                (&earlier[0].0, &earlier[0].1),
            ])
        );

        // Placing 4 there changes the map: a DONE item in Directorio's list, since the
        // Event is Directorio's action, naming whose Guerrillas they are, which Rally
        // places Underground (R 3.3.1; the final review's W2).
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ] {
            game.apply(action).unwrap();
        }
        let ended = ending(&game.observe()).unwrap();
        assert_eq!(ended.faction, Faction::Directorio);
        let (done, _) = read(&ended);
        assert_eq!(
            done[0],
            (
                "rally-record:sierra-maestra".to_owned(),
                "Sierra Maestra · placed 4 Underground 26July Guerrillas".to_owned()
            )
        );
    }

    /// #365 on card 18's played ended panel after Syndicate's Pass: +1 Resource
    /// (R 1.8, 2.3.3), the Pass box, and card 19's Eligibility (R 2.3.7), the same
    /// items the Pass listed ON COMMIT.
    #[test]
    fn syndicate_s_pass_ended_panel_lists_what_the_pass_did() {
        let before = played(9).observe();
        let syndicate = before.resources[Faction::Syndicate.index()];
        let ended = ending(&played(10).observe()).unwrap();
        assert_eq!(ended.heading, "Syndicate · passed");
        assert_eq!(ended.faction, Faction::Syndicate);
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                (
                    "resources-record:syndicate",
                    &format!("Syndicate Resources {syndicate} → {}", syndicate + 1),
                ),
                // Its margin is the lesser of open Casinos − 7 and Resources − 30 (R 7.2):
                // 3 open Casinos give −4, so the Resource term binds, −15 → −14 (W4).
                (
                    "standing-record:syndicate",
                    "Syndicate 3 → 3 (margin -15 → -14)"
                ),
                ("box-record", "Recorded Pass (R 2.3.3)"),
                (
                    "eligibility-record:government",
                    "Government · Eligible for card 19 · Passed"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Eligible for card 19 · took no Operation or Event"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Eligible for card 19 · took no Operation or Event"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 19 · Passed"
                ),
            ])
        );
        assert_eq!(names(&notes), ["ended-note:no-event"]);
    }

    /// #365 on card 19's played ended panel: Directorio's paid Rally space, then card
    /// 20's Eligibility (R 2.3.7; the Manifesto keeps 26July Eligible) under DONE; the
    /// Resources left and 26July's earlier Event (#359's Exception 1) are rule notes.
    #[test]
    fn card_19_s_ended_panel_lists_the_rally_and_card_20_s_eligibility() {
        let view = played(19).observe();
        let ended = ending(&view).unwrap();
        assert_eq!(ended.heading, "Directorio · Rally finished");
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                (
                    "rally-record:camaguey-province",
                    "Camagüey Province · paid 1 Resource · placed 2 Underground Guerrillas"
                ),
                (
                    "box-record",
                    "Took the Operation after the Event box (R 2.3.4)"
                ),
                (
                    "eligibility-record:government",
                    "Government · Eligible for card 20 · took no Operation or Event"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Eligible for card 20 · the Manifesto keeps its executor Eligible"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Ineligible for card 20 · executed Rally"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 20 · took no Operation or Event"
                ),
            ])
        );
        let left = resources(view.resources[Faction::Directorio.index()]);
        assert_eq!(
            notes[0],
            (
                "ended-note:left".to_owned(),
                format!("Directorio has {left} left.")
            )
        );
        assert_eq!(
            names(&notes),
            ["ended-note:left", "ended-note:earlier-action"]
        );
        assert_eq!(notes[1].1, "26July executed the Event (R 2.3.4).");
    }

    /// #365 on card 20's played ended panel (#349's position): each paid space and
    /// Profit's placement as the decision panel listed them, then the box recorded and
    /// card 21's Eligibility under DONE.
    #[test]
    fn card_20_s_ended_panel_lists_construct_the_box_and_eligibility() {
        for (route, profit) in [
            (
                &["syndicate:construct", "construct:las-villas:place"][..],
                false,
            ),
            (
                &[
                    "syndicate:construct",
                    "construct:las-villas:place",
                    "profit",
                    "profit:place:havana:syndicate:underground",
                    "profit:commit",
                ][..],
                true,
            ),
        ] {
            let mut game = played(crate::game::the_twelve::HAVANA_TIE_ACTIONS.len());
            for action in [
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            ]
            .iter()
            .chain(route)
            {
                game.apply(action).unwrap();
            }
            let paid: Vec<(String, String)> = choice::construct_done(&game.observe())
                .map(|(part, item)| (part, item.text))
                .collect();
            assert_eq!(paid.len(), if profit { 2 } else { 1 });
            assert_eq!(paid[0].0, "construct-record:las-villas");
            game.apply("end-construct").unwrap();
            let view = game.observe();
            let ended = ending(&view).unwrap();
            assert_eq!(ended.faction, Faction::Syndicate);
            assert!(
                ended.subtitle.starts_with("Card 20 complete"),
                "{}",
                ended.subtitle
            );
            let (done, notes) = read(&ended);
            assert_eq!(done[..paid.len()], paid[..]);
            assert_eq!(
                done[paid.len()],
                (
                    "box-record".to_owned(),
                    "Took the Operation after the Event box (R 2.3.4)".to_owned()
                )
            );
            let eligibility: Vec<&str> = done[paid.len() + 1..]
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            assert_eq!(
                eligibility,
                [
                    "eligibility-record:government",
                    "eligibility-record:26july",
                    "eligibility-record:directorio",
                    "eligibility-record:syndicate"
                ]
            );
            assert_eq!(
                done.last().unwrap().1,
                "Syndicate · Ineligible for card 21 · executed Construct"
            );
            let left = resources(view.resources[Faction::Syndicate.index()]);
            assert_eq!(
                notes,
                pairs(&[
                    ("ended-note:left", &format!("Syndicate has {left} left.")),
                    (
                        "ended-note:earlier-action",
                        "26July executed the shaded Event (R 2.3.4)."
                    ),
                ])
            );
        }
    }

    /// Review of #84: an early Kidnap owes Santiago's Terror, and a request then
    /// waits on its giver. Finish Terror would withdraw the request, but the authority
    /// refuses it until Santiago is resolved, so the row, its tag and the commit all
    /// say not yet, with the authority's reason and remedy, and the commit is disabled.
    /// Those three keep the authority's timing, once the giver has decided, for each faction
    /// that can be asked. The request's tag names the withdrawal instead (#757).
    #[test]
    fn a_pending_request_does_not_offer_an_end_terror_the_authority_refuses() {
        for giver in [Faction::Government, Faction::Directorio, Faction::Syndicate] {
            let g = giver.name();
            let remedy = format!("Resolve Santiago's Terror once {g} has decided");
            let mut game = crate::terror_chosen(Game::opening_with_seed(19));
            game.submit(Faction::M26, 1, "1:kidnap").unwrap();
            game.submit(Faction::M26, 2, "2:kidnap:roll").unwrap();
            game.submit(Faction::M26, 3, "3:transfer").unwrap();
            game.submit(Faction::M26, 4, &format!("4:ask:{}:1", giver.index()))
                .unwrap();
            for waited in [false, true] {
                if waited {
                    game.submit(giver, 5, "5:wait").unwrap();
                }
                let view = game.observe();
                assert_eq!(mode(&view), Mode::Transfer);
                let end = listed(&view, "terror:finish").unwrap();
                assert!(!end.supported, "the authority refuses it");
                assert_eq!(end.remedies, std::slice::from_ref(&remedy));
                let steps = steps(&view);
                let row = step(&steps, "terror:finish");
                assert_eq!(
                    row.status,
                    Status::Pill(Pill::NotYet, "NOT YET · SANTIAGO OWED".into())
                );
                assert!(row.interactive && !row.bold);
                let b = tag_of(&game, "terror:finish");
                assert_eq!(b.entries[0].label, "NOT YET");
                assert!(
                    words(&b).contains("Santiago Terror is owed"),
                    "{}",
                    words(&b)
                );
                assert_eq!(b.entries[1].chips, std::slice::from_ref(&remedy));
                let commit = commit(&view, Some("terror:finish"), &Interface::default());
                assert!(!commit.enabled);
                assert_eq!(commit.label, "Finish Terror is not available yet");
                let Action::Unsupported(reason) = commit.action else {
                    panic!("a refused Finish Terror commits nothing")
                };
                assert!(reason.contains("Santiago Terror is owed"), "{reason}");
                assert!(
                    reason.contains(&format!("In this task: {remedy}.")),
                    "{reason}"
                );
                // Back is no longer offered after the roll. The pending request's tag names
                // the withdrawal in its place (#757), and not Finish Terror.
                assert!(listed(&view, "back-to-choice").is_none());
                let pending = words(&tag_of(&game, "transfer"));
                assert!(pending.contains("pin Withdraw request."), "{pending}");
                assert!(!pending.contains("Finish Terror"), "{pending}");
                assert_eq!(
                    strip_hint(&view, &Interface::default(), giver),
                    format!("Only {g} can answer. Pin Withdraw request.")
                );
            }
        }
    }

    /// Card 17 settled by a Limited Rally names it: Directorio's one paid space after
    /// 26July's Terror heads "Directorio · Limited Rally finished" (R 2.3.4–5; repair C
    /// of #521), as a Limited Construct's ended panel does.
    #[test]
    fn a_settling_card_17_limited_rally_is_named_limited() {
        let mut game = Game::opening();
        for action in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
        ] {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        let ended = ending(&game.observe()).expect("card 17 settled");
        assert_eq!(ended.heading, "Directorio · Limited Rally finished");
        assert_eq!(ended.faction, Faction::Directorio);
    }

    /// Syndicate acts last on card 17, so its Rally settles the card in each role (#556):
    /// the ended panel lists its spaces, the Profit it committed and the box recorded,
    /// and recalls an earlier action only where there was one.
    #[test]
    fn syndicate_s_rally_settles_card_17_with_its_spaces_and_profit() {
        const PASSES: [&str; 3] = ["pass", "directorio:pass", "government:pass"];
        const EVENT: [&str; 4] = [
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:pass",
        ];
        const OPERATION: [&str; 8] = [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:pass",
            "government:pass",
        ];
        const PROFIT: [&str; 4] = [
            "paid-rally:la-habana:place:1",
            "profit",
            "profit:place:la-habana:syndicate:underground",
            "profit:commit",
        ];
        for (lead, open, steps, heading, done, notes) in [
            (
                &PASSES[..],
                "syndicate:rally",
                &PROFIT[..],
                "Syndicate · Rally finished",
                &["rally-record:la-habana", "profit-record", "box-record"][..],
                &["ended-note:left"][..],
            ),
            (
                &EVENT[..],
                "syndicate:rally",
                &PROFIT[..1],
                "Syndicate · Rally finished",
                &["rally-record:la-habana", "box-record"][..],
                &["ended-note:left", "ended-note:earlier-action"][..],
            ),
            (
                &OPERATION[..],
                "syndicate:limited-rally",
                &PROFIT[..1],
                "Syndicate · Limited Rally finished",
                &["rally-record:la-habana", "box-record"][..],
                &["ended-note:left", "ended-note:earlier-action"][..],
            ),
        ] {
            let mut game = Game::opening();
            for action in lead
                .iter()
                .chain([&open])
                .chain(steps)
                .chain([&"paid-rally:finish"])
            {
                game.apply(action)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let ended = ending(&game.observe()).expect("card 17 settled");
            assert_eq!(ended.heading, heading);
            assert_eq!(ended.faction, Faction::Syndicate);
            let parts: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|item| item.name.as_str())
                .collect();
            assert_eq!(&parts[..done.len()], done, "{heading}");
            let drawn: Vec<&str> = ended
                .column
                .lines
                .iter()
                .map(|line| line.name.as_str())
                .collect();
            assert_eq!(drawn, notes, "{heading}");
        }
    }

    /// #656: the ended panel after a settling card-17 Government Operation lists every DONE
    /// item its open panel listed just before Finish, under the same parts and words: the
    /// Operation's steps in the order they committed, with its Special Activity where
    /// it committed among them (R 4.1: "immediately before, during, or immediately after"),
    /// then the box recorded and the Eligibility.
    #[test]
    fn a_settling_government_operation_lists_its_steps_and_special_activity() {
        const EVENT: [&str; 3] = ["event:shaded", "resolve-shaded", "directorio:pass"];
        // 26July's Terror records Operation Only, so Government's Operation is Limited.
        const LIMITED: [&str; 7] = [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:pass",
        ];
        const SA: [&str; 3] = ["transport-done", "air-strike-done", "reprisal-done"];
        let open_done = |view: &Observation| -> Vec<Named> {
            let text = choice::panel_lines(view);
            text.lists
                .iter()
                .filter(|list| list.kind == LineKind::DoneResult)
                .flat_map(choice::PanelList::said_items)
                .map(|(name, _, said)| (name, said))
                .collect()
        };
        // Each route after the shaded Event, its Finish, and the index the Special
        // Activity takes among the Operation's DONE items, if one is used.
        let routes: [(&str, &[&str], &str, Option<usize>); 14] = [
            (
                "Train with Transport between its paid spaces",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:camaguey-province:3",
                    "train:select:camaguey-province",
                    "train:followup:base",
                    "train:base:space:camaguey-province",
                    "train:base:mix:2t",
                ],
                "train:finish",
                Some(1),
            ),
            (
                "Train alone",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                ],
                "train:finish",
                None,
            ),
            (
                "Garrison with Air Strike before its moves",
                &[
                    "government:garrison",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                    "garrison:commit-moves",
                ],
                "garrison:finish",
                Some(0),
            ),
            (
                "Garrison with Transport after its moves",
                &[
                    "government:garrison",
                    "garrison:commit-moves",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:sierra-maestra:2",
                ],
                "garrison:finish",
                Some(usize::MAX),
            ),
            (
                "Garrison with Reprisal before its moves",
                &[
                    "government:garrison",
                    "reprisal",
                    "reprisal:space:santiago",
                    "reprisal:move:sierra-maestra:26july:active",
                    "garrison:commit-moves",
                ],
                "garrison:finish",
                Some(0),
            ),
            (
                "Sweep with Reprisal after it pays",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "reprisal",
                    "reprisal:here:las-villas",
                ],
                "sweep:finish",
                Some(usize::MAX),
            ),
            (
                "Garrison alone",
                &["government:garrison", "garrison:commit-moves"],
                "garrison:finish",
                None,
            ),
            (
                "Sweep with Air Strike before it pays",
                &[
                    "government:sweep",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                ],
                "sweep:finish",
                Some(0),
            ),
            (
                "Sweep with Transport after it pays",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:oriente:3",
                ],
                "sweep:finish",
                Some(usize::MAX),
            ),
            (
                "Sweep with Transport after its Havana Activation",
                &[
                    "government:sweep",
                    "sweep:dest:add:havana",
                    "sweep:dest:add:oriente",
                    "sweep:commit",
                    "sweep:activate:havana:directorio=2",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:oriente:3",
                ],
                "sweep:finish",
                Some(2),
            ),
            (
                "Sweep alone",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                ],
                "sweep:finish",
                None,
            ),
            (
                "Assault with Air Strike after its first space",
                &[
                    "government:assault",
                    "assault:santiago:26july",
                    "air-strike",
                    "air-strike:strike:oriente:26july:guerrilla",
                ],
                "end-assault",
                Some(1),
            ),
            (
                "Assault with Reprisal after its first space",
                &[
                    "government:assault",
                    "assault:santiago:26july",
                    "reprisal",
                    "reprisal:here:las-villas",
                ],
                "end-assault",
                Some(1),
            ),
            (
                "Assault with Transport before its first space",
                &[
                    "government:assault",
                    "transport",
                    "transport:origin:havana",
                    "transport:move:sierra-maestra:2",
                    "assault:sierra-maestra:26july",
                ],
                "end-assault",
                Some(0),
            ),
        ];
        // Limited Train, Garrison and Sweep take no Special Activity (R 2.3.5).
        let limited: [(&str, &[&str], &str); 3] = [
            (
                "Limited Train",
                &[
                    "government:train",
                    "train:select:havana",
                    "train:place:troops:add",
                    "train:place:troops:add",
                    "train:place:confirm",
                ],
                "train:finish",
            ),
            (
                "Limited Garrison",
                &["government:garrison", "garrison:commit-moves"],
                "garrison:finish",
            ),
            (
                "Limited Sweep",
                &[
                    "government:sweep",
                    "sweep:dest:add:santiago",
                    "sweep:commit",
                    "sweep:activate:santiago:m26=2",
                ],
                "sweep:finish",
            ),
        ];
        let routes = routes
            .into_iter()
            .map(|(route, actions, finish, at)| (route, &EVENT[..], actions, finish, at))
            .chain(
                limited
                    .into_iter()
                    .map(|(route, actions, finish)| (route, &LIMITED[..], actions, finish, None)),
            );
        for (route, prefix, actions, finish, activity_at) in routes {
            let mut game = Game::opening();
            for action in prefix.iter().chain(actions) {
                let view = game.observe();
                game.submit(
                    view.owner,
                    view.revision,
                    &format!("{}:{action}", view.revision),
                )
                .unwrap_or_else(|e| {
                    let offered: Vec<&str> = view.choices.iter().map(|c| c.action()).collect();
                    panic!("{route}: {action}: {e}; offered {offered:?}")
                });
            }
            let view = game.observe();
            let open = open_done(&view);
            let briefed: Vec<String> = super::super::briefing::content(&view, finish)
                .unwrap_or_else(|| panic!("{route}: {finish} has a briefing"))
                .entries
                .iter()
                .filter(|entry| entry.kind == LineKind::DoneResult)
                .flat_map(|entry| entry.items.iter().map(|item| item.text.clone()))
                .collect();
            game.submit(
                view.owner,
                view.revision,
                &format!("{}:{finish}", view.revision),
            )
            .unwrap_or_else(|e| panic!("{route}: {finish}: {e}"));
            let view = game.observe();
            let ended = ending(&view).unwrap_or_else(|| panic!("{route}: card 17 settled"));
            assert_eq!(ended.faction, Faction::Government, "{route}");
            let (done, _) = read(&ended);
            let box_at = done
                .iter()
                .position(|(part, _)| part == "box-record")
                .unwrap_or_else(|| panic!("{route}: {done:?}"));
            let listed = &done[..box_at];
            // The open panel, its Finish briefing and the ended panel list the Special Activity
            // where it committed.
            let found = open
                .iter()
                .position(|(part, _)| SA.contains(&part.as_str()));
            let expected = activity_at.map(|at: usize| at.min(open.len() - 1));
            assert_eq!(found, expected, "{route}: {open:?}");
            assert!(
                open.len() > usize::from(found.is_some()),
                "{route}: no step"
            );
            assert_eq!(listed, open, "{route}");
            let said = open.iter().map(|(_, said)| said.clone());
            assert_eq!(briefed, said.collect::<Vec<_>>(), "{route}");
            // The record lasts until card 18 starts, which describes nothing of card 17's
            // Operations (#545).
            assert!(view.finished_operation.is_some(), "{route}");
            game.submit(
                view.owner,
                view.revision,
                &format!("{}:advance-card", view.revision),
            )
            .unwrap_or_else(|e| panic!("{route}: advance-card: {e}"));
            let view = game.observe();
            assert_eq!(view.current_card, 18, "{route}");
            assert_eq!(view.finished_operation, None, "{route}");
            // Neither card 18's ended panel nor its decision panel lists any of them.
            let drawn: Vec<String> = ending(&view)
                .map(|ended| ended.column.lists)
                .into_iter()
                .chain([choice::panel_lines(&view).lists])
                .flatten()
                .flat_map(|list| list.items)
                .map(|item| item.name)
                .collect();
            for (part, _) in listed {
                assert!(!drawn.contains(part), "{route}: card 18 lists {part}");
            }
        }
    }

    /// The standard set-up with `card` up and one more card in the deck.
    fn dealt(card: u8) -> crate::Start {
        crate::Start {
            current_card: card,
            draw_deck: vec![45],
            ..crate::Start::standard(1)
        }
    }

    /// What the settled card's ended panel lists before the box: what the Operation did.
    fn ended_steps(game: &Game) -> Vec<Named> {
        let ended = ending(&game.observe()).expect("the card settled");
        let (mut done, _) = read(&ended);
        let at = done.iter().position(|(part, _)| part == "box-record");
        done.truncate(at.unwrap_or_else(|| panic!("a box: {done:?}")));
        done
    }

    /// Syndicate's Rally on *Ambassador Smith*, then Government's Pass: Directorio is 2nd
    /// Eligible for a Limited Operation (R 2.3.4).
    const LIMITED_ON_40: [&str; 4] = [
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "paid-rally:finish",
        "government:pass",
    ];

    /// 26July's shaded Event on card 17: Directorio is 2nd Eligible for an Operation with a
    /// Special Activity (R 2.3.4).
    const AFTER_EVENT: [&str; 2] = ["event:shaded", "resolve-shaded"];

    /// #813: a Limited March that settles a card says what it paid and moved. Havana and La
    /// Habana adjoin, and La Habana costs 1 Resource as a Province (R 3.3.2).
    #[test]
    fn a_limited_march_s_ended_panel_lists_its_payment_and_its_move() {
        let game = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let game = submitted(
            game,
            &[
                "directorio:march",
                "march:origin:havana",
                "march:destination:la-habana",
                "march:quantity:0:1",
                "march:group:1:0",
                "march:finish",
            ],
        );
        assert_eq!(
            ended_steps(&game),
            pairs(&[
                ("march-paid", "Paid 1 Resource total"),
                ("march-move:0", "Havana → La Habana · 1 Underground"),
            ])
        );
    }

    /// #813: after Government's Operation as 1st Eligible, the panel of Directorio's Limited
    /// March or Terror still lists what Directorio did (R 2.3.4), and nothing of Government's.
    /// La Habana has Support and Government's 3 Troops, so the 1 Guerrilla that arrives makes
    /// more than 3 and is Activated (R 3.3.2).
    #[test]
    fn a_settling_operation_after_government_s_lists_its_own_steps() {
        // Government Sweeps La Habana with 3 Troops from Havana and an Air Strike.
        const SWEEP: [&str; 13] = [
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:havana",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
            "sweep:activate:la-habana:m26=1",
            "air-strike",
            "air-strike:strike:la-habana:26july:guerrilla",
            "sweep:finish",
        ];
        for (then, did) in [
            (
                &["directorio:terror", "terror:havana", "terror:finish"][..],
                &[(
                    "directorio-terror-done:havana",
                    "Havana · paid 1 · 1 Activated · marker · Passive Support",
                )][..],
            ),
            (
                &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:quantity:0:1",
                    "march:group:1:0",
                    "march:finish",
                ],
                &[
                    ("march-paid", "Paid 1 Resource total"),
                    ("march-move:0", "Havana → La Habana · 1 Active"),
                ],
            ),
        ] {
            let game = submitted(submitted(dealt(5).game().unwrap(), &SWEEP), then);
            assert_eq!(ended_steps(&game), pairs(did));
        }
    }

    /// #813: Directorio's Terror says all it did in each space, in the order resolved (R 3.3.4).
    /// Havana goes from Active to Passive Support and Camagüey Province from Passive Opposition
    /// to Neutral.
    #[test]
    fn directorio_s_terror_says_all_it_did_in_each_space() {
        const HAVANA: (&str, &str) = (
            "directorio-terror-done:havana",
            "Havana · paid 1 · 1 Activated · marker · Passive Support",
        );
        let limited = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let limited = submitted(
            limited,
            &["directorio:terror", "terror:havana", "terror:finish"],
        );
        assert_eq!(ended_steps(&limited), pairs(&[HAVANA]));
        let two = submitted(Game::opening(), &AFTER_EVENT);
        let two = submitted(
            two,
            &[
                "directorio:terror",
                "terror:havana",
                "terror:camaguey-province",
            ],
        );
        let did = pairs(&[
            HAVANA,
            (
                "directorio-terror-done:camaguey-province",
                "Camagüey Province · paid 1 · 1 Activated · marker · Neutral",
            ),
        ]);
        assert_eq!(open_steps(&two), did);
        let two = submitted(two, &["terror:finish"]);
        assert_eq!(ended_steps(&two), did);
    }

    /// #813: Terror in an economic center costs nothing and places Sabotage unless it has one
    /// or no marker is left (R 3.3.4). It moves no Support.
    #[test]
    fn terror_in_an_economic_center_speaks_of_sabotage() {
        const EC: &str = "ec-las-villas-camaguey";
        for (sabotaged, on_map, did) in [
            (false, 0, "Sabotage marker"),
            (true, 0, "already Sabotaged"),
            (false, crate::MARKER_SUPPLY, "no marker"),
            (true, crate::MARKER_SUPPLY - 1, "already Sabotaged"),
        ] {
            let mut start = dealt(40);
            for space in &mut start.spaces {
                if space.id == EC {
                    space.sabotage = sabotaged;
                    space.pieces.push(crate::Group {
                        faction: Faction::Directorio,
                        kind: crate::Kind::Guerrilla,
                        state: crate::State::Underground,
                        count: 1,
                    });
                } else if space.id == "havana" {
                    space.terror = on_map;
                }
            }
            let game = submitted(start.game().unwrap(), &LIMITED_ON_40);
            let game = submitted(
                game,
                &[
                    "directorio:terror",
                    "terror:ec-las-villas-camaguey",
                    "terror:finish",
                ],
            );
            let view = game.observe();
            let name = space_name(&view, EC);
            assert_eq!(
                ended_steps(&game),
                [(
                    format!("directorio-terror-done:{EC}"),
                    format!("{name} · paid 0 · 1 Activated · {did}")
                )],
                "Sabotage {sabotaged}, {on_map} markers in Havana"
            );
        }
    }

    /// What the open panel lists under DONE.
    fn open_steps(game: &Game) -> Vec<Named> {
        let text = choice::panel_lines(&game.observe());
        let done = text
            .lists
            .iter()
            .filter(|list| list.kind == LineKind::DoneResult);
        done.flat_map(choice::PanelList::said_items)
            .map(|(name, _, said)| (name, said))
            .collect()
    }

    type Steps<'a> = &'a [(&'a str, &'a str)];

    /// An Operation played from `start`: what its open panel lists under DONE before `finish`,
    /// and what the ended panel lists after it.
    struct Route<'a> {
        name: &'a str,
        start: &'a crate::Start,
        actions: &'a [&'a str],
        open: Steps<'a>,
        finish: &'a str,
        ended: Steps<'a>,
    }

    impl Route<'_> {
        /// Plays the route once the card has seen `before`, and checks both lists.
        #[track_caller]
        fn play_after(&self, before: &[&str]) -> Game {
            let name = self.name;
            let game = submitted(self.start.game().unwrap(), before);
            let game = submitted(game, self.actions);
            assert_eq!(open_steps(&game), pairs(self.open), "{name}, open");
            let game = submitted(game, &[self.finish]);
            assert_eq!(ended_steps(&game), pairs(self.ended), "{name}, ended");
            game
        }
    }

    /// #813: R 4.1 lets a Special Activity come "immediately before, during, or immediately
    /// after" its Operation, and both panels list Subvert and Assassinate where they came. The
    /// ended panel repeats what the open one listed, and Finish March adds the groups that it
    /// moves and what they cost.
    #[test]
    fn directorio_s_special_activity_stands_where_it_was_taken() {
        const SUBVERT: (&str, &str) = (
            "subvert-done",
            "Subvert in Camagüey Province · gained 1 Resource · now Neutral",
        );
        const RALLY: (&str, &str) = (
            "rally-record:la-habana",
            "La Habana · paid 1 Resource · placed 1 Underground Guerrilla",
        );
        const TERROR: (&str, &str) = (
            "directorio-terror-done:camaguey-province",
            "Camagüey Province · paid 1 · 1 Activated · marker · Neutral",
        );
        const TROOP: (&str, &str) = (
            "assassinate-done",
            "Assassinate in Camagüey Province · removed 1 Government Troop",
        );
        const TO_LA_HABANA: (&str, &str) = ("march-move:0", "Havana → La Habana · 2 Underground");
        let prepared = crate::Start::prepared(5);
        // A Government Troop for Assassinate, which would end Directorio's Control (R 4.4.1).
        let mut guarded = prepared.clone();
        guarded
            .spaces
            .iter_mut()
            .find(|space| space.id == "camaguey-province")
            .unwrap()
            .pieces
            .push(crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: crate::State::Ordinary,
                count: 1,
            });
        let assassinate = [
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
            "directorio:assassinate:target:government:troops",
        ];
        let [open, at, target] = assassinate;
        let routes = [
            Route {
                name: "Rally after Subvert",
                start: &prepared,
                actions: &[
                    "directorio:rally",
                    "subvert",
                    "subvert:camaguey-province",
                    "paid-rally:la-habana:place:1",
                ],
                open: &[SUBVERT, RALLY],
                finish: "paid-rally:finish",
                ended: &[SUBVERT, RALLY],
            },
            Route {
                name: "Rally before Subvert",
                start: &prepared,
                actions: &[
                    "directorio:rally",
                    "paid-rally:la-habana:place:1",
                    "subvert",
                    "subvert:camaguey-province",
                ],
                open: &[RALLY, SUBVERT],
                finish: "paid-rally:finish",
                ended: &[RALLY, SUBVERT],
            },
            Route {
                name: "March after Subvert",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "subvert",
                    "subvert:camaguey-province",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                ],
                open: &[SUBVERT],
                finish: "march:finish",
                ended: &[
                    SUBVERT,
                    ("march-paid", "Paid 1 Resource total"),
                    TO_LA_HABANA,
                ],
            },
            Route {
                name: "Subvert between two moves",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                    "march:resolve-plan",
                    "subvert",
                    "subvert:camaguey-province",
                    "march:origin:camaguey-province",
                    "march:destination:oriente",
                    "march:group:1:0",
                ],
                open: &[
                    ("march-paid", "Paid 1 Resource total"),
                    TO_LA_HABANA,
                    SUBVERT,
                ],
                finish: "march:finish",
                ended: &[
                    ("march-paid", "Paid 2 Resources total"),
                    TO_LA_HABANA,
                    SUBVERT,
                    (
                        "march-move:1",
                        "Camagüey Province → Oriente · 1 Underground",
                    ),
                ],
            },
            Route {
                name: "a moved Guerrilla returned to Available",
                start: &prepared,
                actions: &[
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                    "march:group:2:0",
                    "march:resolve-plan",
                    "remove",
                    "remove:la-habana:underground:1",
                    "done-removal",
                ],
                open: &[("march-paid", "Paid 1 Resource total"), TO_LA_HABANA],
                finish: "march:finish",
                ended: &[("march-paid", "Paid 1 Resource total"), TO_LA_HABANA],
            },
            Route {
                name: "Terror after Assassinate",
                start: &guarded,
                actions: &[
                    "directorio:terror",
                    open,
                    at,
                    target,
                    "terror:camaguey-province",
                ],
                open: &[TROOP, TERROR],
                finish: "terror:finish",
                ended: &[TROOP, TERROR],
            },
            Route {
                name: "Terror before Assassinate",
                start: &guarded,
                actions: &[
                    "directorio:terror",
                    "terror:camaguey-province",
                    open,
                    at,
                    target,
                ],
                open: &[TERROR, TROOP],
                finish: "terror:finish",
                ended: &[TERROR, TROOP],
            },
        ];
        for route in routes {
            let game = route.play_after(&AFTER_EVENT);
            // Card 18 says nothing of it.
            let game = submitted(game, &["advance-card"]);
            assert_eq!(open_steps(&game), [], "{}, card 18", route.name);
        }
    }

    /// #791: both panels of 26July's March and Rally list Infiltrate where it came: "immediately
    /// before, during, or immediately after" its Operation (R 4.1), and whether its cube was
    /// removed or replaced (R 4.3.1). *Election* prints 26July last, so its Operation
    /// settles the card once the others have Passed.
    #[test]
    fn m26_s_infiltrate_stands_where_it_was_taken() {
        const REMOVED: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · removed 1 Police cube",
        );
        const REPLACED: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · replaced 1 Police cube with 1 Guerrilla",
        );
        const TROOP: (&str, &str) = (
            "infiltrate-done",
            "Infiltrate in Santiago de Cuba · removed 1 Troop",
        );
        const RALLY: (&str, &str) = (
            "rally-record:matanzas",
            "Matanzas · paid 1 Resource · placed 1 Underground Guerrilla",
        );
        const ONE: (&str, &str) = ("march-paid", "Paid 1 Resource total");
        const TWO: (&str, &str) = ("march-paid", "Paid 2 Resources total");
        const TO_MATANZAS: (&str, &str) = ("march-move:0", "La Habana → Matanzas · 1 Underground");
        const TO_ORIENTE: (&str, &str) =
            ("march-move:1", "Sierra Maestra → Oriente · 2 Underground");
        const FROM_LA_HABANA: [&str; 3] = [
            "march:origin:la-habana",
            "march:destination:matanzas",
            "march:group:1:0",
        ];
        const REMOVE: [&str; 2] = ["infiltrate", "infiltrate:santiago:remove"];
        const REPLACE: [&str; 2] = ["infiltrate", "infiltrate:santiago:replace"];
        let rally: &[&str] = &["rally"];
        let place: &[&str] = &["paid-rally:matanzas:place:1"];
        let march: &[&str] = &["march"];
        let resolve: &[&str] = &["march:resolve-plan"];
        let to_oriente: &[&str] = &[
            "march:origin:sierra-maestra",
            "march:destination:oriente",
            "march:group:2:0",
        ];
        let standard = dealt(7);
        // Without Police there, Infiltrate takes a Troop.
        let mut troops = standard.clone();
        let mut spaces = troops.spaces.iter_mut();
        let santiago = spaces.find(|space| space.id == "santiago").unwrap();
        santiago.pieces.retain(|g| g.kind != crate::Kind::Police);
        let routes = [
            Route {
                name: "Rally after Infiltrate",
                start: &standard,
                actions: &[rally, &REPLACE, place].concat(),
                open: &[REPLACED, RALLY],
                finish: "paid-rally:finish",
                ended: &[REPLACED, RALLY],
            },
            Route {
                name: "Rally before Infiltrate",
                start: &standard,
                actions: &[rally, place, &REMOVE].concat(),
                open: &[RALLY, REMOVED],
                finish: "paid-rally:finish",
                ended: &[RALLY, REMOVED],
            },
            Route {
                name: "March after Infiltrate",
                start: &standard,
                actions: &[march, &REPLACE, &FROM_LA_HABANA].concat(),
                open: &[REPLACED],
                finish: "march:finish",
                ended: &[REPLACED, ONE, TO_MATANZAS],
            },
            Route {
                name: "Infiltrate between two moves",
                start: &standard,
                actions: &[march, &FROM_LA_HABANA, resolve, &REMOVE, to_oriente].concat(),
                open: &[ONE, TO_MATANZAS, REMOVED],
                finish: "march:finish",
                ended: &[TWO, TO_MATANZAS, REMOVED, TO_ORIENTE],
            },
            Route {
                name: "March before Infiltrate",
                start: &standard,
                actions: &[march, &FROM_LA_HABANA, to_oriente, resolve, &REPLACE].concat(),
                open: &[TWO, TO_MATANZAS, TO_ORIENTE, REPLACED],
                finish: "march:finish",
                ended: &[TWO, TO_MATANZAS, TO_ORIENTE, REPLACED],
            },
            Route {
                name: "a Troop",
                start: &troops,
                actions: &[march, &REMOVE, &FROM_LA_HABANA].concat(),
                open: &[TROOP],
                finish: "march:finish",
                ended: &[TROOP, ONE, TO_MATANZAS],
            },
        ];
        for route in routes {
            route.play_after(&["government:pass", "directorio:pass", "syndicate:pass"]);
        }
    }

    /// #813: Assassinate says that it closed a Casino, and who holds the Cash it commandeered
    /// (R 4.4.3).
    #[test]
    fn assassinate_says_what_it_closed_and_where_the_cash_went() {
        for (target, did) in [
            (
                &["directorio:assassinate:target:syndicate:open-casino"][..],
                pairs(&[(
                    "assassinate-done",
                    "Assassinate in Camagüey Province · closed 1 Syndicate Casino",
                )]),
            ),
            (
                &[
                    "directorio:assassinate:target:government:troops:1",
                    "directorio:assassinate:cash:remove",
                    "directorio:assassinate:commandeer:directorio:active",
                ],
                pairs(&[
                    (
                        "assassinate-done",
                        "Assassinate in Camagüey Province · removed 1 Government Troop",
                    ),
                    (
                        "assassinate-cash-done",
                        "Directorio owns 2 Cash. It goes under Directorio's Guerrilla.",
                    ),
                ]),
            ),
        ] {
            let mut game = Game::opening();
            crate::game::prepare_cash_and_casinos(&mut game);
            let game = submitted(game, &AFTER_EVENT);
            let game = submitted(
                game,
                &[
                    "directorio:terror",
                    "terror:camaguey-province",
                    "directorio:assassinate",
                    "directorio:assassinate:space:camaguey-province",
                ],
            );
            let game = submitted(game, target);
            assert_eq!(open_steps(&game)[1..], did, "open");
            let game = submitted(game, &["terror:finish"]);
            assert_eq!(ended_steps(&game)[1..], did, "ended");
        }
    }

    /// #813: Directorio's Terror says all it did in a space on one drawn line (the owner's
    /// choice of 2026-12-27), also with the longest level and with no marker left. So the
    /// longest list, Terror in all 13 spaces and then Assassinate with Cash,
    /// whose transfers the open panel offers too, keeps that panel inside the window whoever
    /// plays Directorio, and the ended panel keeps its size.
    #[test]
    fn terror_in_every_space_takes_one_line_in_each_and_fits_the_window() {
        for markers_left in [true, false] {
            let mut start = crate::Start::prepared(5);
            start.resources[Faction::Directorio.index()] = 13;
            let mut actions = vec!["directorio:terror".to_owned()];
            for space in &mut start.spaces {
                let santiago = space.id == "santiago";
                space.pieces.retain(|g| g.faction != Faction::Directorio);
                space.pieces.push(crate::Group {
                    faction: Faction::Directorio,
                    kind: crate::Kind::Guerrilla,
                    state: crate::State::Underground,
                    count: 1 + u8::from(santiago),
                });
                if space.population > 0 {
                    space.support = -2;
                }
                if santiago {
                    space.cash = vec![crate::game::CashHolder {
                        faction: Faction::Government,
                        kind: crate::Kind::Troops,
                        state: crate::State::Ordinary,
                        cash: 2,
                    }];
                }
                if space.id == "havana" && !markers_left {
                    space.terror = crate::MARKER_SUPPLY;
                }
                actions.push(format!("terror:{}", space.id));
            }
            actions.extend(
                [
                    "directorio:assassinate",
                    "directorio:assassinate:space:santiago",
                    "directorio:assassinate:target:government:troops:1",
                    "directorio:assassinate:cash:remove",
                    "directorio:assassinate:commandeer:directorio:active",
                ]
                .map(String::from),
            );
            let actions: Vec<&str> = actions.iter().map(String::as_str).collect();
            let game = submitted(start.game().unwrap(), &AFTER_EVENT);
            let game = submitted(game, &actions);
            let view = game.observe();
            let [done] = &choice::panel_lines(&view).lists[..] else {
                panic!("one DONE list");
            };
            assert_eq!(done.items.len(), 15);
            let words = done.items.iter().map(|item| item.words());
            let two_lines: Vec<_> = words.filter(|words| words.contains('\n')).collect();
            assert_eq!(two_lines, [""; 0]);
            let human = Interface::default();
            let mut agent = Interface::default();
            agent.seats[Faction::Directorio.index()] = crate::faction_seats::SeatState::Thinking;
            for ui in [&human, &agent] {
                let extents = choice::panel_extents(&view, ui);
                assert!(
                    extents.bottom <= super::super::results::WINDOW_HEIGHT,
                    "{extents:?}"
                );
            }
            let ended = submitted(game, &["terror:finish"]).observe();
            assert_eq!(ended_growth(&ended, &human), 0.);
        }
    }

    /// #791: the longest lists of 26July's March: 14 Guerrillas in as many groups (R 3.3.2),
    /// then an Infiltrate that places the last one (R 4.3.1), which leaves in a 15th group.
    /// With the moves committed, the open panel keeps its list and its rows inside the window
    /// whoever plays 26July, and the ended one keeps its size. `planned` measures the panel while
    /// as many groups are still planned.
    #[test]
    fn m26_s_longest_march_lists_every_step_inside_the_window() {
        let mut start = dealt(7);
        start.resources[Faction::M26.index()] = 49;
        for space in &mut start.spaces {
            space.support = 0;
            space.pieces.retain(|g| g.faction != Faction::M26);
            // Santiago adjoins one space, where its new Guerrilla goes.
            let count = match space.id.as_str() {
                "santiago" => continue,
                "las-villas" => 3,
                _ => 1,
            };
            space.pieces.push(crate::Group {
                faction: Faction::M26,
                kind: crate::Kind::Guerrilla,
                state: crate::State::Underground,
                count,
            });
        }
        let mut game = submitted(
            start.game().unwrap(),
            &[
                "government:pass",
                "directorio:pass",
                "syndicate:pass",
                "march",
            ],
        );
        let first = |game: &Game, step: &str| {
            let choices = game.observe().choices;
            let mut offered = choices.iter().filter(|c| c.supported);
            let choice = offered.find(|c| c.action().starts_with(step));
            choice.map(|c| c.action().to_owned())
        };
        for _ in 0..14 {
            for step in ["march:origin:", "march:destination:"] {
                let choice = first(&game, step).expect(step);
                game = submitted(game, &[&choice]);
            }
            // One Guerrilla to a group, also from Las Villas.
            for fewer in ["march:quantity:0:2", "march:quantity:0:1"] {
                if first(&game, fewer).is_some() {
                    game = submitted(game, &[fewer]);
                }
            }
            game = submitted(game, &["march:group:1:0"]);
        }
        let infiltrate = [
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
        ];
        let game = submitted(game, &infiltrate);
        // What it paid, the groups and Infiltrate.
        assert_eq!(open_steps(&game).len(), 16);
        let view = game.observe();
        let mut agent = Interface::default();
        agent.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
        let human = Interface::default();
        for ui in [&human, &agent] {
            let extents = choice::panel_extents(&view, ui);
            assert!(
                extents.bottom <= super::super::results::WINDOW_HEIGHT,
                "{extents:?}"
            );
        }
        let last = [
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:group:1:0",
            "march:finish",
        ];
        let game = submitted(game, &last);
        assert_eq!(ended_steps(&game).len(), 17);
        assert_eq!(ended_growth(&game.observe(), &human), 0.);
    }

    /// #813: a list too long for the ended panel extends it downward, and the advance stands 16
    /// reference px below the last line, as the decision panel's commit does (the owner's choice
    /// of 2026-12-27). No March moves as many groups as this one is given here.
    #[test]
    fn a_long_list_grows_the_ended_panel_below_its_last_line() {
        let game = submitted(dealt(40).game().unwrap(), &LIMITED_ON_40);
        let march = [
            "directorio:march",
            "march:origin:havana",
            "march:destination:la-habana",
            "march:quantity:0:1",
            "march:group:1:0",
            "march:finish",
        ];
        let mut view = submitted(game, &march).observe();
        let human = Interface::default();
        assert_eq!(ended_growth(&view, &human), 0.);

        let moved = view.committed_steps.last().unwrap().clone();
        view.committed_steps.extend(vec![moved; 24]);
        let last = ry(ending(&view).unwrap().column.bottom.unwrap());
        let commit = ry(acb::COMMIT[1]);
        assert!(last > commit, "the list must pass the advance: {last}");
        let growth = ended_growth(&view, &human);
        assert!(
            (commit + growth - last - 16.).abs() < 0.05,
            "the advance at {} for a last line ending at {last}",
            commit + growth
        );
    }

    /// Card 17 settled by Government's 2nd Eligible Assault shows that Assault, whatever
    /// the 1st Eligible did (#524): a Limited Assault after 26July's Terror, named
    /// Limited in the heading (repair C of #521), and an ordinary Assault in the Operation +
    /// Special Activity box after the Event.
    #[test]
    fn a_settling_card_17_assault_shows_government_s_assault() {
        let settled = |heading: &str, actions: &[&str]| {
            let mut game = Game::opening();
            for action in actions {
                let view = game.observe();
                game.submit(
                    view.owner,
                    view.revision,
                    &format!("{}:{action}", view.revision),
                )
                .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let view = game.observe();
            let ended = ending(&view).expect("card 17 settled");
            assert_eq!(ended.heading, heading);
            assert_eq!(ended.faction, Faction::Government);
            format!("{:?}", read(&ended))
        };
        let limited = settled(
            "Government · Limited Assault ended",
            &[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
                "directorio:pass",
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
            ],
        );
        assert!(limited.contains("Recorded Limited Operation"), "{limited}");
        assert!(limited.contains("Havana"), "{limited}");
        let after_event = settled(
            "Government · Assault ended",
            &[
                "event:shaded",
                "resolve-shaded",
                "directorio:pass",
                "government:assault",
                // Finish waits for a paid space (#563).
                "assault:havana:none",
                "end-assault",
            ],
        );
        assert!(
            after_event.contains("Took the Operation after the Event box"),
            "{after_event}"
        );
        assert!(
            after_event.contains("26July executed the shaded Event"),
            "{after_event}"
        );
    }

    #[test]
    fn event_preview_names_the_next_faction() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        let mut view = game.observe();
        // Kidnap has yet to end the Operation. Its preview still knows which
        // faction is 2nd Eligible, through the current eligibility record.
        view.eligibility.second = Some(Faction::Syndicate);
        let kidnap = tag(&view, &Interface::default(), "kidnap").unwrap();
        assert!(
            kidnap
                .entries
                .iter()
                .any(|e| e.label == "EVENT FOR SYNDICATE")
        );

        for (revision, action) in
            (1u64..).zip(["kidnap", "kidnap:roll", "terror:santiago:opposition"])
        {
            game.submit(Faction::M26, revision, &format!("{revision}:{action}"))
                .unwrap();
        }
        let mut view = game.observe();
        let end = view
            .choices
            .iter_mut()
            .find(|c| c.action() == "terror:finish")
            .unwrap();
        end.preview.as_mut().unwrap().next.as_mut().unwrap().faction = Faction::Government;
        let end = tag(&view, &Interface::default(), "terror:finish").unwrap();
        assert!(
            end.entries
                .iter()
                .any(|e| e.label == "EVENT FOR GOVERNMENT")
        );
    }

    /// Each resolved Terror is a record line in the first section, in the order
    /// resolved, with what the authority recorded it paid (#171); a Terror marker alone
    /// makes no record. The Finish Terror row words the authority's record.
    #[test]
    fn the_first_section_records_each_resolved_terror_and_what_it_paid() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(5));
        game.submit(Faction::M26, 1, "1:kidnap").unwrap();
        game.submit(Faction::M26, 2, "2:kidnap:roll").unwrap();
        game.submit(Faction::M26, 3, "3:terror:santiago:opposition")
            .unwrap();
        let mut view = game.observe();
        assert_eq!(
            view.resolved,
            [crate::Resolved {
                space: "santiago".into(),
                paid: 1,
                marker: true,
            }]
        );
        let record = |view: &Observation| {
            lines(view)
                .into_iter()
                .filter(|(part, _)| part.starts_with("terror-record:"))
                .collect::<Vec<_>>()
        };
        assert_eq!(lines(&view)[0].1, MAP_LINE);
        // The Operation's spaces first, in the order resolved, then its Special
        // Activity: the Kidnap rolled before Santiago's Terror is the last item.
        assert_eq!(
            lines(&view).last().unwrap(),
            &(
                "kidnap-record".to_owned(),
                view.kidnap.as_ref().unwrap().done("Santiago de Cuba").text
            )
        );
        // R 3.3.4 for 26July: Activate 1 Underground Guerrilla, place a Terror marker
        // and shift toward Active Opposition: Santiago, Neutral at the opening, ends at
        // Passive Opposition.
        let did = " · 1 Guerrilla Activated · Terror marker placed · now Passive Opposition";
        assert_eq!(
            record(&view),
            [(
                "terror-record:santiago".to_owned(),
                format!("Terror in Santiago de Cuba · paid 1 Resource{did}")
            )]
        );
        assert_eq!(
            step(&steps(&view), "terror:finish").status,
            Status::Note("records Operation + Special Activity".into(), false)
        );
        // What it paid is the authority's record, not the cost of a Terror.
        view.resolved[0].paid = 2;
        assert_eq!(
            record(&view)[0].1,
            format!("Terror in Santiago de Cuba · paid 2 Resources{did}")
        );
        // In the order resolved, not the map's order.
        view.resolved.insert(
            0,
            crate::Resolved {
                space: "oriente".into(),
                paid: 1,
                marker: true,
            },
        );
        let spaces: Vec<String> = record(&view)
            .iter()
            .map(|(_, w)| w.split(" · ").next().unwrap().to_owned())
            .collect();
        assert_eq!(spaces, ["Terror in Oriente", "Terror in Santiago de Cuba"]);
        // A marker on the map is not a record; the popover keeps the resolution as
        // history even without its marker.
        use super::super::popover::Mark;
        let santiago = |view: &Observation| {
            let card = super::super::popover::content(view, "santiago", None).unwrap();
            card.rows.iter().find(|r| r.head == "Terror").unwrap().mark
        };
        let mut no_marker = game.observe();
        no_marker
            .spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .terror = 0;
        assert_eq!(santiago(&no_marker), Mark::Done);
        let mut unrecorded = game.observe();
        unrecorded.resolved.clear();
        assert!(record(&unrecorded).is_empty());
        assert_eq!(santiago(&unrecorded), Mark::Unavailable);
    }

    /// The first section's lines wait with the steps while removal mode or a transfer
    /// holds the panel, and stay lit while Kidnap is open, as the target rows did.
    #[test]
    fn the_first_section_s_lines_wait_with_removal_and_the_transfer() {
        for (action, wait) in [("kidnap", false), ("remove", true), ("transfer", true)] {
            let mut game = crate::terror_chosen(Game::opening());
            // A removal waits for the Resource Terror's first space needs (#563).
            game.submit(Faction::M26, 1, "1:transfer").unwrap();
            game.submit(Faction::M26, 2, "2:ask:3:1").unwrap();
            game.submit(Faction::Syndicate, 3, "3:authorize:1").unwrap();
            game.submit(Faction::M26, 4, &format!("4:{action}"))
                .unwrap();
            assert_eq!(lines_wait(mode(&game.observe())), wait, "{action}");
        }
    }

    /// #433: Card 21 ended panel after Directorio Passes (from both unshaded and shaded
    /// Fangio, and at the 49-Resource cap): shows Pass record, Resource change, all four
    /// card 22 Eligibility items, Raúl in preview, and Government's earlier Fangio Event
    /// retained as context.
    #[test]
    fn card_21_pass_ended_panel_shows_pass_eligibility_and_fangio_context() {
        for (shaded, capped) in [(false, false), (true, false), (true, true)] {
            let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
            for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
                .iter()
                .copied()
                .chain([
                    "event:shaded",
                    "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                    "syndicate:construct",
                    "construct:las-villas:place",
                    "end-construct",
                    "advance-card",
                ])
            {
                game.apply(action).unwrap();
            }
            if shaded {
                for action in [
                    "event:shaded",
                    "fangio:shaded:open:las-villas",
                    "fangio:shaded:cash:havana:directorio:underground",
                    "fangio:shaded:commit",
                ] {
                    game.apply(action).unwrap();
                }
            } else {
                game.apply("event:unshaded").unwrap();
                game.apply("fangio:shift:havana").unwrap();
            }
            if capped {
                game.resources[Faction::Directorio.index()] = 49;
            }
            game.apply("directorio:pass").unwrap();
            let view = game.observe();
            assert!(!decision_panel(&view));
            let ended = ending(&view).expect("card 21 Pass draws ended panel");
            assert_eq!(ended.heading, "Directorio · passed");
            assert_eq!(ended.faction, Faction::Directorio);
            assert!(
                ended.subtitle.contains("Card 22 remains the preview"),
                "{}",
                ended.subtitle
            );
            let done_items: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.words())
                .collect();
            let expected_res = if capped {
                "Directorio Resources 49 → 49"
            } else {
                "Directorio Resources 4 → 5"
            };
            assert!(done_items.contains(&expected_res), "{done_items:?}");
            assert!(
                done_items.contains(&"Recorded Pass (R 2.3.3)"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Government · Ineligible for card 22 · executed the Event"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"26July · Eligible for card 22 · took no Operation or Event"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Directorio · Eligible for card 22 · Passed"),
                "{done_items:?}"
            );
            assert!(
                done_items
                    .contains(&"Syndicate · Eligible for card 22 · took no Operation or Event"),
                "{done_items:?}"
            );
            let notes: Vec<(&str, &str)> = ended
                .column
                .lines
                .iter()
                .map(|l| (l.name.as_str(), l.words.as_str()))
                .collect();
            assert!(
                notes
                    .iter()
                    .any(|(part, text)| *part == "ended-note:earlier-action"
                        && text.starts_with("Government executed the ")),
                "{notes:?}"
            );
            assert_eq!(
                notes
                    .iter()
                    .any(|(part, _)| *part == "ended-note:resource-cap"),
                capped,
                "{notes:?}"
            );
        }
    }

    #[test]
    fn card_21_rally_ended_panel_names_its_box_and_fangio_s_context() {
        // Finish needs a paid space (#563), so every ended Rally paid for one.
        for (paid_actions, expect_rally_none) in [
            (&["paid-rally:camaguey-province:place:0"][..], true),
            (
                &[
                    "paid-rally:camaguey-province:place:2",
                    "paid-rally:matanzas:place:1",
                ][..],
                false,
            ),
        ] {
            let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
            for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
                .iter()
                .copied()
                .chain([
                    "event:shaded",
                    "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                    "syndicate:construct",
                    "profit",
                    "profit:side:close",
                    "profit:close:la-habana:casino:1",
                    "profit:commit",
                    "construct:las-villas:place",
                    "end-construct",
                    "advance-card",
                    "event:shaded",
                    "fangio:shaded:open:la-habana",
                    "fangio:shaded:open:las-villas",
                    "fangio:shaded:commit",
                    "directorio:rally",
                ])
                .chain(paid_actions.iter().copied())
                .chain(["paid-rally:finish"])
            {
                game.apply(action)
                    .unwrap_or_else(|e| panic!("{action}: {e}"));
            }
            let view = game.observe();
            assert!(!decision_panel(&view));
            let ended = ending(&view).expect("card 21 Rally draws ended panel");
            assert_eq!(ended.heading, "Directorio · Rally finished");
            assert_eq!(ended.faction, Faction::Directorio);
            assert!(
                ended.subtitle.contains("Card 22 remains the preview"),
                "{}",
                ended.subtitle
            );
            let done_parts: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.name.as_str())
                .collect();
            assert!(done_parts.contains(&"box-record"), "{done_parts:?}");
            let done_items: Vec<&str> = ended.column.lists[0]
                .items
                .iter()
                .map(|l| l.words())
                .collect();
            assert!(
                done_items.contains(&"Directorio · Ineligible for card 22 · executed Rally"),
                "{done_items:?}"
            );
            assert!(
                done_items.contains(&"Government · Ineligible for card 22 · executed the Event"),
                "{done_items:?}"
            );
            let notes: Vec<(&str, &str)> = ended
                .column
                .lines
                .iter()
                .map(|l| (l.name.as_str(), l.words.as_str()))
                .collect();
            assert!(
                notes.iter().all(|(p, _)| *p != "ended-note:none-paid"),
                "{notes:?}"
            );
            assert_eq!(
                notes
                    .iter()
                    .any(|(p, _)| *p == "ended-note:rally-none:camaguey-province"),
                expect_rally_none,
                "{notes:?}"
            );
            assert!(
                notes.iter().any(|(p, _)| *p == "ended-note:left"),
                "{notes:?}"
            );
            assert!(
                notes.iter().any(|(p, t)| *p == "ended-note:earlier-action"
                    && *t == "Government executed the shaded Event (R 2.3.4)."),
                "{notes:?}"
            );
        }
    }

    /// #503 review fix: when Syndicate's 2nd Eligible Pass settles card 17 after a 1st
    /// Eligible Event (`26July Pass -> Directorio Pass -> Government shaded -> Syndicate Pass`),
    /// the ended panel attributes settlement to Syndicate's Pass (`Syndicate · passed`), not
    /// `"Government · Event complete"`.
    #[test]
    fn card_17_pass_after_first_eligible_event_attributes_ended_panel_to_passer() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "event:shaded",
            "resolve-shaded",
            "syndicate:pass",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        assert!(!decision_panel(&view));
        let ended = ending(&view).expect("card 17 Pass-settled ended panel");
        assert_eq!(ended.heading, "Syndicate · passed");
        assert_eq!(ended.faction, Faction::Syndicate);
        let (done, notes) = read(&ended);
        assert_eq!(
            done,
            pairs(&[
                ("resources-record:syndicate", "Syndicate Resources 15 → 16"),
                (
                    "standing-record:syndicate",
                    "Syndicate 3 → 3 (margin -15 → -14)"
                ),
                ("box-record", "Recorded Pass (R 2.3.3)"),
                (
                    "eligibility-record:government",
                    "Government · Ineligible for card 18 · executed the Event"
                ),
                (
                    "eligibility-record:26july",
                    "26July · Ineligible for card 18 · shaded Alberto Bayo keeps it Ineligible"
                ),
                (
                    "eligibility-record:directorio",
                    "Directorio · Eligible for card 18 · Passed"
                ),
                (
                    "eligibility-record:syndicate",
                    "Syndicate · Eligible for card 18 · Passed"
                ),
            ])
        );
        assert!(
            notes
                .iter()
                .any(|(name, words)| name == "ended-note:earlier-action"
                    && words == "Government executed the shaded Event (R 2.3.4)."),
            "{notes:?}"
        );
    }

    /// Every heading that an ended panel can have, for each faction and each action it may take
    /// (R 2.3.3–2.3.5, 3.2–3.3, 4.1–4.5), stands on one line and ends at least 12 reference px
    /// inside the panel's right edge. A second line would be drawn over the subtitle (#832).
    #[test]
    fn every_ended_heading_takes_one_line_inside_the_panel() {
        use crate::Operation::{self, *};
        use crate::SpecialActivity::{self, *};
        use crate::{CardAction, CardActionKind};

        /// An Operation and the Special Activities that may accompany it.
        type Accompanied = (Operation, &'static [SpecialActivity]);
        const GOVERNMENT: &[SpecialActivity] = &[Transport, AirStrike, Reprisal];
        const SYNDICATE: &[SpecialActivity] = &[Profit, Muscle, Bribe];
        let operations: [(Faction, &[Accompanied]); 4] = [
            (
                Faction::Government,
                &[
                    (Train, &[Transport]),
                    (Garrison, GOVERNMENT),
                    (Sweep, GOVERNMENT),
                    (Assault, GOVERNMENT),
                ],
            ),
            (
                Faction::M26,
                &[
                    (Rally, &[Infiltrate]),
                    (March, &[Infiltrate]),
                    (Attack, &[Ambush]),
                    (Terror, &[Kidnap]),
                ],
            ),
            (
                Faction::Directorio,
                &[
                    (Rally, &[Subvert]),
                    (March, &[Subvert]),
                    (Attack, &[Ambush]),
                    (Terror, &[Assassinate]),
                ],
            ),
            (
                Faction::Syndicate,
                &[
                    (Rally, SYNDICATE),
                    (March, SYNDICATE),
                    (Terror, &[Bribe]),
                    (Construct, SYNDICATE),
                ],
            ),
        ];

        // A card settled by a Rally, whose panel is worded from the Rally's own record.
        let mut start = crate::Start::prepared(5);
        start.eligible = [false, true, false, false];
        start.resources = [9; 4];
        let mut game = start.game().unwrap();
        for action in ["rally", "paid-rally:oriente:place:1", "paid-rally:finish"] {
            game.apply(action).unwrap();
        }
        let settled = game.observe();
        let mut headings = std::collections::BTreeSet::new();
        for (faction, operations) in operations {
            let (other, operation) = match faction {
                Faction::Government => (Faction::M26, Terror),
                _ => (Faction::Government, Train),
            };
            let first = CardAction {
                faction: other,
                kind: CardActionKind::OperationOnly(operation),
            };
            let event = CardAction {
                faction: other,
                kind: CardActionKind::Event(None),
            };
            let mut ends = |before: Option<CardAction>, kind| {
                let mut view = settled.clone();
                view.paid_rally.as_mut().unwrap().faction = faction;
                view.eligibility.card_actions = before.into_iter().collect();
                let last = CardAction { faction, kind };
                view.eligibility.card_actions.push(last);
                headings.insert(ending(&view).unwrap().heading);
            };
            ends(None, CardActionKind::Pass { from: 1, to: 2 });
            ends(None, CardActionKind::Event(None));
            for &(operation, activities) in operations {
                ends(None, CardActionKind::OperationOnly(operation));
                ends(Some(first), CardActionKind::LimitedOperation(operation));
                let taken = activities.iter().copied().map(Some);
                for special_activity in taken.chain([None]) {
                    let kind = CardActionKind::OperationAfterEvent {
                        operation,
                        special_activity,
                    };
                    ends(Some(event), kind);
                }
                for &special_activity in activities {
                    let kind = CardActionKind::OperationWithSpecialActivity {
                        operation,
                        special_activity,
                    };
                    ends(None, kind);
                }
            }
        }
        for expected in [
            "Government · passed",
            "26July · Event complete",
            "Syndicate · Limited Construct",
            "Directorio · Limited Rally finished",
            "Government · Garrison with Air Strike ended",
            "Government · Garrison with Transport ended",
        ] {
            assert!(headings.contains(expected), "{expected}: {headings:#?}");
        }

        let [left, _, room] = fig::HEADING;
        let [panel, _, across, _] = PANEL;
        let wrong: Vec<_> = headings
            .iter()
            .map(|heading| {
                let size = acb::HEADING_SIZE;
                let wide = line_width(Face::Regular, size, heading);
                let clear = panel + across - rx(left) - rs(wide);
                (heading, wide, clear)
            })
            .filter(|(_, wide, clear)| *wide > room || *clear < 12.)
            .collect();
        assert!(wrong.is_empty(), "wider than {room}: {wrong:#?}");
    }

    /// Whoever's action settles card 17, the panel names that action and says that the card
    /// is complete: a faction Eligible alone, a last Pass, and Directorio's Limited Terror
    /// after 26July's Terror, which the app's own opening reaches (#787).
    #[test]
    fn whoever_settles_card_17_owns_its_ended_panel() {
        const ALL: [bool; 4] = [true; 4];
        const M26: [bool; 4] = [false, true, false, false];
        const DIRECTORIO: [bool; 4] = [false, false, true, false];
        let cases: [([bool; 4], &[&str], &str, &str); 8] = [
            (M26, &["pass"], "26July · passed", "Recorded Pass (R 2.3.3)"),
            (
                M26,
                &["terror", "terror:oriente:opposition", "terror:finish"],
                "26July · Terror ended",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                M26,
                &["rally", "paid-rally:oriente:place:1", "paid-rally:finish"],
                "26July · Rally finished",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                DIRECTORIO,
                &["directorio:terror", "terror:havana", "terror:finish"],
                "Directorio · Terror ended",
                "Recorded Operation Only (R 2.3.4)",
            ),
            (
                [true, false, false, false],
                &["government:pass"],
                "Government · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                [true, true, false, false],
                &["pass", "government:pass"],
                "Government · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                [false, false, true, true],
                &["directorio:pass", "syndicate:pass"],
                "Syndicate · passed",
                "Recorded Pass (R 2.3.3)",
            ),
            (
                ALL,
                &[
                    "terror",
                    "terror:oriente:opposition",
                    "terror:finish",
                    "directorio:terror",
                    "terror:havana",
                    "terror:finish",
                ],
                "Directorio · Limited Terror ended",
                "Recorded Limited Operation (R 2.3.4–5)",
            ),
        ];
        for (eligible, route, heading, record) in cases {
            let mut start = crate::Start::prepared(5);
            start.eligible = eligible;
            start.resources = [9; 4];
            let mut game = start.game().unwrap();
            for action in route {
                game.apply(action).unwrap();
            }
            let view = game.observe();
            assert!(view.eligibility.next_card.is_some(), "{route:?}");
            let ended = ending(&view).unwrap_or_else(|| panic!("{route:?} ends in a panel"));
            assert_eq!(ended.heading, heading);
            assert_eq!(
                ended.subtitle,
                "Card 17 complete · Eligibility adjusted (R 2.3.7)\nCard 18 remains the preview"
            );
            let (done, notes) = read(&ended);
            assert!(
                done.contains(&("box-record".into(), record.into())),
                "{done:?}"
            );
            let adjusted = done
                .iter()
                .filter(|(name, _)| name.starts_with("eligibility"));
            assert_eq!(adjusted.count(), 4, "{done:?}");
            let passes = ["", "one Pass", "two Passes"];
            let no_event = format!(
                "Card 17 settled without an Event after {}; all four factions are Eligible for Pact of Caracas.",
                passes[route.len().min(2)]
            );
            let says = notes.contains(&("ended-note:no-event".into(), no_event));
            assert_eq!(says, heading.ends_with("· passed"), "{notes:?}");
            let first = names(&notes).contains(&"ended-note:earlier-action");
            assert_eq!(first, eligible == ALL, "{notes:?}");
        }
    }

    /// The last Pass settles any card of a shuffled deck, and its panel names the card that
    /// follows. After the last card it says that the game has ended and that this build names
    /// no winner, and no Eligibility for a card that never comes.
    #[test]
    fn a_turned_card_ends_with_the_next_one_or_with_the_game() {
        let mut game = crate::Start {
            current_card: 23,
            draw_deck: vec![40],
            ..crate::Start::standard(1)
        }
        .game()
        .unwrap();
        for pass in [
            "pass",
            "syndicate:pass",
            "directorio:pass",
            "government:pass",
        ] {
            assert!(decision_panel(&game.observe()));
            game.apply(pass).unwrap();
        }
        let ended = ending(&game.observe()).unwrap();
        assert_eq!(ended.heading, "Government · passed");
        assert_eq!(
            ended.subtitle,
            "Card 23 complete · Eligibility adjusted (R 2.3.7)\nCard 40 remains the preview"
        );
        let (done, notes) = read(&ended);
        let done: Vec<_> = done.iter().map(|(_, words)| words.as_str()).collect();
        assert_eq!(
            done,
            [
                "Government Resources 15 → 18",
                "Recorded Pass (R 2.3.3)",
                "Government · Eligible for card 40 · Passed",
                "26July · Eligible for card 40 · Passed",
                "Directorio · Eligible for card 40 · Passed",
                "Syndicate · Eligible for card 40 · Passed",
            ]
        );
        assert_eq!(
            notes,
            pairs(&[(
                "ended-note:no-event",
                "Card 23 settled without an Event after four Passes; all four factions are Eligible for Ambassador Smith."
            )])
        );

        game.apply("advance-card").unwrap();
        for pass in [
            "syndicate:pass",
            "government:pass",
            "directorio:pass",
            "pass",
        ] {
            game.apply(pass).unwrap();
        }
        let view = game.observe();
        assert!(!decision_panel(&view));
        let ended = ending(&view).unwrap();
        assert_eq!(ended.heading, "26July · passed");
        assert_eq!(
            ended.subtitle,
            "Card 40 complete · The game has ended\nNo card is left to play. This build names no winner."
        );
        let (done, notes) = read(&ended);
        let done: Vec<_> = done.iter().map(|(_, words)| words.as_str()).collect();
        assert_eq!(
            done,
            ["26July Resources 11 → 12", "Recorded Pass (R 2.3.3)",]
        );
        assert_eq!(
            notes,
            pairs(&[(
                "ended-note:no-event",
                "Card 40 settled without an Event after four Passes."
            )])
        );
        assert!(choice::panel_focusable(&view, &Interface::default()).is_empty());
    }
}
