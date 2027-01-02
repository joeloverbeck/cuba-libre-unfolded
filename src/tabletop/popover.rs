//! The space popover of the selected HF-A Survey ink design (#68, #72). Clicking a selectable or blocked space opens it (#58: "clicking a
//! selectable or blocked space opens one popover"); hovering a space shows only its
//! status tag. It lists every action the rules authority offers there, each
//! with its state, and the chosen row's preview above the only button that acts, so a
//! step's consequences are visible before the committing click. Blocked rows state
//! what is missing and the in-task remedies the authority names.
//!
//! In removal mode (#73) the same card is the piece popover: clicking a removable
//! 26July piece opens it (#58 story 49), and hovering one opens nothing. It names the piece, its state and
//! space, offers a quantity for a stack, previews the removal the authority computes,
//! and acts only through Remove; Cancel closes it. The protected Guerrilla shows its
//! reason on hover, and a click on it opens nothing.
//!
//! Layout: `art/atlas/atlas-popover.figcraft`, the HF-A frames of the #66 proposal,
//! page "Popover masters (1920x1280 reference units)", frames A-P1, A-P3 to A-P7. Its
//! frames' sizes, padding, gaps and `Popover/*` text styles are implemented here in
//! reference pixels (foundation 4, "Layout authority": the first consumer implements
//! against the layout), and `atlas-popover.layout.json` records A-P1's parts.
//! The chrome is drawn from the source's production plates (card
//! with its shadow, rules, divider, chosen row, buttons, chips and stepper), exported
//! at 3x and admitted by `popover.sha256`; no fill, stroke or shadow is drawn in code
//! (foundation 4, "Authoring boundary"). The anchor dot and leader are the accepted
//! Atlas status components. Wording is presentation; every fact and number is the
//! authority's own preview, reason or remedy.
use super::palette::{INK, PAPER, PRIMARY, QUIET, RULE};
use super::pieces::{self, Body, Drawn, Setting};
use super::results::{self, LineKind, OnCommit, said};
use super::*;
use crate::game::{ActiveOperation, LaunderMenu, OperationDecision};
use crate::{
    Choice, EventProgress, Gist, Lead, NoteKind, Observation, PendingExchange, ResultItem,
    targets::{PieceState, PieceTarget, SpaceState},
};
use bevy::text::LetterSpacing;
use bevy::ui::FlexWrap;

mod casino;
mod holder;
mod paid_rally;
mod the_twelve;
use bevy::ui::widget::NodeImageMode;
use emblems::Naming;
use highlights::Targeting;

/// Layout values in reference pixels, from the A-P1/A-P3/A-P4 masters.
pub(super) mod frame {
    pub const WIDTH: f32 = 340.;
    /// The protected hover tag, A-P6.
    pub const TAG_WIDTH: f32 = 300.;
    /// The leader from the anchor dot to the card, and the dot's diameter, from the
    /// 16:9 frame's "leader (anchored to Santiago)" and "anchor dot" at its 3.2 scale.
    pub const LEADER: f32 = 39.;
    pub const DOT: f32 = 8.;
    /// Keeps the card this far inside the map and clear of the Operation panel. Not a
    /// FigCraft value: the layout places its one 16:9 card by hand (about 3 reference
    /// pixels from the panel there), so this is the runtime's placement margin for
    /// every space and size, an implementation judgement of #72.
    pub const MARGIN: f32 = 8.;
    /// A row's preview lines, `Popover/Regular 12.5` (bold for the outcome), and its
    /// rule notes, Regular 11 (`art/atlas/HIGHLIGHTS.md`, A-P1 rows).
    pub const LINE_SIZE: f32 = 12.5;
    pub const NOTE_SIZE: f32 = 11.;
    /// The card's subtitle size (`Regular 11`, same scale as rule notes).
    pub const SUBTITLE_SIZE: f32 = 11.;
    /// The committing button's label size (`Bold 14`) and horizontal padding (`12 px` each side).
    pub const BUTTON_SIZE: f32 = 14.;
    pub const BUTTON_PAD_X: f32 = 12.;
    /// The text's inset from the card's sides, and the header's space below the rule.
    pub const INSET: f32 = 14.;
    pub const TOP: f32 = 9.;
    /// The rule's height.
    pub const RULE: f32 = 3.;
    /// The text column of a 340-wide card, inside its 1 px stroke and its insets, in
    /// which a line breaks where its next unit would not fit (#362); and a chosen
    /// row's preview's indent within it.
    pub const TEXT: f32 = WIDTH - 2. - 2. * INSET;
    pub const PREVIEW_INDENT: f32 = 18.;
    /// D · Ruled headings in a row's preview (#362, the frame "A-P8 La Habana
    /// Construct, ON COMMIT (#362)"): a list's heading in bold small capitals and its
    /// letter spacing, and the gap from the heading to the list.
    pub const CAPS_SIZE: f32 = 10.;
    pub const CAPS_SPACING: f32 = 0.8;
    pub const LIST_GAP: f32 = 2.;
    /// The rule at the list's left, in the faction's colour, and the gap between items.
    pub const LIST_RULE_W: f32 = 2.;
    pub const ITEM_GAP: f32 = 2.;
    /// Each item's mark: its left from the list's left, its top below the item's, and
    /// its size; the item's words start `TEXT_X` from the list's left.
    pub const MARK_X: f32 = 8.;
    pub const MARK_TOP: f32 = 1.;
    pub const MARK: f32 = 13.;
    pub const TEXT_X: f32 = 26.;
    /// ON COMMIT's rule repeats one period of its authored dash (`atlas-results.
    /// vectorcraft`, CHOICE.md): 7 reference pixels, which the 189-pixel export draws.
    pub const DASH_PERIOD: f32 = 7.;
    pub const DASH_IMAGE: f32 = 189.;
    /// An item with pieces (#820): the pieces' top and height in their line, for words of
    /// [`LINE_SIZE`], and the reference px of one of the drawing's units
    /// (`drawn-results.figcraft`, `D · Pieces first`).
    pub const PIECE: [f32; 2] = [0.95, 12.95];
    pub const UNIT: f32 = 1. / 2.7;
    /// How an item is set across `width`: a line of its type with the gap below it.
    pub fn item(width: f32) -> super::Setting {
        super::Setting {
            column: super::super::lettering::Column {
                size: LINE_SIZE,
                width,
                naming: super::Naming::FirstMention,
            },
            line: 1.2 * LINE_SIZE + ITEM_GAP,
            words: 0.,
            piece: PIECE,
            unit: UNIT,
        }
    }
}

/// The production plates of `art/atlas/atlas-popover.figcraft` (frame "Production
/// plates"), drawn at reference size in the `Atlas` variables and exported at 3x. The
/// numbers are `atlas-popover.layout.json`'s `plates` (a unit test holds them equal).
pub(super) mod plate {
    /// The card: `paper`, a 1 px `ink` stroke, radius 2 and its drop shadow (`ink` at
    /// 20%, 0/3, blur 10). The export reaches past the card's box by this much (left,
    /// top, right, bottom), and it is nine-sliced 40 px in, clear of the shadow's corners.
    pub const CARD: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-card.png", Some(40.), [15., 12., 15., 18.]);
    /// The notice slip's card (#174): the same plate on a 36 px box, nine-sliced 30 px
    /// in. Bevy scales a nine-slice's corners by at most its node's size over its image's,
    /// so `CARD`'s 130 px canvas would shrink the corners of a card shorter than 100 px
    /// and draw its stroke outside the card; this canvas is 66 px, under a one-line
    /// slip's 70. Its corner slices are `CARD`'s, pixel for pixel.
    pub const SLIP_CARD: (&str, Option<f32>, [f32; 4]) = (
        "atlas-popover-card-slip.png",
        Some(30.),
        [15., 12., 15., 18.],
    );
    /// The committing button: `action/primary`, radius 2.
    pub const PRIMARY: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-primary.png", Some(6.), [0.; 4]);
    /// Cancel: a 1 px `ink-secondary` outline, radius 2.
    pub const CANCEL: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-cancel.png", Some(6.), [0.; 4]);
    /// A remedy chip: a 1 px `action/primary` outline, radius 2.
    pub const CHIP: (&str, Option<f32>, [f32; 4]) = ("atlas-popover-chip.png", Some(6.), [0.; 4]);
    /// The chosen row's `desk` shading, stretched.
    pub const ROW_CHOSEN: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-row-chosen.png", None, [0.; 4]);
    /// The stepper: `paper`, a 1 px `ink` stroke, radius 2; its value cell a 1 px `rule` box.
    pub const STEPPER: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-stepper.png", Some(6.), [0.; 4]);
    pub const STEPPER_VALUE: (&str, Option<f32>, [f32; 4]) =
        ("atlas-popover-stepper-value.png", Some(3.), [0.; 4]);
    /// The 3 px top rules (`action/primary`, or `ink` on A-P6's tag) and the 1 px
    /// `rule` divider, stretched.
    pub const RULE_PRIMARY: &str = "atlas-popover-rule-primary.png";
    pub const RULE_INK: &str = "atlas-popover-rule-ink.png";
    pub const DIVIDER: &str = "atlas-popover-divider.png";
}

/// A named part of the drawn popover, for the seat and the layout comparison.
#[derive(Component, Clone)]
pub(super) struct Part(pub String);

/// The text column of `card`, in reference pixels: [`frame::TEXT`], or the narrower
/// protected tag's.
fn text_width(card: &Card) -> f32 {
    if card.kind == CardKind::Protected {
        frame::TAG_WIDTH - 2. - 2. * frame::INSET
    } else {
        frame::TEXT
    }
}

/// Draws a plate as the next child of `parent`, over its whole box (and past it by the
/// plate's outset; a negative one draws it inside). Drawn before the content it lies
/// beneath it; the focus mark is drawn after (`focus_mark`). A sliced plate keeps its corners at
/// reference size: the exports are 3x, so the corner scale is `s / 3`.
pub(super) fn plate(
    commands: &mut Commands,
    art: &Art,
    parent: Entity,
    (file, slice, outset): (&str, Option<f32>, [f32; 4]),
    s: f32,
) -> Entity {
    let image = ImageNode::new(art.images[file].clone());
    let image = match slice {
        Some(slice) => image.with_mode(NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(slice * 3.),
            max_corner_scale: s / 3.,
            ..default()
        })),
        None => image.with_mode(NodeImageMode::Stretch),
    };
    commands
        .spawn((
            image,
            Node {
                position_type: PositionType::Absolute,
                left: px(-outset[0] * s),
                top: px(-outset[1] * s),
                right: px(-outset[2] * s),
                bottom: px(-outset[3] * s),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

/// The Bold Lato face the `Popover/Bold *` styles use; admitted with the regular face.
#[derive(Resource)]
pub(super) struct Bold(Handle<Font>);

pub(super) fn setup(mut commands: Commands, art: Res<Art>, mut fonts: ResMut<Assets<Font>>) {
    commands.insert_resource(Bold(fonts.add(Font::from_bytes(
        art.verified.files["Lato-Bold.ttf"].clone(),
    ))));
}

/// Which space's popover is kept open, and which of its rows is chosen.
#[derive(Resource, Default)]
pub(super) struct Popover {
    /// The space and the match revision it was opened at. A decision closes it.
    pinned: Option<(String, u64)>,
    /// The chosen row's action, without its revision.
    selected: Option<String>,
    /// Removal mode: the 26July group (`space:group`) whose popover is kept open, and
    /// the match revision it was opened at. A decision closes it.
    piece: Option<(String, u64)>,
    /// The quantity its stepper shows, from 1 to what may be removed now.
    quantity: u8,
    /// The 26July group under the pointer, if any.
    pub hovered: Option<String>,
}

impl Popover {
    /// The space whose popover is kept open, if any.
    pub(super) fn pinned_space(&self) -> Option<&str> {
        self.pinned.as_ref().map(|(space, _)| space.as_str())
    }
    pub(super) fn piece(&self, revision: u64) -> Option<&str> {
        self.piece
            .as_ref()
            .filter(|(_, at)| *at == revision)
            .map(|(key, _)| key.as_str())
    }

    /// A region click while targeting. Outside targeting states it does nothing.
    /// Returns whether the click opened (kept open) a space's popover.
    pub fn click_space(&mut self, space: &str, targeting: &Targeting) -> bool {
        let Some(revision) = targeting.view.as_ref().map(|v| v.revision) else {
            return false;
        };
        // In removal mode a region click only closes a piece popover.
        if targeting.removal.is_some() {
            self.piece = None;
            return false;
        }
        match targeting.state(space) {
            None => {}
            // A no-effect space stays choosable (#169): its popover holds the one
            // plan that removes nothing.
            Some(state) if state.choosable() => {
                if self.pinned.as_ref().is_some_and(|(s, _)| s == space) {
                    self.pinned = None;
                } else {
                    self.pinned = Some((space.into(), revision));
                }
                self.selected = None;
            }
            // Closing the popover is the only effect a not-involved space has.
            Some(_) => {
                self.pinned = None;
                self.selected = None;
            }
        }
        self.pinned.as_ref().is_some_and(|(s, _)| s == space)
    }
    pub fn choose_row(&mut self, action: &str) {
        self.selected = Some(action.into());
    }
    /// The space whose popover is open at `revision`, and its chosen row's action.
    pub fn space(&self, revision: u64) -> Option<(&str, Option<&str>)> {
        self.pinned
            .as_ref()
            .filter(|(_, at)| *at == revision)
            .map(|(space, _)| (space.as_str(), self.selected.as_deref()))
    }
    /// A click in piece management opens or closes the group's popover. A protected
    /// Casino still opens for inspection.
    pub fn click_piece(&mut self, key: &str, targeting: &Targeting) {
        let Some(revision) = targeting.view.as_ref().map(|v| v.revision) else {
            return;
        };
        if targeting
            .piece(key)
            .is_none_or(|target| !piece_opens(target))
        {
            return;
        }
        if self.piece.as_ref().is_some_and(|(k, _)| k == key) {
            self.piece = None;
        } else {
            self.piece = Some((key.into(), revision));
            self.quantity = 1;
        }
        self.selected = None;
    }
    /// The stepper moves between one piece and the group's preview limit. Casinos
    /// can preview any quantity in the stack; other groups stop at the legal maximum.
    pub fn step(&mut self, delta: i8, targeting: &Targeting) {
        if let Some(target) = self.piece.as_ref().and_then(|(k, _)| targeting.piece(k)) {
            self.quantity = (i16::from(self.quantity) + i16::from(delta))
                .clamp(1, i16::from(quantity_limit(target).max(1)))
                as u8;
            // Another quantity is another return: its Cash rows are chosen afresh.
            self.selected = None;
        }
    }
    /// Cancel: closes the piece popover; nothing is decided.
    pub fn close(&mut self) {
        self.piece = None;
    }
    /// Whether a space or piece popover is open: it wins over the briefing tag (the owner's
    /// clash rule, #58).
    pub fn open(&self) -> bool {
        self.pinned.is_some() || self.piece.is_some()
    }
    /// Whether one is open at `revision`: a decision closes it when it is next drawn.
    pub fn open_at(&self, revision: u64) -> bool {
        let at = |kept: &Option<(String, u64)>| kept.as_ref().is_some_and(|(_, r)| *r == revision);
        at(&self.pinned) || at(&self.piece)
    }
    /// Closes any kept-open popover: the AC-B briefing tag opened after it wins
    /// (orchestrator implementation judgement, #58 carry-forward).
    pub fn close_all(&mut self) {
        self.pinned = None;
        self.selected = None;
        self.piece = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Mark {
    /// Can be done now (a filled `action/primary` dot).
    Selectable,
    /// Blocked, with in-task remedies (an `action/primary` ring).
    NotYet,
    /// Blocked with no remedy in this task (an `ink-secondary` ring).
    Unavailable,
    /// Already done here: kept as history (a filled `ink-secondary` dot).
    Done,
}

/// Which popover a card is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum CardKind {
    /// A space's actions (A-P1, A-P3, A-P4).
    Space,
    PaidRally,
    /// A removable 26July group in removal mode (A-P5, A-P7).
    Piece,
    /// A Syndicate group holding Cash in removal mode (#348): a row for its pieces
    /// holding none and, for each holder, its return and its Cash's destinations.
    HolderReturn,
    OpenCasino,
    ClosedCasino,
    /// The protected Guerrilla's hover tag (A-P6).
    Protected,
    /// A space tied for the most Guerrillas under The Twelve's shaded Event (design A).
    TheTwelve,
}

/// A stack's quantity stepper: the value shown, the most that may be removed now and
/// the stack's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) struct Stepper {
    pub value: u8,
    pub max: u8,
    pub count: u8,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Row {
    /// The full choice id, or none for a row naming no choice: history, a card's shared
    /// notes, a holder's lead or a selection short of its quota.
    pub choice: Option<String>,
    pub owner: Faction,
    pub mark: Mark,
    pub chosen: bool,
    pub head: String,
    pub kind: String,
    /// The chosen row's preview, or a blocked row's reason, each line with its kind
    /// (spec #353), in D's order.
    pub lines: Vec<Line>,
    pub remedies: Vec<String>,
    /// Said instead of remedies when nothing in this task can help.
    pub no_remedy: Option<String>,
    /// The committing button, on the chosen row only.
    pub button: Option<String>,
}

impl Row {
    /// A row offering `choice`, with the mark and remedies its availability gives under
    /// [`Mark`]'s contract (#567): selectable when supported; not yet, with the
    /// authority's remedies, when blocked with any; unavailable otherwise. Every row
    /// built from a choice starts here, so a remedy the authority names for a blocked
    /// choice reaches the row unless its builder says why not (only the protected tag
    /// does); a supported choice's row shows none. Builders set the rest; a row that
    /// departs from this mark says why where it does.
    pub(super) fn of(choice: &Choice) -> Self {
        let (mark, remedies) = if choice.supported {
            (Mark::Selectable, vec![])
        } else if choice.remedies.is_empty() {
            (Mark::Unavailable, vec![])
        } else {
            (Mark::NotYet, choice.remedies.clone())
        };
        Self {
            choice: Some(choice.id.clone()),
            remedies,
            ..Self::without_choice(choice.owner, mark)
        }
    }

    /// A row naming no choice, such as history or a card's shared notes, with the mark
    /// its builder gives it.
    pub(super) fn without_choice(owner: Faction, mark: Mark) -> Self {
        Self {
            choice: None,
            owner,
            mark,
            chosen: false,
            head: String::new(),
            kind: String::new(),
            lines: vec![],
            remedies: vec![],
            no_remedy: None,
            button: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Card {
    pub kind: CardKind,
    pub space: String,
    /// The space's name, which its result lines do not repeat.
    #[serde(skip)]
    pub here: String,
    /// The 26July group (`space:group`) of a piece popover or tag.
    pub piece: Option<String>,
    pub revision: u64,
    pub title: String,
    pub subtitle: String,
    pub rows: Vec<Row>,
    /// A piece popover's stepper, for a stack of more than one.
    pub stepper: Option<Stepper>,
    /// A piece popover's Cancel button.
    pub cancel: bool,
    /// Optional checked choice submitted by Cancel (used by a pending Base exchange's
    /// Cash destination popover so Cancel clears the pending exchange).
    #[serde(skip)]
    pub cancel_submit: Option<(Faction, String)>,
    pub footer: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    rally: Option<paid_rally::Procedures>,
    #[serde(skip_serializing_if = "Option::is_none")]
    twelve: Option<the_twelve::Quantities>,
}

const FOOTER: &str = "Choose a row to see what it does; only the button acts.";

impl Card {
    /// The card to read while `ui` gives its faction to an agent (#206): the rows with
    /// their previews, and no button that acts.
    fn read_by(mut self, ui: &Interface) -> Self {
        let Some(agent) = self
            .rows
            .iter()
            .map(|row| row.owner)
            .find(|owner| !ui.plays(*owner))
        else {
            return self;
        };
        for row in &mut self.rows {
            row.button = None;
        }
        self.cancel_submit = None;
        if let Some(rally) = &mut self.rally {
            rally.hide_commit_controls();
        }
        if self.footer == FOOTER {
            self.footer = format!(
                "Choose a row to see what it does; only {}'s seat can act.",
                agent.name()
            );
        }
        self
    }
}
const NO_REMEDY: &str = "Nothing in this task can change this, so no remedy is offered.";

/// An explanation that opens "R 3.3.4. Cost: …" reads as "Cost: … R 3.3.4", as the
/// layout's reason line does: the choice's words, then its rule (#508). Any other
/// explanation reads as the authority wrote it.
fn reason(choice: &Choice) -> String {
    match choice.said.lead() {
        Lead::Stop => format!("{} {}", choice.words(), choice.rule),
        Lead::Words | Lead::Colon => choice.explanation.clone(),
    }
}

fn plural(n: u8, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// Whether Government executes Assault: the space popover then lists a space's plans.
fn assault(view: &Observation) -> bool {
    view.government_assaults()
}

/// Whether The Twelve's shaded Event is open.
fn twelve_open(view: &Observation) -> bool {
    view.the_twelve
        .as_ref()
        .is_some_and(|event| event.removal.is_none())
}

/// Whether Fangio's unshaded Event is open: each City's popover previews and confirms
/// its shift.
fn fangio_unshaded_open(view: &Observation) -> bool {
    view.fangio
        .as_ref()
        .is_some_and(|event| event.is_open() && event.text == crate::EventText::Unshaded)
}

/// Whether Profit mode is open (#346): a space's popover lists who can hold the Cash.
fn profit_mode(view: &Observation) -> bool {
    view.profit.as_ref().is_some_and(|profit| profit.mode)
}

/// Whether Fangio's shaded Event is open (#401): a Casino space's popover lists opening
/// a closed Casino and placing Cash with a holder.
fn fangio_shaded_open(view: &Observation) -> bool {
    view.fangio_shaded.as_ref().is_some_and(|event| event.open)
}

/// Whether Muscle mode is open (#558): a space's popover offers it as the destination, or
/// its cubes.
fn muscle_mode(view: &Observation) -> bool {
    view.muscle.as_ref().is_some_and(|muscle| muscle.mode)
}

/// Whether Bribe mode is open (#559): a space's popover lists the pieces it could affect.
fn bribe_mode(view: &Observation) -> bool {
    view.bribe.as_ref().is_some_and(|bribe| bribe.mode)
}

const MUSCLE_FOOTER: &str = "Chosen here; commit Muscle in the panel.";
const BRIBE_FOOTER: &str = "Chosen here; commit Bribe in the panel.";
const PROFIT_FOOTER: &str = "Chosen here; commit Profit in the panel.";
const FANGIO_SHADED_FOOTER: &str = "Chosen here; commit Fangio in the panel.";

/// Whether Syndicate executes Construct.
fn construct(view: &Observation) -> bool {
    view.syndicate_constructs()
}

/// A line of a popover row (spec #353): its kind, which decides its place and style,
/// and what it says. A result is the rules authority's item; a rule note is its
/// explanation, reason or note, in words alone.
pub(super) type Line = (LineKind, ResultItem);

fn note(words: impl Into<String>) -> Line {
    (LineKind::RuleNote, ResultItem::new(words))
}

/// The authority's ON COMMIT list for an offered commit ([`OnCommit`]): its computed
/// changes, then what it commits besides them.
fn on_commit(choice: &Choice) -> impl Iterator<Item = Line> + '_ {
    OnCommit::of(choice).lines()
}

/// Puts a row's lines in D's order (spec #353, "Placement"): the instruction, then
/// the results, DONE before ON COMMIT, then the rule notes, each kind in the order
/// built.
fn placed(mut lines: Vec<Line>) -> Vec<Line> {
    lines.sort_by_key(|(kind, _)| kind.place());
    lines
}

/// An Assault plan's preview (#169), from the authority: what paying for it does, as
/// the authority's items (the payment, what it removes or closes, and the Control and
/// standings that change), then its rule notes: the capacity arithmetic, whom the plan
/// can affect, that a plan removing nothing affects no piece, and whether another space
/// could still be paid.
fn assault_lines(choice: &Choice, preview: &crate::Preview) -> Vec<Line> {
    let mut lines: Vec<Line> = on_commit(choice).collect();
    if let Some(assault) = &preview.assault {
        lines.push(note(assault.arithmetic.clone()));
        lines.push(note(assault.affects.clone()));
        // The items state what the plan removes or closes; a plan that changes no
        // piece says so.
        if preview.removed.is_empty() && preview.flips.is_empty() {
            lines.push(note(assault.effect.clone()));
        }
    }
    lines.extend(preview.notes.iter().cloned().map(note));
    placed(lines)
}

/// The chosen row's preview: the authority's items for the commit, then its rule
/// notes: a Kidnap's requirement and stakes (opening it rolls nothing), what stays as
/// shown, what the commit leaves unavailable, and the authority's notes.
fn preview_lines(view: &Observation, choice: &Choice) -> Vec<Line> {
    let Some(preview) = &choice.preview else {
        return vec![note(choice.explanation.clone())];
    };
    let pays_ahead = crate::game::launder::pays_ahead(choice.action());
    if assault(view) && !pays_ahead {
        return assault_lines(choice, preview);
    }
    let mut lines: Vec<Line> = on_commit(choice).collect();
    if let Some(stakes) = &preview.kidnap {
        // The requirement, as the authority states it, then the stakes.
        lines.extend(choice.part(Gist::Requirement).map(note));
        lines.push(note(if stakes.ransom() {
            format!("{}. {}", stakes.result_item().text, choice.rule)
        } else {
            format!(
                "The roll takes {} from {} (has {}); at least {}. {}",
                stakes.range(),
                stakes.target.name(),
                stakes.target_resources,
                stakes.minimum,
                choice.rule
            )
        }));
    }
    if !preview.placement_available_forces.is_empty() {
        let steady = match (preview.control.is_empty(), preview.standings.is_empty()) {
            (true, true) => Some("Control and standings stay as shown."),
            (true, false) => Some("Control stays as shown."),
            (false, true) => Some("Standings stay as shown."),
            (false, false) => None,
        };
        lines.extend(steady.map(note));
    }
    for u in &preview.unavailable {
        lines.push(note(format!("Then unavailable: {}.", u.label)));
    }
    if pays_ahead {
        // The list above names only the payment.
        lines.extend(choice.rule_notes.iter().map(note));
    }
    let terror = choice.action().starts_with("terror:");
    if choice.action().starts_with("rally:") {
        lines.push(note(choice.explanation.clone()));
    }
    // The procedure (Terror's, Kidnap's) is already stated above.
    for words in preview
        .notes
        .iter()
        .filter(|n| n.kind != NoteKind::Procedure)
    {
        lines.push(note(words.text.clone()));
    }
    if terror {
        lines.push(note(choice.rule));
    }
    placed(lines)
}

/// How each popover that lists results sets one, for tests: the chosen row of a space's popover, a
/// Casino's card and The Twelve's.
#[cfg(test)]
pub(super) fn item_settings() -> [Setting; 3] {
    let row = frame::item(frame::TEXT - frame::PREVIEW_INDENT - frame::TEXT_X);
    [row, casino::setting(), the_twelve::setting()]
}

/// The Twelve popover's selection that draws `choice`'s row, for tests.
#[cfg(test)]
pub(super) fn twelve_selected(view: &Observation, choice: &Choice) -> Option<String> {
    the_twelve::selected_for(view, choice)
}

/// A row's head and what stands beside it: the pieces that it picks by their Cash, or else `kind`.
fn head_and_pick(choice: &Choice, kind: &str) -> (String, String) {
    let Some(pick) = &choice.pick else {
        return (choice.label.clone(), kind.to_owned());
    };
    // Its label ends with the pick, which stands beside the head here.
    let head = choice.label.strip_suffix(&format!(" · {pick}"));
    (head.unwrap_or(&choice.label).to_owned(), pick.clone())
}

/// Concise commit button for a cube pick whose carried Cash distinguishes sibling rows (#803).
fn cash_pick_button(choice: &Choice, prefix: &str) -> String {
    let base = choice.label.split(" · ").next().unwrap_or(&choice.label);
    match crate::game::cash::carried_cash(choice.action()) {
        0 => format!("{prefix}{base} (no Cash)"),
        sum => format!("{prefix}{base} (+{sum} Cash)"),
    }
}

/// The Base exchange that an open Rally, paid or free, waits on, with the faction that makes it.
fn pending_exchange(view: &Observation) -> Option<(Faction, &PendingExchange)> {
    let paid = view.paid_rally.as_ref();
    let paid = paid.and_then(|rally| Some((rally.faction, rally.pending_exchange.as_ref()?)));
    paid.or_else(|| match &view.event {
        Some(EventProgress::Rally(rally)) => {
            Some((rally.beneficiary, rally.pending_exchange.as_ref()?))
        }
        _ => None,
    })
}

/// A space popover while an open Launder asks which piece's Cash pays (`ChoosingCash` or
/// `Asking`). Separated via [`Observation::operation_decision`] so the paused outer Operation's
/// popover cards, row formatting, and subtitles never compete with Launder (#917).
fn launder_popover(
    view: &Observation,
    place: &crate::Space,
    menu: LaunderMenu,
    here: &[&Choice],
    selected: Option<&str>,
) -> Card {
    let chosen = selected
        .and_then(|a| here.iter().find(|c| c.supported && c.action() == a))
        .or_else(|| here.iter().find(|c| c.supported))
        .map(|c| c.id.clone());
    let here_suffix = format!(" in {}", place.name);
    let rows = here
        .iter()
        .filter(|c| c.supported)
        .map(|choice| {
            let (head, kind) = head_and_pick(choice, "Launder");
            let head = head.strip_suffix(&here_suffix).unwrap_or(&head).to_owned();
            let is_chosen = chosen.as_ref() == Some(&choice.id);
            Row {
                chosen: is_chosen,
                head,
                kind,
                lines: if is_chosen {
                    preview_lines(view, choice)
                } else {
                    vec![]
                },
                button: is_chosen.then(|| "Choose this Cash holder".into()),
                ..Row::of(choice)
            }
        })
        .collect();
    let terrain = super::status::kind(place.terrain);
    Card {
        kind: CardKind::Space,
        space: place.id.clone(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle: format!("{terrain} · {} Launder · 1 Cash", menu.faction().name()),
        rows,
        stepper: None,
        cancel: false,
        cancel_submit: None,
        footer: FOOTER.into(),
        rally: None,
        twelve: None,
    }
}

/// What a space's popover shows, or `None` when no action is offered there.
pub(super) fn content(view: &Observation, space: &str, selected: Option<&str>) -> Option<Card> {
    let here: Vec<&Choice> = view
        .choices
        .iter()
        .filter(|c| c.space() == Some(space))
        .collect();
    if here.is_empty() {
        return None;
    }
    let place = view.spaces.iter().find(|s| s.id == space)?;
    if let Some(OperationDecision::Launder(menu)) = view.operation_decision() {
        return Some(launder_popover(view, place, menu, &here, selected));
    }
    let infiltrate = view.infiltrate_open;
    let subvert = view.subvert_open;
    let assassinate = view.assassinate_phase == Some(crate::game::AssassinatePhase::Space);
    let transport = view
        .transport
        .as_ref()
        .is_some_and(crate::TransportView::is_open);
    let air_strike = view
        .air_strike
        .as_ref()
        .is_some_and(crate::AirStrikeView::is_open);
    let reprisal = view
        .reprisal
        .as_ref()
        .is_some_and(crate::ReprisalView::is_open);
    if !infiltrate
        && !subvert
        && !view.syndicate_activity_mode()
        && view.active_operation() == Some(ActiveOperation::PaidRally)
        && view
            .paid_rally
            .as_ref()
            .is_some_and(|rally| rally.payment_open())
    {
        return paid_rally::content(view, place, &here, selected);
    }
    if twelve_open(view) {
        return the_twelve::content(view, place, &here, selected);
    }
    let free_rally = match &view.event {
        Some(crate::EventProgress::Rally(rally)) => Some(rally),
        _ => None,
    };
    if let Some(pending) = free_rally.and_then(|rally| rally.pending_exchange.as_ref())
        && let Some(card) =
            paid_rally::pending_destination_card(view, place, pending, &here, selected)
    {
        return Some(card);
    }
    let chosen = selected
        .and_then(|a| here.iter().find(|c| c.supported && c.action() == a))
        .or_else(|| {
            if free_rally.is_some() {
                here.iter()
                    .find(|c| c.supported && c.site.as_ref().is_some_and(|s| s.effect))
            } else {
                None
            }
        })
        .or_else(|| here.iter().find(|c| c.supported))
        .map(|c| c.id.clone());
    let assault = assault(view);
    let fangio_unshaded = fangio_unshaded_open(view);
    let profit = profit_mode(view);
    let fangio_shaded = fangio_shaded_open(view);
    let muscle = muscle_mode(view);
    let bribe = bribe_mode(view);
    let construct = construct(view) && !view.syndicate_activity_mode();
    let manifesto = view.manifesto.as_ref().and_then(|event| event.pending());
    // Profit's holder rows, as the authority lists them (B+, from A).
    let holder = |choice: &Choice| {
        view.profit
            .as_ref()?
            .holders
            .iter()
            .find(|row| row.action == choice.action())
    };
    let fangio_row = |choice: &Choice| {
        view.fangio_shaded
            .as_ref()?
            .rows
            .iter()
            .find(|row| row.action == choice.action())
    };
    // A step offered inside an Operation popover that pays for this space ahead of a Launder.
    let pays_ahead = |choice: &Choice| crate::game::launder::pays_ahead(choice.action());
    let head = |choice: &Choice| -> (String, String) {
        if pays_ahead(choice) {
            // The row that pays first says Launder itself.
            let (head, kind) = head_and_pick(choice, "");
            // The popover's title is the space.
            let here = format!(" in {}", place.name);
            (head.strip_suffix(&here).unwrap_or(&head).into(), kind)
        } else if infiltrate {
            head_and_pick(choice, "Infiltrate")
        } else if subvert {
            (choice.label.clone(), "Subvert".into())
        } else if assassinate {
            (choice.label.clone(), "Assassinate".into())
        } else if transport {
            head_and_pick(choice, "Transport")
        } else if air_strike {
            head_and_pick(choice, "Air Strike")
        } else if reprisal {
            (choice.label.clone(), "Reprisal".into())
        } else if muscle {
            head_and_pick(choice, "Muscle")
        } else if bribe {
            head_and_pick(choice, "Bribe")
        } else if profit {
            // A holder row names the piece and who would own the Cash.
            let owner = holder(choice).map_or(String::new(), |row| {
                format!("{} owns it", row.placement.faction.name())
            });
            (choice.label.clone(), owner)
        } else if fangio_shaded {
            let kind = match fangio_row(choice).map(|row| &row.effect) {
                Some(crate::ShadedEffect::OpenCasino { .. }) => "Free · 0 Resources".into(),
                Some(crate::ShadedEffect::PlaceCash(placement)) => {
                    format!("{} owns it", placement.faction.name())
                }
                None => String::new(),
            };
            (choice.label.clone(), kind)
        } else if fangio_unshaded {
            (choice.label.clone(), "Unshaded Event".into())
        } else if view.train.is_some() {
            (choice.label.clone(), "Train".into())
        } else if view.garrison.is_some() {
            head_and_pick(choice, "Garrison")
        } else if view.sweep.is_some() {
            head_and_pick(choice, "Sweep")
        } else if assault {
            // The plan's own label: the targeted factions and, when competing
            // exhaust-one-faction-first spillover plans exist, their counts, or
            // "Removes nothing". When Cash distinguishes sibling holder picks,
            // `head_and_pick` puts the Cash pick beside the head.
            head_and_pick(choice, "Assault")
        } else if construct {
            (choice.label.clone(), "Construct".into())
        } else if manifesto.is_some() {
            (choice.label.clone(), String::new())
        } else if free_rally.is_some() {
            head_and_pick(choice, "Free Rally")
        } else if view.march.is_some() {
            let (head, kind) = head_and_pick(choice, "March");
            let head = if choice.action().starts_with("march:quantity:") {
                let compact = |prefix: &str, delta: &str| {
                    let rest = head.strip_prefix(prefix)?;
                    let (face, tail) = rest.split_once(" · ")?;
                    Some(format!("{face} {delta} · {tail}"))
                };
                compact("Select one fewer ", "−1")
                    .or_else(|| compact("Select one more ", "+1"))
                    .unwrap_or(head)
            } else {
                head
            };
            (head, kind)
        } else if view.attack.is_some() {
            ("Attack".into(), "Operation".into())
        } else if choice.opens_kidnap() {
            (choice.label.clone(), "Special Activity".into())
        } else if view.terror.is_some() {
            // The popover's title is the space; 26July's two ways there keep their own names.
            let head = match crate::game::terror::way(choice.action()) {
                Some(way) => format!("Terror · {way}"),
                None => "Terror".into(),
            };
            let kind = choice.pick.as_deref().unwrap_or("Operation");
            (head, kind.into())
        } else {
            (choice.label.clone(), String::new())
        }
    };
    // What the one button that pays reads (#169): the cost per space, and the space
    // or, for the plan that changes nothing there, that it removes nothing.
    let pay = |choice: &Choice| -> String {
        let cost = match view.operation_cost {
            0 => "Free".to_owned(),
            _ if view.assault_ahead.is_some() => "Paid".into(),
            cost => format!("Pay {cost}"),
        };
        if choice.site.as_ref().is_some_and(|site| site.effect) {
            format!("{cost} · Assault in {}", place.name)
        } else {
            format!("{cost} · Assault removes nothing")
        }
    };
    let mut rows = vec![];
    for choice in here.iter().filter(|c| c.supported) {
        let (head, kind) = head(choice);
        let is_chosen = chosen.as_ref() == Some(&choice.id);
        rows.push(Row {
            chosen: is_chosen,
            head,
            kind,
            lines: if is_chosen {
                preview_lines(view, choice)
            } else {
                vec![]
            },
            button: is_chosen.then(|| {
                if pays_ahead(choice) {
                    choice.label.clone()
                } else if transport {
                    if choice
                        .action()
                        .starts_with(crate::game::transport::ORIGIN_PREFIX)
                    {
                        "Move Troops from here".into()
                    } else if choice.pick.is_some() {
                        cash_pick_button(choice, "")
                    } else {
                        choice.label.clone()
                    }
                } else if air_strike {
                    // The row's head already names any Cash pick beside it.
                    head_and_pick(choice, "Air Strike").0
                } else if reprisal {
                    if choice
                        .action()
                        .starts_with(crate::game::reprisal::SPACE_PREFIX)
                    {
                        "Reprisal here · choose the Guerrilla".into()
                    } else if crate::game::reprisal::moves_cash(choice.action()) {
                        // The row's head names the Guerrilla and its Cash.
                        "Move it here with its Cash".into()
                    } else {
                        choice.label.clone()
                    }
                } else if bribe {
                    // The row's head names the piece; with it the button would not fit.
                    if choice.action().starts_with(crate::game::bribe::FLIP) {
                        "Choose to flip".into()
                    } else {
                        "Choose to remove".into()
                    }
                } else if (profit || fangio_shaded)
                    && crate::game::places_under_a_holder(choice.action())
                {
                    // The row's head names the piece; with it the button would not fit.
                    "Choose this Cash holder".into()
                } else if muscle && choice.pick.is_some() {
                    cash_pick_button(choice, "Choose · ")
                } else if profit || fangio_shaded || muscle {
                    format!("Choose · {}", choice.label)
                } else if fangio_unshaded {
                    if choice.site.as_ref().is_some_and(|site| site.effect) {
                        format!("Shift {} · confirm Event", place.name)
                    } else {
                        format!("Confirm {} · no shift", place.name)
                    }
                } else if view.train.is_some() {
                    let action = choice.action();
                    if let Some(selection) = choice.train_selection {
                        let effective = choice.site.as_ref().is_some_and(|site| site.effect);
                        if selection == crate::TrainSelection::ResolveNow {
                            let cost = match view.operation_cost {
                                0 => "Free".to_owned(),
                                cost => format!("Pay {cost}"),
                            };
                            let effect = if effective { "0 cubes" } else { "no effect" };
                            format!("{cost} · Train in {} ({effect})", place.name)
                        } else {
                            selection.label(&place.name, effective)
                        }
                    } else if action.starts_with("train:base:space:") {
                        format!("Choose cubes for Base in {}", place.name)
                    } else if action.starts_with("train:civic:space:") {
                        format!("Pay 4 · Civic Action in {}", place.name)
                    } else {
                        choice.label.clone()
                    }
                } else if view.garrison.is_some() {
                    let action = choice.action();
                    if action.starts_with("garrison:origin:") {
                        "Move cubes from here".into()
                    } else if action.starts_with("garrison:destination:") {
                        "Garrison here · choose cubes".into()
                    } else if action == "garrison:plan-move" {
                        "Plan move".into()
                    } else if action.starts_with("garrison:quantity:troops:") {
                        if action.ends_with(":add") {
                            "+1 Troop".into()
                        } else {
                            "-1 Troop".into()
                        }
                    } else if action.starts_with("garrison:quantity:police:") {
                        if action.ends_with(":add") {
                            "+1 Police".into()
                        } else {
                            "-1 Police".into()
                        }
                    } else if action.starts_with("garrison:activate:") {
                        if action.ends_with(":none") {
                            "Activate none here".into()
                        } else {
                            "Activate here".into()
                        }
                    } else if action.starts_with("garrison:assault:") {
                        "Free Assault · 0 Resources".into()
                    } else {
                        choice.label.clone()
                    }
                } else if view.sweep.is_some() {
                    let action = choice.action();
                    if action.starts_with("sweep:dest:add:") {
                        "Select for Sweep".into()
                    } else if action.starts_with("sweep:move:") {
                        "Move adjacent Troops here".into()
                    } else if action.starts_with("sweep:dest:remove:") {
                        "Remove from Sweep".into()
                    } else if action.starts_with("sweep:origin:") {
                        "Move Troops from here".into()
                    } else if action == "sweep:plan-move" {
                        "Plan move".into()
                    } else if action.starts_with("sweep:quantity:troops:") {
                        if action.ends_with(":add") {
                            "+1 Troop".into()
                        } else {
                            "-1 Troop".into()
                        }
                    } else if action.starts_with("sweep:activate:") {
                        if action.ends_with(":none") {
                            "Activate none here".into()
                        } else {
                            "Activate here".into()
                        }
                    } else {
                        choice.label.clone()
                    }
                } else if assault {
                    pay(choice)
                } else if construct {
                    if view.construct_ahead.is_some() {
                        if choice.action().ends_with(":none") {
                            "Paid · Resolve (no Casino)".into()
                        } else {
                            format!("Paid · {}", choice.label)
                        }
                    } else {
                        format!("Pay {} · {}", crate::CONSTRUCT_COST, choice.label)
                    }
                } else if manifesto.is_some() {
                    if choice.preview.as_ref().is_some_and(|p| {
                        p.placement_available_forces
                            .iter()
                            .map(|s| s.piece.count)
                            .sum::<u8>()
                            == 1
                    }) {
                        "Place this piece".into()
                    } else {
                        "Place these pieces".into()
                    }
                } else if free_rally.is_some() {
                    if let Some(holders) = choice.exchange_holders() {
                        paid_rally::asks_where_cash_goes(holders.len()).into()
                    } else if choice.action().contains(":base:") {
                        "Free · Place a Base".into()
                    } else {
                        format!("Free · {}", choice.label)
                    }
                } else if view.march.is_some() && choice.action().starts_with("march:group:") {
                    "Plan move".into()
                } else if view.march.is_some() && choice.action().starts_with("march:destination:")
                {
                    match choice.label.split_once(" · ") {
                        Some((_, cost)) => format!("March here · {cost}"),
                        None => "March here".into(),
                    }
                } else if view.march.is_some() && choice.action().starts_with("march:quantity:") {
                    if choice.label.starts_with("Select one fewer") {
                        "Select one fewer".into()
                    } else {
                        "Select one more".into()
                    }
                } else if infiltrate {
                    // With the cube's Cash it has no room for what its row says.
                    choice.label.replace(" with a Guerrilla ·", " ·")
                } else if subvert || assassinate || view.march.is_some() {
                    choice.label.clone()
                } else if view.attack.is_some() {
                    if view.laundering_within().is_some() {
                        format!("Free · Attack in {}", place.name)
                    } else {
                        format!("Pay 1 · Attack in {}", place.name)
                    }
                } else if choice.opens_kidnap() {
                    if (choice.preview.iter())
                        .filter_map(|preview| preview.kidnap.as_ref())
                        .any(crate::KidnapStakes::ransom)
                    {
                        "Open Kidnap · nothing taken yet".into()
                    } else {
                        "Open Kidnap · nothing rolled yet".into()
                    }
                } else if view.terror.is_some() {
                    // What its preview pays: Terror in an economic center, in a free Operation,
                    // or in an already-paid space spends 0 Resources here.
                    let paid = (choice.preview.iter().flat_map(|preview| &preview.resources))
                        .find(|change| change.faction == choice.owner)
                        .map_or(0, |change| change.from - change.to);
                    if view.terror.as_ref().is_some_and(|t| t.ahead.is_some()) {
                        if choice.action().ends_with(":none") {
                            "Paid · Terror (no effect)".into()
                        } else {
                            format!("Paid · Terror in {}", place.name)
                        }
                    } else if paid == 0 {
                        format!("Free · Terror in {}", place.name)
                    } else {
                        format!("Terror in {} · pay {}", place.name, crate::resources(paid))
                    }
                } else {
                    choice.label.clone()
                }
            }),
            ..Row::of(choice)
        });
    }
    let blocked = |choice: &&&Choice| !choice.supported;
    // The quantity Muscle already takes from here, or the piece Bribe already affects.
    let selected_for_activity = |choice: &Choice| {
        muscle
            && view
                .muscle
                .iter()
                .flat_map(|m| &m.from)
                .any(|from| choice.action() == from.take_action())
            || bribe
                && view
                    .bribe
                    .as_ref()
                    .is_some_and(|bribe| bribe.selects(choice.action()))
    };
    for choice in here
        .iter()
        .filter(blocked)
        .filter(|c| !c.remedies.is_empty())
    {
        let (mut head, _) = head(choice);
        if ((view.march.is_some() && choice.action().starts_with("march:quantity:")) || muscle)
            && let Some(pick) = &choice.pick
        {
            head = format!("{head} · {pick}");
        }
        rows.push(Row {
            head,
            kind: if selected_for_activity(choice) {
                "selected"
            } else {
                "not yet"
            }
            .into(),
            lines: vec![note(reason(choice))],
            ..Row::of(choice)
        });
    }
    for choice in here
        .iter()
        .filter(blocked)
        .filter(|c| c.remedies.is_empty())
    {
        let (head, _) = head(choice);
        // A Terror already resolved here is history, not a missing requirement; so is
        // the piece or Casino already chosen for Profit or shaded Fangio.
        let selected = (profit && holder(choice).is_some_and(|row| row.selected))
            || (fangio_shaded && fangio_row(choice).is_some_and(|row| row.selected));
        let done = selected
            || (choice.action().starts_with("terror:")
                && (view.terror.iter().flat_map(|terror| &terror.resolved))
                    .any(|resolved| resolved.space == space));
        let row = Row::of(choice);
        rows.push(Row {
            // History is done, not blocked: the one departure from the choice's mark.
            mark: if done { Mark::Done } else { row.mark },
            head,
            kind: if selected {
                "selected"
            } else if done {
                "done"
            } else {
                "unavailable"
            }
            .into(),
            lines: vec![note(reason(choice))],
            no_remedy: (!done).then(|| NO_REMEDY.into()),
            ..row
        });
    }
    // The committed Kidnap is history of 26July's open Terror only: later Operations, and
    // Directorio's Terror on the same card, never show it.
    let own = view.terror.as_ref();
    let own = own.is_some_and(|terror| terror.faction == Faction::M26);
    if own
        && let Some(ransom) = &view.ransom
        && space == ransom.space()
    {
        rows.push(Row {
            head: "Kidnap · Cash Ransom".into(),
            kind: "done".into(),
            lines: vec![
                (LineKind::DoneResult, ransom.done(&place.name)),
                (LineKind::DoneResult, ransom.transfer.item(&place.name)),
                note("The result stays."),
            ],
            ..Row::without_choice(Faction::M26, Mark::Done)
        });
    }
    if own
        && let Some(kidnap) = &view.kidnap
        && space == kidnap.space
    {
        rows.push(Row {
            head: format!("Kidnap · rolled {}", kidnap.die),
            kind: "done".into(),
            // What the roll did, as the authority's one Kidnap item (shared with the
            // decision panel's DONE list, #361), and that it stays.
            lines: vec![
                (LineKind::DoneResult, kidnap.done(&place.name)),
                note("The result stays."),
            ],
            ..Row::without_choice(Faction::M26, Mark::Done)
        });
    }
    let terrain = super::status::kind(place.terrain);
    let mut subtitle = if infiltrate {
        format!("{terrain} · Infiltrate · 0 Resources")
    } else if subvert {
        format!("{terrain} · Subvert · gains Resources")
    } else if assassinate {
        format!("{terrain} · Assassinate · 0 Resources")
    } else if transport {
        format!("{terrain} · Transport · 0 Resources")
    } else if air_strike {
        format!("{terrain} · Air Strike · 0 Resources")
    } else if reprisal {
        format!("{terrain} · Reprisal · 0 Resources")
    } else if muscle {
        format!("{terrain} · Muscle · 0 Resources")
    } else if bribe {
        format!(
            "{terrain} · Bribe · {}",
            crate::resources(crate::game::bribe::COST)
        )
    } else if profit {
        "Profit · who holds the Cash".to_owned()
    } else if fangio_shaded {
        "Fangio · open a closed Casino or place 1 Cash".to_owned()
    } else if fangio_unshaded {
        let shift = view
            .fangio
            .as_ref()
            .and_then(|event| event.cities.iter().find(|city| city.space == space));
        let detail = match shift {
            Some(city) if city.support == city.resulting_support => {
                "0 levels (already Active Opposition)"
            }
            Some(city) if city.has_m26 && city.support - city.resulting_support == 1 => {
                "26July piece present · 1 level"
            }
            Some(city) if city.has_m26 => "26July piece present · 2 levels",
            _ => "no 26July piece · 1 level",
        };
        format!(
            "{terrain} · Pop {} · {} · {detail}",
            place.population,
            crate::support_level(place.support)
        )
    } else if let Some(faction) = manifesto {
        let presence = crate::game::manifesto::presence(place, faction)
            .expect("The Manifesto offers a space popover only with a qualifying piece");
        format!("{terrain} · {presence}")
    } else if let Some(rally) = free_rally {
        format!(
            "{terrain} · {} free Rally · 0 Resources (as if Neutral)",
            rally.beneficiary.name()
        )
    } else {
        match view.active_operation() {
            Some(ActiveOperation::GovernmentTrain) => {
                let operation =
                    super::choice::operation_heading(view, Faction::Government, "Train");
                format!(
                    "{terrain} · Government {operation} · {}",
                    plural(view.resources[Faction::Government.index()], "Resource")
                )
            }
            Some(ActiveOperation::GovernmentGarrison) => {
                let operation =
                    super::choice::operation_heading(view, Faction::Government, "Garrison");
                format!(
                    "{terrain} · Government {operation} · {}",
                    plural(view.resources[Faction::Government.index()], "Resource")
                )
            }
            Some(ActiveOperation::GovernmentSweep) => {
                let operation =
                    super::choice::operation_heading(view, Faction::Government, "Sweep");
                format!(
                    "{terrain} · Government {operation} · {}",
                    plural(view.resources[Faction::Government.index()], "Resource")
                )
            }
            Some(ActiveOperation::GovernmentAssault) => format!(
                "{terrain} · Government executing Assault · Government has {}",
                plural(view.resources[Faction::Government.index()], "Resource")
            ),
            Some(ActiveOperation::SyndicateConstruct) => format!(
                "{terrain} · Syndicate Construct · {}",
                plural(view.resources[Faction::Syndicate.index()], "Resource")
            ),
            Some(ActiveOperation::March) => {
                let faction = view
                    .march
                    .as_ref()
                    .map_or(view.owner, crate::March::faction);
                let name = faction.name();
                let operation = super::choice::operation_heading(view, faction, "March");
                format!(
                    "{terrain} · {name} {operation} · {}",
                    plural(view.resources[faction.index()], "Resource")
                )
            }
            Some(ActiveOperation::Attack) => {
                let faction = view
                    .attack
                    .as_ref()
                    .map_or(view.owner, crate::Attack::faction);
                let name = faction.name();
                let operation = super::choice::operation_heading(view, faction, "Attack");
                format!(
                    "{terrain} · {name} {operation} · {}",
                    plural(view.resources[faction.index()], "Resource")
                )
            }
            Some(ActiveOperation::Terror) => {
                let faction = view.terror.as_ref().map_or(view.owner, |t| t.faction);
                let operation = super::choice::operation_heading(view, faction, "Terror");
                format!(
                    "{terrain} · {} {operation} · {}",
                    faction.name(),
                    plural(view.resources[faction.index()], "Resource")
                )
            }
            Some(ActiveOperation::PaidRally) | None => terrain.to_owned(),
        }
    };
    if view.owed_terror.as_deref() == Some(space) {
        subtitle.push_str(&format!(" · {} Terror is owed", place.name));
    }
    Some(Card {
        kind: CardKind::Space,
        space: space.into(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle,
        rows,
        stepper: None,
        cancel: false,
        cancel_submit: None,
        footer: if muscle {
            MUSCLE_FOOTER.into()
        } else if bribe {
            BRIBE_FOOTER.into()
        } else if profit {
            PROFIT_FOOTER.into()
        } else if fangio_shaded {
            FANGIO_SHADED_FOOTER.into()
        } else {
            FOOTER.into()
        },
        rally: None,
        twelve: None,
    })
}

/// An open space popover's Tab stops, by their seat names (#168): each row that can be
/// chosen, which Enter chooses as a click does, then the button, which submits the
/// chosen row's choice as a click on it does.
pub(super) fn focusable(
    view: &Observation,
    ui: &Interface,
    space: &str,
    selected: Option<&str>,
) -> Vec<(String, Action)> {
    let Some(card) = content(view, space, selected).map(|card| card.read_by(ui)) else {
        return vec![];
    };
    if let Some(rally) = &card.rally {
        return paid_rally::focusable(&card, rally);
    }
    if let Some(twelve) = &card.twelve {
        return the_twelve::focusable(&card, twelve);
    }
    let mut stops: Vec<(String, Action)> = card
        .rows
        .iter()
        .filter(|row| row.mark == Mark::Selectable)
        .filter_map(|row| row.choice.as_ref()?.split_once(':'))
        .map(|(_, action)| (format!("popover:row:{action}"), Action::Row(action.into())))
        .collect();
    if let Some((row, choice)) = card.rows.iter().find_map(|row| {
        row.button
            .as_ref()
            .and(row.choice.as_ref())
            .map(|c| (row, c))
    }) {
        stops.push((
            "popover:commit".into(),
            Action::Submit(row.owner, card.revision, choice.clone()),
        ));
    }
    if card.kind == CardKind::HolderReturn && card.cancel {
        let action = match &card.cancel_submit {
            Some((owner, choice)) => Action::Submit(*owner, card.revision, choice.clone()),
            None => Action::Dismiss,
        };
        stops.push(("popover:cancel".into(), action));
    }
    stops
}

const PIECE_FOOTER: &str = "Removal stays open for more pieces until Done.";
const PROTECTED_FOOTER: &str = "Shown on hover; a click opens nothing.";

fn piece_opens(target: &PieceTarget) -> bool {
    target.mark == PieceState::Removable || target.kind == Kind::Casino
}

fn quantity_limit(target: &PieceTarget) -> u8 {
    if target.kind == Kind::Casino {
        target.count
    } else {
        target.removable
    }
}

pub(super) fn pieces_focusable(
    view: &Observation,
    ui: &Interface,
    targets: &crate::targets::RemovalTargets,
    popover: &Popover,
) -> Vec<(String, Action)> {
    let mut stops = vec![];
    for target in targets.pieces.iter().filter(|target| piece_opens(target)) {
        let key = format!("{}:{}", target.space, target.group);
        stops.push((format!("own-piece:{key}"), Action::Piece(key.clone())));
        if popover.piece(view.revision) != Some(key.as_str()) {
            continue;
        }
        let Some(card) = piece_content(view, target, popover.quantity, popover.selected.as_deref())
            .map(|card| card.read_by(ui))
        else {
            continue;
        };
        if let Some(stepper) = card.stepper {
            if stepper.value > 1 {
                stops.push(("popover:quantity:minus".into(), Action::Quantity(-1)));
            }
            if stepper.value < stepper.max {
                stops.push(("popover:quantity:plus".into(), Action::Quantity(1)));
            }
        }
        if target.kind == Kind::Casino {
            stops.extend(casino::controls(&card));
        } else {
            // A return that moves Cash: each destination row, then Remove (#348).
            if card.kind == CardKind::HolderReturn {
                stops.extend(
                    card.rows
                        .iter()
                        .filter(|row| row.mark == Mark::Selectable)
                        .filter_map(|row| row.choice.as_ref()?.split_once(':'))
                        .map(|(_, action)| {
                            (format!("popover:row:{action}"), Action::Row(action.into()))
                        }),
                );
            }
            if let Some(row) = card.rows.iter().find(|row| row.button.is_some())
                && let Some(choice) = &row.choice
            {
                stops.push((
                    "popover:commit".into(),
                    Action::Submit(row.owner, card.revision, choice.clone()),
                ));
            }
        }
        stops.push(("popover:cancel".into(), Action::Dismiss));
    }
    stops
}

/// A removal's consequences: the authority's items for the return (what returns, any
/// change of Control, each standing and where a holder's Cash goes), then its rule
/// notes: Control or standings that stay, what the Operation still offers, the rule's
/// notes and the Construct options after Done.
fn removal_lines(view: &Observation, choice: &Choice) -> Vec<Line> {
    let Some(preview) = &choice.preview else {
        return vec![note(choice.explanation.clone())];
    };
    let name = |id: &str| {
        view.spaces
            .iter()
            .find(|s| s.id == id)
            .map_or(id.to_owned(), |s| s.name.clone())
    };
    let mut lines: Vec<Line> = on_commit(choice).collect();
    let space = choice.removal().map(|(s, ..)| s).unwrap_or_default();
    if preview.control.is_empty() {
        lines.push(note(format!(
            "Control: unchanged ({}).",
            view.spaces
                .iter()
                .find(|s| s.id == space)
                .and_then(crate::Space::control)
                .map_or("none", Faction::name)
        )));
    }
    // An Event leaves nothing of an Operation to lose.
    if !view.event_pending && !preview.unavailable.is_empty() {
        let site = |action: &str| {
            let mut choices = view.choices.iter();
            choices.find(|c| c.action() == action)?.space()
        };
        // Named as a player reads them, not by their panel labels.
        let mut lost: Vec<String> = preview
            .unavailable
            .iter()
            .map(|u| match u.choice.as_str() {
                "kidnap" => "Kidnap".to_owned(),
                crate::game::actions::BACK_TO_CHOICE => match view.laundering_within() {
                    Some(_) => "going back to the Launder".to_owned(),
                    None => "going back to the action choice".to_owned(),
                },
                terror if terror.starts_with(crate::game::terror::PREFIX) => {
                    site(terror).map_or(u.label.clone(), |at| format!("Terror in {}", name(at)))
                }
                _ => u.label.clone(),
            })
            .collect();
        // 26July's two ways in one space are lost together.
        lost.dedup();
        lines.push(note(format!("Then unavailable: {}.", lost.join(", "))));
    }
    if preview.standings.is_empty() {
        lines.push(note("Standings: unchanged."));
    }
    let base = preview.removed.iter().any(|r| r.kind == crate::Kind::Base);
    if base && preview.standings.iter().any(|s| s.faction == Faction::M26) {
        lines.push(note("26July's Bases count toward its score."));
    }
    lines.extend(preview.notes.iter().cloned().map(note));
    if let Some(change) = &preview.management {
        lines.extend(change.construct_options.iter().cloned().map(note));
    }
    placed(lines)
}

/// The piece popover for the executing faction's group, or its protected tag. Every
/// fact is the authority's: the removal choice for the stepper's quantity, its preview,
/// and the reason a quantity or the piece itself is refused.
///
/// A return that takes a piece holding Cash lists its destinations (#348); `selected`
/// is the chosen one's action.
pub(super) fn piece_content(
    view: &Observation,
    target: &PieceTarget,
    quantity: u8,
    selected: Option<&str>,
) -> Option<Card> {
    if target.kind == Kind::Casino {
        return casino::content(view, target, quantity);
    }
    let place = view.spaces.iter().find(|s| s.id == target.space)?;
    let choice = |n: u8| {
        target
            .choices
            .get(usize::from(n).checked_sub(1)?)
            .and_then(|id| view.choices.iter().find(|c| &c.id == id))
    };
    let executor = view.executing?;
    let base = target.kind == crate::Kind::Base;
    let (one, many) = match target.kind {
        crate::Kind::Base => ("Base", "Bases"),
        crate::Kind::Troops => ("Troop", "Troops"),
        crate::Kind::Police => ("Police cube", "Police cubes"),
        _ => ("Guerrilla", "Guerrillas"),
    };
    let key = format!("{}:{}", target.space, target.group);
    if target.mark == PieceState::Protected {
        let refused = choice(1)?;
        let holder_prefix = format!("{}:holder:", refused.action());
        let holder_refused = view.choices.iter().find(|c| {
            c.action().starts_with(&holder_prefix) && c.cash_destination().is_some() && !c.supported
        });
        let (reason_choice, title, subtitle) = if let Some(holder) = holder_refused {
            let holding = if target.count == 1 {
                "holds Cash"
            } else {
                "all hold Cash"
            };
            let subtitle = if target.kind == crate::Kind::Guerrilla {
                format!("{} · {:?} · {holding}", place.name, target.state)
            } else {
                format!("{} · {holding}", place.name)
            };
            (
                holder,
                format!("Cash holder · {} {one}", executor.name()),
                subtitle,
            )
        } else {
            (
                refused,
                format!("Protected · {} {one}", executor.name()),
                format!(
                    "{} · {:?} · {}",
                    place.name,
                    target.state,
                    if target.count == 1 {
                        "the last one"
                    } else {
                        "all protected"
                    }
                ),
            )
        };
        // The refusal's reason, then when it lifts, as the authority states each.
        let mut lines = vec![note(reason_choice.without(Gist::Until))];
        lines.extend(reason_choice.part(Gist::Until).map(note));
        return Some(Card {
            kind: CardKind::Protected,
            rally: None,
            twelve: None,
            space: target.space.clone(),
            here: place.name.clone(),
            piece: Some(key),
            revision: view.revision,
            title,
            subtitle,
            // The protected tag (A-P6) states the refusal and when it lifts, never a
            // remedy: a departure from the choice's mark, kept whatever it names.
            rows: vec![Row {
                mark: Mark::Unavailable,
                lines,
                remedies: vec![],
                ..Row::of(reason_choice)
            }],
            stepper: None,
            cancel: false,
            cancel_submit: None,
            footer: PROTECTED_FOOTER.into(),
        });
    }
    let n = quantity.clamp(1, target.removable.max(1));
    let button = if base && target.count == 1 {
        "Remove the Base".to_owned()
    } else {
        format!("Remove {n} {}", if n == 1 { one } else { many })
    };
    // Whether `n` of the group's pieces hold no Cash, so their plain return can be
    // offered, or is refused for another reason the row then states.
    let enough_free = n <= place.free((executor, target.kind, target.state));
    let holder_rows = holder::rows(view, choice(n)?, selected, &button, enough_free);
    let removal = if holder_rows.is_empty() {
        choice(n).filter(|c| c.supported)?
    } else {
        choice(n)?
    };
    let mut lines = vec![];
    if target.removable < target.count
        && let Some(limit) = choice(target.removable + 1)
    {
        lines.push(note(limit.explanation.clone()));
    }
    lines.extend(removal_lines(view, removal));
    // A limit's reason is a rule note: it follows the results.
    let lines = placed(lines);
    let title = if target.kind == crate::Kind::Guerrilla {
        format!("{} Guerrilla · {:?}", executor.name(), target.state)
    } else {
        format!("{} {one}", executor.name())
    };
    let size = if target.count > 1 {
        format!("stack of {}", target.count)
    } else {
        format!("1 {one}")
    };
    Some(Card {
        kind: if holder_rows.is_empty() {
            CardKind::Piece
        } else {
            CardKind::HolderReturn
        },
        rally: None,
        twelve: None,
        space: target.space.clone(),
        here: place.name.clone(),
        piece: Some(key),
        revision: view.revision,
        title,
        subtitle: format!("{} · {size} · voluntary removal (R 1.4.1)", place.name),
        rows: if holder_rows.is_empty() {
            vec![Row {
                chosen: true,
                lines,
                button: Some(button),
                ..Row::of(removal)
            }]
        } else {
            holder_rows
        },
        stepper: (target.count > 1).then_some(Stepper {
            value: n,
            max: target.removable,
            count: target.count,
        }),
        cancel: true,
        cancel_submit: None,
        footer: PIECE_FOOTER.into(),
    })
}

/// The popover's root, kept at its anchor on the space by the shared `LabelAnchor`.
#[derive(Component)]
pub(super) struct Root {
    /// The region's leftmost and rightmost top-surface points, as seen when it opened.
    ends: [Vec3; 2],
    card: Entity,
    leader: Entity,
    anchor_from_top: Option<f32>,
    pub placed: bool,
}

/// The card, for the development seat.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Shown {
    pub card: Card,
    pub pinned: bool,
}

#[derive(Component)]
pub(super) struct CardNode;

/// The region's top-surface ends on screen: leftmost and rightmost, in world space.
fn region_ends(
    space: &str,
    camera: (&Camera, &GlobalTransform),
    meshes: &Query<(Entity, &Mesh3d, &GlobalTransform)>,
    mesh_assets: &Assets<Mesh>,
    controls: &Query<&Control>,
    parents: &Query<&ChildOf>,
) -> Option<[Vec3; 2]> {
    let mut points = vec![];
    for (entity, mesh, at) in meshes {
        let mut current = Some(entity);
        let mut belongs = false;
        while let Some(e) = current {
            if let Ok(Control {
                action: Action::Space(found),
                ..
            }) = controls.get(e)
            {
                belongs = found == space;
                break;
            }
            current = parents.get(e).ok().map(ChildOf::parent);
        }
        if !belongs {
            continue;
        }
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) = mesh_assets
            .get(&mesh.0)
            .and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION))
        {
            points.extend(
                vertices
                    .iter()
                    .map(|v| at.transform_point(Vec3::from_array(*v))),
            );
        }
    }
    let top = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let screen = |p: &Vec3| {
        camera
            .0
            .world_to_viewport(camera.1, *p)
            .map_or(f32::NAN, |s| s.x)
    };
    let surface: Vec<Vec3> = points
        .into_iter()
        .filter(|p| (p.y - top).abs() < 0.001)
        .collect();
    let left = surface
        .iter()
        .min_by(|a, b| screen(a).total_cmp(&screen(b)))?;
    let right = surface
        .iter()
        .max_by(|a, b| screen(a).total_cmp(&screen(b)))?;
    Some([*left, *right])
}

/// The drawing context every popover text shares: the admitted art for emblems.
pub(super) struct Ink<'a> {
    pub art: &'a Art,
}

/// Spawns a line of popover text in the card's flow, drawn whole on one line. Faction
/// names become #60's inline emblems by `naming` (story 60), except 26July on a red
/// button; the words keep every name for the seat (`emblems::Plain`).
#[allow(clippy::too_many_arguments)]
pub(super) fn words(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    text: &str,
    naming: Naming,
    red: bool,
    font: &Handle<Font>,
    size: f32,
    color: Color,
    grow: bool,
) -> Entity {
    words_in(
        commands, ink, parent, text, naming, red, font, size, color, grow, None,
    )
}

/// As [`words`], broken into lines where the next unit would not fit `width` (in the
/// units of `size`), measured in the face and size it is drawn in with each inline
/// emblem at its drawn width, and drawn as broken (`TextLayout::no_wrap`), as the
/// panels' lines are (#356, #362). A citation stays whole and a last line keeps two
/// words where they fit (`lettering::Column`).
#[allow(clippy::too_many_arguments)]
pub(super) fn words_in(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    text: &str,
    naming: Naming,
    red: bool,
    font: &Handle<Font>,
    size: f32,
    color: Color,
    grow: bool,
    width: Option<f32>,
) -> Entity {
    words_after(
        commands,
        ink,
        parent,
        text,
        (naming, &[false; 4]),
        red,
        font,
        size,
        color,
        grow,
        width,
    )
}

/// As [`words_in`], for one of several texts read together: `before` holds the
/// factions mentioned in the earlier ones, for [`Naming::FirstMention`] (#60).
#[allow(clippy::too_many_arguments)]
pub(super) fn words_after(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    text: &str,
    (naming, before): (Naming, &[bool; 4]),
    red: bool,
    font: &Handle<Font>,
    size: f32,
    color: Color,
    grow: bool,
    width: Option<f32>,
) -> Entity {
    let face = if *font == ink.art.italic {
        super::lettering::Face::Italic
    } else if *font == ink.art.font {
        super::lettering::Face::Regular
    } else {
        super::lettering::Face::Bold
    };
    let drawn = match width {
        Some(width) => super::lettering::Column {
            size,
            width,
            naming,
        }
        .lines_in(face, text, before)
        .join("\n"),
        None => text.to_owned(),
    };
    let font = TextFont {
        font: font.clone().into(),
        font_size: size.into(),
        ..default()
    };
    let segments = emblems::segments_after(&drawn, naming, red, &mut before.clone());
    let (first, rest) = match segments.split_first() {
        Some((emblems::Segment::Words(words), rest)) => (words.clone(), rest),
        _ => (String::new(), &segments[..]),
    };
    let root = commands
        .spawn((
            Text::new(first),
            emblems::Plain(text.into()),
            font.clone(),
            TextColor(color),
            TextLayout::no_wrap(),
            Node {
                flex_grow: if grow { 1. } else { 0. },
                flex_shrink: if grow { 1. } else { 0. },
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    emblems::spawn_rest(
        commands,
        ink.art,
        root,
        rest,
        &font,
        TextColor(color),
        size * emblems::HEIGHT,
    );
    root
}

/// A rule or divider: its plate, stretched across the card.
pub(super) fn rule(
    commands: &mut Commands,
    art: &Art,
    parent: Entity,
    height: f32,
    file: &str,
    part: String,
) {
    commands.spawn((
        ImageNode::new(art.images[file].clone()).with_mode(NodeImageMode::Stretch),
        Node {
            height: px(height),
            flex_shrink: 0.,
            ..default()
        },
        Part(part),
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

/// One of the four row state marks: the layout's own 10 px marks, exported from
/// FigCraft and admitted with the highlights (`highlights.json` "marks"), so the "not
/// yet" ring is dashed as designed.
fn mark(commands: &mut Commands, art: &Art, parent: Entity, mark: Mark, s: f32) {
    commands.spawn((
        ImageNode::new(art.images[mark_image(mark)].clone()),
        Node {
            width: px(10. * s),
            height: px(10. * s),
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

fn mark_image(mark: Mark) -> &'static str {
    match mark {
        Mark::Selectable => "atlas-popover-mark-selectable.png",
        Mark::NotYet => "atlas-popover-mark-not-yet.png",
        Mark::Unavailable => "atlas-popover-mark-unavailable.png",
        Mark::Done => "atlas-popover-mark-done.png",
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    commands: &mut Commands,
    art: &Art,
    bold: &Handle<Font>,
    card: &Card,
    pinned: bool,
    ends: [Vec3; 2],
    s: f32,
) {
    let regular = art.font.clone();
    let ink = Ink { art };
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            LabelAnchor::point(ends[1]).left_edge().within_viewport(),
            GlobalZIndex(8),
            Pickable::IGNORE,
            Shown {
                card: card.clone(),
                pinned,
            },
        ))
        .id();
    let image = |key: &str| ImageNode::new(art.images[key].clone());
    commands.spawn((
        image("atlas-status-anchor.png"),
        Node {
            position_type: PositionType::Absolute,
            left: px(-frame::DOT / 2. * s),
            top: px(-frame::DOT / 2. * s),
            width: px(frame::DOT * s),
            height: px(frame::DOT * s),
            ..default()
        },
        ZIndex(1),
        Pickable::IGNORE,
        ChildOf(root),
    ));
    let leader = commands
        .spawn((
            image("atlas-status-leader.png"),
            Node {
                position_type: PositionType::Absolute,
                left: px(0.),
                top: px(-s),
                width: px(frame::LEADER * s),
                height: px(2. * s),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    let casino = matches!(card.kind, CardKind::OpenCasino | CardKind::ClosedCasino);
    // The paid Rally and The Twelve draw their own selected 1920 × 1080 layouts.
    let designed = matches!(card.kind, CardKind::PaidRally | CardKind::TheTwelve);
    let width = match card.kind {
        CardKind::Protected => frame::TAG_WIDTH,
        CardKind::OpenCasino | CardKind::ClosedCasino => casino::WIDTH,
        CardKind::PaidRally => paid_rally::WIDTH,
        CardKind::TheTwelve => the_twelve::WIDTH,
        _ => frame::WIDTH,
    };
    let body = commands
        .spawn((
            CardNode,
            Node {
                position_type: PositionType::Absolute,
                left: px(frame::LEADER * s),
                top: px(0.),
                width: px(width * s),
                height: match card.kind {
                    CardKind::PaidRally => px(paid_rally::height(card) * s),
                    CardKind::TheTwelve => px(the_twelve::height(card) * s),
                    _ if casino => px(casino::height(card) * s),
                    _ => Val::Auto,
                },
                flex_direction: FlexDirection::Column,
                // The plate draws the 1 px stroke inside this padding; then 10 below.
                padding: if casino || designed {
                    UiRect::ZERO
                } else {
                    UiRect::new(px(s), px(s), px(s), px(11. * s))
                },
                ..default()
            },
            Part("popover-card".into()),
            // Opaque to the pointer, so a click on the card never reaches the map.
            ChildOf(root),
        ))
        .id();
    plate(commands, art, body, plate::CARD, s);
    commands.entity(root).insert(Root {
        ends,
        card: body,
        leader,
        anchor_from_top: casino.then_some(casino::ANCHOR_FROM_TOP),
        placed: false,
    });
    if casino {
        casino::draw(commands, &ink, body, card, bold, s);
        return;
    }
    if let Some(rally) = &card.rally {
        paid_rally::draw(commands, art, body, card, rally, bold, s);
        return;
    }
    if let Some(twelve) = &card.twelve {
        the_twelve::draw(commands, art, body, card, twelve, bold, s);
        return;
    }
    // A-P6's tag carries an ink rule: it informs, and nothing on it acts.
    rule(
        commands,
        art,
        body,
        frame::RULE * s,
        if card.kind == CardKind::Protected {
            plate::RULE_INK
        } else {
            plate::RULE_PRIMARY
        },
        "popover-rule".into(),
    );
    let header = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2. * s),
                padding: UiRect::new(
                    px(frame::INSET * s),
                    px(frame::INSET * s),
                    px(frame::TOP * s),
                    px(8. * s),
                ),
                ..default()
            },
            Part("popover-header".into()),
            Pickable::IGNORE,
            ChildOf(body),
        ))
        .id();
    // A title introduces its subject, so it keeps faction names (#60).
    words_in(
        commands,
        &ink,
        header,
        &card.title,
        Naming::Names,
        false,
        bold,
        15. * s,
        INK,
        false,
        Some(text_width(card) * s),
    );
    words_in(
        commands,
        &ink,
        header,
        &card.subtitle,
        Naming::Emblems,
        false,
        &regular,
        frame::SUBTITLE_SIZE * s,
        QUIET,
        false,
        Some(text_width(card) * s),
    );
    match card.kind {
        CardKind::Space => space_rows(commands, &ink, body, card, bold, s),
        CardKind::Piece | CardKind::HolderReturn | CardKind::Protected => {
            piece_body(commands, &ink, body, card, bold, s)
        }
        CardKind::OpenCasino
        | CardKind::ClosedCasino
        | CardKind::PaidRally
        | CardKind::TheTwelve => unreachable!(),
    }
    let footer = commands
        .spawn((
            Node {
                padding: UiRect::new(px(14. * s), px(14. * s), px(6. * s), px(0.)),
                ..default()
            },
            Part("popover-footer".into()),
            Pickable::IGNORE,
            ChildOf(body),
        ))
        .id();
    words_in(
        commands,
        &ink,
        footer,
        &card.footer,
        Naming::Emblems,
        false,
        &regular,
        11. * s,
        QUIET,
        false,
        Some(text_width(card) * s),
    );
}

/// The lines of a row in D · Ruled headings (spec #353): an instruction in ink; each
/// run of results as a list under its small-capital heading, beside a rule in
/// `faction`'s colour (solid for DONE, the faction's authored dash for ON COMMIT), each
/// item in ink after its mark, which only an item's first line carries; then the rule
/// notes in grey Lato Italic. With `named`, the parts are named for the seat and the
/// layout comparison (the chosen row's preview, or a piece popover's).
#[allow(clippy::too_many_arguments)]
fn lines(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    lines: &[Line],
    faction: Faction,
    named: bool,
    bold: &Handle<Font>,
    (here, width, s): (&str, f32, f32),
) {
    let regular = ink.art.font.clone();
    let mut notes = 0;
    // The row's lists are read together: a faction's first mention in them keeps its
    // name, later ones are emblems (#60).
    let mut seen = [false; 4];
    let mut i = 0;
    while i < lines.len() {
        let (kind, item) = &lines[i];
        if kind.heading().is_some() {
            let items: Vec<ResultItem> = lines[i..]
                .iter()
                .take_while(|(k, _)| k == kind)
                .map(|(_, w)| w.clone())
                .collect();
            i += items.len();
            list(
                commands,
                ink,
                parent,
                (*kind, &items, &mut seen),
                faction,
                named,
                bold,
                (here, width, s),
            );
            continue;
        }
        i += 1;
        let note = *kind == LineKind::RuleNote;
        let line = words_in(
            commands,
            ink,
            parent,
            &item.text,
            Naming::Emblems,
            false,
            if note { &ink.art.italic } else { &regular },
            if note {
                frame::NOTE_SIZE
            } else {
                frame::LINE_SIZE
            } * s,
            if note { QUIET } else { INK },
            false,
            Some(width * s),
        );
        commands.entity(line).insert(*kind);
        if named && note {
            commands
                .entity(line)
                .insert(Part(format!("popover-note:{notes}")));
            notes += 1;
        }
    }
}

/// A result list of D · Ruled headings in a popover row ([`lines`]). Its heading carries
/// the list for the seat ([`results::Listed`]), with the items as the authority words
/// them.
#[allow(clippy::too_many_arguments)]
fn list(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    (kind, items, seen): (LineKind, &[ResultItem], &mut [bool; 4]),
    faction: Faction,
    named: bool,
    bold: &Handle<Font>,
    (here, width, s): (&str, f32, f32),
) {
    let (Some(heading), Some(slug), Some(mark)) = (kind.heading(), kind.slug(), kind.mark()) else {
        return;
    };
    let block = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(frame::LIST_GAP * s),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    let name = |part: &str| named.then(|| Part(part.to_owned()));
    let label = commands
        .spawn((
            Text::new(heading),
            TextFont {
                font: bold.clone().into(),
                font_size: (frame::CAPS_SIZE * s).into(),
                ..default()
            },
            LetterSpacing::Px(frame::CAPS_SPACING * s),
            TextColor(QUIET),
            results::Listed {
                part: format!("popover-results-label:{slug}"),
                kind,
                items: said(items),
            },
            Pickable::IGNORE,
            ChildOf(block),
        ))
        .id();
    if let Some(part) = name(&format!("popover-results-label:{slug}")) {
        commands.entity(label).insert(part);
    }
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(block),
        ))
        .id();
    let rule = commands
        .spawn((
            Node {
                width: px(frame::LIST_RULE_W * s),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(body),
        ))
        .id();
    match kind.dash(faction) {
        Some(dash) => {
            commands
                .entity(rule)
                .insert(ImageNode::new(ink.art.images[&dash].clone()).with_mode(
                    NodeImageMode::Tiled {
                        tile_x: false,
                        tile_y: true,
                        // Bevy repeats a tile of the image's pixel height × this value: one
                        // period of the dash at this window's scale.
                        stretch_value: frame::DASH_PERIOD * s / frame::DASH_IMAGE,
                    },
                ));
        }
        None => {
            commands
                .entity(rule)
                .insert(BackgroundColor(super::victory::color(faction)));
        }
    }
    if let Some(part) = name(&format!("popover-results-rule:{slug}")) {
        commands.entity(rule).insert(part);
    }
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_shrink: 1.,
                row_gap: px(frame::ITEM_GAP * s),
                padding: UiRect::left(px((frame::MARK_X - frame::LIST_RULE_W) * s)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(body),
        ))
        .id();
    let setting = frame::item(width - frame::TEXT_X);
    for drawn in pieces::drawn(kind, items, &setting, Some(here), seen) {
        let row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px((frame::TEXT_X - frame::MARK_X - frame::MARK) * s),
                    align_items: AlignItems::FlexStart,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(column),
            ))
            .id();
        let image = commands
            .spawn((
                ImageNode::new(ink.art.images[mark].clone()),
                Node {
                    width: px(frame::MARK * s),
                    height: px(frame::MARK * s),
                    margin: UiRect::top(px(frame::MARK_TOP * s)),
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(row),
            ))
            .id();
        let n = drawn.item;
        let part = named.then(|| drawn.part(&format!("popover-result:{slug}:{n}")));
        if named {
            let part = drawn.part(&format!("popover-results-mark:{slug}:{n}"));
            commands.entity(image).insert(Part(part));
        }
        let laid = match &drawn.body {
            Body::Pieces(laid) => laid,
            Body::Words(_) => {
                let line = words_after(
                    commands,
                    ink,
                    row,
                    &items[n].text,
                    (Naming::FirstMention, &drawn.before),
                    false,
                    &ink.art.font,
                    frame::LINE_SIZE * s,
                    INK,
                    true,
                    Some(setting.column.width * s),
                );
                commands.entity(line).insert(kind);
                if let Some(part) = part {
                    commands.entity(line).insert(Part(part));
                }
                continue;
            }
        };
        // The gap between two items is a part of a line's height.
        let height = setting.line * laid.rows as f32 - frame::ITEM_GAP;
        let line = commands
            .spawn((
                Node {
                    width: px(setting.column.width * s),
                    height: px(height * s),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(row),
            ))
            .id();
        let named = (part.as_deref(), kind);
        laid.draw_in(commands, ink.art, line, frame::LINE_SIZE, named, bold, s);
    }
}

/// The committing button: `action/primary`, Bold 14 in `paper`. It submits its choice
/// as the panel's button does. On red, 26July keeps its name (#60).
#[allow(clippy::too_many_arguments)]
fn commit(
    commands: &mut Commands,
    ink: &Ink,
    parent: Entity,
    label: &str,
    owner: Faction,
    revision: u64,
    choice: &str,
    grow: bool,
    bold: &Handle<Font>,
    s: f32,
) {
    let button = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                flex_grow: if grow { 1. } else { 0. },
                padding: UiRect::new(
                    px(frame::BUTTON_PAD_X * s),
                    px(frame::BUTTON_PAD_X * s),
                    px(7. * s),
                    px(7. * s),
                ),
                ..default()
            },
            Control {
                name: "popover:commit".into(),
                choice: false,
                action: Action::Submit(owner, revision, choice.into()),
            },
            Part("popover-commit".into()),
            ChildOf(parent),
        ))
        .observe(click)
        .id();
    plate(commands, ink.art, button, plate::PRIMARY, s);
    let caption = words(
        commands,
        ink,
        button,
        label,
        Naming::Emblems,
        true,
        bold,
        frame::BUTTON_SIZE * s,
        PAPER,
        false,
    );
    commands.entity(caption).insert(Part(COMMIT_LABEL.into()));
}

const COMMIT_LABEL: &str = "popover-commit-label";

/// A-P1/A-P3/A-P4: one row per action in the space.
fn space_rows(
    commands: &mut Commands,
    ink: &Ink,
    body: Entity,
    card: &Card,
    bold: &Handle<Font>,
    s: f32,
) {
    let regular = ink.art.font.clone();
    for (i, row) in card.rows.iter().enumerate() {
        rule(
            commands,
            ink.art,
            body,
            s,
            plate::DIVIDER,
            format!("popover-divider:{i}"),
        );
        let node = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(if row.chosen { 6. } else { 5. } * s),
                    padding: UiRect::new(
                        px(14. * s),
                        px(14. * s),
                        px(8. * s),
                        px(if row.chosen { 10. } else { 8. } * s),
                    ),
                    ..default()
                },
                Part(if row.chosen {
                    "popover-row-chosen".into()
                } else {
                    "popover-row".into()
                }),
                ChildOf(body),
            ))
            .id();
        if row.chosen {
            plate(commands, ink.art, node, plate::ROW_CHOSEN, s);
        }
        let action = row
            .choice
            .as_ref()
            .and_then(|c| c.split_once(':'))
            .map(|(_, a)| a.to_owned());
        match &action {
            // Choosing a selectable row only shows its preview. The chosen row keeps
            // its name, so keyboard focus stays on it once Enter has chosen it (#168);
            // choosing it again changes nothing.
            Some(action) if row.mark == Mark::Selectable => {
                commands
                    .entity(node)
                    .insert(Control {
                        name: format!("popover:row:{action}"),
                        choice: false,
                        action: Action::Row(action.clone()),
                    })
                    .observe(click);
            }
            _ => {
                commands.entity(node).insert(Pickable::IGNORE);
            }
        }
        let head = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8. * s),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(node),
            ))
            .id();
        mark(commands, ink.art, head, row.mark, s);
        let quiet_head = matches!(row.mark, Mark::Unavailable | Mark::Done);
        // The action grows beside its mark and its kind; it breaks in the room they
        // leave.
        let kind = super::lettering::width(&row.kind, 11., Naming::Emblems, &[false; 4]);
        words_in(
            commands,
            ink,
            head,
            &row.head,
            Naming::Emblems,
            false,
            bold,
            13. * s,
            if quiet_head { QUIET } else { INK },
            true,
            Some((frame::TEXT - 10. - 8. - 8. - kind) * s),
        );
        words(
            commands,
            ink,
            head,
            &row.kind,
            Naming::Emblems,
            false,
            &regular,
            11. * s,
            if row.mark == Mark::NotYet {
                PRIMARY
            } else {
                QUIET
            },
            false,
        );
        let parent = if row.chosen {
            commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4. * s),
                        padding: UiRect::left(px(frame::PREVIEW_INDENT * s)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(node),
                ))
                .id()
        } else {
            node
        };
        let width = if row.chosen {
            frame::TEXT - frame::PREVIEW_INDENT
        } else {
            frame::TEXT
        };
        lines(
            commands,
            ink,
            parent,
            &row.lines,
            row.owner,
            row.chosen || row.mark == Mark::Done,
            bold,
            (&card.here, width, s),
        );
        if !row.remedies.is_empty() || row.no_remedy.is_some() {
            let remedies = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(6. * s),
                        row_gap: px(5. * s),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(node),
                ))
                .id();
            let lead = row.no_remedy.as_deref().unwrap_or("In this task:");
            words_in(
                commands,
                ink,
                remedies,
                lead,
                Naming::Emblems,
                false,
                &regular,
                11. * s,
                QUIET,
                false,
                Some(frame::TEXT * s),
            );
            for remedy in &row.remedies {
                let chip = commands
                    .spawn((
                        Node {
                            // 3/7, inside the plate's 1 px outline.
                            padding: UiRect::new(px(8. * s), px(8. * s), px(4. * s), px(4. * s)),
                            ..default()
                        },
                        Pickable::IGNORE,
                        ChildOf(remedies),
                    ))
                    .id();
                plate(commands, ink.art, chip, plate::CHIP, s);
                words(
                    commands,
                    ink,
                    chip,
                    remedy,
                    Naming::Emblems,
                    false,
                    &regular,
                    12. * s,
                    PRIMARY,
                    false,
                );
            }
        }
        if let (Some(label), Some(choice)) = (&row.button, &row.choice) {
            commit(
                commands,
                ink,
                node,
                label,
                row.owner,
                card.revision,
                choice,
                false,
                bold,
                s,
            );
        }
    }
}

/// A-P5/A-P7: the stack's quantity, the removal's consequences, Remove and Cancel;
/// A-P6: the protected Guerrilla's reason. One divider above the body.
#[allow(clippy::too_many_arguments)]
fn quantity_stepper(
    commands: &mut Commands,
    ink: &Ink,
    node: Entity,
    stepper: Stepper,
    label: &str,
    bold: &Handle<Font>,
    s: f32,
) {
    let regular = ink.art.font.clone();
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8. * s),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(node),
        ))
        .id();
    words(
        commands,
        ink,
        head,
        label,
        Naming::Emblems,
        false,
        bold,
        13. * s,
        INK,
        false,
    );
    // 80 × 26, radius 2, `paper` with a 1 px `ink` stroke: −, the value in a
    // `rule`-boxed cell, +. A step past the bounds is drawn in `rule` and inert.
    let frame = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                // Inside the plate's 1 px stroke.
                padding: UiRect::all(px(s)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(head),
        ))
        .id();
    plate(commands, ink.art, frame, plate::STEPPER, s);
    for (glyph, width, step) in [("−", 24., Some(-1)), ("", 30., None), ("+", 24., Some(1))] {
        let enabled = match step {
            Some(-1) => stepper.value > 1,
            Some(_) => stepper.value < stepper.max,
            None => true,
        };
        let cell = commands
            .spawn((
                Node {
                    width: px(width * s),
                    height: px(24. * s),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: if step.is_none() {
                        UiRect::all(px(s))
                    } else {
                        UiRect::ZERO
                    },
                    ..default()
                },
                ChildOf(frame),
            ))
            .id();
        if step.is_none() {
            plate(commands, ink.art, cell, plate::STEPPER_VALUE, s);
        }
        match step {
            Some(step) if enabled => {
                commands
                    .entity(cell)
                    .insert(Control {
                        name: format!(
                            "popover:quantity:{}",
                            if step < 0 { "minus" } else { "plus" }
                        ),
                        choice: false,
                        action: Action::Quantity(step),
                    })
                    .observe(click);
            }
            _ => {
                commands.entity(cell).insert(Pickable::IGNORE);
            }
        }
        let text = if step.is_none() {
            stepper.value.to_string()
        } else {
            glyph.to_owned()
        };
        words(
            commands,
            ink,
            cell,
            &text,
            Naming::Emblems,
            false,
            bold,
            14. * s,
            if enabled { INK } else { RULE },
            false,
        );
    }
    words(
        commands,
        ink,
        head,
        &format!("of {}", stepper.count),
        Naming::Emblems,
        false,
        &regular,
        13. * s,
        INK,
        false,
    );
}

fn piece_body(
    commands: &mut Commands,
    ink: &Ink,
    body: Entity,
    card: &Card,
    bold: &Handle<Font>,
    s: f32,
) {
    // A return that moves Cash (#348): its destination rows are chosen as a space
    // popover's rows are, and Remove is on the chosen row.
    let holder = card.kind == CardKind::HolderReturn;
    // Its stepper, if any, stands under one divider; each row brings its own.
    let node = (!holder || card.stepper.is_some()).then(|| {
        rule(
            commands,
            ink.art,
            body,
            s,
            plate::DIVIDER,
            "popover-divider:0".into(),
        );
        commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6. * s),
                    padding: UiRect::new(px(14. * s), px(14. * s), px(8. * s), px(10. * s)),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(body),
            ))
            .id()
    });
    if let (Some(node), Some(stepper)) = (node, card.stepper) {
        quantity_stepper(commands, ink, node, stepper, "Remove", bold, s);
    }
    if holder {
        space_rows(commands, ink, body, card, bold, s);
        if card.cancel {
            let actions = commands
                .spawn((
                    Node {
                        padding: UiRect::new(px(14. * s), px(14. * s), px(6. * s), px(0.)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(body),
                ))
                .id();
            let action = match &card.cancel_submit {
                Some((owner, choice)) => Action::Submit(*owner, card.revision, choice.clone()),
                None => Action::Dismiss,
            };
            cancel(commands, ink, actions, action, s);
        }
        return;
    }
    let node = node.expect("A card of one row has its body");
    let Some(row) = card.rows.first() else {
        return;
    };
    let preview = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4. * s),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(node),
        ))
        .id();
    lines(
        commands,
        ink,
        preview,
        &row.lines,
        row.owner,
        true,
        bold,
        (&card.here, text_width(card), s),
    );
    let (Some(label), Some(choice)) = (&row.button, &row.choice) else {
        return;
    };
    let actions = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(8. * s),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(node),
        ))
        .id();
    commit(
        commands,
        ink,
        actions,
        label,
        row.owner,
        card.revision,
        choice,
        true,
        bold,
        s,
    );
    if card.cancel {
        cancel(commands, ink, actions, Action::Dismiss, s);
    }
}

/// The piece or pending-exchange popover's Cancel button.
fn cancel(commands: &mut Commands, ink: &Ink, actions: Entity, action: Action, s: f32) {
    let regular = ink.art.font.clone();
    let cancel = commands
        .spawn((
            Node {
                // 7/12, inside the plate's 1 px outline.
                padding: UiRect::new(px(13. * s), px(13. * s), px(8. * s), px(8. * s)),
                ..default()
            },
            Control {
                name: "popover:cancel".into(),
                choice: false,
                action,
            },
            ChildOf(actions),
        ))
        .observe(click)
        .id();
    plate(commands, ink.art, cancel, plate::CANCEL, s);
    words(
        commands,
        ink,
        cancel,
        "Cancel",
        Naming::Emblems,
        false,
        &regular,
        14. * s,
        INK,
        false,
    );
}

/// Which 26July group the pointer is over, for the piece popover's hover (#73). The
/// nearest hit decides, so a piece in front of its region wins.
pub(super) fn hover_piece(
    hits: Res<HoverMap>,
    pieces: Query<&OwnPiece>,
    parents: Query<&ChildOf>,
    counts: Query<&LabelAnchor, With<Count>>,
    mut popover: ResMut<Popover>,
) {
    let hovered = hits.get(&PointerId::Mouse).and_then(|hits| {
        let (entity, _) = hits.iter().min_by(|a, b| a.1.depth.total_cmp(&b.1.depth))?;
        // A piece's count stands for its piece.
        let entity = match counts.get(*entity) {
            Ok(LabelAnchor {
                to: unfolded_tabletop::label_anchor::Anchor::Entity { entity, .. },
                ..
            }) => *entity,
            _ => *entity,
        };
        let mut current = Some(entity);
        while let Some(e) = current {
            if let Ok(piece) = pieces.get(e) {
                return Some(piece.key.clone());
            }
            current = parents.get(e).ok().map(ChildOf::parent);
        }
        None
    });
    if popover.hovered != hovered {
        popover.hovered = hovered;
    }
}

/// What anchors a popover: the regions' meshes and controls for a space, and the
/// 26July tokens for a piece.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Anchors<'w, 's> {
    meshes: Query<'w, 's, (Entity, &'static Mesh3d, &'static GlobalTransform)>,
    mesh_assets: Res<'w, Assets<Mesh>>,
    controls: Query<'w, 's, &'static Control>,
    parents: Query<'w, 's, &'static ChildOf>,
    pieces: Query<'w, 's, (&'static OwnPiece, &'static GlobalTransform)>,
}

/// Opens, replaces or closes the popover from the targeting state, the pinned space,
/// and in removal mode the piece the pointer rests on.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut commands: Commands,
    art: Res<Art>,
    ui: Res<Interface>,
    targeting: Res<Targeting>,
    mut popover: ResMut<Popover>,
    bold: Res<Bold>,
    fonts: Res<Assets<Font>>,
    mut context: ResMut<bevy::text::FontCx>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<TableCamera>>,
    anchors: Anchors,
    roots: Query<Entity, With<Root>>,
    main_view: Res<super::areas::Layout>,
    mut previous: Local<Option<(Card, bool, f32)>>,
) {
    let Some(view) = &targeting.view else {
        return;
    };
    // Removal mode (#73): the piece popover replaces the space popover.
    let removable = |key: &str| targeting.piece(key).is_some_and(piece_opens);
    if popover
        .piece
        .as_ref()
        .is_some_and(|(key, revision)| *revision != view.revision || !removable(key))
    {
        popover.piece = None;
    }
    let offered = |space: &str| targeting.state(space).is_some_and(SpaceState::choosable);
    let pending_exchange = pending_exchange(view);
    if let Some((space, revision)) = popover.pinned.as_ref()
        && (*revision != view.revision || !offered(space))
    {
        if let Some((faction, pending)) = pending_exchange
            && ui.plays(faction)
            && pending.space == *space
            && *revision + 1 == view.revision
            && offered(space)
        {
            let kept = space.clone();
            popover.pinned = Some((kept, view.revision));
            popover.selected = None;
        } else {
            popover.pinned = None;
            popover.selected = None;
        }
    }
    let designed_scale = (window.width() / 1920.).min(window.height() / 1080.);
    let ref_scale = reference_pixel(&window);
    let pinned = popover.pinned.as_ref().map(|(space, _)| space.clone());
    // A space's popover opens on a click only; hover keeps the status tag.
    let space = pinned.clone();
    let shown = if targeting.removal.is_some() {
        let kept = popover.piece.as_ref().map(|(key, _)| key.clone());
        // A removable piece's popover opens on a click only (#58 story 49); hover
        // shows only the protected Guerrilla's reason tag (story 48).
        let key = kept.clone().or_else(|| {
            popover.hovered.clone().filter(|key| {
                ui.status.visible().is_some()
                    && ui.rested.is_none()
                    && targeting
                        .piece(key)
                        .is_some_and(|t| t.mark == PieceState::Protected)
            })
        });
        key.and_then(|key| {
            let quantity = if kept.as_ref() == Some(&key) {
                popover.quantity
            } else {
                1
            };
            let selected = kept
                .is_some()
                .then_some(popover.selected.as_deref())
                .flatten();
            piece_content(view, targeting.piece(&key)?, quantity, selected)
                .map(|card| (card.read_by(&ui), kept.is_some(), ref_scale))
        })
    } else {
        // The room `place` keeps the card in: the clear area less its two margins.
        let room = main_view.clear(&window).height() - 2. * frame::MARGIN * ref_scale;
        space.and_then(|space| {
            content(view, &space, popover.selected.as_deref()).map(|card| {
                let s = if card.twelve.is_some() {
                    the_twelve::fit(&card, designed_scale, room)
                } else if card.rally.is_some() {
                    designed_scale
                } else {
                    ref_scale
                };
                (card.read_by(&ui), pinned.is_some(), s)
            })
        })
    };
    let bold_ready = fonts
        .get(&bold.0)
        .is_some_and(|font| unfolded_tabletop::loading::font_registered(font, &mut context));
    if *previous == shown || !bold_ready {
        return;
    }
    let ends = match &shown {
        // A piece popover is anchored beside its piece.
        Some((
            Card {
                piece: Some(key), ..
            },
            ..,
        )) => {
            let Some(at) = anchors
                .pieces
                .iter()
                .find(|(p, _)| &p.key == key)
                .map(|(_, at)| at.translation())
            else {
                return;
            };
            Some([at - Vec3::X * 0.16, at + Vec3::X * 0.16])
        }
        Some((card, ..)) => {
            // Retried next frame until the region's mesh is loaded.
            let Some(ends) = region_ends(
                &card.space,
                *camera,
                &anchors.meshes,
                &anchors.mesh_assets,
                &anchors.controls,
                &anchors.parents,
            ) else {
                return;
            };
            Some(ends)
        }
        None => None,
    };
    for root in &roots {
        commands.entity(root).despawn();
    }
    previous.clone_from(&shown);
    if let (Some((card, pinned, s)), Some(ends)) = (shown, ends) {
        spawn(&mut commands, &art, &bold.0, &card, pinned, ends, s);
    }
}

/// Puts the card beside its space: to the right of the region if it fits before the
/// Operation panel, else to its left, and vertically inside the map. The shared
/// `LabelAnchor` keeps the root on the region's end as the camera moves.
#[allow(clippy::type_complexity)]
pub(super) fn place(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<TableCamera>>,
    main_view: Res<super::areas::Layout>,
    mut roots: Query<(&mut Root, &mut LabelAnchor)>,
    mut nodes: Query<(&mut Node, &ComputedNode)>,
) {
    let (camera, camera_at) = *camera;
    let s = reference_pixel(&window);
    // Cards open in the part of the window the areas at its edges leave clear.
    let map = main_view.clear(&window);
    let panel_left = window.width() - 540. * s;
    let margin = frame::MARGIN * s;
    for (mut root, mut anchor) in &mut roots {
        let Ok((_, card)) = nodes.get(root.card) else {
            continue;
        };
        let width = frame::LEADER * s + card.size().x * card.inverse_scale_factor;
        let height = card.size().y * card.inverse_scale_factor;
        if height <= 0. {
            continue;
        }
        let [left_end, right_end] = root.ends;
        let project = |p: Vec3| camera.world_to_viewport(camera_at, p).ok();
        let (Some(left_at), Some(right_at)) = (project(left_end), project(right_end)) else {
            continue;
        };
        let right = right_at.x + width + margin <= panel_left.min(window.width());
        let fits_left = left_at.x - width - margin >= map.min.x;
        let (to, at, sign) = if right || !fits_left {
            (right_end, right_at, 1.)
        } else {
            (left_end, left_at, -1.)
        };
        // The Casino card uses C's leader position. Other cards center on the anchor.
        let anchor_from_top = root.anchor_from_top.map_or(height / 2., |y| y * s);
        let top = (at.y - anchor_from_top)
            .min(map.max.y - margin - height)
            .max(map.min.y + margin)
            - at.y;
        let card_left = if sign > 0. { frame::LEADER * s } else { -width };
        let leader_left = if sign > 0. { 0. } else { -frame::LEADER * s };
        let wanted = LabelAnchor::point(to).left_edge().within_viewport();
        let mut changed = *anchor != wanted;
        if changed {
            *anchor = wanted;
        }
        // UI layout snaps the card to whole physical pixels, so its measured height
        // can alternate by a pixel as its top moves by half of one (#72's Oriente card
        // at 3840×2160 never settled). Moving it only for a change beyond a pixel lets
        // it rest.
        let off =
            |value: Val, wanted: f32| !matches!(value, Val::Px(at) if (at - wanted).abs() <= 1.);
        for (entity, left, top) in [(root.card, card_left, top), (root.leader, leader_left, -s)] {
            if let Ok((mut node, _)) = nodes.get_mut(entity)
                && (off(node.left, left) || off(node.top, top))
            {
                node.left = px(left);
                node.top = px(top);
                changed = true;
            }
        }
        root.placed = !changed;
    }
}

fn bounds(node: &ComputedNode, at: &UiGlobalTransform) -> [f32; 4] {
    let center = at.translation * node.inverse_scale_factor;
    let half = node.size() * node.inverse_scale_factor / 2.;
    [
        center.x - half.x,
        center.y - half.y,
        center.x + half.x,
        center.y + half.y,
    ]
}

/// The shown popover for the development seat: its card, whether it is kept open,
/// the card's bounds and the anchor dot's centre, in logical window pixels.
pub(super) fn observe(world: &mut World) -> Option<serde_json::Value> {
    let (shown, root, anchor) = world
        .query::<(&Shown, &Root, &Node)>()
        .iter(world)
        .next()
        .map(|(shown, root, node)| (shown.clone(), root.card, (node.left, node.top)))?;
    let card = world
        .query::<(&ComputedNode, &UiGlobalTransform)>()
        .get(world, root)
        .ok()
        .map(|(node, at)| bounds(node, at));
    let anchor = match anchor {
        (Val::Px(x), Val::Px(y)) => Some([x, y]),
        _ => None,
    };
    // The named parts, for the comparison with `atlas-popover.layout.json`, with the
    // text a part draws: the words a line drawn by `words` stands for, or the text a
    // node draws, its lines as drawn.
    // A line's kind (spec #353) is reported as `line_kind`, beside the row's `kind`.
    type Drawn = (
        String,
        [f32; 4],
        Option<String>,
        Option<LineKind>,
        Option<[f32; 4]>,
    );
    let mut parts: Vec<Drawn> = world
        .query::<(
            &Part,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&Text>,
            Option<&emblems::Plain>,
            Option<&LineKind>,
            Option<&bevy::text::TextLayoutInfo>,
        )>()
        .iter(world)
        .map(|(part, node, at, text, plain, kind, layout)| {
            // A line drawn by `words` reports all its words, those beside its inline
            // emblems included.
            let text = plain
                .map(|p| p.0.clone())
                .or_else(|| text.map(|t| t.0.clone()));
            let ink = layout
                .filter(|_| part.0 == COMMIT_LABEL)
                .and_then(|layout| super::seat::ink_bounds(node, at, layout));
            (part.0.clone(), bounds(node, at), text, kind.copied(), ink)
        })
        .collect();
    parts.sort_by(|a, b| a.0.cmp(&b.0).then(a.1[1].total_cmp(&b.1[1])));
    let parts: Vec<_> = parts
        .into_iter()
        .map(|(part, bounds, text, kind, ink)| {
            let mut part = serde_json::json!({"part": part, "bounds": bounds, "text": text});
            if let Some(kind) = kind {
                part["line_kind"] = serde_json::json!(kind);
            }
            if let Some(ink) = ink {
                part["ink"] = serde_json::json!(ink);
            }
            part
        })
        .collect();
    Some(serde_json::json!({
        "parts": parts,
        "space": shown.card.space,
        "piece": shown.card.piece,
        "kind": shown.card.kind,
        "pinned": shown.pinned,
        "card": shown.card,
        "bounds": card,
        "anchor": anchor,
    }))
}

/// A kept-open popover not yet drawn, or a drawn one not yet beside its space.
pub(super) fn unsettled(world: &mut World) -> Vec<String> {
    let popover = world.resource::<Popover>();
    let pinned = popover.pinned.is_some() || popover.piece.is_some();
    let roots: Vec<bool> = world
        .query::<&Root>()
        .iter(world)
        .map(|r| r.placed)
        .collect();
    if (pinned && roots.is_empty()) || roots.iter().any(|placed| !placed) {
        vec!["space popover placement".into()]
    } else {
        vec![]
    }
}

/// Checks that a popover card's subtitle stays on a single line inside its text column
/// and every committing button fits horizontally inside the button plate (#551 retro).
#[cfg(test)]
pub(super) fn check_card_fit(card: &Card) -> Vec<String> {
    let mut errors = Vec::new();
    let text_w = text_width(card);
    let subtitle_col = lettering::Column {
        size: frame::SUBTITLE_SIZE,
        width: text_w,
        naming: Naming::Emblems,
    };
    let sub_lines = subtitle_col.lines_in(lettering::Face::Regular, &card.subtitle, &[false; 4]);
    // The Manifesto's names each kind of piece that qualifies the space (HIGHLIGHTS.md).
    let two = ["Terror is owed", " has "];
    let max_sub_lines = if two.iter().any(|words| card.subtitle.contains(words)) {
        2
    } else {
        1
    };
    if sub_lines.len() > max_sub_lines {
        errors.push(format!(
            "popover subtitle wrapped into {} lines {:?} (width {text_w:.1}, raw {:?})",
            sub_lines.len(),
            sub_lines,
            card.subtitle
        ));
    } else if sub_lines.len() > 1
        && Faction::ALL
            .iter()
            .any(|f| sub_lines[0].trim_end().ends_with(f.name()))
    {
        errors.push(format!(
            "popover subtitle orphaned faction emblem at line break {:?} (raw {:?})",
            sub_lines, card.subtitle
        ));
    }
    let button_max = text_w - 2. * frame::BUTTON_PAD_X;
    let button_col = lettering::Column {
        size: frame::BUTTON_SIZE,
        width: button_max,
        naming: Naming::Emblems,
    };
    // On the red button 26July keeps its name, since its emblem is red (`emblems::segments`).
    let names = lettering::Column {
        naming: Naming::Names,
        ..button_col
    };
    let m26 = Faction::M26.name();
    let drawn = |column: lettering::Column, words: &str| {
        column.width_in(lettering::Face::Bold, words, &[false; 4])
    };
    for row in &card.rows {
        if let Some(btn) = &row.button {
            let around: f32 = btn.split(m26).map(|part| drawn(button_col, part)).sum();
            let w = around + btn.matches(m26).count() as f32 * drawn(names, m26);
            if w > button_max + 0.01 {
                errors.push(format!(
                    "popover button {btn:?} measures {w:.1} > {button_max:.1}"
                ));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #567: a row built from a choice takes its mark and remedies from the choice under
    /// [`Mark`]'s contract (selectable when supported; not yet, with the authority's
    /// remedies in order, when blocked with any; unavailable otherwise), with the
    /// choice's id and owner and nothing chosen.
    #[test]
    fn a_row_takes_its_mark_and_remedies_from_its_choice() {
        let mut choice = Game::opening().observe().choices.remove(0);
        let remedies = ["Request a Resource transfer", "Choose Terror"].map(String::from);
        for (supported, remedies, mark, shown) in [
            (true, &remedies[..], Mark::Selectable, &[][..]),
            (false, &remedies[..], Mark::NotYet, &remedies[..]),
            (false, &[][..], Mark::Unavailable, &[][..]),
        ] {
            choice.supported = supported;
            choice.remedies = remedies.to_vec();
            let row = Row::of(&choice);
            assert_eq!(
                (row.mark, row.remedies.as_slice()),
                (mark, shown),
                "supported {supported}, remedies {remedies:?}"
            );
            assert_eq!(
                (row.choice.as_deref(), row.owner),
                (Some(choice.id.as_str()), choice.owner)
            );
            assert!(
                !row.chosen && row.button.is_none() && row.no_remedy.is_none(),
                "{row:?}"
            );
        }
    }

    /// #753: in Terror each space's popover names the faction, whether its Operation is
    /// Limited, and its own balance, on a refused row's card too.
    #[test]
    fn a_terror_popover_names_the_faction_that_executes_it() {
        let limited: &[&str] = &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:terror",
        ];
        for (played, space, subtitle, kind) in [
            (
                &["pass", "directorio:terror"][..],
                "havana",
                "City · Directorio Terror · 5 Resources",
                "Operation",
            ),
            (
                &["pass", "directorio:terror"],
                "sierra-maestra",
                "Province · Mountain · Directorio Terror · 5 Resources",
                "unavailable",
            ),
            (
                limited,
                "havana",
                "City · Directorio Limited Terror · 5 Resources",
                "Operation",
            ),
            (
                &["terror"],
                "santiago",
                "City · 26July Terror · 0 Resources",
                "not yet",
            ),
        ] {
            let mut game = Game::opening_with_seed(5);
            for action in played {
                choose(&mut game, action);
            }
            let card = content(&game.observe(), space, None).unwrap();
            assert_eq!(card.subtitle, subtitle, "{played:?}");
            let row = card.rows.iter().find(|row| row.head == "Terror").unwrap();
            assert_eq!(row.kind, kind, "{played:?}, {space}");
            let button =
                (kind == "Operation").then(|| format!("Terror in {} · pay 1 Resource", card.title));
            assert_eq!(row.button, button, "{played:?}, {space}");
            assert_eq!(check_card_fit(&card), Vec::<String>::new(), "{space}");
        }
    }

    /// #753: while Directorio chooses Assassinate's space, the popover speaks of Assassinate,
    /// which costs nothing (R 4.4.3), as Infiltrate's and Subvert's do of theirs, and not of
    /// Terror and its cost. Where it is refused the row says so under the same name.
    #[test]
    fn assassinate_s_popover_names_assassinate_and_no_cost() {
        let mut game = Game::opening();
        crate::game::prepare_cash_and_casinos(&mut game);
        for action in [
            "pass",
            "directorio:terror",
            "terror:camaguey-province",
            "directorio:assassinate",
        ] {
            choose(&mut game, action);
        }
        let view = game.observe();
        let card = content(&view, "camaguey-province", None).unwrap();
        assert_eq!(
            card.subtitle,
            "Province · Forest · Assassinate · 0 Resources"
        );
        let [row] = &card.rows[..] else {
            panic!("{:?}", card.rows)
        };
        let label = "Assassinate · Camagüey Province";
        assert_eq!(
            (row.head.as_str(), row.kind.as_str(), row.button.as_deref()),
            (label, "Assassinate", Some(label))
        );
        assert_eq!(check_card_fit(&card), Vec::<String>::new());

        let refused = content(&view, "havana", None).unwrap();
        assert_eq!(refused.subtitle, "City · Assassinate · 0 Resources");
        let [row] = &refused.rows[..] else {
            panic!("{:?}", refused.rows)
        };
        assert_eq!(
            (row.head.as_str(), row.kind.as_str(), row.button.as_deref()),
            ("Assassinate · Havana", "unavailable", None)
        );
        assert_eq!(check_card_fit(&refused), Vec::<String>::new());

        // Its space chosen and its piece removed, the same popover is Terror's again.
        choose(&mut game, "directorio:assassinate:space:camaguey-province");
        choose(
            &mut game,
            "directorio:assassinate:target:syndicate:open-casino",
        );
        let after = content(&game.observe(), "camaguey-province", None).unwrap();
        assert_eq!(
            after.subtitle,
            "Province · Forest · Directorio Terror · 4 Resources"
        );
    }

    /// The plates' slices and outsets are the layout record's, read from the FigCraft
    /// source and its exports.
    #[test]
    fn the_plates_are_the_layout_record_s() {
        let record: serde_json::Value =
            serde_json::from_str(include_str!("../../art/atlas/atlas-popover.layout.json"))
                .unwrap();
        let sliced = [
            plate::CARD,
            plate::SLIP_CARD,
            plate::PRIMARY,
            plate::CANCEL,
            plate::CHIP,
            plate::ROW_CHOSEN,
            plate::STEPPER,
            plate::STEPPER_VALUE,
        ];
        let stretched = [plate::RULE_PRIMARY, plate::RULE_INK, plate::DIVIDER]
            .map(|file| (file, None, [0.; 4]));
        for (file, slice, outset) in sliced.into_iter().chain(stretched) {
            let recorded = &record["plates"][file.trim_end_matches(".png")];
            assert_eq!(
                recorded["slice"].as_f64().map(|v| v as f32),
                slice,
                "{file}"
            );
            let recorded: Vec<f32> = recorded["outset"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() as f32)
                .collect();
            assert_eq!(recorded, outset, "{file}");
        }
        assert_eq!(record["size"][0].as_f64(), Some(f64::from(frame::WIDTH)));
    }

    fn choose(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id).unwrap();
    }

    fn card(game: &Game, space: &str, selected: Option<&str>) -> Card {
        content(&game.observe(), space, selected).unwrap()
    }

    fn text(row: &Row) -> String {
        row.lines
            .iter()
            .map(|(_, l)| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The lines of `kind`, in order.
    fn of(row: &Row, kind: LineKind) -> Vec<&str> {
        row.lines
            .iter()
            .filter(|(k, _)| *k == kind)
            .map(|(_, l)| l.text.as_str())
            .collect()
    }

    /// Spec #353's checks on a row's lines: results before rule notes, DONE before ON
    /// COMMIT, one effect per ON COMMIT item (no "·"-joined effects; a DONE item may be
    /// one step's result, corrections item 12) and no doubled stop.
    fn assert_placed(row: &Row) {
        let rank = |k: &LineKind| match k {
            LineKind::Instruction => 0,
            LineKind::DoneResult => 1,
            LineKind::OnCommitResult(_) | LineKind::Planned => 2,
            LineKind::RuleNote => 3,
        };
        assert!(
            row.lines.windows(2).all(|w| rank(&w[0].0) <= rank(&w[1].0)),
            "{:?}",
            row.lines
        );
        for (kind, item) in &row.lines {
            let words = &item.text;
            assert!(!words.contains(".."), "{words}");
            if *kind == LineKind::ON_COMMIT {
                assert!(!words.contains(" · "), "{words}");
            }
            if matches!(kind, LineKind::DoneResult | LineKind::OnCommitResult(_)) {
                assert!(!words.ends_with('.'), "{words}");
                assert!(
                    words.starts_with(char::is_uppercase) || words.starts_with(char::is_numeric),
                    "{words}"
                );
            }
        }
    }

    #[test]
    fn santiago_at_0_resources_previews_opening_kidnap_and_states_terror_s_remedies() {
        let card = card(&crate::terror_chosen(Game::opening()), "santiago", None);
        assert_eq!(card.title, "Santiago de Cuba");
        assert_eq!(card.rows.len(), 2);
        let kidnap = &card.rows[0];
        assert_eq!(kidnap.choice.as_deref(), Some("1:kidnap"));
        assert!(kidnap.chosen);
        assert_eq!(
            kidnap.button.as_deref(),
            Some("Open Kidnap · nothing rolled yet")
        );
        // Opening Kidnap rolls nothing, so it changes no game state: its stakes and
        // requirement are rule notes, with no ON COMMIT list (spec #353).
        assert_placed(kidnap);
        assert!(of(kidnap, LineKind::ON_COMMIT).is_empty());
        let lines = of(kidnap, LineKind::RuleNote).join(" ");
        for fact in [
            "2 Underground Guerrillas vs 1 Police; must outnumber.",
            "The roll takes 1–6 Resources from Government (has 6); at least 1. R 4.1, 4.3.3",
            "Opening rolls nothing",
            "accepted commitment policy",
        ] {
            assert!(lines.contains(fact), "{fact}: {lines}");
        }
        let terror = &card.rows[1];
        assert_eq!(terror.mark, Mark::NotYet);
        assert_eq!(text(terror), "26July cannot pay 1 Resource");
        assert_eq!(
            terror.remedies,
            ["Kidnap here first", "Request a Resource transfer"]
        );
        assert!(terror.button.is_none());
    }

    #[test]
    fn a_funded_santiago_terror_previews_its_cost_flip_shift_and_standing() {
        let mut game = crate::terror_chosen(Game::opening());
        for step in ["transfer", "ask:3:1", "authorize:1"] {
            choose(&mut game, step);
        }
        // All are selectable, in the authority's order: at Neutral 26July chooses which way.
        let first = card(&game, "santiago", None);
        let heads: Vec<&str> = first.rows.iter().map(|row| row.head.as_str()).collect();
        assert_eq!(
            heads,
            [
                "Terror · toward Active Opposition",
                "Terror · toward Neutral",
                "Kidnap · from Government"
            ]
        );
        let terror = card(&game, "santiago", Some("terror:santiago:opposition"));
        let row = terror.rows.iter().find(|r| r.chosen).unwrap();
        // Handoff arithmetic: 26July 1 → 0; Santiago Neutral → Passive Opposition,
        // Pop 1, so 26July 7 → 8 and margin −8 → −7. One effect per item, then the
        // rule reference.
        assert_placed(row);
        assert_eq!(
            of(row, LineKind::ON_COMMIT),
            [
                "26July Resources 1 → 0",
                "Santiago de Cuba: 1 26July Guerrilla Underground → Active",
                "Santiago de Cuba: Terror marker placed",
                "Santiago de Cuba: Neutral → Passive Opposition",
                "26July 7 → 8 (margin -8 → -7)",
            ]
        );
        assert_eq!(of(row, LineKind::RuleNote), ["R 3.3.4"]);
        assert_eq!(
            row.button.as_deref(),
            Some("Terror in Santiago de Cuba · pay 1 Resource")
        );
        // Choosing Kidnap instead shows its stakes and keeps Terror one click away.
        let kidnap = card(&game, "santiago", Some("kidnap"));
        assert!(
            kidnap
                .rows
                .iter()
                .any(|r| r.chosen && r.head.starts_with("Kidnap"))
        );
        let terrors = kidnap.rows.iter().filter(|r| r.head.starts_with("Terror"));
        assert_eq!(terrors.filter(|r| !r.chosen).count(), 2);
    }

    #[test]
    fn after_a_removal_santiago_s_kidnap_has_no_remedy() {
        let mut game = crate::terror_chosen(Game::opening());
        // A removal waits for the Resource Terror's first space needs (#563).
        for step in [
            "transfer",
            "ask:3:1",
            "authorize:1",
            "remove",
            "remove:santiago:underground:1",
            "done-removal",
        ] {
            choose(&mut game, step);
        }
        let card = card(&game, "santiago", None);
        let kidnap = card
            .rows
            .iter()
            .find(|r| r.head == "Kidnap · from Government")
            .unwrap();
        assert_eq!(kidnap.mark, Mark::Unavailable);
        assert_eq!(kidnap.no_remedy.as_deref(), Some(NO_REMEDY));
        // The Resource the removal waited for pays Santiago's Terror (#563).
        let terrors = card.rows.iter().filter(|r| r.head.starts_with("Terror"));
        assert!(terrors.clone().all(|r| r.mark == Mark::Selectable));
        assert_eq!(terrors.count(), 2);
    }

    #[test]
    fn a_rolled_kidnap_stays_as_history_beside_the_owed_terror() {
        let mut game = crate::terror_chosen(Game::opening());
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:roll");
        let view = game.observe();
        let kidnap = view.kidnap.clone().unwrap();
        let card = content(&view, "santiago", None).unwrap();
        assert!(
            card.subtitle.ends_with("Santiago de Cuba Terror is owed"),
            "{}",
            card.subtitle
        );
        assert_eq!(card.rows[0].head, "Terror · toward Active Opposition");
        let history = card.rows.last().unwrap();
        assert_eq!(history.mark, Mark::Done);
        assert_eq!(history.head, format!("Kidnap · rolled {}", kidnap.die));
        assert_placed(history);
        // The shared builder's one DONE item, as the decision panel lists it (#361).
        assert_eq!(
            of(history, LineKind::DoneResult),
            [kidnap.done("Santiago de Cuba").text]
        );
        assert_eq!(of(history, LineKind::RuleNote), ["The result stays."]);
    }

    /// 26July's Kidnap belongs to its own Terror, and not to the one that Directorio takes after it
    /// on the same card.
    #[test]
    fn directorio_s_terror_does_not_list_26july_s_kidnap() {
        let mut start = crate::Start::prepared(5);
        let mut spaces = start.spaces.iter_mut();
        let santiago = spaces.find(|space| space.id == "santiago").unwrap();
        santiago.pieces.push(crate::Group {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 1,
        });
        let mut game = start.game().unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:terror",
        ] {
            choose(&mut game, action);
        }
        let card = content(&game.observe(), "santiago", None).unwrap();
        let heads: Vec<_> = card.rows.iter().map(|row| row.head.as_str()).collect();
        assert_eq!(heads, ["Terror"]);
    }

    fn piece(game: &Game, key: &str, quantity: u8) -> Card {
        let view = game.observe();
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| format!("{}:{}", p.space, p.group) == key)
            .unwrap();
        piece_content(&view, target, quantity, None).unwrap()
    }

    /// A-P5 before Kidnap: a stack of 2 with nothing owed offers 1 or 2; each quantity
    /// previews its own removal and acts through the authority's choice for it.
    #[test]
    fn a_santiago_stack_offers_each_quantity_with_its_own_preview() {
        let mut game = crate::terror_chosen(Game::opening());
        // A removal waits for the Resource Terror's first space needs (#563).
        for action in ["transfer", "ask:3:1", "authorize:1"] {
            choose(&mut game, action);
        }
        choose(&mut game, "remove");
        let one = piece(&game, "santiago:underground", 1);
        assert_eq!(one.kind, CardKind::Piece);
        assert_eq!(one.title, "26July Guerrilla · Underground");
        assert_eq!(
            one.subtitle,
            "Santiago de Cuba · stack of 2 · voluntary removal (R 1.4.1)"
        );
        assert_eq!(
            one.stepper,
            Some(Stepper {
                value: 1,
                max: 2,
                count: 2
            })
        );
        let row = &one.rows[0];
        assert_eq!(
            row.choice.as_deref(),
            Some("5:remove:santiago:underground:1")
        );
        assert_eq!(row.button.as_deref(), Some("Remove 1 Guerrilla"));
        assert_placed(row);
        assert_eq!(
            of(row, LineKind::ON_COMMIT),
            ["Santiago de Cuba: 1 Underground 26July Guerrilla returns to Available"]
        );
        let notes = of(row, LineKind::RuleNote).join(" ");
        for fact in [
            "Control: unchanged (Government).",
            "Then unavailable: going back to the action choice, Kidnap.",
            "Standings: unchanged.",
        ] {
            assert!(notes.contains(fact), "{fact}: {notes}");
        }
        assert!(one.cancel);
        assert_eq!(one.footer, PIECE_FOOTER);
        let two = piece(&game, "santiago:underground", 2);
        assert_eq!(
            two.rows[0].choice.as_deref(),
            Some("5:remove:santiago:underground:2")
        );
        assert_eq!(two.rows[0].button.as_deref(), Some("Remove 2 Guerrillas"));
        assert_eq!(
            of(&two.rows[0], LineKind::ON_COMMIT),
            ["Santiago de Cuba: 2 Underground 26July Guerrillas return to Available"]
        );
        // A quantity past the bound shows the most allowed.
        assert_eq!(piece(&game, "santiago:underground", 9), two);
    }

    /// A-P5 after the roll: at most 1, with the owed Terror's reason; then A-P6.
    #[test]
    fn the_owed_terror_limits_the_stack_then_protects_the_last_guerrilla() {
        let mut game = crate::terror_chosen(Game::opening());
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:roll");
        choose(&mut game, "remove");
        let card = piece(&game, "santiago:underground", 2);
        assert_eq!(card.stepper.map(|s| (s.value, s.max)), Some((1, 1)));
        // The limit's reason is a rule note, after the return's items.
        assert_placed(&card.rows[0]);
        assert_eq!(
            of(&card.rows[0], LineKind::RuleNote)[0],
            "Terror in Santiago de Cuba is owed, so its last Underground 26July Guerrilla stays until that Terror resolves (local policy)."
        );
        choose(&mut game, "remove:santiago:underground:1");
        let tag = piece(&game, "santiago:underground", 1);
        assert_eq!(tag.kind, CardKind::Protected);
        assert_eq!(tag.title, "Protected · 26July Guerrilla");
        assert_eq!(
            tag.subtitle,
            "Santiago de Cuba · Underground · the last one"
        );
        assert_eq!(tag.rows[0].button, None);
        assert_eq!(
            text(&tag.rows[0]),
            "Terror in Santiago de Cuba is owed, so its last Underground 26July Guerrilla stays until that Terror resolves (local policy)."
        );
        assert_eq!(tag.footer, PROTECTED_FOOTER);
        assert!(!tag.cancel);
    }

    /// A-P7: the Base, with Control and its standing (7 → 6, margin −8 → −9).
    #[test]
    fn the_base_previews_control_and_its_standing() {
        let mut game = crate::terror_chosen(Game::opening());
        // A removal waits for the Resource Terror's first space needs (#563).
        for action in ["transfer", "ask:3:1", "authorize:1"] {
            choose(&mut game, action);
        }
        choose(&mut game, "remove");
        let card = piece(&game, "sierra-maestra:base", 1);
        assert_eq!(card.title, "26July Base");
        assert_eq!(
            card.subtitle,
            "Sierra Maestra · 1 Base · voluntary removal (R 1.4.1)"
        );
        assert_eq!(card.stepper, None);
        assert_eq!(card.rows[0].button.as_deref(), Some("Remove the Base"));
        assert_placed(&card.rows[0]);
        assert_eq!(
            of(&card.rows[0], LineKind::ON_COMMIT),
            [
                "Sierra Maestra: 1 26July Base returns to Available",
                "Sierra Maestra: 26July Control → none",
                "26July 7 → 6 (margin -8 → -9)",
            ]
        );
        assert!(
            of(&card.rows[0], LineKind::RuleNote)
                .contains(&"26July's Bases count toward its score.")
        );
    }

    #[test]
    fn no_space_has_a_popover_at_the_action_choice() {
        assert!(content(&Game::opening().observe(), "santiago", None).is_none());
    }

    /// Card 18 with Government's Assault opened (#169): seed 2's Kidnap roll takes 5
    /// of Government's 6, 26July gives `give` back, and the shaded Event makes every
    /// 26July Guerrilla Active.
    fn assault(give: u8) -> Game {
        let mut game = crate::terror_chosen(Game::opening_with_seed(2));
        for action in ["kidnap", "kidnap:roll", "terror:santiago:opposition"] {
            choose(&mut game, action);
        }
        if give > 0 {
            choose(&mut game, "transfer");
            choose(&mut game, &format!("give:0:{give}"));
        }
        for action in [
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
        ] {
            choose(&mut game, action);
        }
        game
    }

    /// #169: Havana's popover lists its plans, those that close the Casino first and
    /// the plan that removes nothing last. The chosen row shows the authority's
    /// preview and the one button that pays. Worked from R 3.2.4 on the handoff's
    /// position: a City, 6 Troops + 4 Police = 10; Directorio's 2 Guerrillas are
    /// Underground; Syndicate has no Guerrillas, so its open Casino closes (R 1.4.5),
    /// which takes Syndicate's open Casinos from 3 to 2; its margin stays −15, the
    /// lesser of 2 − 7 and its 15 Resources − 30 (R 7.2). A space costs 2 (R 6.3.1).
    #[test]
    fn havana_s_assault_popover_lists_its_plans_and_previews_the_chosen_one() {
        let game = assault(4);
        let card = card(&game, "havana", None);
        assert_eq!(card.title, "Havana");
        assert_eq!(
            card.subtitle,
            "City · Government executing Assault · Government has 5 Resources"
        );
        assert_eq!(
            card.rows
                .iter()
                .map(|r| (r.head.as_str(), r.kind.as_str(), r.mark, r.chosen))
                .collect::<Vec<_>>(),
            [
                ("Target Syndicate", "Assault", Mark::Selectable, true),
                ("Removes nothing", "Assault", Mark::Selectable, false),
            ]
        );
        let chosen = &card.rows[0];
        assert_eq!(chosen.button.as_deref(), Some("Pay 2 · Assault in Havana"));
        assert_placed(chosen);
        assert_eq!(
            of(chosen, LineKind::ON_COMMIT),
            [
                "Government Resources 5 → 3",
                "Havana: 1 Syndicate Casino open → closed",
                "Syndicate 3 → 2 (margin -15 → -15)",
            ]
        );
        assert_eq!(
            of(chosen, LineKind::RuleNote),
            [
                "6 Troops + 4 Police = 10 in a City (R 3.2.4).",
                "Syndicate: 0 Active, 0 Underground, 1 open Casino. Directorio: 0 Active, 2 Underground. Assault cannot remove its Underground Guerrillas until they are Activated.",
            ]
        );
        assert!(card.rows[1].button.is_none() && card.rows[1].lines.is_empty());

        // The plan that removes nothing, once chosen, says so on its button.
        let card = super::content(&game.observe(), "havana", Some("assault:havana:none")).unwrap();
        let nothing = &card.rows[1];
        assert!(nothing.chosen && !card.rows[0].chosen);
        assert_eq!(
            nothing.button.as_deref(),
            Some("Pay 2 · Assault removes nothing")
        );
        assert_placed(nothing);
        assert_eq!(
            of(nothing, LineKind::ON_COMMIT),
            ["Government Resources 5 → 3"]
        );
        let notes = of(nothing, LineKind::RuleNote).join(" ");
        for fact in [
            "6 Troops + 4 Police = 10 in a City (R 3.2.4).",
            "R 3.2.4: No pieces affected.",
        ] {
            assert!(notes.contains(fact), "{fact}: {notes}");
        }
    }

    /// #180: a space nothing can pay for opens to say why. Its plans are listed, each
    /// unavailable with the authority's reason and no remedy, and no button pays.
    #[test]
    fn an_unpayable_space_s_popover_lists_its_plans_without_a_button() {
        let mut game = assault(0);
        game.resources = [1, 0, 0, 0];
        let mut targeting = Targeting::default();
        targeting.targets = crate::targets::space_targets(&game.observe());
        targeting.view = Some(game.observe());
        assert_eq!(targeting.state("havana"), Some(SpaceState::Unpayable));
        assert!(Popover::default().click_space("havana", &targeting));
        let card = card(&game, "havana", None);
        assert_eq!(
            card.rows
                .iter()
                .map(|r| (r.head.as_str(), r.kind.as_str(), r.mark))
                .collect::<Vec<_>>(),
            [
                ("Target Syndicate", "unavailable", Mark::Unavailable),
                ("Removes nothing", "unavailable", Mark::Unavailable),
            ]
        );
        for row in &card.rows {
            assert!(row.button.is_none() && !row.chosen && row.remedies.is_empty());
            assert_eq!(row.no_remedy.as_deref(), Some(NO_REMEDY));
            assert!(
                text(row).contains("Government has 1 Resource and cannot pay 2 Resources"),
                "{}",
                text(row)
            );
        }
    }

    /// A no-effect space's popover holds the one plan that removes nothing, chosen,
    /// with the button that says so. Matanzas is empty Grassland: 0 Troops = 0.
    #[test]
    fn a_no_effect_space_s_popover_holds_the_one_plan_that_removes_nothing() {
        let game = assault(4);
        let card = card(&game, "matanzas", None);
        assert_eq!(card.rows.len(), 1);
        let row = &card.rows[0];
        assert_eq!((row.head.as_str(), row.chosen), ("Removes nothing", true));
        assert_eq!(
            row.button.as_deref(),
            Some("Pay 2 · Assault removes nothing")
        );
        assert_placed(row);
        assert_eq!(of(row, LineKind::ON_COMMIT), ["Government Resources 5 → 3"]);
        let lines = of(row, LineKind::RuleNote).join(" ");
        for fact in [
            "0 Troops = 0 in Grassland. 0 Police do not count (R 3.2.4).",
            "No enemy pieces are there.",
            "R 3.2.4: No pieces affected.",
        ] {
            assert!(lines.contains(fact), "{fact}: {lines}");
        }
        // A paid space has no popover.
        let mut paid = game.clone();
        choose(&mut paid, "assault:matanzas:none");
        assert!(content(&paid.observe(), "matanzas", None).is_none());
    }

    /// With 1 Resource Government cannot pay 2: Santiago's rows are not yet, each with
    /// the authority's reason and the Resource transfer that would open it, and no
    /// button is offered.
    #[test]
    fn a_blocked_assault_space_states_the_cost_and_the_transfer_that_opens_it() {
        let game = assault(0);
        assert_eq!(game.observe().resources, [1, 4, 5, 15]);
        let card = card(&game, "santiago", None);
        assert_eq!(
            card.rows
                .iter()
                .map(|r| (r.head.as_str(), r.kind.as_str(), r.mark))
                .collect::<Vec<_>>(),
            [
                ("Target 26July", "not yet", Mark::NotYet),
                ("Removes nothing", "not yet", Mark::NotYet),
            ]
        );
        for row in &card.rows {
            assert!(row.button.is_none() && !row.chosen);
            assert_eq!(row.remedies, ["Request a Resource transfer"]);
            assert!(
                text(row)
                    .starts_with("Government has 1 Resource and cannot pay 2 Resources (R 6.3.1)."),
                "{}",
                text(row)
            );
        }
        assert!(
            text(&card.rows[0]).contains("Return 2 26July Active Guerrillas to Available Forces")
        );
    }

    /// Spec #353's criterion (#362), on the played #349 position: the Havana tie, The
    /// Twelve's split return, then Construct. La Habana, an uncontrolled Province with
    /// no Casino, offers only a closed Casino's placement (R 3.3.5). Worked from the
    /// rules: Construct costs 5, so Syndicate's 16 Resources become 11; the Casino comes
    /// from Syndicate's Available Forces; a closed Casino counts for neither Control nor
    /// the open Casinos (R 1.4.4, 1.7), so Control and the open Casinos stay, which the
    /// Control explanation states as a rule note. Syndicate's margin is the lesser of
    /// its open Casinos − 7 and its Resources − 30 (R 7.2): 3 − 7 and 16 − 30 give −14,
    /// and after paying, 11 − 30 gives −19.
    #[test]
    fn la_habana_s_construct_lists_each_effect_on_commit_above_its_button() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct",
            ])
        {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let available = crate::game::total(&view.available, Faction::Syndicate, Kind::Casino);
        assert_eq!(view.resources[Faction::Syndicate.index()], 16);
        let card = content(&view, "la-habana", None).unwrap();
        let row = card.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row.button.as_deref(), Some("Pay 5 · Place 1 closed Casino"));
        assert_placed(row);
        assert_eq!(
            of(row, LineKind::ON_COMMIT),
            [
                "Syndicate Resources 16 → 11".to_owned(),
                "La Habana: 1 closed Syndicate Casino placed".to_owned(),
                format!(
                    "Syndicate Casinos Available {available} → {}",
                    available - 1
                ),
                "Syndicate 3 → 3 (margin -14 → -19)".to_owned(),
            ]
        );
        assert_eq!(
            of(row, LineKind::RuleNote)[0],
            "Control stays as it is: a closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7)."
        );
        // The preview's items are the authority's, and its notes no longer repeat them.
        let preview = view
            .choices
            .iter()
            .find(|c| row.choice.as_deref() == Some(c.id.as_str()))
            .and_then(|c| c.preview.as_ref())
            .unwrap();
        assert_eq!(preview.on_commit.len(), 4);
        assert!(
            preview.notes.iter().all(|n| !n.contains("→")),
            "{:?}",
            preview.notes
        );
    }

    /// #362: a popover's line breaks where its next unit would not fit the card's text
    /// column, measured with each inline emblem at its drawn width, so no line starts
    /// after an emblem mid-phrase ("'s open Casinos"), no citation splits and the last
    /// line keeps two words. The Control explanation of a Construct preview, a grey
    /// italic note in the chosen row's preview column.
    #[test]
    fn a_popover_line_breaks_only_where_the_next_unit_does_not_fit() {
        let note = "Control stays as it is: a closed Casino counts for neither Control nor Syndicate's open Casinos until it opens (R 1.4.4, 1.7).";
        let column = super::super::lettering::Column {
            size: frame::NOTE_SIZE,
            width: frame::TEXT - frame::PREVIEW_INDENT,
            naming: Naming::Emblems,
        };
        let lines = column.lines_in(super::super::lettering::Face::Italic, note, &[false; 4]);
        assert!(lines.len() > 1, "{lines:?}");
        assert_eq!(lines.join(" "), note);
        for line in &lines {
            assert!(!line.starts_with('\''), "{lines:?}");
            assert!(
                !line.ends_with(" R") && !line.starts_with("1."),
                "{lines:?}"
            );
        }
        assert!(
            lines.last().unwrap().split_whitespace().count() >= 2,
            "{lines:?}"
        );
        assert!(lines.iter().any(|l| l.contains("Syndicate's")), "{lines:?}");
    }

    /// A click opens a no-effect space's popover, as it does a selectable or blocked
    /// one; a click on a paid space, which is not involved, opens nothing.
    #[test]
    fn a_click_opens_a_no_effect_space_and_not_a_paid_one() {
        let mut game = assault(4);
        choose(&mut game, "assault:santiago:26july");
        let view = game.observe();
        let mut targeting = Targeting::default();
        targeting.targets = crate::targets::space_targets(&view);
        targeting.view = Some(view.clone());
        assert_eq!(targeting.state("matanzas"), Some(SpaceState::NoEffect));
        assert_eq!(targeting.state("santiago"), Some(SpaceState::NotInvolved));
        let mut popover = Popover::default();
        assert!(popover.click_space("matanzas", &targeting));
        assert_eq!(popover.space(view.revision), Some(("matanzas", None)));
        assert!(!popover.click_space("santiago", &targeting));
        assert!(popover.space(view.revision).is_none());
    }

    /// #504: When a free Rally beneficiary has >1 qualifying Base space, clicking a
    /// qualifying space opens a Free Rally space popover with its procedures, arithmetic
    /// and Neutral rule note, exposes keyboard focus stops, and hides the commit button
    /// while an agent holds the beneficiary.
    #[test]
    fn multi_base_free_rally_space_popover_shows_procedures_and_respects_held_seat() {
        let mut game = Game::opening_with_seed(5);
        game.apply("event:unshaded").unwrap();
        let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: Kind::Base,
            state: crate::State::Ordinary,
            count: 1,
        });
        for group in &mut game.available {
            if group.faction == Faction::M26 && group.kind == Kind::Base {
                group.count -= 1;
            }
        }
        game.apply("rally:beneficiary:26july").unwrap();
        let view = game.observe();
        let card = content(&view, "havana", None).expect("Havana free Rally popover");
        assert_eq!(card.kind, CardKind::Space);
        assert!(
            card.subtitle.contains("26July free Rally"),
            "{}",
            card.subtitle
        );
        assert!(card.subtitle.contains("0 Resources"), "{}", card.subtitle);
        assert!(card.rows.iter().all(|r| r.kind == "Free Rally"));
        let chosen = card.rows.iter().find(|r| r.chosen).expect("chosen row");
        assert!(
            chosen
                .button
                .as_deref()
                .is_some_and(|b| b.starts_with("Free · ")),
            "{:?}",
            chosen.button
        );
        assert!(
            chosen
                .lines
                .iter()
                .any(|(_, note)| note.text.contains("Rally treats Havana as Neutral")),
            "{:?}",
            chosen.lines
        );
        let ui = Interface::default();
        let stops = focusable(&view, &ui, "havana", None);
        assert!(
            stops
                .iter()
                .any(|(name, _)| name == "popover:row:rally:havana:place:0")
        );
        assert!(stops.iter().any(|(name, _)| name == "popover:commit"));

        // When an agent holds 26July, read_by removes commit buttons.
        let mut held = Interface::default();
        held.seats[Faction::M26.index()] = crate::faction_seats::SeatState::Thinking;
        let read_only = card.read_by(&held);
        assert!(read_only.rows.iter().all(|r| r.button.is_none()));
    }

    /// Train can still replace cubes in Camagüey City after Santiago takes the last
    /// Available Police. Only the time of payment changes (R 3.2.1, 6.3.1).
    #[test]
    fn placing_the_last_police_changes_when_train_charges_for_camaguey_city() {
        let mut start = crate::Start::prepared(5);
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        // Move all 3 Available Troops and 7 of the 8 Available Police to Havana.
        for (kind, extra) in [(Kind::Troops, 3), (Kind::Police, 7)] {
            havana
                .pieces
                .iter_mut()
                .find(|p| p.kind == kind)
                .unwrap()
                .count += extra;
        }
        let mut game = start.game().unwrap();
        for action in ["pass", "directorio:pass", "government:train"] {
            choose(&mut game, action);
        }
        let city = "train:select:camaguey-city";
        let offer = |game: &Game, button: &str| {
            let view = game.observe();
            let card = content(&view, "camaguey-city", None).unwrap();
            assert_eq!(card.rows[0].button.as_deref(), Some(button));
            let choice = view
                .choices
                .into_iter()
                .find(|c| c.action() == city)
                .unwrap();
            assert!(choice.site.unwrap().effect);
            choice.preview
        };
        let charge = |from, to| crate::ResourceChange {
            faction: Faction::Government,
            from,
            to,
        };
        let balance = |game: &Game| game.observe().resources[Faction::Government.index()];
        assert!(offer(&game, "Train in Camagüey City · choose cubes").is_none());
        choose(&mut game, city);
        assert_eq!(balance(&game), 6);
        let mut zero = game.clone();
        let confirm = "train:place:confirm";
        let choice = zero
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == confirm)
            .unwrap();
        assert_eq!(choice.preview.unwrap().resources, [charge(6, 4)]);
        choose(&mut zero, confirm);
        assert_eq!(balance(&zero), 4);
        let paid = zero.observe().train.unwrap().paid;
        assert_eq!(
            paid,
            [crate::TrainResolution {
                space: "camaguey-city".into(),
                paid: 2,
                troops: 0,
                police: 0,
            }]
        );

        choose(&mut game, "train:place:cancel");
        assert_eq!(balance(&game), 6);
        assert!(game.observe().train.unwrap().paid.is_empty());
        for action in ["train:select:santiago", "train:place:police:add", confirm] {
            choose(&mut game, action);
        }
        assert_eq!(balance(&game), 4);
        let preview = offer(&game, "Pay 2 · Train in Camagüey City (0 cubes)").unwrap();
        assert_eq!(preview.resources, [charge(4, 2)]);
        choose(&mut game, city);
        assert_eq!(balance(&game), 2);
        let resolved = game.observe().train.unwrap().paid;
        assert_eq!(resolved[0].space, "santiago");
        assert_eq!(resolved[1..], paid);
    }

    /// With Cash, even a Province without a Base can wait for a Launder (R 2.3.6).
    /// Shorter row headings must leave both reversible buttons intact.
    #[test]
    fn train_buttons_say_what_comes_next_independently_of_the_row_heading() {
        let mut start = crate::Start::prepared(5);
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.cash.push(crate::CashHolder {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1,
        });
        let mut game = start.game().unwrap();
        for action in ["pass", "directorio:pass", "government:train"] {
            choose(&mut game, action);
        }
        let mut view = game.observe();
        for (space, button) in [
            ("camaguey-city", "Train in Camagüey City · choose cubes"),
            ("las-villas", "Train in Las Villas · pay next"),
            ("la-habana", "Train in La Habana · pay next"),
        ] {
            let choice = view
                .choices
                .iter_mut()
                .find(|c| c.space() == Some(space))
                .unwrap();
            assert!(choice.preview.is_none());
            choice.label = "Train here".into();
            let card = content(&view, space, None).unwrap();
            assert_eq!(card.rows[0].button.as_deref(), Some(button));
        }
    }

    struct InspectedTrainPopover {
        button: Option<String>,
        lines: Vec<String>,
        seat_explanation: String,
    }

    fn open_train_from(start: crate::Start) -> Game {
        let mut game = start.game().unwrap();
        for action in ["pass", "directorio:pass", "government:train"] {
            choose(&mut game, action);
        }
        game
    }

    fn inspect_train_popover(game: &Game, space: &str) -> InspectedTrainPopover {
        let view = game.observe();
        let card = content(&view, space, None).expect("Train popover");
        assert_eq!(check_card_fit(&card), Vec::<String>::new(), "{space}");
        let seat = crate::faction_seats::View::of(
            &view,
            vec![],
            &[],
            Faction::Government,
            [crate::faction_seats::Player::Human; 4],
        );
        let offer = seat
            .choices
            .into_iter()
            .find(|c| c.id.ends_with(&format!(":train:select:{space}")))
            .expect("Government seat offer");
        let row = &card.rows[0];
        InspectedTrainPopover {
            button: row.button.clone(),
            lines: row.lines.iter().map(|(_, l)| l.text.clone()).collect(),
            seat_explanation: offer.explanation,
        }
    }

    /// #894: A Province with no Government Base and no legal follow-up states whether payment
    /// happens now, waits for the next step, is free, or is blocked, fitting cleanly in the
    /// popover and agreeing with the Government faction-seat offer (R 2.3.6, 3.1.2, 3.2.1, 6.3.1).
    #[test]
    fn train_no_effect_province_popover_and_seat_offer_agree_with_payment_timing() {
        let with_cash_in_havana = || {
            let mut start = crate::Start::prepared(5);
            start
                .spaces
                .iter_mut()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .push(crate::CashHolder {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: State::Ordinary,
                    cash: 1,
                });
            start
        };

        // 1. Paid Train, PayNext (Launder possible): button and body agree payment waits,
        //    including worst-case Embargoed wording fit.
        let mut game = open_train_from(with_cash_in_havana());
        let shown = inspect_train_popover(&game, "la-habana");
        assert_eq!(
            shown.button.as_deref(),
            Some("Train in La Habana · pay next")
        );
        assert_eq!(shown.lines, std::slice::from_ref(&shown.seat_explanation));
        assert!(
            shown
                .seat_explanation
                .contains("no Government Base and no legal follow-up"),
            "{}",
            shown.seat_explanation
        );
        assert!(
            shown
                .seat_explanation
                .contains("payment waits for the next step"),
            "{}",
            shown.seat_explanation
        );
        assert!(
            shown.seat_explanation.contains("no map effect"),
            "{}",
            shown.seat_explanation
        );
        assert!(
            !shown.seat_explanation.contains("selecting it pays"),
            "{}",
            shown.seat_explanation
        );

        let mut embargoed_cash = with_cash_in_havana();
        embargoed_cash.alliance = crate::UsAlliance::Embargoed;
        embargoed_cash.resources[Faction::Government.index()] = 49;
        let emb = inspect_train_popover(&open_train_from(embargoed_cash), "la-habana");
        assert_eq!(emb.lines, std::slice::from_ref(&emb.seat_explanation));
        assert!(
            emb.seat_explanation
                .starts_with("Embargoed US Alliance: 4 Resources per space (49 → 45).")
        );

        // 2. Free Limited Train via Launder: popover button, rendered lines, and seat offer
        //    promise no Resource charge.
        for action in ["train:select:las-villas", "launder", "government:train"] {
            choose(&mut game, action);
        }
        let free = inspect_train_popover(&game, "la-habana");
        assert_eq!(
            free.button.as_deref(),
            Some("Free · Train in La Habana (no effect)")
        );
        assert!(
            free.lines
                .iter()
                .any(|l| l.contains("The free Train takes 1 space")),
            "{:?}",
            free.lines
        );
        assert!(
            free.lines
                .iter()
                .all(|l| !l.contains("Government Resources") && !l.contains("US Alliance")),
            "{:?}",
            free.lines
        );
        assert!(
            free.seat_explanation
                .starts_with("The Operation is free (R 3.1.2).")
        );
        assert!(
            free.seat_explanation.contains("no map effect"),
            "{}",
            free.seat_explanation
        );
        assert!(
            !free.seat_explanation.contains("pays")
                && !free.seat_explanation.contains("US Alliance cost"),
            "{}",
            free.seat_explanation
        );

        // 3. Normal paid Train (no Cash, ResolveNow) across Firm, Reluctant and Embargoed:
        //    popover button, preview lines, fit, and seat offer agree on immediate charge.
        for (alliance, rate) in [
            (crate::UsAlliance::Firm, 2u8),
            (crate::UsAlliance::Reluctant, 3u8),
            (crate::UsAlliance::Embargoed, 4u8),
        ] {
            let mut start = crate::Start::prepared(5);
            start.alliance = alliance;
            let paid = inspect_train_popover(&open_train_from(start), "la-habana");
            assert_eq!(
                paid.button.as_deref(),
                Some(format!("Pay {rate} · Train in La Habana (no effect)").as_str())
            );
            let debit = format!("Government Resources 6 → {}", 6 - rate);
            assert!(
                paid.lines.iter().any(|l| l.contains(&debit)),
                "{:?}",
                paid.lines
            );
            assert!(
                paid.seat_explanation
                    .contains("selecting it pays the US Alliance cost with no map effect"),
                "{}",
                paid.seat_explanation
            );
        }

        // 4. Underfunded paid Train (ResolveNow and PayNext, plus Embargoed card fit):
        //    refusal popover and seat offer never promise payment.
        for (with_cash, alliance, balance) in [
            (false, crate::UsAlliance::Firm, 1u8),
            (true, crate::UsAlliance::Firm, 1u8),
            (true, crate::UsAlliance::Embargoed, 3u8),
        ] {
            let mut start = if with_cash {
                with_cash_in_havana()
            } else {
                crate::Start::prepared(5)
            };
            start.alliance = alliance;
            start.resources[Faction::Government.index()] = balance;
            let low = inspect_train_popover(&open_train_from(start), "la-habana");
            assert!(low.button.is_none());
            assert_eq!(low.lines, std::slice::from_ref(&low.seat_explanation));
            assert!(
                low.seat_explanation.contains("cannot pay"),
                "{}",
                low.seat_explanation
            );
            assert!(
                low.seat_explanation.contains("no map effect"),
                "{}",
                low.seat_explanation
            );
            assert!(
                !low.seat_explanation.contains("selecting it pays"),
                "{}",
                low.seat_explanation
            );
        }
    }

    /// #895: Train's cube-placement explanation uses singular "1 Available cube" for a limit
    /// of 1 and "1 Troop" when 1 Troop is Available, passing `check_card_fit` and matching
    /// the Government faction-seat offer (R 1.4.1, 3.1.2, 3.2.1, 6.3.1).
    #[test]
    fn train_choose_cubes_popover_and_seat_offer_match_singular_and_plural_availability() {
        let with_available_cubes = |avail_t: u8, avail_p: u8| {
            let mut start = crate::Start::prepared(5);
            let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
            for (kind, extra) in [(Kind::Troops, 3 - avail_t), (Kind::Police, 8 - avail_p)] {
                havana
                    .pieces
                    .iter_mut()
                    .find(|p| p.faction == Faction::Government && p.kind == kind)
                    .unwrap()
                    .count += extra;
            }
            start
        };

        // 1. Funded paid Train in Camagüey City across singular/plural cube and Troop counts.
        for (avail_t, avail_p, expected_note) in [
            (
                0,
                1,
                "May place up to 1 Available cube (0 Troops, 1 Police Available).",
            ),
            (
                1,
                0,
                "May place up to 1 Available cube (1 Troop, 0 Police Available).",
            ),
            (
                1,
                1,
                "May place up to 2 Available cubes (1 Troop, 1 Police Available).",
            ),
            (
                3,
                8,
                "May place up to 4 Available cubes (3 Troops, 8 Police Available).",
            ),
        ] {
            let shown = inspect_train_popover(
                &open_train_from(with_available_cubes(avail_t, avail_p)),
                "camaguey-city",
            );
            assert_eq!(
                shown.button.as_deref(),
                Some("Train in Camagüey City · choose cubes")
            );
            let expected =
                format!("Firm US Alliance: 2 Resources per space (6 → 4). {expected_note}");
            assert_eq!(shown.seat_explanation, expected);
            assert_eq!(shown.lines, std::slice::from_ref(&shown.seat_explanation));
        }

        // Embargoed 49 → 45 explanation parity with 1 Available cube, checked via `check_card_fit`.
        let mut embargoed = with_available_cubes(0, 1);
        embargoed.alliance = crate::UsAlliance::Embargoed;
        embargoed.resources[Faction::Government.index()] = 49;
        let emb = inspect_train_popover(&open_train_from(embargoed), "camaguey-city");
        assert_eq!(
            emb.seat_explanation,
            "Embargoed US Alliance: 4 Resources per space (49 → 45). May place up to 1 Available cube (0 Troops, 1 Police Available)."
        );
        assert_eq!(emb.lines, std::slice::from_ref(&emb.seat_explanation));

        // 2. Province with a Government Base (Las Villas), Free Limited Train, and underfunded Train.
        for (avail_t, avail_p, expected_note) in [
            (
                0,
                1,
                "May place up to 1 Available cube (0 Troops, 1 Police Available).",
            ),
            (
                1,
                0,
                "May place up to 1 Available cube (1 Troop, 0 Police Available).",
            ),
        ] {
            let mut base_start = with_available_cubes(avail_t, avail_p);
            base_start
                .spaces
                .iter_mut()
                .find(|s| s.id == "las-villas")
                .unwrap()
                .pieces
                .push(crate::Group {
                    faction: Faction::Government,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                });
            let base = inspect_train_popover(&open_train_from(base_start), "las-villas");
            assert_eq!(
                base.button.as_deref(),
                Some("Train in Las Villas · choose cubes")
            );
            assert_eq!(
                base.seat_explanation,
                format!("Firm US Alliance: 2 Resources per space (6 → 4). {expected_note}")
            );
            assert_eq!(base.lines, std::slice::from_ref(&base.seat_explanation));

            let mut free_start = with_available_cubes(avail_t, avail_p);
            free_start
                .spaces
                .iter_mut()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .push(crate::CashHolder {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: State::Ordinary,
                    cash: 1,
                });
            let mut free_game = open_train_from(free_start);
            for action in ["train:select:las-villas", "launder", "government:train"] {
                choose(&mut free_game, action);
            }
            let free = inspect_train_popover(&free_game, "camaguey-city");
            assert_eq!(
                free.button.as_deref(),
                Some("Train in Camagüey City · choose cubes")
            );
            assert_eq!(
                free.seat_explanation,
                format!("The Operation is free (R 3.1.2). {expected_note}")
            );
            assert_eq!(free.lines, std::slice::from_ref(&free.seat_explanation));

            for (alliance, balance, rate) in [
                (crate::UsAlliance::Firm, 1u8, 2u8),
                (crate::UsAlliance::Embargoed, 3u8, 4u8),
            ] {
                let mut low_start = with_available_cubes(avail_t, avail_p);
                low_start.alliance = alliance;
                low_start.resources[Faction::Government.index()] = balance;
                let low = inspect_train_popover(&open_train_from(low_start), "camaguey-city");
                assert!(low.button.is_none());
                assert_eq!(
                    low.seat_explanation,
                    format!(
                        "Government has {} and cannot pay {} ({} US Alliance, R 6.3.1). {expected_note}",
                        crate::resources(balance),
                        crate::resources(rate),
                        alliance.name(),
                    )
                );
                assert_eq!(low.lines, std::slice::from_ref(&low.seat_explanation));
            }
        }

        // 3. Control: 0 Available cubes keeps its button and R 1.4.1 wording unchanged.
        let none = inspect_train_popover(
            &open_train_from(with_available_cubes(0, 0)),
            "camaguey-city",
        );
        assert_eq!(
            none.button.as_deref(),
            Some("Pay 2 · Train in Camagüey City (0 cubes)")
        );
        assert_eq!(
            none.seat_explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). No Government cubes are Available to place (R 1.4.1)."
        );
    }

    #[test]
    fn government_train_popovers_briefings_and_transfer_header_never_say_assault() {
        let mut game = Game::opening_with_seed(5);
        for action in ["pass", "directorio:pass", "government:train"] {
            choose(&mut game, action);
        }
        let view = game.observe();
        assert!(!view.government_assaults());

        let cam = content(&view, "camaguey-city", None).expect("Camagüey City Train popover");
        assert_eq!(
            cam.rows[0].button.as_deref(),
            Some("Train in Camagüey City · choose cubes")
        );
        let lv = content(&view, "las-villas", None).expect("Las Villas Train popover");
        assert_eq!(
            lv.rows[0].button.as_deref(),
            Some("Pay 2 · Train in Las Villas (0 cubes)")
        );
        let lh = content(&view, "la-habana", None).expect("La Habana Train popover");
        assert_eq!(
            lh.rows[0].button.as_deref(),
            Some("Pay 2 · Train in La Habana (no effect)")
        );

        let transfer_open = {
            let mut copy = game.clone();
            choose(&mut copy, "transfer");
            copy.observe()
        };
        let (_, transfer_sub) = super::super::transfer::header_text(&transfer_open);
        assert!(transfer_sub.contains("executes Train"), "{transfer_sub}");
        assert!(!transfer_sub.contains("Assault"), "{transfer_sub}");

        // Base-space & Civic-space popovers and Finish briefing also use Train wording.
        choose(&mut game, "train:select:camaguey-city");
        choose(&mut game, "train:place:confirm");
        let paid = game.observe();
        let finish_brief =
            super::super::briefing::content(&paid, "train:finish").expect("Finish Train briefing");
        assert!(
            finish_brief
                .entries
                .iter()
                .any(|e| matches!(e.kind, crate::tabletop::results::LineKind::DoneResult)),
            "{finish_brief:?}"
        );
        let mut base_game = game.clone();
        choose(&mut base_game, "train:followup:base");
        let base_pop =
            content(&base_game.observe(), "camaguey-city", None).expect("Base-space popover");
        assert_eq!(
            base_pop.rows[0].button.as_deref(),
            Some("Choose cubes for Base in Camagüey City")
        );
        choose(&mut game, "train:followup:civic-action");
        let civic_pop =
            content(&game.observe(), "camaguey-city", None).expect("Civic-space popover");
        assert_eq!(
            civic_pop.rows[0].button.as_deref(),
            Some("Pay 4 · Civic Action in Camagüey City")
        );

        // 26July's rolled Kidnap must not leak into Government's Santiago Limited Train popover.
        let mut after_kidnap = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:train",
        ] {
            choose(&mut after_kidnap, action);
        }
        let santiago_pop = content(&after_kidnap.observe(), "santiago", None)
            .expect("Santiago Limited Train popover");
        assert!(
            santiago_pop.rows.iter().all(|r| !r.head.contains("Kidnap")),
            "{:?}",
            santiago_pop.rows
        );
    }

    #[test]
    fn government_garrison_popovers_briefings_and_transfer_header_never_say_train() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:garrison",
        ] {
            choose(&mut game, action);
        }
        let view = game.observe();
        assert!(!view.government_assaults());
        // Rolled Kidnap from 26July's Terror must not leak into Government's Santiago popover.
        let santiago = content(&view, "santiago", None).expect("Santiago Garrison origin popover");
        assert_eq!(
            santiago.rows[0].button.as_deref(),
            Some("Move cubes from here")
        );
        assert!(
            santiago
                .rows
                .iter()
                .all(|r| !r.head.contains("Kidnap") && !r.head.contains("Train")),
            "{:?}",
            santiago.rows
        );

        let transfer_open = {
            let mut copy = game.clone();
            choose(&mut copy, "transfer");
            copy.observe()
        };
        let (_, transfer_sub) = super::super::transfer::header_text(&transfer_open);
        assert!(transfer_sub.contains("executes Garrison"), "{transfer_sub}");
        assert!(!transfer_sub.contains("Train"), "{transfer_sub}");

        choose(&mut game, "garrison:origin:havana");
        let dest = content(&game.observe(), "ec-las-villas-camaguey", None)
            .expect("Las Villas–Camagüey EC destination popover");
        assert_eq!(
            dest.rows[0].button.as_deref(),
            Some("Garrison here · choose cubes")
        );
        choose(&mut game, "garrison:cancel-move");
        choose(&mut game, "garrison:commit-moves");
        let finish_brief = super::super::briefing::content(&game.observe(), "garrison:finish")
            .expect("Finish Garrison briefing");
        assert!(
            finish_brief
                .entries
                .iter()
                .any(|e| matches!(e.kind, crate::tabletop::results::LineKind::DoneResult)),
            "{finish_brief:?}"
        );
        assert!(!finish_brief.rules.contains("Train"));
    }

    #[test]
    fn garrison_and_march_popover_buttons_and_subtitles_fit_inside_card() {
        let check_card = |label: &str, card: &Card| {
            let errors = check_card_fit(card);
            assert!(errors.is_empty(), "{label}: {}", errors.join("; "));
        };

        // 1. March destination popover on Oriente–Sierra Maestra EC (playtest screenshot 05-46-43).
        let mut march = Game::opening_with_seed(5);
        choose(&mut march, "march");
        choose(&mut march, "march:origin:oriente");
        let march_ec = content(&march.observe(), "ec-oriente-sierra", None)
            .expect("Oriente–Sierra Maestra EC March popover");
        assert_eq!(
            march_ec.rows[0].button.as_deref(),
            Some("March here · 0 Resources")
        );
        check_card("March -> ec-oriente-sierra", &march_ec);

        // 2. Limited Garrison across origin, all 3 EC destinations, Activation (target & none),
        //    and optional free Assault (playtest screenshots 05-47-50, 05-48-53, 05-52-24).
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
            choose(&mut game, action);
        }
        check_card(
            "Limited Garrison origin Havana",
            &content(&game.observe(), "havana", None).unwrap(),
        );
        choose(&mut game, "garrison:origin:havana");
        for ec in [
            "ec-pinar-la-habana",
            "ec-las-villas-camaguey",
            "ec-oriente-sierra",
        ] {
            let card = content(&game.observe(), ec, None).unwrap();
            assert_eq!(
                card.rows[0].button.as_deref(),
                Some("Garrison here · choose cubes")
            );
            check_card(&format!("Limited Garrison destination {ec}"), &card);
        }
        choose(&mut game, "garrison:destination:ec-oriente-sierra");
        choose(&mut game, "garrison:quantity:troops:add");
        choose(&mut game, "garrison:plan-move");
        choose(&mut game, "garrison:commit-moves");
        let act_target = content(
            &game.observe(),
            "ec-oriente-sierra",
            Some("garrison:activate:ec-oriente-sierra:m26=1"),
        )
        .unwrap();
        assert_eq!(act_target.rows[0].button.as_deref(), Some("Activate here"));
        check_card("Limited Garrison Activate target", &act_target);
        let act_none = content(
            &game.observe(),
            "ec-oriente-sierra",
            Some("garrison:activate:ec-oriente-sierra:none"),
        )
        .unwrap();
        assert_eq!(
            act_none.rows[1].button.as_deref(),
            Some("Activate none here")
        );
        check_card("Limited Garrison Activate none", &act_none);
        choose(&mut game, "garrison:activate:ec-oriente-sierra:m26=1");
        let assault_card = content(&game.observe(), "ec-oriente-sierra", None).unwrap();
        assert_eq!(
            assault_card.rows[0].button.as_deref(),
            Some("Free Assault · 0 Resources")
        );
        check_card("Limited Garrison free Assault", &assault_card);
    }

    #[test]
    fn government_sweep_popovers_briefings_and_transfer_header_never_say_train_or_garrison() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:sweep",
        ] {
            choose(&mut game, action);
        }
        let view = game.observe();
        assert!(!view.government_assaults());
        // Rolled Kidnap from 26July's Terror must not leak into Government's Santiago popover.
        let santiago =
            content(&view, "santiago", None).expect("Santiago Sweep destination popover");
        assert_eq!(santiago.rows[0].button.as_deref(), Some("Select for Sweep"));
        assert!(
            santiago.rows.iter().all(|r| !r.head.contains("Kidnap")
                && !r.head.contains("Train")
                && !r.head.contains("Garrison")),
            "{:?}",
            santiago.rows
        );

        let transfer_open = {
            let mut copy = game.clone();
            choose(&mut copy, "transfer");
            copy.observe()
        };
        let (_, transfer_sub) = super::super::transfer::header_text(&transfer_open);
        assert!(transfer_sub.contains("executes Sweep"), "{transfer_sub}");
        assert!(!transfer_sub.contains("Train"), "{transfer_sub}");
        assert!(!transfer_sub.contains("Garrison"), "{transfer_sub}");

        choose(&mut game, "sweep:dest:add:santiago");
        choose(&mut game, "sweep:commit");
        choose(&mut game, "sweep:activate:santiago:m26=1");
        let finish_brief = super::super::briefing::content(&game.observe(), "sweep:finish")
            .expect("Finish Sweep briefing");
        assert!(
            finish_brief
                .entries
                .iter()
                .any(|e| matches!(e.kind, crate::tabletop::results::LineKind::DoneResult)),
            "{finish_brief:?}"
        );
        assert!(!finish_brief.rules.contains("Train"));
        assert!(!finish_brief.rules.contains("Garrison"));
    }

    #[test]
    fn sweep_popover_buttons_and_subtitles_fit_inside_card() {
        let button_max = frame::TEXT - 24.;
        let button_col = lettering::Column {
            size: 14.,
            width: button_max,
            naming: Naming::Emblems,
        };
        let subtitle_col = lettering::Column {
            size: 11.,
            width: frame::TEXT,
            naming: Naming::Emblems,
        };
        let check_card = |label: &str, card: &Card| {
            let sub_lines =
                subtitle_col.lines_in(lettering::Face::Regular, &card.subtitle, &[false; 4]);
            assert_eq!(
                sub_lines.len(),
                1,
                "{label} subtitle wrapped into {sub_lines:?} (raw: {:?})",
                card.subtitle
            );
            for row in &card.rows {
                if let Some(btn) = &row.button {
                    let w = button_col.width_in(lettering::Face::Bold, btn, &[false; 4]);
                    assert!(
                        w <= button_max,
                        "{label} button {btn:?} measures {w:.1} > {button_max:.1}"
                    );
                }
            }
        };

        // Limited Sweep across longest-named spaces (Camagüey Province, Sierra Maestra, Camagüey City).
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
            choose(&mut game, action);
        }
        for space_id in [
            "camaguey-province",
            "sierra-maestra",
            "pinar-del-rio",
            "havana",
        ] {
            let card = content(&game.observe(), space_id, None).unwrap();
            assert_eq!(card.rows[0].button.as_deref(), Some("Select for Sweep"));
            check_card(&format!("Limited Sweep select {space_id}"), &card);
        }
        choose(&mut game, "sweep:dest:add:camaguey-province");
        let selected_move = content(
            &game.observe(),
            "camaguey-province",
            Some("sweep:move:camaguey-province"),
        )
        .unwrap();
        assert_eq!(
            selected_move.rows[0].button.as_deref(),
            Some("Move adjacent Troops here")
        );
        check_card("Limited Sweep move row Camagüey Province", &selected_move);

        let selected_remove = content(
            &game.observe(),
            "camaguey-province",
            Some("sweep:dest:remove:camaguey-province"),
        )
        .unwrap();
        assert_eq!(
            selected_remove.rows[1].button.as_deref(),
            Some("Remove from Sweep")
        );
        check_card(
            "Limited Sweep remove row Camagüey Province",
            &selected_remove,
        );

        choose(&mut game, "sweep:move:camaguey-province");
        for origin_id in ["camaguey-city", "las-villas"] {
            let card = content(&game.observe(), origin_id, None).unwrap();
            assert_eq!(
                card.rows[0].button.as_deref(),
                Some("Move Troops from here")
            );
            check_card(&format!("Limited Sweep origin {origin_id}"), &card);
        }
        choose(&mut game, "sweep:origin:las-villas");
        choose(&mut game, "sweep:quantity:troops:add");
        choose(&mut game, "sweep:quantity:troops:add");
        choose(&mut game, "sweep:plan-move");
        choose(&mut game, "sweep:commit");

        let act_target = content(
            &game.observe(),
            "camaguey-province",
            Some("sweep:activate:camaguey-province:directorio=1"),
        )
        .unwrap();
        assert_eq!(act_target.rows[0].button.as_deref(), Some("Activate here"));
        check_card(
            "Limited Sweep Activate target Camagüey Province",
            &act_target,
        );

        let act_none = content(
            &game.observe(),
            "camaguey-province",
            Some("sweep:activate:camaguey-province:none"),
        )
        .unwrap();
        assert_eq!(
            act_none.rows[1].button.as_deref(),
            Some("Activate none here")
        );
        check_card("Limited Sweep Activate none Camagüey Province", &act_none);
    }

    /// #806: a Launder's rows in a space's popover. The one that pays for an Assault first says what
    /// it opens, and each marker's row names its holder once, with the Cash beside it.
    #[test]
    fn launder_rows_say_what_they_do_and_name_each_holder_once() {
        let mut start = crate::Start {
            current_card: 6,
            draw_deck: vec![1],
            ..crate::Start::standard(1)
        };
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for kind in [crate::Kind::Troops, crate::Kind::Police] {
            havana.cash.push(crate::CashHolder {
                faction: Faction::Government,
                kind,
                state: State::Ordinary,
                cash: 1,
            });
        }
        let mut game = start.game().unwrap();
        choose(&mut game, "government:assault");
        let view = game.observe();
        let row = "launder:assault:havana".to_owned();
        let card = content(&view, "havana", Some(&row)).unwrap();
        assert_eq!(check_card_fit(&card), Vec::<String>::new());
        let pays = card.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(pays.head, "Pay 2, then Launder");
        let mut notes = pays.lines.iter().map(|(_, item)| item.text.as_str());
        assert!(
            notes.any(|text| text.contains("free Limited Operation")),
            "the chosen row says what a Launder does"
        );

        choose(&mut game, &row);
        let view = game.observe();
        let card = content(&view, "havana", None).unwrap();
        assert_eq!(check_card_fit(&card), Vec::<String>::new());
        let heads = card.rows.iter().map(|r| (r.head.as_str(), r.kind.as_str()));
        assert_eq!(
            heads.collect::<Vec<_>>(),
            [
                ("Government Troops", "holding 1 Cash"),
                ("Government Police", "holding 1 Cash"),
            ]
        );
    }

    /// #802: a March quantity popover with Cash holders labels bare and Cash-holding rows
    /// through `head_and_pick`, uses short +/- buttons, and fits the popover card cleanly.
    #[test]
    fn march_quantity_popover_with_cash_holders_fits_and_names_cash() {
        let mut start = crate::Start {
            current_card: 17,
            draw_deck: vec![1],
            ..crate::Start::standard(1)
        };
        start.resources[Faction::M26.index()] = 10;
        let santiago = start
            .spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap();
        santiago
            .pieces
            .iter_mut()
            .find(|g| {
                g.faction == Faction::M26
                    && g.kind == crate::Kind::Guerrilla
                    && g.state == State::Underground
            })
            .unwrap()
            .count += 2;
        santiago.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        santiago.cash.push(crate::CashHolder {
            faction: Faction::M26,
            kind: crate::Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        let mut game = start.game().unwrap();
        for action in [
            "march",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
        ] {
            choose(&mut game, action);
        }
        let view = game.observe();
        let card = content(&view, "sierra-maestra", None).unwrap();
        assert_eq!(check_card_fit(&card), Vec::<String>::new());
        let heads: Vec<(&str, &str)> = card
            .rows
            .iter()
            .map(|r| (r.head.as_str(), r.kind.as_str()))
            .collect();
        assert_eq!(
            heads,
            vec![
                ("Underground −1 · 0 selected", "no Cash"),
                ("Underground −1 · 0 selected", "holding 2 Cash"),
                ("Underground −1 · 0 selected", "holding 1 Cash"),
                (
                    "Plan · Santiago de Cuba → Sierra Maestra · 3 Underground + 3 Cash",
                    "March"
                ),
            ]
        );
        for action in [
            "march:quantity:0:0",
            "march:quantity:0:cash:2:0",
            "march:group:3:0:cash:2,1:0",
        ] {
            let selected = content(&view, "sierra-maestra", Some(action)).unwrap();
            assert_eq!(check_card_fit(&selected), Vec::<String>::new(), "{action}");
            let chosen = selected.rows.iter().find(|r| r.chosen).unwrap();
            if action.starts_with("march:quantity:") {
                assert_eq!(chosen.button.as_deref(), Some("Select one fewer"));
            } else {
                assert_eq!(chosen.button.as_deref(), Some("Plan move"));
            }
        }

        // Wave 2: move 2 Cash-holding Underground Guerrillas into Sierra Maestra (which has 1
        // unmoved bare Underground Guerrilla), leaving remaining = 1 beside bare = 1 and
        // holders = [2, 1]. Both blocked +1 Cash rows keep their Cash label in the row head
        // beside "not yet" so they stay distinct at a glance.
        choose(&mut game, "march:quantity:0:0");
        choose(&mut game, "march:group:2:0:cash:2,1:0");
        choose(&mut game, "march:resolve-plan");
        choose(&mut game, "march:origin:sierra-maestra");
        choose(&mut game, "march:destination:oriente");
        let wave2_view = game.observe();
        let wave2 = content(&wave2_view, "oriente", None).unwrap();
        assert_eq!(check_card_fit(&wave2), Vec::<String>::new());
        let blocked: Vec<(&str, &str)> = wave2
            .rows
            .iter()
            .filter(|r| r.kind == "not yet")
            .map(|r| (r.head.as_str(), r.kind.as_str()))
            .collect();
        assert_eq!(
            blocked,
            vec![
                ("Underground +1 · 1 selected · holding 2 Cash", "not yet"),
                ("Underground +1 · 1 selected · holding 1 Cash", "not yet"),
            ]
        );
    }

    /// Infiltrate's button names the cube's Cash on one line, under a row that says the rest (#805).
    #[test]
    fn infiltrate_popover_buttons_with_cash_holders_fit() {
        let mut start = crate::Start {
            current_card: 14,
            draw_deck: vec![5],
            ..crate::Start::standard(1)
        };
        let space = start.spaces.iter_mut().find(|s| s.id == "santiago");
        space.unwrap().cash.push(crate::CashHolder {
            faction: Faction::Government,
            kind: crate::Kind::Police,
            state: State::Ordinary,
            cash: 2,
        });
        let mut game = start.game().unwrap();
        for action in ["rally", "infiltrate"] {
            choose(&mut game, action);
        }
        let view = game.observe();
        // Only the selected row has a button.
        for (action, button) in [
            ("remove", "Remove one Police cube · no Cash"),
            ("remove:holder:1", "Remove one Police cube · holding 2 Cash"),
            ("replace", "Replace one Police cube · no Cash"),
            (
                "replace:holder:1",
                "Replace one Police cube · holding 2 Cash",
            ),
        ] {
            let action = format!("infiltrate:santiago:{action}");
            let card = content(&view, "santiago", Some(&action)).unwrap();
            assert_eq!(check_card_fit(&card), Vec::<String>::new(), "{action}");
            let mut buttons = card.rows.iter().filter_map(|row| row.button.as_deref());
            assert_eq!(buttons.next(), Some(button));
            let kinds: Vec<_> = card.rows.iter().map(|row| &*row.kind).collect();
            assert_eq!(
                kinds,
                ["no Cash", "holding 2 Cash", "no Cash", "holding 2 Cash"]
            );
        }
    }

    /// #803: Garrison, Sweep, Transport and Muscle popovers with mixed bare and distinct Cash
    /// holders label rows via `head_and_pick`, use concise buttons, and fit the popover cleanly.
    #[test]
    fn garrison_sweep_transport_and_muscle_popovers_with_cash_holders_fit_and_name_cash() {
        let mut start = crate::Start {
            current_card: 1,
            draw_deck: vec![5],
            ..crate::Start::standard(1)
        };
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.cash.extend([
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: State::Ordinary,
                cash: 2,
            },
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            },
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: State::Ordinary,
                cash: 1,
            },
        ]);

        // 1. Garrison destination popover with bare + distinct Cash-holding Troops and Police.
        let no_duplicate_pick = |label: &str, card: &Card| {
            for row in &card.rows {
                if !row.kind.is_empty() && row.kind != "selected" && row.kind != "not yet" {
                    assert!(
                        !row.head.contains(&row.kind),
                        "{label}: row head {:?} repeats kind {:?}",
                        row.head,
                        row.kind
                    );
                }
            }
        };
        let mut garrison = start.clone().game().unwrap();
        for action in [
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:troops:cash:2:add",
            "garrison:quantity:police:cash:1:add",
        ] {
            choose(&mut garrison, action);
        }
        let g_view = garrison.observe();
        for action in [
            "garrison:quantity:troops:add",
            "garrison:quantity:troops:cash:2:remove",
            "garrison:quantity:troops:cash:1:add",
            "garrison:quantity:police:cash:1:remove",
            "garrison:plan-move",
        ] {
            let card = content(&g_view, "ec-oriente-sierra", Some(action)).unwrap();
            no_duplicate_pick("garrison", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "garrison {action}"
            );
        }

        // 2. Sweep destination popover with bare + distinct Cash-holding Troops.
        let mut sweep = start.clone().game().unwrap();
        for action in [
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:havana",
            "sweep:quantity:troops:cash:2:add",
        ] {
            choose(&mut sweep, action);
        }
        let s_view = sweep.observe();
        for action in [
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:cash:2:remove",
            "sweep:quantity:troops:cash:1:add",
            "sweep:plan-move",
        ] {
            let card = content(&s_view, "la-habana", Some(action)).unwrap();
            no_duplicate_pick("sweep", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "sweep {action}"
            );
        }

        // 3. Transport destination popover with 1..=3 mixed bare + 2-Cash + 1-Cash Troops.
        let mut transport = start.game().unwrap();
        for action in ["government:assault", "transport", "transport:origin:havana"] {
            choose(&mut transport, action);
        }
        let t_view = transport.observe();
        for action in [
            "transport:move:sierra-maestra:1",
            "transport:move:sierra-maestra:2:cash:2",
            "transport:move:sierra-maestra:3:cash:2,1",
        ] {
            let card = content(&t_view, "sierra-maestra", Some(action)).unwrap();
            no_duplicate_pick("transport", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "transport {action}"
            );
        }

        // 4. Muscle origin popover with bare + distinct Cash-holding Police (both open and selected).
        let mut m_start = crate::Start {
            current_card: 38,
            draw_deck: vec![5],
            ..crate::Start::standard(1)
        };
        m_start.resources[Faction::Syndicate.index()] = 10;
        let cam = m_start
            .spaces
            .iter_mut()
            .find(|s| s.id == "camaguey-city")
            .unwrap();
        cam.pieces
            .iter_mut()
            .find(|g| g.faction == Faction::Government && g.kind == crate::Kind::Police)
            .unwrap()
            .count = 3;
        cam.cash.extend([
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: State::Ordinary,
                cash: 2,
            },
            crate::CashHolder {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: State::Ordinary,
                cash: 1,
            },
        ]);
        let mut muscle = m_start.game().unwrap();
        for action in [
            "syndicate:rally",
            "muscle",
            "muscle:to:havana",
            "muscle:take:camaguey-city:1:cash:2",
        ] {
            choose(&mut muscle, action);
        }
        let m_view = muscle.observe();
        for action in [
            "muscle:take:camaguey-city:1",
            "muscle:take:camaguey-city:2:cash:2,1",
        ] {
            let card = content(&m_view, "camaguey-city", Some(action)).unwrap();
            no_duplicate_pick("muscle", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "muscle {action}"
            );
            assert!(
                card.rows
                    .iter()
                    .any(|r| r.kind == "selected" && r.head.contains("holding 2 Cash")),
                "selected Muscle Cash row should keep its pick label: {:?}",
                card.rows
            );
        }
    }

    /// #804: Assault, Garrison free Assault and Air Strike popovers with bare vs Cash-holding
    /// Active Guerrillas label rows via `head_and_pick`, fit cleanly inside the 340 px popover,
    /// and their Cash-owner and Seizure decision panels fit every row, commit label and seat card.
    #[test]
    fn assault_garrison_assault_and_air_strike_cash_popovers_and_panels_fit() {
        let mut start = crate::Start {
            current_card: 1,
            draw_deck: vec![5],
            ..crate::Start::standard(1)
        };
        for space in &mut start.spaces {
            space.pieces.clear();
            space.cash.clear();
        }
        let oriente = start.spaces.iter_mut().find(|s| s.id == "oriente").unwrap();
        oriente.pieces.extend([
            crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
            crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Police,
                state: State::Ordinary,
                count: 1,
            },
            crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
            crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
            crate::Group {
                faction: Faction::Syndicate,
                kind: crate::Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
        ]);
        oriente.cash.extend([
            crate::CashHolder {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: State::Active,
                cash: 2,
            },
            crate::CashHolder {
                faction: Faction::Syndicate,
                kind: crate::Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            },
        ]);

        let no_duplicate_pick = |label: &str, card: &Card| {
            for row in &card.rows {
                if !row.kind.is_empty() {
                    assert!(
                        !row.head.contains(&row.kind),
                        "{label}: row head {:?} repeats kind {:?}",
                        row.head,
                        row.kind
                    );
                }
            }
        };

        // 1. Assault popover with bare vs Cash-holding Directorio Active Guerrilla.
        let mut assault = start.clone().game().unwrap();
        choose(&mut assault, "government:assault");
        let a_view = assault.observe();
        for action in [
            "assault:oriente:directorio",
            "assault:oriente:directorio:holders:directorio:1",
        ] {
            let card = content(&a_view, "oriente", Some(action)).unwrap();
            no_duplicate_pick("assault", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "assault {action}"
            );
        }

        // 2. Assault Cash-owner question panel (Directorio, marker 1 of 2, longest destination
        // labels including "Syndicate Underground (1 Cash)") and Government Seizure panel.
        choose(
            &mut assault,
            "assault:oriente:directorio:holders:directorio:1",
        );
        let owner_view = assault.observe();
        assert_eq!(
            super::super::choice::check_panel_row_and_commit_fit(&owner_view),
            Vec::<String>::new()
        );
        assert_eq!(
            super::super::choice::over_the_seat_cards(
                &owner_view,
                &super::super::Interface::default()
            ),
            None
        );
        choose(&mut assault, "assault:cash:remove");
        choose(&mut assault, "assault:cash:remove");
        let seize_view = assault.observe();
        assert_eq!(
            super::super::choice::check_panel_row_and_commit_fit(&seize_view),
            Vec::<String>::new()
        );
        assert_eq!(
            super::super::choice::over_the_seat_cards(
                &seize_view,
                &super::super::Interface::default()
            ),
            None
        );

        // 3. Garrison free Assault popover with bare vs Cash-holding Directorio Active Guerrilla.
        let mut g_start = start.clone();
        let ec = g_start
            .spaces
            .iter_mut()
            .find(|s| s.id == "ec-oriente-sierra")
            .unwrap();
        ec.pieces.extend([
            crate::Group {
                faction: Faction::Government,
                kind: crate::Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
            crate::Group {
                faction: Faction::Directorio,
                kind: crate::Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        ]);
        ec.cash.push(crate::CashHolder {
            faction: Faction::Directorio,
            kind: crate::Kind::Guerrilla,
            state: State::Active,
            cash: 1,
        });
        let mut garrison = g_start.game().unwrap();
        choose(&mut garrison, "government:garrison");
        choose(&mut garrison, "garrison:commit-moves");
        let g_view = garrison.observe();
        for action in [
            "garrison:assault:ec-oriente-sierra:directorio=1",
            "garrison:assault:ec-oriente-sierra:directorio=1:holders:directorio:1",
        ] {
            let card = content(&g_view, "ec-oriente-sierra", Some(action)).unwrap();
            no_duplicate_pick("garrison-assault", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "garrison-assault {action}"
            );
        }

        // 4. Air Strike popover with bare vs Cash-holding Directorio Active Guerrilla.
        let mut air = start.game().unwrap();
        choose(&mut air, "government:assault");
        choose(&mut air, "air-strike");
        let air_view = air.observe();
        for action in [
            "air-strike:strike:oriente:directorio:guerrilla",
            "air-strike:strike:oriente:directorio:guerrilla:holder:1",
        ] {
            let card = content(&air_view, "oriente", Some(action)).unwrap();
            no_duplicate_pick("air-strike", &card);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "air-strike {action}"
            );
        }
    }

    /// #910, #917: while `view.operation_decision()` is `Some(OperationDecision::Launder(_))`
    /// (`LaunderMenu::ChoosingCash` or `LaunderMenu::Asking`), `popover::content` emits
    /// `"{terrain} · <Faction> Launder · 1 Cash"` across all 9 outer Operations (Paid Rally
    /// ordinary/pay-ahead/2nd-Eligible/Syndicate, Attack, March, Terror, Construct, Train, Garrison,
    /// Sweep, Assault), all 5 terrains × 4 factions, and a card 17 Cash request with
    /// `check_card_fit`, preserves Cash-holder row/button/footer/agent fields and
    /// `ChoosingOperation` returning `None`, and leaves pay-ahead, `LaunderPhase::Playing`,
    /// Special Activity, and owed-Terror subtitles unchanged.
    #[test]
    fn choosing_cash_popover_subtitle_names_launder_across_all_outer_operations_and_terrains() {
        use crate::{CashHolder, Group, LaunderPhase, Start, State as PieceState};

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

        let choose_prefix = |game: &mut Game, prefix: &str| {
            let action = game
                .observe()
                .choices
                .iter()
                .find(|c| c.supported && c.action().starts_with(prefix))
                .unwrap_or_else(|| panic!("expected supported choice starting with {prefix:?}"))
                .action()
                .to_owned();
            choose(game, &action);
        };

        struct CashCardCheck<'a> {
            label: &'a str,
            space: &'a str,
            faction: Faction,
            terrain: &'a str,
            head: &'a str,
        }

        let assert_choosing_cash = |view: &Observation, expected: CashCardCheck<'_>| {
            assert!(
                matches!(
                    view.operation_decision(),
                    Some(OperationDecision::Launder(LaunderMenu::ChoosingCash {
                        faction,
                        ..
                    })) if faction == expected.faction
                ),
                "{}: {:?}",
                expected.label,
                view.operation_decision()
            );
            assert_eq!(
                view.launder.as_ref().map(|l| (l.faction, l.phase)),
                Some((expected.faction, LaunderPhase::ChoosingCash)),
                "{}",
                expected.label
            );
            let expected_subtitle = format!(
                "{} · {} Launder · 1 Cash",
                expected.terrain,
                expected.faction.name()
            );
            let card = content(view, expected.space, None).unwrap_or_else(|| {
                panic!(
                    "{}: expected ChoosingCash popover in {}",
                    expected.label, expected.space
                )
            });
            assert_eq!(card.subtitle, expected_subtitle, "{}", expected.label);
            assert_eq!(
                check_card_fit(&card),
                Vec::<String>::new(),
                "{}",
                expected.label
            );
            assert_eq!(card.footer, FOOTER, "{}", expected.label);
            let chosen = card
                .rows
                .iter()
                .find(|row| row.chosen)
                .unwrap_or_else(|| panic!("{}: expected a chosen row", expected.label));
            assert_eq!(chosen.head, expected.head, "{}", expected.label);
            assert_eq!(chosen.kind, "holding 1 Cash", "{}", expected.label);
            assert_eq!(
                chosen.button.as_deref(),
                Some("Choose this Cash holder"),
                "{}",
                expected.label
            );
            assert!(
                chosen.lines.iter().any(|(kind, item)| {
                    *kind == LineKind::RuleNote
                        && item.text.contains("pays for the free Limited Operation")
                }),
                "{}: {:?}",
                expected.label,
                chosen.lines
            );

            let mut agent_ui = Interface::default();
            agent_ui.seats[expected.faction.index()] = crate::faction_seats::SeatState::Thinking;
            let agent_card = card.read_by(&agent_ui);
            assert_eq!(agent_card.subtitle, expected_subtitle, "{}", expected.label);
            assert!(
                agent_card.rows.iter().all(|row| row.button.is_none()),
                "{}: agent card must hide commit buttons",
                expected.label
            );
            assert_eq!(
                agent_card.footer,
                format!(
                    "Choose a row to see what it does; only {}'s seat can act.",
                    expected.faction.name()
                ),
                "{}",
                expected.label
            );
        };

        let mut base = Start::prepared(5);
        for f in Faction::ALL {
            base.resources[f.index()] = 15;
        }
        let four_terrains = [
            ("santiago", "City"),
            ("oriente", "Province · Forest"),
            ("matanzas", "Province · Grassland"),
            ("ec-oriente-sierra", "Economic center"),
        ];
        let insurgent_start = |faction: Faction, spaces: &[&str]| {
            let mut start = base.clone();
            for &space in spaces {
                add_cash(
                    &mut start,
                    space,
                    faction,
                    Kind::Guerrilla,
                    PieceState::Underground,
                );
            }
            start
        };

        let m26_four_spaces: Vec<&str> = four_terrains.iter().map(|&(s, _)| s).collect();
        let m26_four = insurgent_start(Faction::M26, &m26_four_spaces);
        let m26_mtn = insurgent_start(Faction::M26, &["santiago", "sierra-maestra"]);
        let dir_two = insurgent_start(Faction::Directorio, &["havana", "matanzas"]);
        let syn_two = insurgent_start(Faction::Syndicate, &["havana", "las-villas"]);
        let mut gov_start = Start {
            current_card: 6,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        gov_start.resources[Faction::Government.index()] = 15;
        for (space, kind) in [
            ("havana", Kind::Troops),
            ("havana", Kind::Police),
            ("matanzas", Kind::Troops),
            ("las-villas", Kind::Troops),
        ] {
            add_cash(
                &mut gov_start,
                space,
                Faction::Government,
                kind,
                PieceState::Ordinary,
            );
        }

        // 1. Paid Rally: ordinary (4 terrains), pay-ahead (+ Mountain), 2nd-Eligible Directorio,
        // Syndicate, plus ChoosingOperation returning None.
        let mut g = m26_four.clone().game().unwrap();
        for a in ["rally", "paid-rally:sierra-maestra:place:1", "launder"] {
            choose(&mut g, a);
        }
        let view = g.observe();
        for (space, terrain) in four_terrains {
            assert_choosing_cash(
                &view,
                CashCardCheck {
                    label: "m26-paid-rally",
                    space,
                    faction: Faction::M26,
                    terrain,
                    head: "26July Guerrilla · Underground",
                },
            );
        }
        choose_prefix(&mut g, "launder:cash:");
        let choose_op_view = g.observe();
        assert!(matches!(
            choose_op_view.operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingOperation {
                faction: Faction::M26,
                operation: crate::Operation::Rally,
            }))
        ));
        assert_eq!(
            choose_op_view.launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::ChoosingOperation)
        );
        assert!(content(&choose_op_view, "santiago", None).is_none());

        let mut g = m26_mtn.clone().game().unwrap();
        choose(&mut g, "rally");
        // Non-Launder control: pay-ahead Paid Rally popover keeps Paid Rally's card/subtitle.
        let rally_ahead_card = content(
            &g.observe(),
            "sierra-maestra",
            Some("launder:rally:sierra-maestra"),
        )
        .unwrap();
        assert_eq!(rally_ahead_card.kind, CardKind::PaidRally);
        assert_eq!(
            rally_ahead_card.subtitle,
            "26July Rally  ·  Active Opposition"
        );
        choose(&mut g, "launder:rally:sierra-maestra");
        let view = g.observe();
        for (space, terrain) in [
            ("santiago", "City"),
            ("sierra-maestra", "Province · Mountain"),
        ] {
            assert_choosing_cash(
                &view,
                CashCardCheck {
                    label: "m26-paid-rally-pay-ahead",
                    space,
                    faction: Faction::M26,
                    terrain,
                    head: "26July Guerrilla · Underground",
                },
            );
        }

        let mut g = dir_two.clone().game().unwrap();
        for a in [
            "terror",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "launder",
        ] {
            choose(&mut g, a);
        }
        assert_choosing_cash(
            &g.observe(),
            CashCardCheck {
                label: "dir-2nd-paid-limited-rally",
                space: "havana",
                faction: Faction::Directorio,
                terrain: "City",
                head: "Directorio Guerrilla · Underground",
            },
        );

        let mut g = syn_two.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
            "paid-rally:camaguey-province:place:1",
            "launder",
        ] {
            choose(&mut g, a);
        }
        assert_choosing_cash(
            &g.observe(),
            CashCardCheck {
                label: "syn-paid-rally",
                space: "havana",
                faction: Faction::Syndicate,
                terrain: "City",
                head: "Syndicate Guerrilla · Underground",
            },
        );

        // 2. Insurgent Attack, March, Terror, and Construct outer Operations.
        for (label, start, route, space, faction, head) in [
            (
                "m26-attack",
                &m26_four,
                &["attack", "attack:santiago", "launder"][..],
                "santiago",
                Faction::M26,
                "26July Guerrilla · Underground",
            ),
            (
                "dir-attack",
                &dir_two,
                &["pass", "directorio:attack", "attack:havana", "launder"][..],
                "havana",
                Faction::Directorio,
                "Directorio Guerrilla · Underground",
            ),
        ] {
            let mut g = start.clone().game().unwrap();
            for a in route {
                choose(&mut g, a);
            }
            assert_choosing_cash(
                &g.observe(),
                CashCardCheck {
                    label,
                    space,
                    faction,
                    terrain: "City",
                    head,
                },
            );
        }

        for (label, start, route, space, faction, head) in [
            (
                "m26-march",
                &m26_four,
                &[
                    "march",
                    "march:origin:oriente",
                    "march:destination:camaguey-province",
                ][..],
                "santiago",
                Faction::M26,
                "26July Guerrilla · Underground",
            ),
            (
                "dir-march",
                &dir_two,
                &[
                    "pass",
                    "directorio:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                ][..],
                "havana",
                Faction::Directorio,
                "Directorio Guerrilla · Underground",
            ),
            (
                "syn-march",
                &syn_two,
                &[
                    "pass",
                    "directorio:pass",
                    "government:pass",
                    "syndicate:march",
                    "march:origin:havana",
                    "march:destination:la-habana",
                ][..],
                "havana",
                Faction::Syndicate,
                "Syndicate Guerrilla · Underground",
            ),
        ] {
            let mut g = start.clone().game().unwrap();
            for a in route {
                choose(&mut g, a);
            }
            choose_prefix(&mut g, "march:group:");
            choose(&mut g, "launder");
            assert_choosing_cash(
                &g.observe(),
                CashCardCheck {
                    label,
                    space,
                    faction,
                    terrain: "City",
                    head,
                },
            );
        }

        let mut g = m26_four.clone().game().unwrap();
        choose(&mut g, "terror");
        // Non-Launder control: pay-ahead Terror popover keeps Terror's subtitle.
        let terror_ahead_card =
            content(&g.observe(), "santiago", Some("launder:terror:santiago")).unwrap();
        assert_eq!(
            terror_ahead_card.subtitle,
            "City · 26July Terror · 15 Resources"
        );
        choose(&mut g, "launder:terror:santiago");
        assert_choosing_cash(
            &g.observe(),
            CashCardCheck {
                label: "m26-terror-pay-ahead",
                space: "santiago",
                faction: Faction::M26,
                terrain: "City",
                head: "26July Guerrilla · Underground",
            },
        );
        // Non-Launder control: LaunderPhase::Playing Free Limited Terror keeps its subtitle.
        choose_prefix(&mut g, "launder:cash:");
        choose(&mut g, "terror");
        let free_terror_card = content(&g.observe(), "santiago", None).unwrap();
        assert_eq!(
            free_terror_card.subtitle,
            "City · 26July Free Limited Terror · 14 Resources"
        );

        let mut g = syn_two.clone().game().unwrap();
        for a in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:construct",
        ] {
            choose(&mut g, a);
        }
        // Non-Launder control: pay-ahead Construct popover keeps Construct's subtitle.
        let construct_ahead_card =
            content(&g.observe(), "havana", Some("launder:construct:havana")).unwrap();
        assert_eq!(
            construct_ahead_card.subtitle,
            "City · Syndicate Construct · 15 Resources"
        );
        choose(&mut g, "launder:construct:havana");
        assert_choosing_cash(
            &g.observe(),
            CashCardCheck {
                label: "syn-construct-pay-ahead",
                space: "havana",
                faction: Faction::Syndicate,
                terrain: "City",
                head: "Syndicate Guerrilla · Underground",
            },
        );

        // 3. Government Train, Garrison, Sweep, and Assault outer Operations.
        // Non-Launder control: pay-ahead Assault popover keeps Assault's subtitle.
        let mut g_assault_ahead = gov_start.clone().game().unwrap();
        choose(&mut g_assault_ahead, "government:assault");
        let assault_ahead_card = content(
            &g_assault_ahead.observe(),
            "havana",
            Some("launder:assault:havana"),
        )
        .unwrap();
        assert_eq!(
            assault_ahead_card.subtitle,
            "City · Government executing Assault · Government has 15 Resources"
        );

        for (label, route) in [
            (
                "gov-train",
                &["government:train", "train:select:las-villas", "launder"][..],
            ),
            ("gov-garrison", &["government:garrison", "launder"][..]),
            (
                "gov-sweep",
                &["government:sweep", "sweep:dest:add:la-habana", "launder"][..],
            ),
            (
                "gov-assault",
                &["government:assault", "launder:assault:havana"][..],
            ),
        ] {
            let mut g = gov_start.clone().game().unwrap();
            for a in route {
                choose(&mut g, a);
            }
            let view = g.observe();
            for (space, terrain) in [
                ("havana", "City"),
                ("matanzas", "Province · Grassland"),
                ("las-villas", "Province · Mountain"),
            ] {
                assert_choosing_cash(
                    &view,
                    CashCardCheck {
                        label,
                        space,
                        faction: Faction::Government,
                        terrain,
                        head: "Government Troops",
                    },
                );
            }
        }
        // Non-Launder control: LaunderPhase::Playing Free Limited Train keeps its subtitle.
        let mut g_free_train = gov_start.clone().game().unwrap();
        for a in ["government:train", "train:select:las-villas", "launder"] {
            choose(&mut g_free_train, a);
        }
        choose_prefix(&mut g_free_train, "launder:cash:");
        choose(&mut g_free_train, "government:train");
        let free_train_card = content(&g_free_train.observe(), "havana", None).unwrap();
        assert_eq!(
            free_train_card.subtitle,
            "City · Government Free Limited Train · 13 Resources"
        );

        // 4. All 4 factions × all 5 terrain kinds through real popover::content + check_card_fit.
        for (faction, kind, state, start_base, route, head) in [
            (
                Faction::M26,
                Kind::Guerrilla,
                PieceState::Underground,
                base.clone(),
                &["terror", "launder:terror:santiago"][..],
                "26July Guerrilla · Underground",
            ),
            (
                Faction::Directorio,
                Kind::Guerrilla,
                PieceState::Underground,
                base.clone(),
                &["pass", "directorio:terror", "launder:terror:santiago"][..],
                "Directorio Guerrilla · Underground",
            ),
            (
                Faction::Syndicate,
                Kind::Guerrilla,
                PieceState::Underground,
                base.clone(),
                &[
                    "pass",
                    "directorio:pass",
                    "government:pass",
                    "syndicate:terror",
                    "launder:terror:santiago",
                ][..],
                "Syndicate Guerrilla · Underground",
            ),
            (
                Faction::Government,
                Kind::Troops,
                PieceState::Ordinary,
                Start {
                    current_card: 6,
                    draw_deck: vec![1],
                    ..Start::standard(1)
                },
                &["government:garrison", "launder"][..],
                "Government Troops",
            ),
        ] {
            let mut s_four = start_base.clone();
            s_four.resources[faction.index()] = 15;
            for (space, _) in four_terrains {
                add_cash(&mut s_four, space, faction, kind, state);
            }
            let mut g_four = s_four.game().unwrap();
            for a in route {
                choose(&mut g_four, a);
            }
            let v_four = g_four.observe();
            for (space, terrain) in four_terrains {
                assert_choosing_cash(
                    &v_four,
                    CashCardCheck {
                        label: "all-terrains-4",
                        space,
                        faction,
                        terrain,
                        head,
                    },
                );
            }

            let mut s_mtn = start_base;
            s_mtn.resources[faction.index()] = 15;
            for space in ["santiago", "las-villas"] {
                add_cash(&mut s_mtn, space, faction, kind, state);
            }
            let mut g_mtn = s_mtn.game().unwrap();
            for a in route {
                choose(&mut g_mtn, a);
            }
            assert_choosing_cash(
                &g_mtn.observe(),
                CashCardCheck {
                    label: "all-terrains-mountain",
                    space: "las-villas",
                    faction,
                    terrain: "Province · Mountain",
                    head,
                },
            );
        }

        // 5. Additional non-Launder controls: Special Activity (Infiltrate) and owed Terror.
        let mut g_sa = base.clone().game().unwrap();
        for a in ["rally", "infiltrate"] {
            choose(&mut g_sa, a);
        }
        let inf_card = content(&g_sa.observe(), "santiago", None).unwrap();
        assert_eq!(inf_card.subtitle, "City · Infiltrate · 0 Resources");

        let mut g_owed = crate::terror_chosen(Game::opening());
        for a in ["kidnap", "kidnap:roll"] {
            choose(&mut g_owed, a);
        }
        let owed_card = content(&g_owed.observe(), "santiago", None).unwrap();
        assert!(
            owed_card
                .subtitle
                .ends_with(" · Santiago de Cuba Terror is owed"),
            "{}",
            owed_card.subtitle
        );

        // 6. Card 17 Cash request (LaunderMenu::Asking): Directorio's Cash popovers in Las Villas
        // and Camagüey Province identify 26July's Launder while Paid Rally stays paused.
        let mut asking_start = Start {
            current_card: 17,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        asking_start.resources = [20; 4];
        for space_id in ["las-villas", "camaguey-province"] {
            add_cash(
                &mut asking_start,
                space_id,
                Faction::Directorio,
                Kind::Guerrilla,
                PieceState::Underground,
            );
        }
        let mut g_ask = asking_start.game().unwrap();
        for a in [
            "rally",
            "paid-rally:oriente:place:1",
            "launder",
            "launder:ask:directorio",
        ] {
            choose(&mut g_ask, a);
        }
        let asking_view = g_ask.observe();
        assert_eq!(
            asking_view.operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::Asking {
                faction: Faction::M26,
                operation: crate::Operation::Rally,
                asked: Faction::Directorio,
            }))
        );
        for (space, terrain) in [
            ("las-villas", "Province · Mountain"),
            ("camaguey-province", "Province · Forest"),
        ] {
            let card = content(&asking_view, space, None)
                .unwrap_or_else(|| panic!("expected Asking popover in {space}"));
            assert_eq!(card.kind, CardKind::Space);
            assert_eq!(
                card.subtitle,
                format!("{terrain} · 26July Launder · 1 Cash")
            );
            assert_eq!(check_card_fit(&card), Vec::<String>::new(), "{space}");
            let chosen = card.rows.iter().find(|row| row.chosen).unwrap();
            assert_eq!(chosen.head, "Directorio Guerrilla · Underground");
            assert_eq!(chosen.button.as_deref(), Some("Choose this Cash holder"));
        }
    }
}
