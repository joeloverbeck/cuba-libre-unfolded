//! The Cash that the factions the human plays may transfer (R 4.5.2, #560), as the decision
//! panel lists it (#821): the selected design **D · Pieces to click, by owner**
//! (`art/proposals/cash-transfers`, CHOICE.md).
//!
//! Each piece that holds Cash has one line below the option rows: its space, the piece with
//! its Cash, and the pieces that could receive it, each a button that pins its transfer as an
//! option row pins its option. Transfers that leave the same position are offered once (#824), so
//! a piece whose every transfer repeats another line's has no line. A heading says whose Cash its
//! lines are: that of the faction that decides, then that of the human's other factions. An
//! agent's Cash is not listed: only its seat may transfer it.
//!
//! The rules authority offers the transfers and says what each piece holds
//! ([`crate::CashTransferOffer`]). This module only arranges them.
use super::choice::{self, Part, fig, rect, rs};
use super::lettering::{Face, line_width};
use super::palette::{INK, PAPER, QUIET, RULE};
use super::pieces::Piece;
use super::planned;
use super::*;
use crate::{CashPlacement, CashTransferOffer, CashTransferOutcome, Choice, Observation};

/// Sizes and places in the panel's frame units, from the node `D · Pieces to click, by owner`
/// in `art/proposals/cash-transfers/cash-transfers.figcraft`. Places across are from the rows'
/// left, and places down from the top of their line.
mod at {
    /// From the last option row to the first heading, from a heading to its first line, and
    /// from one owner's last line to the next heading.
    pub const BELOW_ROWS: f32 = 24.;
    pub const HEADING: f32 = 40.;
    pub const APART: f32 = 18.;
    /// A receiver's button is as high as its line, and the space between two lines.
    pub const LINE: f32 = 80.;
    pub const LINES_GAP: f32 = 6.;
    /// A space's name beside its lines: its top, its type size and the space after it.
    pub const NAME: [f32; 3] = [17., 36.45, 24.];
    /// The same above its lines: its top, and the height it adds.
    pub const NAME_ABOVE: [f32; 2] = [-4., 40.];
    /// A piece's top and height, and the widths of a cube and a Guerrilla.
    pub const PIECE: [f32; 2] = [9., 62.];
    pub const CUBE: f32 = 58.9;
    pub const CYLINDER: f32 = 39.3;
    /// The Cash of the piece that gives: its top, its size, its distance from the piece and
    /// from the next Cash.
    pub const CASH: [f32; 4] = [13., 54., 6., 4.];
    /// Opacity of a Cash marker left behind on the giving piece (#801), matching `available::fig`.
    pub const LEFT_BEHIND: f32 = 0.4;
    /// "1 of 2": its distance from the Cash, its top and its type size.
    pub const LIKE: [f32; 3] = [10., 22., 30.];
    /// The arrow, from the widest giver's right: its left, its top, its type size and the left
    /// of the first receiver.
    pub const ARROW: [f32; 4] = [10., 14., 40.5, 58.];
    /// Why nobody can receive the Cash, in the arrow's place: its left, top and type size.
    pub const REASON: [f32; 3] = [14., 19., 35.1];
    /// Between two receivers of one faction, and of two.
    pub const RECEIVERS_GAP: [f32; 2] = [5., 14.];
    /// A receiver's button: from its side to what it holds, its rule and its corners.
    pub const BUTTON: [f32; 3] = [9., 2.7, 4.];
    /// The Cash that a receiver has already stands behind it: its top, how far the first one
    /// shows past the piece, and each other one past the one before.
    pub const HELD: [f32; 3] = [20., 28., 15.];
    /// The words of the receiver under the pointer: how far their plate reaches left of the
    /// button and stands from it, its height, and the words' left, top and type size in it.
    pub const WORDS: [f32; 6] = [10., 12., 58., 19., 8., 33.6];
    /// How far the outline of a line that nobody can receive from reaches left of its giver.
    pub const OUTLINE: f32 = 17.;
}

/// The size of a Cash marker beside or behind a piece, and the corners of a button.
pub(super) const CASH: f32 = at::CASH[1];
pub(super) const CORNER: f32 = at::BUTTON[2];

const NOBODY: &str = "no other Guerrilla or cube is there";
const ONLY_ALIKE: &str = "only pieces like it are there";

fn width(piece: Piece) -> f32 {
    piece.either(at::CUBE, at::CYLINDER)
}

/// A piece that may receive the Cash of its line, as a button.
#[derive(Debug)]
pub(super) struct Receiver<'a> {
    pub choice: &'a Choice,
    pub piece: Piece,
    faction: Faction,
    /// The Cash it holds already.
    pub holds: u8,
    /// It in words: "Directorio Guerrilla · Underground".
    words: String,
}

impl Receiver<'_> {
    fn width(&self) -> f32 {
        let [_, first, next] = at::HELD;
        let held = match self.holds {
            0 => 0.,
            cash => first + f32::from(cash - 1) * next,
        };
        width(self.piece) + held + 2. * at::BUTTON[0]
    }
}

/// What a line says after its giver.
#[derive(Debug)]
pub(super) enum To<'a> {
    Receivers(Vec<Receiver<'a>>),
    /// The refused choice, and why nobody there can receive the Cash.
    Nobody(&'a Choice, &'static str),
}

/// A piece that holds Cash.
#[derive(Debug)]
pub(super) struct Line<'a> {
    owner: Faction,
    /// Opaque handle for this holder from the rules authority, for controls and part names.
    holder: &'a str,
    pub space: &'a str,
    pub giver: Piece,
    pub cash: u8,
    /// How many of its Cash markers are selected to move (`1..=cash`).
    pub sending: u8,
    /// Distinct Cash amounts this holder has offered transfers for, ascending.
    pub amounts: Vec<u8>,
    /// How many pieces like it there hold as much. They share its line.
    pub like: usize,
    pub to: To<'a>,
    /// Every offered choice of this holder across all `amounts`.
    #[cfg(test)]
    all: Vec<&'a Choice>,
    /// Maximum horizontal reach after the giver across all `amounts`, so toggling Cash never
    /// shifts whether a space's name stands beside or above its lines.
    max_reach: f32,
}

impl Line<'_> {
    /// "1 of 2", where the line stands for several pieces.
    fn like(&self) -> Option<String> {
        (self.like > 1).then(|| format!("1 of {}", self.like))
    }

    /// What clicking the `n`-th Cash icon (1-indexed) beside the giver sets `sending` to, or
    /// `None` if that icon is fixed (1st icon, single offered amount, or an amount not offered).
    fn cash_toggle(&self, n: u8) -> Option<u8> {
        if n < 2 || self.amounts.len() < 2 {
            return None;
        }
        let target = if n <= self.sending { n - 1 } else { n };
        self.amounts.contains(&target).then_some(target)
    }

    fn giver_width(&self) -> f32 {
        let [_, size, after, between] = at::CASH;
        let cash = f32::from(self.cash);
        let like = self.like().map_or(0., |words| {
            at::LIKE[0] + line_width(Face::Regular, at::LIKE[2], &words)
        });
        width(self.giver) + after + cash * size + (cash - 1.) * between + like
    }

    /// Each receiver with its button's left, from the widest giver's right.
    fn receivers(&self) -> Vec<(&Receiver<'_>, f32)> {
        let To::Receivers(receivers) = &self.to else {
            return vec![];
        };
        place_receivers(receivers)
    }
}

fn place_receivers<'a>(
    receivers: impl IntoIterator<Item = &'a Receiver<'a>>,
) -> Vec<(&'a Receiver<'a>, f32)> {
    let [same, other] = at::RECEIVERS_GAP;
    let mut left = at::ARROW[3];
    let mut before = None;
    let mut placed = vec![];
    for receiver in receivers {
        left += match before {
            None => 0.,
            Some(faction) if faction == receiver.faction => same,
            Some(_) => other,
        };
        placed.push((receiver, left));
        left += receiver.width();
        before = Some(receiver.faction);
    }
    placed
}

/// The pieces that hold Cash of one or more owners, under their heading.
#[derive(Debug)]
pub(super) struct Section<'a> {
    part: &'static str,
    pub heading: String,
    pub lines: Vec<Line<'a>>,
}

/// The transfers as the panel lists them, and where they stand.
#[derive(Debug)]
pub(super) struct Block<'a> {
    pub sections: Vec<Section<'a>>,
    /// The first heading's top.
    top: f32,
    /// The left of the givers whose space's name stands beside them; the others' is the rows'.
    beside: f32,
    /// The spaces whose name stands beside their lines.
    named_beside: Vec<&'a str>,
    /// The width of the widest giver, after which every arrow stands.
    givers: f32,
}

/// The lines of every faction the human plays, in the order drawn, with whose they are.
fn lines<'a>(view: &'a Observation, ui: &Interface) -> Vec<Line<'a>> {
    let mut grouped: Vec<(&'a CashTransferOffer, Vec<&'a Choice>)> = vec![];
    for choice in choice::panel_options(view, ui) {
        let Some(offer) = choice.cash_transfer.as_ref() else {
            continue;
        };
        if let Some((_, group)) = grouped.iter_mut().find(|(head, _)| head.from == offer.from) {
            group.push(choice);
        } else {
            grouped.push((offer, vec![choice]));
        }
    }
    // Pieces stand by space order, then faction, Troops, Police, Underground and Active
    // Guerrillas, then held Cash.
    let order = |at: &CashPlacement| (at.faction.index(), at.kind as u8, at.state as u8);
    let space_index = |id: &str| {
        view.spaces
            .iter()
            .position(|space| space.id == id)
            .unwrap_or(usize::MAX)
    };
    grouped.sort_by_key(|(head, _)| (space_index(&head.from.space), order(&head.from), head.held));
    grouped
        .into_iter()
        .filter_map(|(head, group)| {
            let offered = to(head, &group, ui, &order)?;
            Some(Line {
                owner: head.from.faction,
                holder: &head.holder_id,
                space: &head.space_name,
                giver: Piece::of(&head.from),
                cash: head.held,
                sending: offered.sending,
                amounts: offered.amounts,
                like: head.like,
                to: offered.to,
                #[cfg(test)]
                all: offered.all,
                max_reach: offered.max_reach,
            })
        })
        .collect()
}

/// The resolved transfer offers for one Cash holder on the panel.
struct Offered<'a> {
    sending: u8,
    amounts: Vec<u8>,
    to: To<'a>,
    #[cfg(test)]
    all: Vec<&'a Choice>,
    max_reach: f32,
}

/// What the panel offers for the Cash of `head`, or `None` where it offers nothing for it.
fn to<'a>(
    head: &'a CashTransferOffer,
    choices: &[&'a Choice],
    ui: &Interface,
    order: &impl Fn(&CashPlacement) -> (usize, u8, u8),
) -> Option<Offered<'a>> {
    let mut all_moves: Vec<(u8, (usize, u8, u8), Receiver<'a>)> = choices
        .iter()
        .filter_map(|&choice| {
            let offer = choice.cash_transfer.as_ref()?;
            let CashTransferOutcome::Move { to, holds, amount } = &offer.outcome else {
                return None;
            };
            Some((
                *amount,
                order(to),
                Receiver {
                    choice,
                    piece: Piece::of(to),
                    faction: to.faction,
                    holds: *holds,
                    words: offer.receiver_label()?,
                },
            ))
        })
        .collect();
    if all_moves.is_empty() {
        let why = match head.outcome {
            CashTransferOutcome::OnlyAlike => ONLY_ALIKE,
            CashTransferOutcome::NoOtherPiece => NOBODY,
            CashTransferOutcome::Move { .. } => return None,
        };
        let refused = *choices.first()?;
        let reach = at::REASON[0] + line_width(Face::Regular, at::REASON[2], why);
        return Some(Offered {
            sending: head.held,
            amounts: vec![],
            to: To::Nobody(refused, why),
            #[cfg(test)]
            all: vec![refused],
            max_reach: reach,
        });
    }
    // Order receivers by piece order, bare before holding.
    all_moves.sort_by_key(|(_, ord, r)| (*ord, r.holds));
    let mut amounts: Vec<u8> = all_moves.iter().map(|(amt, ..)| *amt).collect();
    amounts.sort_unstable();
    amounts.dedup();
    let sending = ui
        .choice
        .cash_send
        .get(&head.holder_id)
        .copied()
        .filter(|amt| amounts.contains(amt))
        .unwrap_or_else(|| *amounts.last().expect("non-empty amounts"));
    #[cfg(test)]
    let all: Vec<&'a Choice> = all_moves.iter().map(|(_, _, r)| r.choice).collect();
    let max_reach = amounts
        .iter()
        .map(|&amt| {
            let by_amount = all_moves
                .iter()
                .filter(|(a, ..)| *a == amt)
                .map(|(_, _, r)| r);
            place_receivers(by_amount)
                .last()
                .map_or(0., |(receiver, left)| left + receiver.width())
        })
        .fold(0., f32::max);
    let receivers: Vec<Receiver<'a>> = all_moves
        .into_iter()
        .filter_map(|(amt, _, r)| (amt == sending).then_some(r))
        .collect();
    Some(Offered {
        sending,
        amounts,
        to: To::Receivers(receivers),
        #[cfg(test)]
        all,
        max_reach,
    })
}

/// The transfers of the factions the human plays at `view`, or `None` where they have none.
/// They stand below the option rows, which end at `rows`, or at `first` where the panel has no
/// row (frame units).
pub(super) fn block<'a>(
    view: &'a Observation,
    ui: &Interface,
    rows: Option<f32>,
    first: f32,
) -> Option<Block<'a>> {
    let top = rows.map_or(first, |bottom| bottom + at::BELOW_ROWS);
    let (own, others): (Vec<_>, Vec<_>) = lines(view, ui)
        .into_iter()
        .partition(|line| line.owner == view.owner);
    let click = |lines: &[Line]| {
        let any = |line: &Line| matches!(line.to, To::Receivers(_));
        let some = lines.iter().any(any);
        if some {
            " · CLICK WHO RECEIVES IT"
        } else {
            ""
        }
    };
    let of = |faction: Faction| format!("{}'S CASH", faction.name().to_uppercase());
    let mut sections = vec![];
    let deciding = !own.is_empty();
    if deciding {
        sections.push(Section {
            part: "cash-transfers:deciding",
            heading: of(view.owner) + click(&own),
            lines: own,
        });
    }
    if !others.is_empty() {
        let mut played = Faction::ALL
            .into_iter()
            .filter(|&faction| faction != view.owner && ui.plays(faction));
        let only = played.next().filter(|_| played.next().is_none());
        let whose = match only {
            Some(faction) => of(faction),
            None if ui.plays(view.owner) => "YOUR OTHER FACTIONS' CASH".into(),
            None => "YOUR FACTIONS' CASH".into(),
        };
        let what = match (deciding, only) {
            (false, _) => click(&others),
            (true, Some(_)) => " · IT MAY BE TRANSFERRED AT ANY TIME",
            (true, None) => " · THEY MAY TRANSFER IT AT ANY TIME",
        };
        sections.push(Section {
            part: "cash-transfers:others",
            heading: whose + what,
            lines: others,
        });
    }
    if sections.is_empty() {
        return None;
    }
    let every = || sections.iter().flat_map(|section| &section.lines);
    let givers = every().map(Line::giver_width).fold(0., f32::max);
    // A name stands beside its lines where all of them have the room after the widest such
    // name, and above them elsewhere.
    let [_, size, after] = at::NAME;
    let mut spaces: Vec<(&str, [f32; 2])> = vec![];
    for line in every() {
        let reach = line.max_reach;
        match spaces.iter_mut().find(|(space, _)| *space == line.space) {
            Some((_, [_, most])) => *most = most.max(reach),
            None => {
                let name = line_width(Face::Bold, size, line.space);
                spaces.push((line.space, [name, reach]));
            }
        }
    }
    let fits = |name: f32, reach: f32| name + after + givers + reach <= fig::ROW_W;
    spaces.retain(|(_, [name, reach])| fits(*name, *reach));
    let widest =
        |spaces: &[(&str, [f32; 2])]| spaces.iter().map(|(_, [name, _])| *name).fold(0., f32::max);
    while !spaces
        .iter()
        .all(|(_, [_, reach])| fits(widest(&spaces), *reach))
    {
        let longest = |(_, [name, reach]): &(&str, [f32; 2])| name + reach;
        let most = spaces.iter().map(longest).fold(0., f32::max);
        spaces.retain(|space| longest(space) < most);
    }
    Some(Block {
        top,
        beside: widest(&spaces) + after,
        named_beside: spaces.into_iter().map(|(space, _)| space).collect(),
        givers,
        sections,
    })
}

/// A line with its places: its top, and its giver's left.
struct Placed<'a> {
    line: &'a Line<'a>,
    top: f32,
    left: f32,
}

/// The lines of a [`Section`] with their places: the heading's top, and each space's name with
/// its top.
struct PlacedSection<'a> {
    section: &'a Section<'a>,
    top: f32,
    names: Vec<(&'a str, f32)>,
    lines: Vec<Placed<'a>>,
}

impl Block<'_> {
    fn placed(&self) -> Vec<PlacedSection<'_>> {
        let mut top = self.top;
        let place = |section| {
            let mut placed = PlacedSection {
                section,
                top,
                names: vec![],
                lines: vec![],
            };
            top += at::HEADING;
            for line in &section.lines {
                let beside = self.named_beside.contains(&line.space);
                let [above, height] = at::NAME_ABOVE;
                if placed
                    .names
                    .last()
                    .is_none_or(|(name, _)| *name != line.space)
                {
                    let name = if beside { at::NAME[0] } else { above };
                    placed.names.push((line.space, top + name));
                    top += if beside { 0. } else { height };
                }
                let left = if beside { self.beside } else { 0. };
                placed.lines.push(Placed { line, top, left });
                top += at::LINE + at::LINES_GAP;
            }
            top += at::APART - at::LINES_GAP;
            placed
        };
        self.sections.iter().map(place).collect()
    }

    #[cfg(test)]
    pub(super) fn top(&self) -> f32 {
        self.top
    }

    /// What the plate of the receiver or Cash icon `option` says, and its place: below the
    /// button, or above it on the last line, where the commit or the strip's hint stands beneath.
    fn words(&self, option: &str) -> Option<(String, [f32; 4])> {
        let lines: Vec<Placed> = self
            .placed()
            .into_iter()
            .flat_map(|section| section.lines)
            .collect();
        let last = lines.len().checked_sub(1)?;
        let [_, apart, plate, ..] = at::WORDS;
        let place_plate = |said: String, x: f32, y: f32, height: f32, above: bool| {
            let top = if above {
                y - apart - plate
            } else {
                y + height + apart
            };
            let place = plate_at(&said, x, top);
            (said, place)
        };
        for (at, line) in lines.iter().enumerate() {
            let above = at == last;
            if let Some((to, [x, y, _, height])) = self
                .buttons(line)
                .into_iter()
                .find(|(to, _)| to.choice.action() == option)
            {
                return Some(place_plate(format!("to {}", to.words), x, y, height, above));
            }
            for (n, target, [x, _, _, _]) in Self::cash_buttons(line) {
                if format!("{}-cash:{n}", line.line.holder) == option {
                    let said = if target < line.line.sending {
                        format!("leave behind · send {target} of {}", line.line.cash)
                    } else if target == line.line.cash {
                        format!("send all {}", line.line.cash)
                    } else {
                        format!("send {target} of {}", line.line.cash)
                    };
                    return Some(place_plate(said, x, line.top, at::LINE, above));
                }
            }
        }
        None
    }

    /// The bottom of the last line.
    pub(super) fn bottom(&self) -> f32 {
        let placed = self.placed();
        let last = placed.last().and_then(|section| section.lines.last());
        last.map_or(self.top, |line| line.top + at::LINE)
    }

    /// The choices that the lines pin at their currently selected amounts, in the order drawn.
    pub(super) fn choices(&self) -> Vec<&Choice> {
        let lines = self.sections.iter().flat_map(|section| &section.lines);
        lines
            .flat_map(|line| match &line.to {
                To::Receivers(receivers) => receivers.iter().map(|to| to.choice).collect(),
                To::Nobody(refused, _) => vec![*refused],
            })
            .collect()
    }

    /// Every offered Cash transfer choice reachable through this block across all amounts.
    #[cfg(test)]
    pub(super) fn all_choices(&self) -> Vec<&Choice> {
        self.sections
            .iter()
            .flat_map(|section| &section.lines)
            .flat_map(|line| line.all.iter().copied())
            .collect()
    }

    /// The interactive Cash icon controls on `placed`: `(icon_n, target_amount, place)`.
    fn cash_buttons(placed: &Placed) -> Vec<(u8, u8, [f32; 4])> {
        let [below, size, after, between] = at::CASH;
        let mut left = placed.left + width(placed.line.giver) + after;
        let mut buttons = vec![];
        for n in 1..=placed.line.cash {
            if let Some(target) = placed.line.cash_toggle(n) {
                buttons.push((
                    n,
                    target,
                    [fig::ROW_X + left, placed.top + below, size, size],
                ));
            }
            left += size + between;
        }
        buttons
    }

    /// The block's stops for Tab, in the order drawn: each line's Cash amount controls, then its
    /// receiver buttons (or refused line).
    pub(super) fn focusable(&self) -> Vec<(String, Action)> {
        let mut stops = vec![];
        for section in self.placed() {
            for line in &section.lines {
                for (n, target, _) in Self::cash_buttons(line) {
                    stops.push((
                        format!("option:{}-cash:{n}", line.line.holder),
                        Action::CashAmount(line.line.holder.to_owned(), target),
                    ));
                }
                match &line.line.to {
                    To::Receivers(receivers) => {
                        for to in receivers {
                            let action = to.choice.action();
                            stops.push((format!("option:{action}"), Action::Pin(action.into())));
                        }
                    }
                    To::Nobody(refused, _) => {
                        let action = refused.action();
                        stops.push((format!("option:{action}"), Action::Pin(action.into())));
                    }
                }
            }
        }
        stops
    }

    /// Each receiver with its button's place.
    fn buttons<'a>(&self, placed: &Placed<'a>) -> Vec<(&'a Receiver<'a>, [f32; 4])> {
        let from = fig::ROW_X + placed.left + self.givers;
        let receivers = placed.line.receivers().into_iter();
        receivers
            .map(|(to, left)| (to, [from + left, placed.top, to.width(), at::LINE]))
            .collect()
    }

    /// The place of a line whose Cash nobody can receive, with room for the bar of its outline
    /// before the giver.
    fn refused_line(placed: &Placed) -> [f32; 4] {
        let left = placed.left - at::OUTLINE;
        let width = fig::ROW_W - left;
        [fig::ROW_X + left, placed.top, width, at::LINE]
    }

    /// The lines wider than the panel's column.
    #[cfg(test)]
    pub(super) fn too_wide(&self) -> Vec<String> {
        let mut wide = vec![];
        for placed in self.placed() {
            let size = (Face::Bold, fig::CAPS_SIZE);
            let heading = &placed.section.heading;
            let spaced = heading.chars().count() as f32 * fig::CAPS_SPACING;
            let across = line_width(size.0, size.1, heading) + spaced;
            if across > fig::ROW_W {
                wide.push(format!("{heading} measures {across:.1}"));
            }
            for placed in &placed.lines {
                let right = placed.left + self.givers + placed.line.max_reach;
                if right > fig::ROW_W {
                    wide.push(format!("{:?} ends at {right:.1}", placed.line));
                }
            }
        }
        wide
    }
}

/// Sets how many Cash markers `holder` transfers, updating a pinned or focused transfer of
/// `holder` to keep the same receiving piece at the new amount if offered (else clearing it),
/// and keeping keyboard focus on a live Cash control of `holder` if the focused icon disappeared.
pub(super) fn choose_amount(view: &Observation, ui: &mut Interface, holder: &str, amount: u8) {
    let focused_cash_control = ui.choice.focus.as_deref().is_some_and(|focused| {
        block(view, ui, None, 0.).is_some_and(|prev| {
            prev.focusable().into_iter().any(|(name, action)| {
                name == focused && matches!(action, Action::CashAmount(h, _) if h == holder)
            })
        })
    });
    ui.choice.cash_send.insert(holder.to_owned(), amount);
    let receiver_of = |action: &str| -> Option<&CashPlacement> {
        let offer = view
            .choices
            .iter()
            .find(|c| c.action() == action)?
            .cash_transfer
            .as_ref()?;
        if offer.holder_id != holder {
            return None;
        }
        match &offer.outcome {
            CashTransferOutcome::Move { to, .. } => Some(to),
            CashTransferOutcome::NoOtherPiece | CashTransferOutcome::OnlyAlike => None,
        }
    };
    let next_block = block(view, ui, None, 0.);
    let remap_receiver = |to: &CashPlacement| -> Option<String> {
        next_block
            .as_ref()?
            .choices()
            .into_iter()
            .find_map(|choice| {
                let offer = choice.cash_transfer.as_ref()?;
                match &offer.outcome {
                    CashTransferOutcome::Move { to: next_to, .. }
                        if offer.holder_id == holder && next_to == to =>
                    {
                        Some(choice.action().to_owned())
                    }
                    _ => None,
                }
            })
    };
    if let Some(to) = ui.choice.pinned.as_deref().and_then(receiver_of) {
        ui.choice.pinned = remap_receiver(to);
    }
    if let Some(focused) = ui.choice.focus.as_deref() {
        if let Some(to) = focused.strip_prefix("option:").and_then(receiver_of) {
            ui.choice.focus = remap_receiver(to).map(|act| format!("option:{act}"));
        } else if focused_cash_control && let Some(next) = next_block.as_ref() {
            let stops = next.focusable();
            if stops.iter().all(|(name, _)| name != focused) {
                ui.choice.focus = stops
                    .into_iter()
                    .find(|(_, action)| matches!(action, Action::CashAmount(h, _) if h == holder))
                    .map(|(name, _)| name);
            }
        }
    }
    ui.dirty = true;
}

/// Draws the block.
pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    block: &Block,
    ui: &Interface,
    s: f32,
    o: Vec2,
) {
    let words = |commands: &mut Commands, content: &str, at, kind, part: String| {
        planned::words(commands, art, content, at, kind, part, s, o)
    };
    let [piece_top, height] = at::PIECE;
    for placed in block.placed() {
        let section = placed.section;
        let label = words(
            commands,
            &section.heading,
            [0., placed.top, fig::CAPS_SIZE],
            (Face::Bold, QUIET),
            section.part.into(),
        );
        commands
            .entity(label)
            .insert(bevy::text::LetterSpacing::Px(rs(fig::CAPS_SPACING) * s));
        for (name, top) in &placed.names {
            let part = format!("{}:{name}", section.part);
            let place = [0., *top, at::NAME[1]];
            words(commands, name, place, (Face::Bold, INK), part);
        }
        for line in &placed.lines {
            let Line { giver, .. } = *line.line;
            let part = format!("option:{}", line.line.holder);
            let x = fig::ROW_X + line.left;
            let place = [x, line.top + piece_top, width(giver), height];
            giver.draw(commands, art, place, format!("{part}-piece"), s, o);
            let [below, size, after, between] = at::CASH;
            let mut left = line.left + width(giver) + after;
            for n in 1..=line.line.cash {
                let icon_pos = [fig::ROW_X + left, line.top + below];
                let left_behind = n > line.line.sending;
                let icon_part = if let Some(target) = line.line.cash_toggle(n) {
                    let control_part = format!("{part}-cash:{n}");
                    planned::area(
                        commands,
                        [icon_pos[0], icon_pos[1], size, size],
                        &control_part,
                        Action::CashAmount(line.line.holder.to_owned(), target),
                        s,
                        o,
                    );
                    format!("{control_part}-icon")
                } else {
                    format!("{part}-cash:{n}")
                };
                let icon = cash(commands, art, n, icon_pos, 5, icon_part, s, o);
                if left_behind {
                    commands
                        .entity(icon)
                        .entry::<ImageNode>()
                        .and_modify(|mut image| {
                            image.color = Color::WHITE.with_alpha(at::LEFT_BEHIND);
                        });
                }
                left += size + between;
            }
            let quiet = (Face::Regular, QUIET);
            if let Some(like) = line.line.like() {
                let [after, below, size] = at::LIKE;
                let place = [left - between + after, line.top + below, size];
                words(commands, &like, place, quiet, format!("{part}-like"));
            }
            let from = line.left + block.givers;
            if let To::Nobody(refused, why) = &line.line.to {
                let [left, below, size] = at::REASON;
                let place = [from + left, line.top + below, size];
                words(commands, why, place, quiet, format!("{part}-label"));
                let pin = Action::Pin(refused.action().into());
                planned::area(commands, Block::refused_line(line), &part, pin, s, o);
                continue;
            }
            let [left, below, size, _] = at::ARROW;
            let place = [from + left, line.top + below, size];
            words(commands, "→", place, quiet, format!("{part}-arrow"));
            for (to, place) in block.buttons(line) {
                let action = to.choice.action();
                let part = format!("option:{action}");
                let button =
                    planned::area(commands, place, &part, Action::Pin(action.into()), s, o);
                let pinned = ui.choice.pinned.as_deref() == Some(action);
                self::button(commands, button, pinned, s);
                let side = at::BUTTON[0];
                let [x, y, ..] = place;
                let [below, first, next] = at::HELD;
                let right = x + side + width(to.piece) + first;
                for n in 1..=to.holds {
                    let left = right - at::CASH[1] + f32::from(n - 1) * next;
                    let part = format!("{part}-cash:{n}");
                    cash(commands, art, n, [left, y + below], 4, part, s, o);
                }
                let place = [x + side, y + piece_top, width(to.piece), height];
                to.piece
                    .draw(commands, art, place, format!("{part}-piece"), s, o);
            }
        }
    }
}

/// Draws the `n`-th Cash marker of a piece at its left and top (frame units). The first one
/// stands over the next ones.
#[allow(clippy::too_many_arguments)] // The marker, its place and the shared layout.
pub(super) fn cash(
    commands: &mut Commands,
    art: &Art,
    n: u8,
    [x, y]: [f32; 2],
    layer: i32,
    part: String,
    s: f32,
    o: Vec2,
) -> Entity {
    let place = rect(x, y, CASH, CASH);
    let icon = picture(commands, art, "atlas-top-cash.png", place, s, o, layer);
    commands
        .entity(icon)
        .insert((Part(part), ZIndex(-i32::from(n))));
    icon
}

/// Gives the `area` of a piece the look of a button: a paper plate, or ink while it is `pinned`.
pub(super) fn button(commands: &mut Commands, area: Entity, pinned: bool, s: f32) {
    let fill = if pinned { INK } else { PAPER };
    commands.entity(area).insert(BackgroundColor(fill));
    ring(commands, area, if pinned { INK } else { RULE }, s);
}

/// Rules the `area` of a piece round with a button's line, in `ink`.
pub(super) fn ring(commands: &mut Commands, area: Entity, ink: Color, s: f32) {
    let [_, border, corner] = at::BUTTON;
    commands
        .entity(area)
        .insert(BorderColor::all(ink))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.border = UiRect::all(px(rs(border) * s));
            node.border_radius = BorderRadius::all(px(rs(corner) * s));
        });
}

/// The place of the plate with the words `said` of a control whose left is `x`: from the control's
/// left, moved within the rows, and its top at `top` (frame units). Words wider than the rows begin
/// at their left.
pub(super) fn plate_at(said: &str, x: f32, top: f32) -> [f32; 4] {
    let [back, _, height, inset, _, size] = at::WORDS;
    let wide = line_width(Face::Regular, size, said) + 2. * inset;
    let left = (x - back).min(fig::ROW_X + fig::ROW_W - wide);
    let left = left.max(fig::ROW_X);
    [left, top, wide, height]
}

/// Draws the plate beside a hovered or focused receiver button or Cash amount control
/// ([`Block::words`]), unless `option` is `pinned` (then the button is inked and the commit names
/// the piece). Marks the line where `option` is the refusal of a holder whose Cash nobody can
/// receive. Returns what it drew.
#[allow(clippy::too_many_arguments)] // The block, its option and the shared layout.
pub(super) fn say(
    commands: &mut Commands,
    art: &Art,
    block: &Block,
    option: &str,
    pinned: bool,
    s: f32,
    o: Vec2,
) -> Option<Entity> {
    let lines: Vec<Placed> = block
        .placed()
        .into_iter()
        .flat_map(|section| section.lines)
        .collect();
    let refused = |line: &&Placed| matches!(&line.line.to, To::Nobody(choice, _) if choice.action() == option);
    if let Some(line) = lines.iter().find(refused) {
        return Some(planned::outline(commands, Block::refused_line(line), s, o));
    }
    if pinned {
        return None;
    }
    let (said, place) = block.words(option)?;
    let part = Part("cash-transfer-words".into());
    Some(plate(commands, art, &said, place, part, s, o))
}

/// Draws the plate with the words `said` at its place ([`plate_at`]).
pub(super) fn plate(
    commands: &mut Commands,
    art: &Art,
    said: &str,
    place: [f32; 4],
    part: Part,
    s: f32,
    o: Vec2,
) -> Entity {
    let [x, y, w, h] = place;
    let [x, y, w, h] = rect(x, y, w, h);
    let [_, _, _, inset, down, size] = at::WORDS;
    let label = words_in_plate(art, said, [inset, down, size], part, s);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + x * s),
                top: px(o.y + y * s),
                width: px(w * s),
                height: px(h * s),
                border_radius: BorderRadius::all(px(rs(CORNER) * s)),
                ..default()
            },
            BackgroundColor(INK),
            GlobalZIndex(7),
            Pickable::IGNORE,
            children![label],
        ))
        .id()
}

/// The words of a hovered or focused control, inside their plate.
fn words_in_plate(
    art: &Art,
    said: &str,
    [left, top, size]: [f32; 3],
    part: Part,
    s: f32,
) -> impl Bundle {
    (
        Text::new(said),
        TextLayout::no_wrap(),
        TextFont {
            font: art.font.clone().into(),
            font_size: FontSize::Px(rs(size) * s),
            ..default()
        },
        TextColor(PAPER),
        Node {
            position_type: PositionType::Absolute,
            left: px(rs(left) * s),
            top: px(rs(top) * s),
            ..default()
        },
        part,
        Pickable::IGNORE,
    )
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::faction_seats::SeatState;
    use crate::{CashHolder, Group, Kind, Start, State};
    use Faction::{Directorio, Government, M26, Syndicate};

    pub(in crate::tabletop) type Kept = (Faction, Kind, State);
    pub(in crate::tabletop) const T: Kept = (Government, Kind::Troops, State::Ordinary);
    pub(in crate::tabletop) const P: Kept = (Government, Kind::Police, State::Ordinary);
    pub(in crate::tabletop) const M: Kept = (M26, Kind::Guerrilla, State::Underground);
    pub(in crate::tabletop) const D: Kept = (Directorio, Kind::Guerrilla, State::Underground);
    pub(in crate::tabletop) const S: Kept = (Syndicate, Kind::Guerrilla, State::Underground);
    pub(in crate::tabletop) const MA: Kept = (M26, Kind::Guerrilla, State::Active);
    pub(in crate::tabletop) const DA: Kept = (Directorio, Kind::Guerrilla, State::Active);
    pub(in crate::tabletop) const SA: Kept = (Syndicate, Kind::Guerrilla, State::Active);
    /// Every kind and face of the pieces that can hold Cash.
    pub(in crate::tabletop) const EVERY: [Kept; 8] = [T, P, M, MA, D, DA, S, SA];

    /// A space, its Guerrillas and cubes, and the Cash that some of them hold.
    pub(in crate::tabletop) type Place<'a> = (&'a str, &'a [Kept], &'a [(Kept, u8)]);
    pub(in crate::tabletop) type Board<'a> = &'a [Place<'a>];

    /// `card` dealt on the standard set-up, with the Guerrillas and cubes of the spaces of
    /// `board` replaced, and one of each group but Syndicate's Guerrillas in the other spaces, so
    /// that the game has enough.
    pub(in crate::tabletop) fn start(card: u8, board: Board) -> Start {
        let mut start = Start {
            current_card: card,
            draw_deck: vec![45],
            resources: [40; 4],
            ..Start::standard(1)
        };
        for space in &mut start.spaces {
            let Some((_, pieces, held)) = board.iter().find(|(id, ..)| *id == space.id) else {
                space.pieces.retain(|group| group.piece() != S);
                space.pieces.iter_mut().for_each(|group| group.count = 1);
                continue;
            };
            let stays = |group: &Group| matches!(group.kind, Kind::Base | Kind::Casino);
            space.pieces.retain(stays);
            for &(faction, kind, state) in *pieces {
                let same = |group: &&mut Group| group.piece() == (faction, kind, state);
                if let Some(group) = space.pieces.iter_mut().find(same) {
                    group.count += 1;
                } else {
                    space.pieces.push(Group {
                        faction,
                        kind,
                        state,
                        count: 1,
                    });
                }
            }
            for &((faction, kind, state), cash) in *held {
                space.cash.push(CashHolder {
                    faction,
                    kind,
                    state,
                    cash,
                });
            }
        }
        start
    }

    fn at(card: u8, board: Board, steps: &[&str]) -> Observation {
        submitted(start(card, board).game().unwrap(), steps).observe()
    }

    /// The seats with an agent playing each of `agents`, and the human the others.
    pub(in crate::tabletop) fn seated(agents: &[Faction]) -> Interface {
        let mut ui = Interface::default();
        for faction in agents {
            ui.seats[faction.index()] = SeatState::Thinking;
        }
        ui
    }

    /// The four holders of the design's sheets 2 and 3, one in each of 4 spaces.
    const FOUR: Board = &[
        ("havana", &[T, P, M, D, S], &[(P, 1)]),
        ("camaguey-province", &[T, P, M, D, SA], &[(SA, 1)]),
        ("santiago", &[T, P, M, D, S], &[(D, 1)]),
        ("ec-oriente-sierra", &[T, P, M, D, S], &[(M, 1)]),
    ];
    /// The design's sheet 4: 4 holders beside every other kind and face, 40 transfers.
    const FULLEST: Board = &[(
        "havana",
        &[T, T, P, P, M, MA, D, D, DA, S, S, SA],
        &[(T, 1), (P, 1), (D, 1), (S, 1)],
    )];

    /// Every kind and face, and the kinds of the two holders of a space.
    pub(in crate::tabletop) const BESIDE_CUBES: [Kept; 10] = [T, P, M, MA, D, DA, S, SA, T, P];
    const BESIDE_BOTH: [Kept; 10] = [T, P, M, MA, D, DA, S, SA, T, D];
    const BESIDE_S: [Kept; 10] = [T, P, M, MA, D, DA, S, SA, T, S];
    const BESIDE_M: [Kept; 10] = [T, P, M, MA, D, DA, S, SA, T, M];
    /// The tallest lines there can be, two owners' and one owner's: two holders in each of two
    /// Economic Centers, whose names have no room beside them.
    pub(in crate::tabletop) const TALLEST: [Board; 2] = [
        &[
            ("ec-pinar-la-habana", &BESIDE_BOTH, &[(T, 1), (D, 1)]),
            ("ec-oriente-sierra", &BESIDE_BOTH, &[(T, 1), (D, 1)]),
        ],
        &[
            ("ec-pinar-la-habana", &BESIDE_CUBES, &[(T, 1), (P, 1)]),
            ("ec-oriente-sierra", &BESIDE_CUBES, &[(T, 1), (P, 1)]),
        ],
    ];

    /// The same with Cash of Syndicate's and of 26July's, which has a heading of its own while
    /// that faction decides.
    pub(in crate::tabletop) const TALLEST_OF_OTHERS: [Board; 2] = [
        &[
            ("ec-pinar-la-habana", &BESIDE_S, &[(T, 1), (S, 1)]),
            ("ec-oriente-sierra", &BESIDE_S, &[(T, 1), (S, 1)]),
        ],
        &[
            ("ec-pinar-la-habana", &BESIDE_M, &[(T, 1), (M, 1)]),
            ("ec-oriente-sierra", &BESIDE_M, &[(T, 1), (M, 1)]),
        ],
    ];

    /// The headings, and the spaces of the lines below each.
    fn sections(view: &Observation, ui: &Interface) -> Vec<(String, Vec<String>)> {
        let block = choice::transfers(view, ui);
        let sections = block.into_iter().flat_map(|block| block.sections);
        sections
            .map(|section| {
                let spaces = section.lines.iter().map(|line| line.space.to_owned());
                (section.heading, spaces.collect())
            })
            .collect()
    }

    /// Only an owner may transfer Cash (R 4.5.2), so the panel lists that of the factions the
    /// human plays, and its headings say whose it is.
    #[test]
    fn each_heading_says_whose_cash_stands_below_it() {
        let view = at(7, FOUR, &[]);
        assert_eq!(view.owner, Government);
        let [havana, camaguey, santiago, center] = [
            "Havana",
            "Camagüey Province",
            "Santiago de Cuba",
            "Oriente–Sierra Maestra EC",
        ];
        for (agents, expected) in [
            (
                &[][..],
                &[
                    ("GOVERNMENT'S CASH · CLICK WHO RECEIVES IT", &[havana][..]),
                    (
                        "YOUR OTHER FACTIONS' CASH · THEY MAY TRANSFER IT AT ANY TIME",
                        &[camaguey, center, santiago],
                    ),
                ][..],
            ),
            (
                &[Government],
                &[(
                    "YOUR FACTIONS' CASH · CLICK WHO RECEIVES IT",
                    &[camaguey, center, santiago],
                )],
            ),
            (
                &[M26, Directorio],
                &[
                    ("GOVERNMENT'S CASH · CLICK WHO RECEIVES IT", &[havana]),
                    (
                        "SYNDICATE'S CASH · IT MAY BE TRANSFERRED AT ANY TIME",
                        &[camaguey],
                    ),
                ],
            ),
            (
                &[Government, M26, Directorio],
                &[("SYNDICATE'S CASH · CLICK WHO RECEIVES IT", &[camaguey])],
            ),
            (
                &[M26, Directorio, Syndicate],
                &[("GOVERNMENT'S CASH · CLICK WHO RECEIVES IT", &[havana])],
            ),
            (&[Government, M26, Directorio, Syndicate], &[]),
        ] {
            let listed = sections(&view, &seated(agents));
            let mut listed: Vec<(&str, Vec<&str>)> = listed
                .iter()
                .map(|(heading, spaces)| (&**heading, spaces.iter().map(String::as_str).collect()))
                .collect();
            for (_, spaces) in &mut listed {
                spaces.sort_unstable();
            }
            let expected: Vec<(&str, Vec<&str>)> = expected
                .iter()
                .map(|(heading, spaces)| (*heading, spaces.to_vec()))
                .collect();
            assert_eq!(listed, expected, "agents play {agents:?}");
        }
        // Without Cash of its own, the deciding faction has no heading.
        let others = at(7, &FOUR[1..], &[]);
        let headings: Vec<String> = sections(&others, &Interface::default())
            .into_iter()
            .map(|(heading, _)| heading)
            .collect();
        assert_eq!(
            headings,
            ["YOUR OTHER FACTIONS' CASH · CLICK WHO RECEIVES IT"]
        );
    }

    /// A line as it reads: "Police 1 → Troops, Police+2".
    fn read(line: &Line) -> String {
        let to = match &line.to {
            To::Nobody(_, why) => (*why).to_owned(),
            To::Receivers(receivers) => {
                let named = receivers.iter().map(|to| match to.holds {
                    0 => format!("{:?}", to.piece),
                    cash => format!("{:?}+{cash}", to.piece),
                });
                named.collect::<Vec<_>>().join(", ")
            }
        };
        let like = line
            .like()
            .map_or(String::new(), |like| format!(" ({like})"));
        format!("{:?} {}{like} → {to}", line.giver, line.cash)
    }

    fn lines_of(board: Board) -> Vec<String> {
        lines(&at(7, board, &[]), &Interface::default())
            .iter()
            .map(read)
            .collect()
    }

    /// Each holder with its Cash and its receivers by faction, bare before holding (#824's
    /// transfers, each position once).
    #[test]
    fn a_line_draws_the_giver_its_cash_and_who_may_receive_it() {
        // The pieces stand in the space in another order.
        assert_eq!(
            lines_of(&[("havana", &[D, P, P, P, T], &[(P, 2), (P, 1)])]),
            [
                "Police 1 → Troops, Underground(Directorio)",
                "Police 2 → Troops, Police+1, Underground(Directorio)",
            ]
        );
        assert_eq!(
            lines_of(&[("havana", &[SA, T, P, P, M], &[(P, 1), (P, 1)])]),
            ["Police 1 (1 of 2) → Troops, Police+1, Underground(M26), Active(Syndicate)"]
        );
        assert_eq!(
            lines_of(&[
                ("havana", &[P], &[(P, 1)]),
                ("santiago", &[S, S, S], &[(S, 1)]),
                ("camaguey-city", &[S, S, S], &[(S, 2)]),
            ]),
            [
                "Police 1 → no other Guerrilla or cube is there",
                // Splitting 1 of 2 onto a bare Syndicate Guerrilla leaves a new position [1, 1].
                "Underground(Syndicate) 2 → Underground(Syndicate)",
                "Underground(Syndicate) 1 → only pieces like it are there",
            ]
        );
        // Whichever of the two gives, one of them holds 3, so the first offers it for both;
        // the 2-holder can also split 1 onto the 1-holder, which is unchanged ([1, 2] == [2, 1]).
        assert_eq!(
            lines_of(&[("havana", &[P, P], &[(P, 1), (P, 2)])]),
            ["Police 1 → Police+2"]
        );
    }

    /// #801: clicking a Cash icon beside a multi-Cash giver leaves that Cash (and any after it)
    /// behind, updates the offered receivers and any pinned receiver, and clicking a dimmed icon
    /// brings it back; single-amount splits and non-contiguous amounts ([1, 3]) work cleanly too.
    #[test]
    fn cash_icons_select_how_much_cash_transfers() {
        // 1. 2 Cash on Police beside Troops + Directorio: default sends all 2; clicking Cash 2
        // leaves 1 behind (sending 1 of 2), updating a pinned receiver to `:amount:1`, and
        // clicking dimmed Cash 2 brings it back.
        let view = at(7, &[("havana", &[P, P, T, D], &[(P, 2)])], &[]);
        let mut ui = Interface::default();
        let holder = "cash-transfer:havana:government:police:1";
        let block = choice::transfers(&view, &ui).unwrap();
        let line = &block.sections[0].lines[0];
        assert_eq!(
            (line.cash, line.sending, line.amounts.as_slice()),
            (2, 2, &[1, 2][..])
        );
        assert_eq!(line.cash_toggle(1), None);
        assert_eq!(line.cash_toggle(2), Some(1));
        let full_to_dr = format!("{holder}:to:directorio:underground");
        let half_to_dr = format!("{holder}:to:directorio:underground:amount:1");
        assert!(block.choices().iter().any(|c| c.action() == full_to_dr));
        assert!(block.choices().iter().all(|c| c.action() != half_to_dr));

        // Pin and focus Directorio at 2 Cash, then click Cash 2 -> sending 1, both pin and
        // focus move to `:amount:1`, and bare Police also appears as a receiver (splitting 2 into
        // 1 + 1).
        ui.choice.pinned = Some(full_to_dr.clone());
        ui.choice.focus = Some(format!("option:{full_to_dr}"));
        choose_amount(&view, &mut ui, holder, 1);
        assert_eq!(ui.choice.pinned.as_deref(), Some(half_to_dr.as_str()));
        assert_eq!(
            ui.choice.focus.as_deref(),
            Some(format!("option:{half_to_dr}").as_str())
        );
        let block = choice::transfers(&view, &ui).unwrap();
        let line = &block.sections[0].lines[0];
        assert_eq!((line.sending, line.cash_toggle(2)), (1, Some(2)));
        assert!(block.choices().iter().any(|c| c.action() == half_to_dr));
        assert!(
            block
                .choices()
                .iter()
                .any(|c| c.action() == format!("{holder}:to:government:police:amount:1"))
        );

        // Pin and focus bare Police (only valid at amount 1), then bring Cash 2 back -> both
        // pin and focus clear cleanly.
        let half_to_police = format!("{holder}:to:government:police:amount:1");
        ui.choice.pinned = Some(half_to_police.clone());
        ui.choice.focus = Some(format!("option:{half_to_police}"));
        choose_amount(&view, &mut ui, holder, 2);
        assert_eq!(ui.choice.pinned, None);
        assert_eq!(ui.choice.focus, None);

        // 2. Single-amount partial split: 2 Police alone with 2 Cash on one -> only amount 1 is
        // offered, so sending defaults to 1 (icon 2 left behind) with zero toggles.
        let split_only = at(7, &[("havana", &[P, P], &[(P, 2)])], &[]);
        let block = choice::transfers(&split_only, &Interface::default()).unwrap();
        let line = &block.sections[0].lines[0];
        assert_eq!(
            (line.cash, line.sending, line.amounts.as_slice()),
            (2, 1, &[1][..])
        );
        assert_eq!(line.cash_toggle(2), None);

        // 3. Non-contiguous amounts [1, 3]: 2 Police alone holding 3 and 1 -> moving 2 is
        // unchanged ([1, 3] == [3, 1]), so amounts are [1, 3]; icon 2 switches 3 -> 1 and
        // icon 3 switches 1 -> 3, with hover plates staying inside the panel.
        let gap = at(7, &[("havana", &[P, P], &[(P, 3), (P, 1)])], &[]);
        let mut ui = Interface::default();
        let block = choice::transfers(&gap, &ui).unwrap();
        let line = &block.sections[0].lines[0];
        assert_eq!(
            (line.cash, line.sending, line.amounts.as_slice()),
            (3, 3, &[1, 3][..])
        );
        assert_eq!((line.cash_toggle(2), line.cash_toggle(3)), (Some(1), None));
        let (said, [left, top, wide, high]) = block.words(&format!("{holder}-cash:2")).unwrap();
        assert_eq!(said, "leave behind · send 1 of 3");
        assert!(top + high <= block.bottom());
        assert!(left >= fig::ROW_X && left + wide <= fig::ROW_X + fig::ROW_W + 0.1);
        ui.choice.focus = Some(format!("option:{holder}-cash:2"));
        choose_amount(&gap, &mut ui, holder, 1);
        assert_eq!(
            ui.choice.focus.as_deref(),
            Some(format!("option:{holder}-cash:3").as_str())
        );
        let block = choice::transfers(&gap, &ui).unwrap();
        let line = &block.sections[0].lines[0];
        assert_eq!(
            (line.sending, line.cash_toggle(2), line.cash_toggle(3)),
            (1, None, Some(3))
        );
        let (said, _) = block.words(&format!("{holder}-cash:3")).unwrap();
        assert_eq!(said, "send all 3");
    }

    /// The panel ends where the accepted drawing's sheets end, in reference px.
    #[test]
    fn the_panel_ends_where_the_design_draws_it() {
        let one: Board = &[("havana", &[T, P, D, S], &[(S, 1)])];
        let others = &[Government, M26, Directorio][..];
        for (sheet, board, agents, drawn) in [
            (1, one, others, 956.1),
            (2, FOUR, &[], 1016.7),
            (3, FOUR, &[Government], 1019.8),
            (4, FULLEST, &[], 1016.7),
        ] {
            let ends = choice::panel_extents(&at(7, board, &[]), &seated(agents)).bottom;
            assert!(
                (ends - drawn).abs() < 1.,
                "sheet {sheet}: {ends} for {drawn}"
            );
        }
    }

    /// The plate that names a receiver stays in the lines' own width and room: it covers neither
    /// the commit nor the strip's hint, which stand below the last line.
    #[test]
    fn the_plate_that_names_a_receiver_stays_above_what_stands_below_the_lines() {
        let one: Board = &[("havana", &[T, P, D, S], &[(S, 1)])];
        for board in [one, FOUR, FULLEST] {
            let view = at(7, board, &[]);
            let block = choice::transfers(&view, &seated(&[])).unwrap();
            for option in block.choices() {
                let (said, [left, top, wide, high]) = block.words(option.action()).unwrap();
                assert!(
                    top + high <= block.bottom(),
                    "{said}: {top} and {high} high"
                );
                assert!(
                    left >= fig::ROW_X && left + wide <= fig::ROW_X + fig::ROW_W + 0.1,
                    "{said}: {left} and {wide} wide"
                );
            }
        }
    }

    /// The spaces with the longest names, in which a name is least likely to stand beside its
    /// lines.
    pub(in crate::tabletop) const LONG: [&str; 4] = [
        "ec-pinar-la-habana",
        "ec-oriente-sierra",
        "camaguey-province",
        "santiago",
    ];

    /// Every way to hold the 4 Cash in up to 4 spaces, as the amounts in each space.
    pub(in crate::tabletop) fn shares() -> Vec<Vec<Vec<u8>>> {
        fn amounts(left: u8, most: u8) -> Vec<Vec<u8>> {
            let mut all = vec![vec![]];
            for first in 1..=left.min(most) {
                for mut rest in amounts(left - first, first) {
                    rest.insert(0, first);
                    all.push(rest);
                }
            }
            all
        }
        let mut found: Vec<Vec<Vec<u8>>> = vec![vec![]];
        let mut all = vec![];
        for _ in 0..4 {
            let mut next = vec![];
            for spaces in &found {
                let used: u8 = spaces.iter().flatten().sum();
                for held in amounts(4 - used, 4 - used) {
                    if !held.is_empty() {
                        next.push([spaces.clone(), vec![held]].concat());
                    }
                }
            }
            all.extend(next.clone());
            found = next;
        }
        all.retain(|spaces| spaces.iter().flatten().sum::<u8>() == 4);
        all
    }

    /// How tall the transfers stand below the last row, in reference px, or 0 without any.
    fn height(view: &Observation, ui: &Interface) -> f32 {
        let Some(block) = block(view, ui, Some(0.), 0.) else {
            return 0.;
        };
        assert_eq!(block.too_wide(), [""; 0]);
        rs(block.bottom())
    }

    /// Who decides for each of [`TALLEST`]: a person who plays every faction, and an agent. An
    /// agent lists none of its own Cash, so all 4 can stand in its panel only while a faction
    /// without any decides.
    const DECIDERS: [(&[&str], &[Faction]); 2] =
        [(&[], &[]), (&["government:pass"], &[Directorio])];

    /// Every share of the Cash held by every kind in turn, in the spaces with the longest names,
    /// beside a piece of every kind and face (Syndicate's 6 Guerrillas in the first two), fits
    /// the panel and stands no taller than [`TALLEST`]. Those are as tall as the design's
    /// calculation: 227.4 px with a person deciding and 178.5 with an agent.
    #[test]
    fn no_transfers_stand_taller_than_the_design_allows() {
        let heights = |board: Board| {
            DECIDERS.map(|(steps, agents)| height(&at(7, board, steps), &seated(agents)))
        };
        let most = [heights(TALLEST[0])[0], heights(TALLEST[1])[1]];
        for (most, drawn) in most.iter().zip([227.4, 178.5]) {
            assert!((most - drawn).abs() < 1.5, "{most} for {drawn}");
        }
        let passes = ["government:pass", "directorio:pass", "syndicate:pass"];
        for (board, passed) in TALLEST_OF_OTHERS.into_iter().zip([2, 3]) {
            let height = height(&at(7, board, &passes[..passed]), &seated(&[]));
            assert!((height - 227.4).abs() < 1.5, "{height} for {board:?}");
        }
        for share in shares() {
            for givers in [[T, P, T, P], [T, P, D, S], [P, D, P, D], [M, MA, D, S]] {
                let mut kinds = givers.iter().cycle();
                let spaces = LONG.into_iter().zip(&share).enumerate();
                let board: Vec<_> = spaces
                    .map(|(n, (space, held))| {
                        let held = held.iter().map(|cash| (*kinds.next().unwrap(), *cash));
                        let held: Vec<(Kept, u8)> = held.collect();
                        let holders = held.iter().map(|(kept, _)| *kept);
                        let beside = EVERY
                            .into_iter()
                            .filter(|kept| n < 2 || kept.0 != Syndicate);
                        (space, beside.chain(holders).collect::<Vec<_>>(), held)
                    })
                    .collect();
                let board: Vec<Place> = board
                    .iter()
                    .map(|(space, pieces, held)| (*space, &**pieces, &**held))
                    .collect();
                for (height, most) in heights(&board).into_iter().zip(most) {
                    assert!(height <= most + 1e-3, "{height} over {most}: {board:?}");
                }
            }
        }
    }

    /// The decisions at which the panel lists transfers under its rows, by the steps to each
    /// on card 7: each faction's action menu, then each Operation as it opens.
    const DECISIONS: [&[&str]; 20] = [
        &[],
        &["government:pass"],
        &["government:pass", "directorio:pass"],
        &["government:pass", "directorio:pass", "syndicate:pass"],
        &["government:train"],
        &["government:garrison"],
        &["government:sweep"],
        &["government:assault"],
        &["government:pass", "directorio:rally"],
        &["government:pass", "directorio:march"],
        &["government:pass", "directorio:terror"],
        &["government:pass", "directorio:attack"],
        &["government:pass", "directorio:pass", "syndicate:rally"],
        &["government:pass", "directorio:pass", "syndicate:march"],
        &["government:pass", "directorio:pass", "syndicate:terror"],
        &["government:pass", "directorio:pass", "syndicate:construct"],
        &[
            "government:pass",
            "directorio:pass",
            "syndicate:pass",
            "rally",
        ],
        &[
            "government:pass",
            "directorio:pass",
            "syndicate:pass",
            "march",
        ],
        &[
            "government:pass",
            "directorio:pass",
            "syndicate:pass",
            "attack",
        ],
        &[
            "government:pass",
            "directorio:pass",
            "syndicate:pass",
            "terror",
        ],
    ];

    /// What is wrong with the panel at `view` for the human deciding and for an agent: every
    /// transfer (full and partial) is reachable by Tab + Cash amount controls, its line fits, and
    /// the panel ends above the seat cards.
    fn misplaced(what: &str, view: &Observation) -> Vec<String> {
        let mut wrong = choice::check_panel_row_and_commit_fit(view);
        let unlisted = choice::options_without_a_row(view);
        wrong.extend(unlisted.iter().map(|act| format!("{act} has no place")));
        for agents in [&[][..], &[view.owner]] {
            let ui = seated(agents);
            let mut reached: std::collections::BTreeSet<String> =
                choice::panel_focusable(view, &ui)
                    .into_iter()
                    .map(|(s, _)| s)
                    .collect();
            // Every Cash amount toggle reachable by Tab exposes its receivers' Tab stops.
            for (_, action) in choice::panel_focusable(view, &ui) {
                if let Action::CashAmount(holder, amount) = action {
                    let mut toggled = seated(agents);
                    choose_amount(view, &mut toggled, &holder, amount);
                    for (s, _) in choice::panel_focusable(view, &toggled) {
                        reached.insert(s);
                    }
                    if let Some(extents) = choice::over_the_seat_cards(view, &toggled) {
                        wrong.push(format!("agents {agents:?}, {holder}={amount}: {extents}"));
                    }
                }
            }
            for choice in &view.choices {
                let transfers = choice.cash_transfer.is_some();
                let stop = format!("option:{}", choice.action());
                if transfers && ui.can_confirm(choice) && !reached.contains(&stop) {
                    wrong.push(format!("agents {agents:?}: Tab does not reach {stop}"));
                }
            }
            let crowded = choice::over_the_seat_cards(view, &ui);
            wrong.extend(crowded.map(|extents| format!("agents {agents:?}: {extents}")));
        }
        wrong
            .iter()
            .map(|wrong| format!("{what}: {wrong}"))
            .collect()
    }

    /// #821, #801: the panel ends above the seat cards with 1 to 4 holders, in the fullest space,
    /// with stacked Cash (partial transfers), and with the tallest lines there can be, at each of
    /// [`DECISIONS`]. A long DONE list is #822's.
    #[test]
    fn the_panel_ends_above_the_seat_cards_at_each_menu_and_operation() {
        let mut boards: Vec<(String, Board)> = (1..=4)
            .map(|holders| (format!("{holders} holders"), &FOUR[..holders]))
            .collect();
        let stacked: Board = &[("havana", &[T, P, P, M, D, S], &[(P, 3), (D, 1)])];
        boards.push(("stacked Cash".into(), stacked));
        boards.push(("the fullest space".into(), FULLEST));
        boards.extend(TALLEST.map(|board| ("the tallest lines".into(), board)));
        boards.extend(TALLEST_OF_OTHERS.map(|board| ("the tallest lines".into(), board)));
        let mut wrong = vec![];
        for (name, board) in boards {
            for steps in DECISIONS {
                let what = format!("{name}, {}", steps.last().unwrap_or(&"the first menu"));
                wrong.extend(misplaced(&what, &at(7, board, steps)));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// #918: stepping across every available Cash amount of every line exposes exactly one
    /// reachable receiver button for every supported Cash transfer visible to the human, with no
    /// duplicates and no extras, including paused spaces and refused holders.
    #[test]
    fn every_visible_supported_transfer_has_exactly_one_receiver_button_across_amounts() {
        let assert_exact_parity = |label: &str, view: &Observation, agents: &[Faction]| {
            let base_ui = seated(agents);
            let expected: Vec<&str> = choice::panel_options(view, &base_ui)
                .filter(|c| c.supported && c.cash_transfer.is_some())
                .map(Choice::action)
                .collect();
            let mut seen: Vec<String> = vec![];
            if let Some(base_block) = choice::transfers(view, &base_ui) {
                let holder_amounts: Vec<(String, Vec<u8>)> = base_block
                    .sections
                    .iter()
                    .flat_map(|s| &s.lines)
                    .map(|l| (l.holder.to_owned(), l.amounts.clone()))
                    .collect();
                for (holder, amounts) in holder_amounts {
                    for amount in amounts {
                        let mut ui = seated(agents);
                        choose_amount(view, &mut ui, &holder, amount);
                        let block = choice::transfers(view, &ui).unwrap();
                        let line = block
                            .sections
                            .iter()
                            .flat_map(|s| &s.lines)
                            .find(|l| l.holder == holder)
                            .unwrap();
                        let To::Receivers(receivers) = &line.to else {
                            panic!("{label}: expected receivers for {holder} at amount {amount}");
                        };
                        for receiver in receivers {
                            seen.push(receiver.choice.action().to_owned());
                        }
                    }
                }
            }
            let unique: std::collections::BTreeSet<&str> =
                seen.iter().map(String::as_str).collect();
            assert_eq!(
                seen.len(),
                unique.len(),
                "{label} (agents {agents:?}): duplicate receiver buttons across amounts: {seen:#?}"
            );
            let expected_set: std::collections::BTreeSet<&str> = expected.into_iter().collect();
            assert_eq!(
                unique, expected_set,
                "{label} (agents {agents:?}): panel receiver buttons diverged from visible offers"
            );
        };

        let cases: &[(&str, Board)] = &[
            ("3 and 1 Police", &[("havana", &[P, P], &[(P, 3), (P, 1)])]),
            (
                "2 Cash partial + full",
                &[("havana", &[P, P, T, D], &[(P, 2)])],
            ),
            (
                "duplicate alike holders",
                &[("havana", &[SA, T, P, P, M], &[(P, 1), (P, 1)])],
            ),
            (
                "refused holders beside split",
                &[
                    ("havana", &[P], &[(P, 1)]),
                    ("santiago", &[S, S, S], &[(S, 1)]),
                    ("camaguey-city", &[S, S, S], &[(S, 2)]),
                ],
            ),
            ("four spaces", FOUR),
            ("fullest space", FULLEST),
        ];
        for (name, board) in cases {
            let view = at(7, board, &[]);
            for agents in [&[][..], &[Government], &[Government, M26]] {
                assert_exact_parity(name, &view, agents);
            }
        }

        // Paused space (unspent Launder marker in Havana): Havana exposes no line or button while
        // Santiago's transfers remain exact.
        let paused = at(
            7,
            &[
                ("havana", &[P, T, D], &[(P, 1), (D, 1)]),
                ("santiago", &[S, D, T], &[(D, 2)]),
            ],
            &[
                "government:assault",
                "assault:camaguey-city:none",
                "launder",
                "launder:cash:havana:government:police:1",
            ],
        );
        assert!(
            choice::transfers(&paused, &Interface::default())
                .unwrap()
                .sections
                .iter()
                .flat_map(|s| &s.lines)
                .all(|l| l.space != "Havana"),
            "paused space Havana must have no Cash transfer line"
        );
        assert_exact_parity("paused Havana via Launder", &paused, &[]);
        assert_exact_parity("paused Havana via Launder", &paused, &[Government]);
    }
}
