//! The selected refined B frame in art/atlas/paid-rally/rally.figcraft, and the
//! selected Atlas HolderReturn destination step when a Base exchange returns Cash
//! holders (R 3.3.1, 4.5.2).
use super::super::emblems::Naming;
use super::super::lettering::Column;
use super::*;
#[cfg(test)]
use crate::Group;
use crate::game::ExchangeStep;
use crate::{
    CashDestination, Gist, Kind, NoteKind, PendingExchange, RallyAction, Space, State,
    support_level,
};

pub(super) const WIDTH: f32 = 430.;
const EFFECT_TOP: f32 = 310.;
const BASE_EFFECT_HEIGHT: f32 = 158.;
const CASH_START_Y: f32 = 111.;
const CASH_COLUMN_WIDTH: f32 = 390.;
const CASH_PARAGRAPH_GAP: f32 = 4.;
const BUTTON_GAP: f32 = 11.;
const BUTTON_HEIGHT: f32 = 44.;
const BOTTOM_MARGIN: f32 = 16.;

/// The Exchange row's height, its separator included.
const EXCHANGE_ROW: f32 = 50.;

/// The Launder pay-ahead row's height, its separator included.
const LAUNDER_ROW: f32 = 50.;

/// The most exchanges that name their Guerrillas on one line, as many as have room for their names,
/// and how far below it the next line starts.
const CHIPS: usize = 6;
const CHIP_LINE: f32 = 41.;

/// Where the payment preview starts: below `faction`'s procedure rows.
fn effect_top(faction: Faction, has_launder: bool) -> f32 {
    let base =
        if Procedure::rows(faction, false).any(|(procedure, _)| procedure == Procedure::Exchange) {
            EFFECT_TOP
        } else {
            EFFECT_TOP - EXCHANGE_ROW
        };
    if has_launder {
        base + LAUNDER_ROW
    } else {
        base
    }
}

/// Measures wrapped Cash preview lines in Lato Regular across the payment column and
/// returns `(laid_out_lines, effect_height)`, growing `effect_height` past the base
/// 158 px when multi-line 2-holder previews need more vertical room.
fn cash_lines_layout(cash_lines: &[String]) -> (Vec<(f32, f32, f32, String)>, f32) {
    if cash_lines.is_empty() {
        return (Vec::new(), BASE_EFFECT_HEIGHT);
    }
    let (size, line_height) = if cash_lines.len() == 1 {
        (14., 18.)
    } else {
        (13., 17.)
    };
    let column = Column {
        size,
        width: CASH_COLUMN_WIDTH,
        naming: Naming::Names,
    };
    let mut y = CASH_START_Y;
    let mut out = Vec::new();
    for (idx, paragraph) in cash_lines.iter().enumerate() {
        if idx > 0 {
            y += CASH_PARAGRAPH_GAP;
        }
        for visual in column.lines(paragraph, &[false; 4]) {
            out.push((y, line_height, size, visual));
            y += line_height;
        }
    }
    let effect_height = (y + 4.).max(BASE_EFFECT_HEIGHT);
    (out, effect_height)
}

pub(super) fn height(card: &Card) -> f32 {
    let rally = card
        .rally
        .as_ref()
        .expect("a Rally's card has its procedures");
    let effect_height =
        (rally.preview.as_ref()).map_or(BASE_EFFECT_HEIGHT, |p| cash_lines_layout(&p.cash_lines).1);
    let top = rally.effect_top(card.rows[0].owner);
    top + effect_height + BUTTON_GAP + BUTTON_HEIGHT + BOTTOM_MARGIN
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Procedure {
    Recruit,
    Exchange,
    Recover,
    Launder,
}

impl Procedure {
    const ALL: [Self; 4] = [Self::Recruit, Self::Exchange, Self::Recover, Self::Launder];

    /// The rows `faction`'s popover draws, each with its height while not selected.
    /// Syndicate exchanges no Guerrillas for a Base (R 3.3.1), so it has no such row.
    /// `Launder` stands last only where the space offers pay-ahead Launder (R 2.3.6).
    fn rows(faction: Faction, has_launder: bool) -> impl Iterator<Item = (Self, f32)> {
        Self::ALL
            .into_iter()
            .zip([49., EXCHANGE_ROW - 1., 60., LAUNDER_ROW - 1.])
            .filter(move |(procedure, _)| {
                (*procedure != Self::Exchange || faction != Faction::Syndicate)
                    && (*procedure != Self::Launder || has_launder)
            })
    }

    fn of(action: RallyAction) -> Self {
        match action {
            RallyAction::Place(_) => Self::Recruit,
            RallyAction::ReplaceWithBase { .. } => Self::Exchange,
            RallyAction::FlipUnderground(_) => Self::Recover,
        }
    }

    fn control(self) -> &'static str {
        match self {
            Self::Recruit => "popover:row:recruit",
            Self::Exchange => "popover:row:exchange",
            Self::Recover => "popover:row:recover",
            Self::Launder => "popover:row:launder",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Recruit => "Recruit Guerrillas",
            Self::Exchange => "Exchange 2 Guerrillas for 1 Base",
            Self::Recover => "Turn all Guerrillas Underground",
            Self::Launder => "Pay 1, then Launder",
        }
    }

    fn image(self, faction: Faction) -> Option<&'static str> {
        match (self, faction) {
            (Self::Recruit, Faction::M26) => Some("atlas-available-26july-guerrilla.png"),
            (Self::Exchange, Faction::M26) => Some("atlas-available-26july-base.png"),
            (Self::Recruit, Faction::Syndicate) => Some("atlas-available-syndicate-guerrilla.png"),
            (Self::Recruit, _) => Some("atlas-available-directorio-guerrilla.png"),
            (Self::Exchange, _) => Some("atlas-available-directorio-base.png"),
            (Self::Recover | Self::Launder, _) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
struct LaunderRow {
    action: String,
    summary: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
struct OptionRow {
    effect: RallyAction,
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    chip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    control: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    summary: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    opens_cash: bool,
}

impl OptionRow {
    fn variant(&self) -> (String, String) {
        if let (Some(control), Some(chip)) = (&self.control, &self.chip) {
            return (control.clone(), chip.clone());
        }
        match self.effect {
            RallyAction::Place(n) => (format!("popover:quantity:{n}"), n.to_string()),
            RallyAction::ReplaceWithBase { underground, .. } => (
                format!("popover:exchange:{underground}"),
                underground.to_string(),
            ),
            RallyAction::FlipUnderground(_) => unreachable!("Recovery has no variants"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct PendingControls {
    summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    rechoose: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cancel: Option<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Procedures {
    options: Vec<OptionRow>,
    selected: RallyAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected_action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    launder: Option<LaunderRow>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    selected_launder: bool,
    #[serde(skip)]
    zero_cost: bool,
    arithmetic: String,
    recovery: String,
    preview: Option<Payment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cash_step_note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refusal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pending: Option<PendingControls>,
}

/// Whether only its cost stops a payment: it is unpayable in this task, or a named
/// remedy such as a Resource transfer would fund it (#563).
fn stopped_by_cost(choice: &Choice) -> bool {
    choice.site.as_ref().is_some_and(|s| s.unpayable) || !choice.remedies.is_empty()
}

impl Procedures {
    pub(super) fn hide_commit_controls(&mut self) {
        if let Some(pending) = &mut self.pending {
            pending.rechoose = None;
            pending.cancel = None;
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
struct Payment {
    here: [u8; 2],
    available: [u8; 2],
    bases_here: [u8; 2],
    bases_available: [u8; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    recovery_faces: Option<RecoveryFaces>,
    resources: [u8; 2],
    control: String,
    standing: Option<[i16; 2]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cash_lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
struct RecoveryFaces {
    active: [u8; 2],
    underground: [u8; 2],
}

fn holder_cash_count(place: &Space, owner: Faction, state: State, k: u8) -> u8 {
    let held = place.holders_of((owner, Kind::Guerrilla, state));
    let at = usize::from(k).saturating_sub(1);
    held.get(at).copied().unwrap_or(0)
}

fn exchange_chip_and_summary(
    place: &Space,
    owner: Faction,
    underground: u8,
    active: u8,
    holders: Option<&[(State, u8)]>,
) -> (String, String, String) {
    let tag = |state: State, k: u8| {
        let letter = if state == State::Underground {
            "U"
        } else {
            "A"
        };
        format!("{letter}{k}")
    };
    let face_word = |state: State| {
        if state == State::Underground {
            "Underground"
        } else {
            "Active"
        }
    };
    let ordinal = |n: u8| match n {
        1 => "1st".into(),
        2 => "2nd".into(),
        3 => "3rd".into(),
        _ => format!("{n}th"),
    };
    let holder_text = |state: State, k: u8, cash: u8| {
        let face = face_word(state);
        if k == 1 {
            format!("{face} ({cash} Cash)")
        } else {
            format!("{} {face} ({cash} Cash)", ordinal(k))
        }
    };
    match holders {
        None => {
            let chip = match (underground, active) {
                (2, 0) => "2U".into(),
                (1, 1) => "1U+1A".into(),
                _ => "2A".into(),
            };
            let summary = match (underground, active) {
                (2, 0) => "Return 2 Underground (holding no Cash).".into(),
                (1, 1) => "Return 1 Underground and 1 Active (no Cash).".into(),
                _ => "Return 2 Active (holding no Cash).".into(),
            };
            (format!("popover:exchange:{underground}"), chip, summary)
        }
        Some([(s, k)]) => {
            let other = if (*s == State::Underground && underground == 2)
                || (*s == State::Active && active == 1)
            {
                State::Underground
            } else {
                State::Active
            };
            let other_letter = if other == State::Underground {
                "U"
            } else {
                "A"
            };
            let chip = format!("{}+{other_letter}", tag(*s, *k));
            let cash = holder_cash_count(place, owner, *s, *k);
            let summary = format!("{} + 1 {}.", holder_text(*s, *k, cash), face_word(other));
            let slug = format!(
                "{}:{k}",
                if *s == State::Underground {
                    "underground"
                } else {
                    "active"
                }
            );
            (
                format!("popover:exchange:{underground}:{slug}"),
                chip,
                summary,
            )
        }
        Some([(s1, k1), (s2, k2)]) => {
            let chip = format!("{}+{}", tag(*s1, *k1), tag(*s2, *k2));
            let c1 = holder_cash_count(place, owner, *s1, *k1);
            let c2 = holder_cash_count(place, owner, *s2, *k2);
            let summary = format!(
                "{} + {}.",
                holder_text(*s1, *k1, c1),
                holder_text(*s2, *k2, c2)
            );
            let s1_slug = if *s1 == State::Underground {
                "underground"
            } else {
                "active"
            };
            let s2_slug = if *s2 == State::Underground {
                "underground"
            } else {
                "active"
            };
            (
                format!("popover:exchange:{underground}:{s1_slug}:{k1},{s2_slug}:{k2}"),
                chip,
                summary,
            )
        }
        Some(_) => (
            format!("popover:exchange:{underground}"),
            format!("{underground}U"),
            "Return 2 Guerrillas for 1 Base.".into(),
        ),
    }
}

/// A Rally's choice of where the Cash of a Guerrilla that its Base exchange returns goes, paid or
/// free.
pub(super) fn pending_destination_card(
    view: &Observation,
    place: &Space,
    pending: &PendingExchange,
    here: &[&Choice],
    selected: Option<&str>,
) -> Option<Card> {
    let slot = pending.next_unassigned()?;
    let holder = pending.holders.get(slot)?;
    let dest_choices: Vec<&Choice> = here
        .iter()
        .copied()
        .filter(|c| c.exchange_cash().is_some())
        .collect();
    let first = dest_choices.first()?;
    let owner = first.owner;
    let state_word = if holder.state == State::Underground {
        "Underground"
    } else {
        "Active"
    };
    let live_cash = holder_cash_count(place, owner, holder.state, holder.holder);
    let title = if pending.holders.len() > 1 {
        format!(
            "{} · Cash destination {} of {}",
            place.name,
            slot + 1,
            pending.holders.len()
        )
    } else {
        format!("{} · Cash destination", place.name)
    };
    let subtitle = format!("Base exchange · {state_word} Guerrilla · {live_cash} Cash (R 4.5.2)");
    let warning = first.part(Gist::NoHolderStays);
    let lead_line = if dest_choices.len() == 1 {
        format!(
            "No other Guerrilla or cube stays in {}, so its {live_cash} Cash goes back to Available (R 4.5.2).",
            place.name
        )
    } else {
        format!(
            "Choose a surviving Guerrilla or cube in {} to receive its {live_cash} Cash, or remove it to Available (R 4.5.2).{}",
            place.name,
            warning.map_or(String::new(), |w| format!(" {w}"))
        )
    };
    // The holder's lead names no choice: choosing its Cash's destination, listed below,
    // is the next step, so it is "not yet".
    let mut rows = vec![Row {
        head: format!("Choose where its {live_cash} Cash goes"),
        kind: "choose who receives its Cash".into(),
        lines: vec![note(lead_line)],
        ..Row::without_choice(owner, Mark::NotYet)
    }];
    let button_label = if slot + 1 < pending.holders.len() {
        "Choose · next holder"
    } else {
        "Preview Base exchange"
    };
    for choice in dest_choices {
        let is_chosen = selected == Some(choice.action());
        let kind = match choice.exchange_cash() {
            Some(CashDestination::Holder(p)) => format!("{} owns it", p.faction.name()),
            _ => "nobody owns it".into(),
        };
        rows.push(Row {
            chosen: is_chosen,
            head: choice.label.clone(),
            kind,
            lines: if is_chosen {
                vec![note(choice.explanation.clone())]
            } else {
                vec![]
            },
            button: is_chosen.then(|| button_label.into()),
            ..Row::of(choice)
        });
    }
    let cancel_id = view
        .choices
        .iter()
        .find(|c| c.exchange_step() == Some(ExchangeStep::Cancel) && c.supported)
        .map(|c| (c.owner, c.id.clone()));
    Some(Card {
        kind: CardKind::HolderReturn,
        space: place.id.clone(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title,
        subtitle,
        rows,
        stepper: None,
        cancel: cancel_id.is_some(),
        cancel_submit: cancel_id,
        footer: "Choose a destination, then return to the Rally preview.".into(),
        rally: None,
        twelve: None,
    })
}

fn pending_commit_card(
    view: &Observation,
    place: &Space,
    pending: &PendingExchange,
    here: &[&Choice],
) -> Option<Card> {
    let commit = here
        .iter()
        .copied()
        .find(|c| c.exchange_step() == Some(ExchangeStep::Commit))?;
    let rechoose = view
        .choices
        .iter()
        .find(|c| c.exchange_step() == Some(ExchangeStep::Rechoose) && c.supported)
        .map(|c| c.id.clone());
    let cancel = view
        .choices
        .iter()
        .find(|c| c.exchange_step() == Some(ExchangeStep::Cancel) && c.supported)
        .map(|c| c.id.clone());
    let effect = pending.action();
    let preview = payment_preview(view, place, commit);
    // No holder is left where their owner has transferred the Cash since they were picked.
    let summary = if preview.is_some() {
        match pending.holders.len() {
            0 => "Neither holds Cash now.",
            1 => "1 Cash holder · Cash destination ready.",
            _ => "2 Cash holders · Cash destination ready.",
        }
        .into()
    } else if stopped_by_cost(commit) {
        match pending.holders.len() {
            0 => "Neither holds Cash now · needs 1 Resource.",
            _ => "Cash destination ready · needs 1 Resource.",
        }
        .into()
    } else {
        "Pending Base exchange is obsolete.".into()
    };
    let cost = cost_word(view);
    let zero_cost = cost != "Pay 1";
    Some(Card {
        kind: CardKind::PaidRally,
        space: place.id.clone(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle: format!(
            "{} Rally  ·  {}",
            commit.owner.name(),
            support_level(place.support)
        ),
        rows: vec![Row {
            chosen: true,
            head: Procedure::Exchange.title().into(),
            button: commit
                .supported
                .then(|| format!("{cost}  ·  Exchange for 1 Base")),
            ..Row::of(commit)
        }],
        stepper: None,
        cancel: false,
        cancel_submit: None,
        footer: String::new(),
        twelve: None,
        rally: Some(Procedures {
            options: vec![OptionRow {
                effect,
                action: commit.action().into(),
                chip: None,
                control: None,
                summary: None,
                opens_cash: false,
            }],
            selected: effect,
            selected_action: Some(commit.action().into()),
            launder: None,
            selected_launder: false,
            zero_cost,
            arithmetic: "Cancel pending exchange to recruit.".into(),
            recovery: "Cancel pending exchange to flip.".into(),
            preview,
            cash_step_note: None,
            refusal: (!commit.supported && !stopped_by_cost(commit)).then(|| commit.first_line()),
            pending: Some(PendingControls {
                summary,
                rechoose,
                cancel,
            }),
        }),
    })
}

fn cost_word(view: &Observation) -> &'static str {
    if view.laundering_within().is_some() {
        "Free"
    } else if view.paid_rally.as_ref().is_some_and(|r| r.ahead.is_some()) {
        "Paid"
    } else {
        "Pay 1"
    }
}

/// The button that opens a Base exchange which returns `holders` Guerrillas that hold Cash.
pub(super) fn asks_where_cash_goes(holders: usize) -> &'static str {
    match holders {
        2 => "Choose Cash destinations",
        _ => "Choose Cash destination",
    }
}

pub(super) fn content(
    view: &Observation,
    place: &Space,
    here: &[&Choice],
    selected: Option<&str>,
) -> Option<Card> {
    if let Some(pending) = view
        .paid_rally
        .as_ref()
        .and_then(|r| r.pending_exchange.as_ref())
        .filter(|p| p.space == place.id)
    {
        if let Some(card) = pending_destination_card(view, place, pending, here, selected) {
            return Some(card);
        }
        return pending_commit_card(view, place, pending, here);
    }

    let launder_choice = here
        .iter()
        .copied()
        .find(|choice| choice.action().starts_with(crate::game::launder::RALLY));
    let choices: Vec<_> = here
        .iter()
        .filter_map(|choice| Some((choice.paid_rally_action()?, *choice)))
        .collect();
    let recruit = choices
        .iter()
        .find(|(effect, _)| matches!(effect, RallyAction::Place(_)));
    let initial = choices
        .iter()
        .find(|(effect, c)| *effect == RallyAction::Place(1) && c.supported)
        .or_else(|| choices.iter().find(|(_, c)| c.supported))
        .or_else(|| {
            choices
                .iter()
                .find(|(effect, _)| *effect == RallyAction::Place(1))
        })
        .or_else(|| choices.first())?;
    let selected_launder = launder_choice.is_some_and(|launder| selected == Some(launder.action()));
    let &(effect, rally_choice) = choices
        .iter()
        .find(|(_, choice)| Some(choice.action()) == selected)
        .unwrap_or(initial);
    let choice = if selected_launder {
        launder_choice.expect("selected launder choice exists")
    } else {
        rally_choice
    };
    let faction = choice.owner;

    let exchange_has_holders = choices.iter().any(|(_, c)| c.exchange_holders().is_some());
    let opens_cash = if selected_launder {
        None
    } else {
        choice.exchange_holders()
    };

    let arithmetic = recruit
        .map(|(_, choice)| choice.first_line())
        .unwrap_or_else(|| "No Available Guerrillas.".into());
    let recovery = match choices.iter().find_map(|(effect, _)| match effect {
        RallyAction::FlipUnderground(n) => Some(*n),
        _ => None,
    }) {
        None if faction == Faction::Syndicate => "Requires an open Casino.".into(),
        None => format!("Requires a {} Base.", faction.name()),
        Some(0) => match crate::game::total(&place.pieces, faction, Kind::Guerrilla) {
            0 => "No Guerrillas here.",
            1 => "Already Underground.",
            2 => "Both are already Underground.",
            _ => "All are already Underground.",
        }
        .into(),
        Some(1) => "Turn 1 Active Guerrilla Underground.".into(),
        Some(_) => "Turn all Active Guerrillas Underground.".into(),
    };

    let cost = cost_word(view);
    let zero_cost = !selected_launder && cost != "Pay 1";
    let button = choice.supported.then(|| {
        if selected_launder {
            choice.label.clone()
        } else {
            match effect {
                RallyAction::Place(0) => format!("{cost}  ·  Place 0 Guerrillas"),
                RallyAction::Place(_) => format!("{cost}  ·  {}", choice.label),
                RallyAction::ReplaceWithBase { .. } => match opens_cash.as_ref().map(Vec::len) {
                    Some(holders) => asks_where_cash_goes(holders).into(),
                    None => format!("{cost}  ·  Exchange for 1 Base"),
                },
                RallyAction::FlipUnderground(_) => {
                    format!("{cost}  ·  Turn Guerrillas Underground")
                }
            }
        }
    });

    let options: Vec<OptionRow> = choices
        .iter()
        .map(|(opt_effect, opt_choice)| {
            let holders = opt_choice.exchange_holders();
            let (control, chip, summary) = match opt_effect {
                RallyAction::ReplaceWithBase {
                    underground,
                    active,
                } if exchange_has_holders => {
                    let (ctrl, ch, sum) = exchange_chip_and_summary(
                        place,
                        opt_choice.owner,
                        *underground,
                        *active,
                        holders.as_deref(),
                    );
                    (Some(ctrl), Some(ch), Some(sum))
                }
                _ => (None, None, None),
            };
            OptionRow {
                effect: *opt_effect,
                action: opt_choice.action().into(),
                chip,
                control,
                summary,
                opens_cash: holders.is_some(),
            }
        })
        .collect();

    let cash_step_note = (opens_cash.is_some() && choice.supported).then(|| choice.first_line());
    let launder = launder_choice.map(|l| LaunderRow {
        action: l.action().into(),
        summary: "Pay now, Launder, then resolve Rally here.".into(),
    });
    let head = if selected_launder {
        Procedure::Launder.title().into()
    } else {
        Procedure::of(effect).title().into()
    };

    Some(Card {
        kind: CardKind::PaidRally,
        space: place.id.clone(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle: format!(
            "{} Rally  ·  {}",
            faction.name(),
            support_level(place.support)
        ),
        rows: vec![Row {
            chosen: true,
            head,
            button,
            ..Row::of(choice)
        }],
        stepper: None,
        cancel: false,
        cancel_submit: None,
        footer: String::new(),
        twelve: None,
        rally: Some(Procedures {
            options,
            selected: effect,
            selected_action: Some(choice.action().into()),
            launder,
            selected_launder,
            zero_cost,
            arithmetic,
            recovery,
            preview: payment_preview(view, place, choice),
            cash_step_note,
            refusal: (!choice.supported && !stopped_by_cost(choice)).then(|| choice.first_line()),
            pending: None,
        }),
    })
}

fn payment_preview(view: &Observation, place: &Space, choice: &Choice) -> Option<Payment> {
    let faction = choice.owner;
    let preview = choice.preview.as_ref()?;
    let balance = view.resources[faction.index()];
    let resources = preview
        .resources
        .iter()
        .find(|change| change.faction == faction)
        .map(|change| [change.from, change.to])
        .unwrap_or([balance, balance]);
    let change = |kind| {
        let here = crate::game::total(&place.pieces, faction, kind);
        let available = crate::game::total(&view.available, faction, kind);
        let placed = preview
            .placement_available_forces
            .iter()
            .find(|p| p.piece.kind == kind && p.piece.faction == faction);
        let added = placed.map_or(0, |p| p.piece.count);
        let returned: u8 = preview
            .removed
            .iter()
            .filter(|p| p.kind == kind && p.faction == faction)
            .map(|p| p.count)
            .sum();
        let available_after = placed.map_or(available + returned, |p| p.to);
        (
            [here, here + added - returned],
            [available, available_after],
        )
    };
    let (here, available) = change(Kind::Guerrilla);
    let (bases_here, bases_available) = change(Kind::Base);

    let face_count = |state| {
        place
            .pieces
            .iter()
            .find(|p| p.faction == faction && p.kind == Kind::Guerrilla && p.state == state)
            .map_or(0, |p| p.count)
    };
    let recovery_faces = preview
        .flips
        .iter()
        .find(|p| p.faction == faction && p.to == State::Underground)
        .map(|flip| {
            let active = face_count(State::Active);
            let underground = face_count(State::Underground);
            RecoveryFaces {
                active: [active, active - flip.count],
                underground: [underground, underground + flip.count],
            }
        });
    let standing = preview
        .standings
        .iter()
        .find(|change| change.faction == faction)
        .map(|s| match faction {
            // Syndicate needs both Casinos and Resources (R 7.2), so its Casino count
            // alone is no standing: this is the margin the table's header shows.
            Faction::Syndicate => [s.margin_from, s.margin_to],
            _ => [s.score_from, s.score_to],
        });
    let control = match (place.control(), preview.control.first()) {
        (_, Some(change)) => format!(
            "Control: {} → {}.",
            control_name(change.from),
            control_name(change.to)
        ),
        (Some(owner), None) if owner == faction && standing.is_some() => "Control retained".into(),
        (Some(owner), None) => format!("{} retains Control.", owner.name()),
        (None, None) => "The space stays Uncontrolled.".into(),
    };
    let moved = preview.exchanged_cash.as_ref();
    let moves = moved.map_or(&[][..], |moved| &moved.holders);
    let mut cash_lines: Vec<String> = (moves.iter())
        .map(|(cash, to)| format!("{cash} Cash → {}", to.words()))
        .collect();
    // What becomes of Cash Available stands with the one holder whose Cash goes there, or on a
    // line of its own after two.
    let freed: Vec<usize> = (0..moves.len())
        .filter(|&n| moves[n].1 == crate::CashDestination::Available)
        .collect();
    if let Some([from, to]) = moved.map(|moved| moved.available)
        && from != to
    {
        let change = format!("Cash Available {from} → {to}");
        match freed[..] {
            [only] => cash_lines[only].push_str(&format!(" ({change})")),
            _ => cash_lines.push(change),
        }
    }
    if cash_lines.is_empty()
        && let Some(carried_note) = preview
            .notes
            .iter()
            .find(|n| n.kind == NoteKind::CarriedCash)
    {
        cash_lines.push(carried_note.text.clone());
    }
    Some(Payment {
        here,
        available,
        bases_here,
        bases_available,
        recovery_faces,
        resources,
        control,
        standing,
        cash_lines,
    })
}

fn control_name(control: Option<Faction>) -> &'static str {
    control.map_or("Uncontrolled", Faction::name)
}

pub(super) fn focusable(card: &Card, rally: &Procedures) -> Vec<(String, Action)> {
    let mut stops = Vec::new();
    if let Some(pending) = &rally.pending {
        if let Some(rechoose) = &pending.rechoose {
            stops.push((
                "popover:exchange:rechoose".into(),
                submit_as_rally_owner(card, rechoose),
            ));
        }
        if let Some(cancel) = &pending.cancel {
            stops.push(("popover:cancel".into(), submit_as_rally_owner(card, cancel)));
        }
        if card.rows[0].button.is_some() {
            stops.push(("popover:commit".into(), payment_action(card)));
        }
        return stops;
    }
    for procedure in Procedure::ALL {
        if procedure == Procedure::Launder {
            if let Some(launder) = &rally.launder {
                stops.push((
                    procedure.control().into(),
                    Action::Row(launder.action.clone()),
                ));
            }
            continue;
        }
        if let Some(option) = rally.row_choice(procedure) {
            stops.push((
                procedure.control().into(),
                Action::Row(option.action.clone()),
            ));
        }
        if let Some(variants) = rally.selected_variants(procedure) {
            stops.extend(
                variants
                    .iter()
                    .map(|option| (option.variant().0, Action::Row(option.action.clone()))),
            );
        }
    }
    if card.rows[0].button.is_some() {
        stops.push(("popover:commit".into(), payment_action(card)));
    }
    stops
}

impl Procedures {
    fn options_for(&self, procedure: Procedure) -> impl Iterator<Item = &OptionRow> {
        self.options
            .iter()
            .filter(move |option| Procedure::of(option.effect) == procedure)
    }

    fn selected_option(&self) -> Option<&OptionRow> {
        self.selected_action
            .as_deref()
            .and_then(|act| self.options.iter().find(|o| o.action == act))
            .or_else(|| self.options.iter().find(|o| o.effect == self.selected))
    }

    fn selected_procedure(&self) -> Procedure {
        if self.selected_launder {
            Procedure::Launder
        } else {
            Procedure::of(self.selected)
        }
    }

    fn row_choice(&self, procedure: Procedure) -> Option<&OptionRow> {
        if self.selected_procedure() == procedure
            && let Some(chosen) = self.selected_option()
        {
            return Some(chosen);
        }
        self.options_for(procedure)
            .find(|option| option.effect == self.selected)
            .or_else(|| {
                self.options_for(procedure)
                    .find(|option| option.effect == RallyAction::Place(1))
            })
            .or_else(|| self.options_for(procedure).next())
    }

    fn selected_variants(&self, procedure: Procedure) -> Option<Vec<&OptionRow>> {
        if self.selected_procedure() != procedure {
            return None;
        }
        let variants: Vec<_> = self.options_for(procedure).collect();
        (variants.len() > 1).then_some(variants)
    }

    /// How much taller the selected row is for the lines of exchanges after its first.
    fn more_chip_lines(&self) -> f32 {
        let named = self.selected_variants(Procedure::Exchange);
        let named = named.filter(|variants| variants.iter().any(|option| option.chip.is_some()));
        named.map_or(0., |variants| {
            (variants.len().div_ceil(CHIPS) - 1) as f32 * CHIP_LINE
        })
    }

    /// Where the payment preview starts, below as many lines of exchanges as there are.
    fn effect_top(&self, faction: Faction) -> f32 {
        effect_top(faction, self.launder.is_some()) + self.more_chip_lines()
    }
}

fn submit_as_rally_owner(card: &Card, choice: &str) -> Action {
    Action::Submit(card.rows[0].owner, card.revision, choice.to_owned())
}

fn payment_action(card: &Card) -> Action {
    submit_as_rally_owner(
        card,
        card.rows[0]
            .choice
            .as_deref()
            .expect("A payment is a choice"),
    )
}

type Bounds = [f32; 4];

struct Layout<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    art: &'a Art,
    bold: &'a Handle<Font>,
    scale: f32,
}

impl Layout<'_, '_, '_> {
    fn node(&mut self, parent: Entity, bounds: Bounds, part: &str) -> Entity {
        let [x, y, w, h] = bounds.map(|n| px(n * self.scale));
        let mut entity = self.commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: x,
                top: y,
                width: w,
                height: h,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
        if !part.is_empty() {
            entity.insert(Part(part.into()));
        }
        entity.id()
    }

    fn solid(&mut self, parent: Entity, bounds: Bounds, part: &str, color: Color) -> Entity {
        let node = self.node(parent, bounds, part);
        self.commands.entity(node).insert(BackgroundColor(color));
        node
    }

    fn image(&mut self, parent: Entity, bounds: Bounds, file: &str) {
        let node = self.node(parent, bounds, "");
        self.commands
            .entity(node)
            .insert(ImageNode::new(self.art.images[file].clone()));
    }

    fn control(&mut self, entity: Entity, name: impl Into<String>, action: Action) {
        self.commands
            .entity(entity)
            .remove::<Pickable>()
            .insert(Control {
                name: name.into(),
                choice: false,
                action,
            })
            .observe(click);
    }

    fn text(
        &mut self,
        parent: Entity,
        bounds: Bounds,
        words: impl Into<String>,
        style: (f32, bool, Color),
    ) -> Entity {
        let node = self.node(parent, bounds, "");
        let (size, bold, color) = style;
        let words = words.into();
        let font = if bold { self.bold } else { &self.art.font };
        self.commands.entity(node).insert((
            Text::new(words.clone()),
            emblems::Plain(words),
            TextFont {
                font: font.clone().into(),
                font_size: (size * self.scale).into(),
                ..default()
            },
            TextColor(color),
        ));
        node
    }

    fn centered(&mut self, parent: Entity, bounds: Bounds, words: impl Into<String>, color: Color) {
        self.centered_sized(parent, bounds, words, 18., color);
    }

    fn centered_sized(
        &mut self,
        parent: Entity,
        bounds: Bounds,
        words: impl Into<String>,
        size: f32,
        color: Color,
    ) {
        let node = self.text(parent, bounds, words, (size, true, color));
        self.commands
            .entity(node)
            .insert(TextLayout::justify(Justify::Center));
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    body: Entity,
    card: &Card,
    rally: &Procedures,
    bold: &Handle<Font>,
    scale: f32,
) {
    let mut layout = Layout {
        commands,
        art,
        bold,
        scale,
    };
    let faction = card.rows[0].owner;
    layout.solid(body, [0., 0., WIDTH, 4.], "popover-rule", PRIMARY);
    layout.image(body, [20., 18., 30., 30.], &emblems::image(faction));
    layout.text(body, [61., 11., 348., 31.], &card.title, (26., true, INK));
    layout.text(
        body,
        [61., 48., 348., 19.],
        &card.subtitle,
        (16., false, QUIET),
    );

    // Give each FigCraft separator its own band so a selected row cannot cover it.
    const SEPARATOR_HEIGHT: f32 = 1.;
    let selected = rally.selected_procedure();
    let mut top = 84.;
    for (procedure, collapsed) in Procedure::rows(faction, rally.launder.is_some()) {
        let height = if procedure == selected {
            collapsed + 55. + rally.more_chip_lines()
        } else {
            collapsed
        };
        draw_procedure(
            &mut layout,
            body,
            [12., top, 406., height],
            card,
            rally,
            procedure,
        );
        top += height;
        layout.solid(body, [20., top, 390., SEPARATOR_HEIGHT], "", RULE);
        top += SEPARATOR_HEIGHT;
    }

    let effect_height = rally
        .preview
        .as_ref()
        .map_or(BASE_EFFECT_HEIGHT, |p| cash_lines_layout(&p.cash_lines).1);
    let effect = layout.node(
        body,
        [20., rally.effect_top(faction), 390., effect_height],
        "rally-payment-preview",
    );
    layout.text(
        effect,
        [0., 1., 176., 17.],
        if rally.zero_cost {
            "IF YOU CONFIRM"
        } else {
            "IF YOU PAY"
        },
        (14., true, QUIET),
    );
    if let Some(preview) = &rally.preview {
        draw_payment(
            &mut layout,
            effect,
            preview,
            rally.selected,
            rally.selected_launder,
            faction,
        );
    } else if let Some(cash_note) = &rally.cash_step_note {
        layout.text(
            effect,
            [0., 35., 390., 24.],
            "Choose Cash destination next.",
            (19., true, INK),
        );
        layout.text(
            effect,
            [0., 66., 390., 84.],
            cash_note,
            (14.5, false, QUIET),
        );
    } else if let Some(refusal) = &rally.refusal {
        layout.text(
            effect,
            [0., 35., 390., 24.],
            if rally.pending.is_some() {
                "Pending exchange is obsolete."
            } else {
                "Not yet supported here."
            },
            (19., true, INK),
        );
        layout.text(effect, [0., 66., 390., 84.], refusal, (14.5, false, QUIET));
    } else {
        layout.text(
            effect,
            [0., 35., 390., 24.],
            format!("Needs 1 {} Resource.", faction.name()),
            (19., true, INK),
        );
        if !card.rows[0].remedies.is_empty() {
            layout.text(
                effect,
                [0., 66., 390., 24.],
                card.rows[0].remedies.join(" · "),
                (14.5, false, QUIET),
            );
        }
    }

    let button_top = rally.effect_top(faction) + effect_height + BUTTON_GAP;
    let button = [20., button_top, 390., BUTTON_HEIGHT];
    if let Some(label) = &card.rows[0].button {
        let pay = layout.solid(body, button, "popover-commit", PRIMARY);
        layout.control(pay, "popover:commit", payment_action(card));
        layout.centered(pay, [0., 9., 390., 25.], label, PAPER);
    } else if rally.preview.is_some() || rally.cash_step_note.is_some() {
        layout.centered(
            body,
            button,
            format!("{}’s seat pays", faction.name()),
            QUIET,
        );
    }
}

fn draw_procedure(
    layout: &mut Layout,
    body: Entity,
    bounds: Bounds,
    card: &Card,
    rally: &Procedures,
    procedure: Procedure,
) {
    use super::super::palette::DESK;
    let selected = rally.selected_procedure() == procedure;
    let choice = rally.row_choice(procedure);
    let row_action = if procedure == Procedure::Launder {
        rally.launder.as_ref().map(|l| l.action.as_str())
    } else {
        choice.map(|c| c.action.as_str())
    };
    let variants = rally.selected_variants(procedure);
    let row = if selected {
        let row = layout.solid(body, bounds, "rally-selected-row", DESK);
        layout.image(row, [8., 16., 12., 12.], mark_image(card.rows[0].mark));
        row
    } else {
        layout.node(body, bounds, "")
    };
    if rally.pending.is_none()
        && let Some(action) = row_action
    {
        layout.control(row, procedure.control(), Action::Row(action.to_owned()));
    }
    if let Some(image) = procedure.image(card.rows[0].owner) {
        layout.image(row, [28., 9., 19., 24.], image);
    }
    let color = if row_action.is_some() { INK } else { QUIET };
    layout.text(
        row,
        [53., 8., 343., 22.],
        procedure.title(),
        (18., true, color),
    );

    match procedure {
        Procedure::Recruit if selected => {
            layout.text(
                row,
                [53., 34., 340., 25.],
                &rally.arithmetic,
                (16., false, QUIET),
            );
        }
        Procedure::Exchange => {
            if let Some(pending) = &rally.pending {
                layout.text(
                    row,
                    [53., 34., 343., 22.],
                    &pending.summary,
                    (15.5, false, QUIET),
                );
                let mut x = 53.;
                if let Some(rechoose) = &pending.rechoose {
                    let cell =
                        layout.solid(row, [x, 61., 154., 33.], "popover:exchange:rechoose", PAPER);
                    layout.control(
                        cell,
                        "popover:exchange:rechoose",
                        submit_as_rally_owner(card, rechoose),
                    );
                    layout.centered_sized(cell, [0., 6., 154., 22.], "Change Cash", 15., INK);
                    x += 162.;
                }
                if let Some(cancel) = &pending.cancel {
                    let cell = layout.solid(row, [x, 61., 104., 33.], "popover:cancel", PAPER);
                    layout.control(cell, "popover:cancel", submit_as_rally_owner(card, cancel));
                    layout.centered_sized(cell, [0., 6., 104., 22.], "Cancel", 15., INK);
                }
                return;
            }
            let selected_summary = rally
                .selected_option()
                .and_then(|opt| opt.summary.as_deref());
            let (top, summary) = if let Some(custom) = selected_summary.filter(|_| selected) {
                (
                    if variants.is_some() { 34. } else { 43. },
                    custom.to_owned(),
                )
            } else {
                match rally.selected {
                    RallyAction::ReplaceWithBase {
                        underground,
                        active,
                    } if variants.is_some() => (
                        34.,
                        format!("Underground to return · {underground}, plus {active} Active."),
                    ),
                    RallyAction::ReplaceWithBase { underground, .. } => match underground {
                        0 => (43., "Return both Active Guerrillas.".into()),
                        1 => (43., "Return 1 Active and 1 Underground Guerrilla.".into()),
                        _ => (43., "Return both Underground Guerrillas.".into()),
                    },
                    _ if choice.is_none() => (27., "No legal exchange here.".into()),
                    _ => (27., String::new()),
                }
            };
            if !summary.is_empty() {
                layout.text(
                    row,
                    [53., top, 343., 22.],
                    summary,
                    (if selected { 15.5 } else { 15. }, false, QUIET),
                );
            }
        }
        Procedure::Recover => {
            layout.text(
                row,
                [53., 32., 343., 22.],
                &rally.recovery,
                (15., false, QUIET),
            );
        }
        Procedure::Launder if selected => {
            if let Some(launder) = &rally.launder {
                layout.text(
                    row,
                    [53., 34., 340., 25.],
                    &launder.summary,
                    (15., false, QUIET),
                );
            }
        }
        Procedure::Recruit | Procedure::Launder => {}
    }
    if let Some(variants) = variants {
        draw_variants(
            layout,
            row,
            rally.selected_action.as_deref(),
            rally.selected,
            &variants,
        );
    }
}

fn draw_variants(
    layout: &mut Layout,
    row: Entity,
    selected_action: Option<&str>,
    selected: RallyAction,
    variants: &[&OptionRow],
) {
    let has_chips = variants.iter().any(|o| o.chip.is_some());
    let on_a_line = if has_chips { CHIPS } else { variants.len() };
    let count = variants.len().min(on_a_line) as f32;
    let max_width = if has_chips { 74. } else { 47. };
    let width = ((345. - 8. * (count - 1.)) / count).min(max_width);
    let font_size = if has_chips { 14.5 } else { 18. };
    let text_top = if has_chips { 7. } else { 4. };

    for (index, option) in variants.iter().enumerate() {
        let chosen = selected_action.map_or(option.effect == selected, |act| option.action == act);
        let (name, label) = option.variant();
        let cell = layout.solid(
            row,
            [
                53. + (index % on_a_line) as f32 * (width + 8.),
                61. + (index / on_a_line) as f32 * CHIP_LINE,
                width,
                33.,
            ],
            &name,
            if chosen { INK } else { PAPER },
        );
        layout.control(cell, name, Action::Row(option.action.clone()));
        layout.centered_sized(
            cell,
            [0., text_top, width, 24.],
            label,
            font_size,
            if chosen { PAPER } else { INK },
        );
    }
}

/// What the payment does to Control and to `faction`'s standing, on one line.
/// Syndicate's is the margin, longer than the other factions' scores, so its name,
/// which the card's subtitle gives, is left out.
fn control_line(preview: &Payment, faction: Faction) -> String {
    let control = preview.control.trim_end_matches('.');
    match preview.standing {
        Some([from, to]) if faction == Faction::Syndicate => {
            format!("{control} · Margin {from} → {to}")
        }
        Some([from, to]) => {
            format!("{control}  ·  {} standing {from} → {to}", faction.name())
        }
        None => preview.control.clone(),
    }
}

fn draw_payment(
    layout: &mut Layout,
    effect: Entity,
    preview: &Payment,
    action: RallyAction,
    selected_launder: bool,
    faction: Faction,
) {
    let control = control_line(preview, faction);
    let compact = !preview.cash_lines.is_empty();
    if selected_launder {
        layout.text(
            effect,
            [0., 35., 390., 23.],
            "Opens Launder before resolving here.",
            (18., true, INK),
        );
        layout.text(
            effect,
            [0., 66., 390., 19.],
            "This space resolves after the free Operation.",
            (15.5, false, QUIET),
        );
    } else {
        match action {
            RallyAction::Place(0) | RallyAction::FlipUnderground(0) => {
                let words = if action == RallyAction::Place(0) {
                    "No pieces move."
                } else {
                    "No Guerrillas change face."
                };
                layout.text(effect, [0., 35., 390., 23.], words, (19., true, INK));
                layout.text(
                    effect,
                    [0., 66., 390., 19.],
                    "This counts as Rallying in this space.",
                    (16., false, QUIET),
                );
            }
            RallyAction::Place(_) | RallyAction::ReplaceWithBase { .. } => {
                let header_top = if compact { 1. } else { 7. };
                let r1 = if compact { 23. } else { 36. };
                let r2 = if compact { 45. } else { 63. };
                layout.text(
                    effect,
                    [189., header_top, 92., 18.],
                    "Here",
                    (15., true, QUIET),
                );
                layout.text(
                    effect,
                    [280., header_top, 110., 18.],
                    "Available",
                    (15., true, QUIET),
                );
                payment_row(
                    layout,
                    effect,
                    r1,
                    "Guerrillas",
                    preview.here,
                    Some(preview.available),
                    compact,
                );
                if matches!(action, RallyAction::ReplaceWithBase { .. }) {
                    payment_row(
                        layout,
                        effect,
                        r2,
                        "Bases",
                        preview.bases_here,
                        Some(preview.bases_available),
                        compact,
                    );
                }
            }
            RallyAction::FlipUnderground(_) => {
                if let Some(faces) = &preview.recovery_faces {
                    let header_top = if compact { 1. } else { 7. };
                    let r1 = if compact { 23. } else { 36. };
                    let r2 = if compact { 45. } else { 63. };
                    layout.text(
                        effect,
                        [189., header_top, 92., 18.],
                        "Here",
                        (15., true, QUIET),
                    );
                    payment_row(
                        layout,
                        effect,
                        r1,
                        "Active Guerrillas",
                        faces.active,
                        None,
                        compact,
                    );
                    payment_row(
                        layout,
                        effect,
                        r2,
                        "Underground Guerrillas",
                        faces.underground,
                        None,
                        compact,
                    );
                }
            }
        }
    }
    let [from, to] = preview.resources;
    let res_top = if compact { 68. } else { 95. };
    let ctrl_top = if compact { 90. } else { 124. };
    layout.text(
        effect,
        [0., res_top, 174., 20.],
        format!("{} Resources", faction.name()),
        (if compact { 16. } else { 17. }, false, INK),
    );
    layout.text(
        effect,
        [174., res_top - 2., 216., 22.],
        format!("{from} → {to}"),
        (if compact { 17. } else { 18. }, true, INK),
    );
    layout.text(
        effect,
        [0., ctrl_top, 390., 20.],
        control,
        (if compact { 14. } else { 15. }, false, QUIET),
    );
    if compact {
        let (lines, _) = cash_lines_layout(&preview.cash_lines);
        for (y, h, size, text) in lines {
            let node = layout.text(
                effect,
                [0., y, CASH_COLUMN_WIDTH, h],
                text,
                (size, false, INK),
            );
            layout.commands.entity(node).insert(TextLayout::no_wrap());
        }
    }
}

fn payment_row(
    layout: &mut Layout,
    effect: Entity,
    top: f32,
    label: &str,
    [from, to]: [u8; 2],
    available: Option<[u8; 2]>,
    compact: bool,
) {
    let label_size = if compact { 16. } else { 17. };
    let value_size = if compact { 17. } else { 18. };
    layout.text(
        effect,
        [0., top + 1., 186., 20.],
        label,
        (label_size, false, INK),
    );
    layout.text(
        effect,
        [189., top, 92., 22.],
        format!("{from} → {to}"),
        (value_size, true, INK),
    );
    if let Some([from, to]) = available {
        layout.text(
            effect,
            [280., top, 110., 22.],
            format!("{from} → {to}"),
            (value_size, true, INK),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::lettering::{Face, line_width};
    use super::*;
    use crate::{CashHolder, Game};
    const FACTION: Faction = Faction::Directorio;

    /// 26July's Rally on card 17 with no Resource: Sierra Maestra's payment is stopped
    /// only by its cost, which a transfer would fund, so the popover says what it needs
    /// and names that remedy rather than an unsupported procedure (#563 review).
    #[test]
    fn a_payment_a_transfer_would_fund_names_its_need_and_remedy() {
        let mut game = Game::opening();
        game.apply("rally").unwrap();
        let view = game.observe();
        assert_eq!(view.resources[Faction::M26.index()], 0);
        let card = super::super::content(&view, "sierra-maestra", None).unwrap();
        let rally = card.rally.as_ref().unwrap();
        assert_eq!(rally.refusal, None);
        assert_eq!(card.rows[0].remedies, ["Request a Resource transfer"]);
        assert_eq!(card.rows[0].mark, Mark::NotYet);
    }

    /// Syndicate's Rally (#556) has two procedures, placing and flipping (R 3.3.1): its
    /// popover draws no Base exchange and is shorter by that row. Its flip needs an open
    /// Casino, and its standing is the header's: 15 Resources of the 31 it needs (R 7.2).
    #[test]
    fn syndicate_s_popover_has_no_base_exchange_and_shows_its_header_standing() {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
        ] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        let rows: Vec<_> = Procedure::rows(Faction::Syndicate, false)
            .map(|(procedure, _)| procedure)
            .collect();
        assert!(rows == [Procedure::Recruit, Procedure::Recover]);
        let standing = view
            .standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap();
        assert_eq!(standing.margin, -15);

        let matanzas = super::super::content(&view, "matanzas", None).unwrap();
        let rally = matanzas.rally.as_ref().unwrap();
        assert_eq!(rally.recovery, "Requires an open Casino.");
        assert_eq!(rally.preview.as_ref().unwrap().standing, Some([-15, -16]));
        // The line about Control and standing stays on one line in every space. The
        // control is a wording that a 4K capture showed wrapping onto Pay.
        let wide = |words: &str| lettering::width(words, 15., Naming::Names, &[false; 4]);
        assert!(wide("Government retains Control  ·  Syndicate standing -15 → -16") > 390.);
        let mut measured = 0;
        for space in &view.spaces {
            let card = super::super::content(&view, &space.id, None);
            let rally = card.as_ref().and_then(|card| card.rally.as_ref());
            if let Some(preview) = rally.and_then(|rally| rally.preview.as_ref()) {
                let line = control_line(preview, Faction::Syndicate);
                assert!(wide(&line) <= 390., "{}: {line}: {}", space.id, wide(&line));
                measured += 1;
                // Every Control change, at the lowest margins a payment can reach.
                let holders = [None, Some(Faction::Government), Some(Faction::M26)]
                    .into_iter()
                    .chain([Some(Faction::Directorio), Some(Faction::Syndicate)]);
                for from in holders.clone() {
                    for to in holders.clone().filter(|to| *to != from) {
                        let mut changed = preview.clone();
                        changed.control =
                            format!("Control: {} → {}.", control_name(from), control_name(to));
                        changed.standing = Some([-30, -31]);
                        let line = control_line(&changed, Faction::Syndicate);
                        assert!(wide(&line) <= 390., "{line}: {}", wide(&line));
                    }
                }
            }
        }
        assert_eq!(measured, 10, "every City and Province");
        let button = effect_top(Faction::Syndicate, false) + BASE_EFFECT_HEIGHT + BUTTON_GAP;
        assert_eq!(height(&matanzas), button + BUTTON_HEIGHT + BOTTOM_MARGIN);
        assert_eq!(effect_top(Faction::Directorio, false), EFFECT_TOP);
    }

    #[test]
    fn cash_holder_base_exchange_steps_through_holder_return_and_back_to_payment_preview() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::CAMAGUEY_RALLY_ACTIONS {
            game.apply(action).unwrap();
        }
        let cam_idx = game
            .spaces
            .iter()
            .position(|s| s.id == "camaguey-province")
            .unwrap();
        // Legal fixture: 3 Underground DR Guerrillas (2 holders: 2 Cash + 1 Cash; 1 non-holder)
        // + 1 Government Troop in Camagüey Province.
        game.available
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 1;
        game.spaces[cam_idx]
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == FACTION && p.kind == Kind::Guerrilla && p.state == State::Underground
            })
            .unwrap()
            .count += 1;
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
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });

        // 1. PaidRally popover distinguishes holders and offers "Choose Cash destinations".
        let view = game.observe();
        let two_act = "paid-rally:camaguey-province:base:2:holders:underground:1,underground:2";
        let card = super::super::content(&view, "camaguey-province", Some(two_act)).unwrap();
        assert_eq!(card.kind, CardKind::PaidRally);
        assert_eq!(
            card.rows[0].button.as_deref(),
            Some("Choose Cash destinations")
        );
        let rally = card.rally.as_ref().unwrap();
        assert!(rally.cash_step_note.is_some());
        let exchange_variants = rally.selected_variants(Procedure::Exchange).unwrap();
        let chips: Vec<String> = exchange_variants.iter().map(|o| o.variant().1).collect();
        assert_eq!(chips, ["U1+U", "U2+U", "U1+U2"]);
        let summaries: Vec<&str> = exchange_variants
            .iter()
            .map(|o| o.summary.as_deref().unwrap())
            .collect();
        assert_eq!(
            summaries,
            [
                "Underground (2 Cash) + 1 Underground.",
                "2nd Underground (1 Cash) + 1 Underground.",
                "Underground (2 Cash) + 2nd Underground (1 Cash).",
            ]
        );
        for summary in &summaries {
            assert!(!summary.contains("holder 1"), "{summary}");
            assert!(!summary.contains("Underground 1"), "{summary}");
            assert!(!summary.contains("Underground 2"), "{summary}");
        }

        // 2. Opening pending exchange switches Camagüey's popover to CardKind::HolderReturn (slot 1).
        game.apply(two_act).unwrap();
        // Where their owner transfers the Cash of both, nothing is left to ask about.
        let mut given = game.clone();
        for _ in 0..2 {
            let give =
                "cash-transfer:camaguey-province:directorio:underground:1:to:government:troops";
            let view = given.observe();
            let give = view
                .choices
                .iter()
                .find(|c| c.action().starts_with(give) && !c.action().contains(":amount:"));
            let give = give.unwrap();
            given.submit(FACTION, view.revision, &give.id).unwrap();
        }
        let card = super::super::content(&given.observe(), "camaguey-province", None).unwrap();
        let pending = card.rally.as_ref().unwrap().pending.as_ref().unwrap();
        assert_eq!(pending.summary, "Neither holds Cash now.");
        given.resources[FACTION.index()] = 0;
        let card = super::super::content(&given.observe(), "camaguey-province", None).unwrap();
        let pending = card.rally.as_ref().unwrap().pending.as_ref().unwrap();
        assert_eq!(
            pending.summary,
            "Neither holds Cash now · needs 1 Resource."
        );
        let view = game.observe();
        let slot1 = super::super::content(&view, "camaguey-province", None).unwrap();
        assert_eq!(slot1.kind, CardKind::HolderReturn);
        assert_eq!(slot1.title, "Camagüey Province · Cash destination 1 of 2");
        assert!(slot1.cancel);
        assert!(slot1.cancel_submit.is_some());
        let troops = "paid-rally:exchange:cash:1:government:troops";
        let slot1_chosen = super::super::content(&view, "camaguey-province", Some(troops)).unwrap();
        let row = slot1_chosen.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row.head, "Government Troops");
        assert_eq!(row.kind, "Government owns it");
        assert_eq!(row.button.as_deref(), Some("Choose · next holder"));

        // 3. Picking slot 1 advances to slot 2 CardKind::HolderReturn (with stacked Troop holder!).
        game.apply(troops).unwrap();
        let view = game.observe();
        let slot2 = super::super::content(&view, "camaguey-province", None).unwrap();
        assert_eq!(slot2.kind, CardKind::HolderReturn);
        assert_eq!(slot2.title, "Camagüey Province · Cash destination 2 of 2");
        let stack_troops = "paid-rally:exchange:cash:2:government:troops:1";
        let slot2_chosen =
            super::super::content(&view, "camaguey-province", Some(stack_troops)).unwrap();
        let row2 = slot2_chosen.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row2.head, "Government Troops · holding Cash");
        assert_eq!(row2.kind, "Government owns it");
        assert_eq!(row2.button.as_deref(), Some("Preview Base exchange"));

        // 4. Picking slot 2 returns to CardKind::PaidRally payment preview with both Cash lines!
        game.apply(stack_troops).unwrap();
        let view = game.observe();
        let ready = super::super::content(&view, "camaguey-province", None).unwrap();
        assert_eq!(ready.kind, CardKind::PaidRally);
        assert_eq!(
            ready.rows[0].button.as_deref(),
            Some("Pay 1  ·  Exchange for 1 Base")
        );
        let ready_rally = ready.rally.as_ref().unwrap();
        assert!(ready_rally.pending.is_some());
        let preview = ready_rally.preview.as_ref().unwrap();
        assert_eq!(
            preview.cash_lines,
            [
                "2 Cash → under Government's Troops, Government owns it",
                "1 Cash → under Government's Troops holding Cash, Government owns it",
            ]
        );
        let stops: Vec<String> = super::focusable(&ready, ready_rally)
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            stops,
            [
                "popover:exchange:rechoose",
                "popover:cancel",
                "popover:commit"
            ]
        );
    }

    /// Four Underground Guerrillas, two of them holding 2 and 1 Cash, and three Active ones, one
    /// holding 1, make 12 pairs, the most that leave different positions. Each has a chip with
    /// room for its name, on two lines, and the rest of the card moves down for the second.
    #[test]
    fn the_most_exchanges_stand_on_two_lines_with_room_for_each_name() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::CAMAGUEY_RALLY_ACTIONS {
            game.apply(action).unwrap();
        }
        let cam_idx = (game.spaces.iter())
            .position(|s| s.id == "camaguey-province")
            .unwrap();
        let space = &mut game.spaces[cam_idx];
        space.cash.clear();
        let own = |group: &Group| (group.faction, group.kind) == (FACTION, Kind::Guerrilla);
        space.pieces.retain(|group| !own(group));
        for (state, count, held) in [
            (State::Underground, 4, &[2, 1][..]),
            (State::Active, 3, &[1][..]),
        ] {
            let (faction, kind) = (FACTION, Kind::Guerrilla);
            space.pieces.push(Group {
                faction,
                kind,
                state,
                count,
            });
            space.cash.extend(held.iter().map(|&cash| CashHolder {
                faction,
                kind,
                state,
                cash,
            }));
        }
        let on_map = game.spaces.iter().flat_map(|space| &space.pieces);
        let on_map: u8 = on_map
            .filter(|group| own(group))
            .map(|group| group.count)
            .sum();
        let available = game.available.iter_mut().find(|group| own(group));
        available.unwrap().count = 15 - on_map;
        let view = game.observe();
        let mix = Some("paid-rally:camaguey-province:base:1");
        let card = super::super::content(&view, "camaguey-province", mix).unwrap();
        let rally = card.rally.as_ref().unwrap();
        let variants = rally.selected_variants(Procedure::Exchange).unwrap();
        assert_eq!(variants.len(), 12);
        assert_eq!(rally.more_chip_lines(), CHIP_LINE);
        let room = (345. - 8. * (CHIPS as f32 - 1.)) / CHIPS as f32;
        for option in variants {
            let (_, name) = option.variant();
            let wide = line_width(Face::Bold, 14.5, &name);
            assert!(wide <= room, "{name} is {wide} wide, with room for {room}");
        }
        assert!(rally.launder.is_some());
        assert_eq!(
            rally.effect_top(FACTION),
            EFFECT_TOP + LAUNDER_ROW + CHIP_LINE
        );
    }

    #[test]
    fn two_holder_cash_preview_attributes_available_accurately_and_wraps_within_bounds() {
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
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 1;
        game.spaces[cam_idx]
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == FACTION && p.kind == Kind::Guerrilla && p.state == State::Underground
            })
            .unwrap()
            .count += 1;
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
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        });
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        game.apply("paid-rally:camaguey-province:base:2:holders:underground:1,underground:2")
            .unwrap();

        // Case A: Holder 1 -> Cash Available, Holder 2 -> surviving Government Troops.
        // `(Cash Available 1 → 3)` MUST attach to holder 1's return line, NEVER to holder 2's!
        let mut mixed = game.clone();
        mixed.apply("paid-rally:exchange:cash:1:available").unwrap();
        mixed
            .apply("paid-rally:exchange:cash:2:government:troops")
            .unwrap();
        let mixed_card =
            super::super::content(&mixed.observe(), "camaguey-province", None).unwrap();
        let mixed_preview = mixed_card.rally.as_ref().unwrap().preview.as_ref().unwrap();
        assert_eq!(
            mixed_preview.cash_lines,
            [
                "2 Cash → back to Available (Cash Available 1 → 3)",
                "1 Cash → under Government's Troops, Government owns it",
            ]
        );
        assert!(!mixed_preview.cash_lines[1].contains("Cash Available"));

        // Case B: Both holders -> Cash Available puts the combined Cash Available change
        // on its own line rather than misattributing both holders' total to holder 2 alone.
        let mut both_avail = game.clone();
        both_avail
            .apply("paid-rally:exchange:cash:1:available")
            .unwrap();
        both_avail
            .apply("paid-rally:exchange:cash:2:available")
            .unwrap();
        let both_card =
            super::super::content(&both_avail.observe(), "camaguey-province", None).unwrap();
        let both_preview = both_card.rally.as_ref().unwrap().preview.as_ref().unwrap();
        assert_eq!(
            both_preview.cash_lines,
            [
                "2 Cash → back to Available",
                "1 Cash → back to Available",
                "Cash Available 1 → 4",
            ]
        );

        // Case C: Long 2-holder wrapped lines (e.g. stacked onto a 2nd holder) advance `y`
        // by measured wrapped line height without overlapping each other or the Pay button.
        let long_lines = vec![
            "2 Cash → under Government's Troops holding Cash, Government owns it".to_owned(),
            "1 Cash → under Directorio's 2nd Underground Guerrilla holding Cash, Directorio owns it"
                .to_owned(),
        ];
        let (laid, effect_h) = cash_lines_layout(&long_lines);
        assert!(
            laid.len() >= 3,
            "expected multi-line wrapping for long 2-holder lines: {laid:?}"
        );
        let col = Column {
            size: 13.,
            width: CASH_COLUMN_WIDTH,
            naming: Naming::Names,
        };
        for pair in laid.windows(2) {
            let (y0, h0, _, _) = &pair[0];
            let (y1, _, _, _) = &pair[1];
            assert!(
                y0 + h0 <= *y1,
                "wrapped Cash lines overlap: prev ({y0} + {h0}) > next ({y1})"
            );
        }
        for (_, _, _, text) in &laid {
            let w = col.width(text, &[false; 4]);
            assert!(
                w <= CASH_COLUMN_WIDTH + 0.5,
                "wrapped line exceeds column width ({w} > {CASH_COLUMN_WIDTH}): {text:?}"
            );
        }
        let (last_y, last_h, _, _) = laid.last().unwrap();
        assert!(
            last_y + last_h <= effect_h,
            "last Cash line ({last_y} + {last_h}) overflows effect height ({effect_h})"
        );
        let button_top = EFFECT_TOP + effect_h + BUTTON_GAP;
        assert!(EFFECT_TOP + effect_h < button_top);
        assert!(effect_h > BASE_EFFECT_HEIGHT);

        // Also check `height(&card)` accounts for the grown effect height on `both_card` and `mixed_card`.
        for card in [&mixed_card, &both_card] {
            let lines = &card
                .rally
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .cash_lines;
            let (laid, eh) = cash_lines_layout(lines);
            let (ly, lh, _, _) = laid.last().unwrap();
            assert!(ly + lh <= eh);
            let btn_top = EFFECT_TOP + eh + BUTTON_GAP;
            assert!(btn_top + BUTTON_HEIGHT + BOTTOM_MARGIN <= height(card));
        }
    }
}
