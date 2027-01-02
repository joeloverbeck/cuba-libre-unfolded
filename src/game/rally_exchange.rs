//! A Rally's exchange of 2 Guerrillas for a Base (R 3.3.1) while some of them hold Cash: their
//! faction says where it goes before the exchange commits (R 4.5.2). A paid Rally and *Alberto
//! Bayo*'s free one both exchange here.
use super::cash::{
    CASH_MOVES, CashMoved, DestinationStage, Exchange, ExchangeWalk, Gone, PendingHolderCash,
    Piece, Replaced, cash_words, destinations, exchange_follows, no_own_holder_left,
};
use super::rally::guerrilla;
use super::*;
use crate::game::pile_facts::ordinal;

/// The rules every step of a pending Base exchange falls under: Rally's Base (3.3.1)
/// and the returned holders' Cash (4.5.2).
const RULE: &str = "R 3.3.1, 4.5.2";
const HOLDERS: &str = ":holders:";
const CASH: &str = "exchange:cash:";
const RECHOOSE: &str = "exchange:rechoose";
const CANCEL: &str = "exchange:cancel";
const COMMIT: &str = "exchange:commit";

/// A decision about an exchange that returns Cash holders. Its id begins `paid-rally:` in a paid
/// Rally and `rally:` in a free one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExchangeStep<'a> {
    /// `<space>:base:<n>:holders:<spec>`: open the exchange of `underground` Underground and
    /// `2 - underground` Active Guerrillas with these holders among them. `<spec>` lists 1 or 2
    /// `<underground|active>:<k>` in canonical order (Underground before Active, ascending
    /// 1-based ordinal).
    Open {
        space: &'a str,
        underground: u8,
        holders: Vec<(State, u8)>,
    },
    /// `exchange:cash:<slot>:<destination>`: where the Cash of the id's `<slot>`-th holder goes, by
    /// the destination's slug. The id counts from 1, and `slot` here from 0.
    Cash {
        slot: usize,
        destination: &'a str,
    },
    Rechoose,
    Cancel,
    Commit,
}

impl<'a> ExchangeStep<'a> {
    pub(crate) fn parse(action: &'a str) -> Option<Self> {
        let paid = action.strip_prefix(paid_rally::PAYMENT);
        let step = paid.or_else(|| action.strip_prefix(rally::PREFIX))?;
        if let Some(cash) = step.strip_prefix(CASH) {
            let (slot, destination) = cash.split_once(':')?;
            let slot: usize = slot.parse().ok().filter(|s| matches!(s, 1 | 2))?;
            let slot = slot - 1;
            return (!destination.is_empty()).then_some(Self::Cash { slot, destination });
        }
        match step {
            RECHOOSE => Some(Self::Rechoose),
            CANCEL => Some(Self::Cancel),
            COMMIT => Some(Self::Commit),
            _ => Self::opening(step),
        }
    }

    fn opening(step: &'a str) -> Option<Self> {
        let (exchange, spec) = step.split_once(HOLDERS)?;
        let (space, action) = rally::procedure(exchange)?;
        let RallyAction::ReplaceWithBase {
            underground,
            active,
        } = action
        else {
            return None;
        };
        let mut holders = Vec::new();
        for item in spec.split(',') {
            let (face, k) = item.split_once(':')?;
            let state = parse_state(face)?;
            let k: u8 = k.parse().ok().filter(|k| *k > 0)?;
            holders.push((state, k));
        }
        if holders.len() > 2 {
            return None;
        }
        if let [a, b] = holders[..]
            && (state_rank(a.0), a.1) >= (state_rank(b.0), b.1)
        {
            return None;
        }
        let returned = |face| holders.iter().filter(|(state, _)| *state == face).count();
        if returned(State::Underground) > usize::from(underground)
            || returned(State::Active) > usize::from(active)
        {
            return None;
        }
        Some(Self::Open {
            space,
            underground,
            holders,
        })
    }

    /// The exchange that it opens.
    #[cfg(feature = "tabletop")]
    pub(crate) fn opens(&self) -> Option<RallyAction> {
        let &Self::Open { underground, .. } = self else {
            return None;
        };
        Some(RallyAction::ReplaceWithBase {
            underground,
            active: 2 - underground,
        })
    }
}

fn state_slug(state: State) -> &'static str {
    match state {
        State::Underground => "underground",
        State::Active => "active",
        _ => unreachable!("Guerrillas are Underground or Active"),
    }
}

fn parse_state(word: &str) -> Option<State> {
    match word {
        "underground" => Some(State::Underground),
        "active" => Some(State::Active),
        _ => None,
    }
}

fn state_rank(state: State) -> u8 {
    match state {
        State::Underground => 0,
        State::Active => 1,
        _ => 2,
    }
}

/// A Base exchange that is open because 1 or 2 of its Guerrillas hold Cash. Opening it commits no
/// payment, piece move or Cash change; choosing Cash destinations previews the whole exchange, and
/// committing pays what the Rally costs, returns both Guerrillas, places the Base and moves all
/// affected Cash together. Cancel discards it without changing the position.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingExchange {
    pub space: String,
    pub underground: u8,
    pub active: u8,
    pub holders: Vec<PendingHolderCash>,
}

impl PendingExchange {
    /// How many of `faction`'s Guerrillas return, by face.
    fn returns(&self, faction: Faction) -> [(Piece, u8); 2] {
        [
            (guerrilla(faction, State::Underground), self.underground),
            (guerrilla(faction, State::Active), self.active),
        ]
    }

    pub fn action(&self) -> RallyAction {
        RallyAction::ReplaceWithBase {
            underground: self.underground,
            active: self.active,
        }
    }

    /// 0-based index of the first returned holder still awaiting a Cash destination.
    pub fn next_unassigned(&self) -> Option<usize> {
        self.holders.iter().position(|h| h.destination.is_none())
    }
}

/// One way to exchange 2 Guerrillas in a space for a Base.
pub(super) struct ExchangeRow {
    /// `<space>:base:<n>`, with `:holders:<spec>` where holders are among them.
    pub step: String,
    pub action: RallyAction,
    /// What it replaces, in a sentence.
    pub label: String,
    /// What each of the two holds, in the order in which `action` names them, where some hold
    /// Cash: "2 Cash, no Cash".
    pub pick: Option<String>,
    /// What opening it asks, where holders are among them. The others commit at once.
    pub asks: Option<String>,
}

/// Every way to exchange 2 of `faction`'s Guerrillas in `space` for one of its `available_bases`
/// that leaves another position, those with the fewest holders of each mix of faces first.
pub(super) fn exchange_rows(
    space: &Space,
    faction: Faction,
    available_bases: u8,
) -> Vec<ExchangeRow> {
    let mut rows = vec![];
    for exchange in rally::base_exchanges(space, faction, available_bases) {
        let RallyAction::ReplaceWithBase { underground, .. } = exchange else {
            unreachable!("A Base exchange replaces Guerrillas")
        };
        let face = |first: bool| match (underground, first) {
            (2, _) | (1, true) => guerrilla(faction, State::Underground),
            _ => guerrilla(faction, State::Active),
        };
        let (first, second) = (face(true), face(false));
        let step = format!("{}:base:{underground}", space.id);
        let some_hold = [first, second]
            .iter()
            .any(|&piece| !space.holders_of(piece).is_empty());
        for pair in Replaced::pairs(space, first, second) {
            let held = pair.iter().filter_map(|replaced| {
                let (k, cash) = replaced.holder?;
                Some((replaced.piece.2, k, cash))
            });
            let held: Vec<(State, u8, u8)> = held.collect();
            let each = pair.map(|replaced| match replaced.holder {
                Some((_, cash)) => cash_words(cash),
                None => "no Cash".to_owned(),
            });
            let pick = some_hold.then(|| match held.is_empty() {
                true => "no Cash".to_owned(),
                false => each.join(", "),
            });
            let ([a, b], next) = match held.as_slice() {
                [] => {
                    let mut label = exchange.description();
                    if some_hold {
                        label += " · holding no Cash";
                    }
                    rows.push(ExchangeRow {
                        step: step.clone(),
                        action: exchange,
                        label,
                        pick,
                        asks: None,
                    });
                    continue;
                }
                &[(state, k, cash)] => {
                    let other = pair.iter().find(|replaced| replaced.holder.is_none());
                    let other = match other.expect("one of the two holds no Cash").piece.2 {
                        State::Underground => "1 Underground Guerrilla holding no Cash",
                        _ => "1 Active Guerrilla holding no Cash",
                    };
                    let next = format!(
                        "choose where its {} goes in {} or to",
                        cash_words(cash),
                        space.name
                    );
                    ([holder_phrase(state, k, cash), other.to_owned()], next)
                }
                held => {
                    let next = format!(
                        "choose Cash destinations for both holders in {} or",
                        space.name
                    );
                    let phrase = |(state, k, cash)| holder_phrase(state, k, cash);
                    ([held[0], held[1]].map(phrase), next)
                }
            };
            let spec = held
                .iter()
                .map(|&(state, k, _)| format!("{}:{k}", state_slug(state)));
            let spec = spec.collect::<Vec<_>>().join(",");
            rows.push(ExchangeRow {
                step: format!("{step}{HOLDERS}{spec}"),
                action: exchange,
                label: format!("Replace {a} and {b} with a Base"),
                pick,
                asks: Some(format!(
                    "Returns {a} and {b} for 1 Base. Next, {next} Cash Available"
                )),
            });
        }
    }
    rows
}

fn holder_phrase(state: State, k: u8, cash: u8) -> String {
    let face = match state {
        State::Underground => "Underground",
        State::Active => "Active",
        _ => "",
    };
    if k == 1 {
        format!("the {face} Guerrilla holding {}", cash_words(cash))
    } else {
        format!(
            "the {} {face} Guerrilla holding {}",
            ordinal(k),
            cash_words(cash)
        )
    }
}

/// The refusal that destination submission and confirmation give where `walk` stopped, with
/// `unassigned` for a slot still awaiting its destination.
fn walk_refusal(walk: &ExchangeWalk, unassigned: &str) -> Option<String> {
    let space_name = &walk.space.name;
    match walk.stage {
        DestinationStage::Walked => None,
        DestinationStage::Unassigned(_) => Some(unassigned.into()),
        DestinationStage::Obsolete { slot, marked: true } => Some(format!(
            "{space_name}: the chosen Cash destination for the {} returned holder is obsolete after a board change. Change Cash destinations or cancel (R 4.5.2).",
            ordinal(slot as u8 + 1)
        )),
        DestinationStage::Obsolete { marked: false, .. } => Some(format!(
            "{space_name}: the chosen Cash destination is no longer in the space. Change Cash destinations or cancel (R 4.5.2)."
        )),
    }
}

/// The Rally that is open, as one that may exchange Guerrillas for a Base.
struct Exchanging {
    faction: Faction,
    /// What a space costs it.
    cost: u8,
    /// What its choices' ids begin with.
    ids: &'static str,
}

impl Exchanging {
    fn id(&self, step: &str) -> String {
        format!("{}{step}", self.ids)
    }

    /// The label of its exchange's commit.
    fn commit(&self) -> String {
        match self.cost {
            0 => "Exchange for 1 Base".to_owned(),
            cost => format!("Pay {cost} · Exchange for 1 Base"),
        }
    }
}

const NOT_OPEN: &str = "Rally is not open.";
const NOT_PENDING: &str = "No Base exchange is pending.";

impl Game {
    fn exchanging(&self) -> Option<Exchanging> {
        if let Some(rally) = self.operations.rally() {
            let cost = if self.operations.free() || rally.ahead.is_some() {
                0
            } else {
                paid_rally::COST
            };
            return Some(Exchanging {
                faction: rally.faction,
                cost,
                ids: paid_rally::PAYMENT,
            });
        }
        let rally = self.operations.event_rally()?;
        Some(Exchanging {
            faction: rally.beneficiary,
            cost: 0,
            ids: rally::PREFIX,
        })
    }

    /// The Base exchange that waits for its Cash destinations or its commit.
    pub(super) fn pending_exchange(&self) -> Option<&PendingExchange> {
        match self.operations.rally() {
            Some(rally) => rally.pending_exchange.as_ref(),
            None => self.operations.event_rally()?.pending_exchange.as_ref(),
        }
    }

    fn pending_exchange_mut(&mut self) -> Option<&mut Option<PendingExchange>> {
        if self.operations.rally().is_some() {
            return Some(&mut self.operations.rally_mut()?.pending_exchange);
        }
        Some(&mut self.operations.event_rally_mut()?.pending_exchange)
    }

    /// Why the open Rally cannot be made in `space`, or `None` where it can.
    fn exchange_space_refusal(&self, space: &Space) -> Option<String> {
        if let Some(rally) = self.operations.rally() {
            return rally.space_refusal(space);
        }
        let rally = self.operations.event_rally()?;
        let mut open = rally.remaining_spaces(&self.spaces);
        (!open.any(|open| open.id == space.id)).then(|| {
            format!(
                "{} has no {} Base now, so the free Rally does not reach it (R 5.5). Cancel the pending Base exchange.",
                space.name,
                rally.beneficiary.name()
            )
        })
    }

    /// The pending exchange walked over its first `slots` chosen Cash destinations, or the refusal
    /// where its Guerrillas or the exchange itself no longer apply.
    fn walk_pending_exchange(
        &self,
        pending: &PendingExchange,
        slots: usize,
    ) -> Result<ExchangeWalk, String> {
        let faction = self.exchanging().ok_or(NOT_OPEN)?.faction;
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == pending.space)
            .ok_or("Unknown Rally space.")?;
        let eff = self.effective_space(space);
        if let Some(reason) = self.exchange_space_refusal(&eff) {
            return Err(reason);
        }
        if eff.ordinary_base_capacity() == 0 {
            return Err(format!(
                "{}: already at the 2-Base stacking limit (R 1.4.2). Cancel the pending Base exchange.",
                eff.name
            ));
        }
        if total(&self.available, faction, Kind::Base) == 0 {
            return Err(format!(
                "No {} Base in Available Forces (R 1.4.1). Cancel the pending Base exchange.",
                faction.name()
            ));
        }
        let exchange = Exchange {
            space: &eff,
            returns: pending.returns(faction),
            holders: &pending.holders,
        };
        exchange.walk(slots).map_err(|gone| match gone {
            Gone::Removed => format!(
                "{}: a selected Cash holder was removed after this Base exchange opened. Cancel the pending Base exchange (R 4.5.2).",
                space.name
            ),
            Gone::Absent => format!(
                "{}: a selected Cash holder is no longer on the board. Cancel the pending Base exchange (R 4.5.2).",
                space.name
            ),
            Gone::TooFew => format!(
                "{}: fewer than 2 qualifying {} Guerrillas remain for this Base exchange. Cancel the pending Base exchange (R 3.3.1).",
                space.name,
                faction.name()
            ),
        })
    }

    /// Walks every chosen Cash destination in `pending`, or refuses where one is still missing.
    fn validate_pending_commit(&self, pending: &PendingExchange) -> Result<ExchangeWalk, String> {
        let walk = self.walk_pending_exchange(pending, pending.holders.len())?;
        let missing =
            "Choose a Cash destination for every returned holder before confirming (R 4.5.2).";
        match walk_refusal(&walk, missing) {
            Some(reason) => Err(reason),
            None => Ok(walk),
        }
    }

    pub(super) fn pending_exchange_choices(&self, pending: &PendingExchange) -> Vec<Choice> {
        let rally = self.exchanging().expect("the exchange's Rally is open");
        let faction = rally.faction;
        let name = faction.name();
        let mut choices = Vec::new();
        let space = self.space_named(&pending.space);
        let plural_dest = if pending.holders.len() > 1 {
            "Change Cash destinations"
        } else {
            "Change Cash destination"
        };
        match self.walk_pending_exchange(pending, pending.holders.len()) {
            Err(reason) => {
                choices.push(
                    self.offer(&rally.id(COMMIT), rally.commit(), false, RULE, reason)
                        .at(&pending.space, true),
                );
            }
            Ok(walk) => match walk.stage {
                DestinationStage::Obsolete { slot, .. } => {
                    let reason = format!(
                        "{}: the chosen Cash destination{} is no longer legal after a board change. Change Cash destination or cancel (R 4.5.2).",
                        space.name,
                        if pending.holders.len() > 1 {
                            format!(" for the {} returned holder", ordinal(slot as u8 + 1))
                        } else {
                            String::new()
                        }
                    );
                    choices.push(
                        self.offer(&rally.id(COMMIT), rally.commit(), false, RULE, reason)
                            .at(&pending.space, true),
                    );
                    choices.push(self.offer(
                        &rally.id(RECHOOSE),
                        plural_dest,
                        true,
                        RULE,
                        "Clear the obsolete destination and choose surviving recipients again (R 4.5.2).",
                    ));
                }
                DestinationStage::Unassigned(slot) => {
                    let live_cash = walk.cash[slot];
                    let dests = destinations(&walk.space);
                    let warning = if dests.len() > 1 {
                        no_own_holder_left(&walk.space, faction)
                    } else {
                        None
                    };
                    let step_note = if pending.holders.len() > 1 {
                        format!(
                            "Cash destination {} of {} ({})",
                            slot + 1,
                            pending.holders.len(),
                            cash_words(live_cash)
                        )
                    } else {
                        format!("Returned Guerrilla holds {}", cash_words(live_cash))
                    };
                    for dest in dests {
                        let action = rally.id(&format!("{CASH}{}:{}", slot + 1, dest.slug()));
                        let (label, outcome) = match &dest {
                            CashDestination::Available => (
                                "Remove the Cash to Available".to_owned(),
                                format!("{} goes back to Available", cash_words(live_cash)),
                            ),
                            CashDestination::Holder(p) => (
                                p.row_label(),
                                format!(
                                    "{} goes {}, and {} owns it",
                                    cash_words(live_cash),
                                    p.under(),
                                    p.faction.name()
                                ),
                            ),
                        };
                        choices.push(
                            self.offer(
                                &action,
                                label,
                                true,
                                "R 4.5.2",
                                Said::words(format!(
                                    "{} · {step_note}: {outcome} (R 4.5.2). Nothing commits until you confirm the Base exchange.",
                                    space.name
                                ))
                                .then_any(Gist::NoHolderStays, warning.clone()),
                            )
                            .at(&pending.space, true),
                        );
                    }
                    if slot > 0 {
                        choices.push(self.offer(
                            &rally.id(RECHOOSE),
                            plural_dest,
                            true,
                            RULE,
                            "Clear earlier Cash destination selection and choose again (R 4.5.2).",
                        ));
                    }
                }
                DestinationStage::Walked => {
                    let can_pay = self.resources[faction.index()] >= rally.cost;
                    let summary: Vec<String> = pending
                        .holders
                        .iter()
                        .zip(&walk.cash)
                        .filter_map(|(h, &cash)| {
                            let dest = h.destination.as_ref()?;
                            Some(match dest {
                                CashDestination::Available => {
                                    format!("{} to Available", cash_words(cash))
                                }
                                CashDestination::Holder(p) => format!(
                                    "{} {} ({} owns it)",
                                    cash_words(cash),
                                    p.under(),
                                    p.faction.name()
                                ),
                            })
                        })
                        .collect();
                    // A holder whose Cash moved since returns without any (R 4.5.2).
                    let cash = match summary.as_slice() {
                        [] => String::new(),
                        moves => format!(" · Cash: {}", moves.join("; ")),
                    };
                    let payment = if can_pay {
                        let returns = match rally.cost {
                            0 => "Return".to_owned(),
                            cost => format!("Pay {}, return", resources(cost)),
                        };
                        if summary.is_empty() {
                            format!("R 3.3.1. {returns} both Guerrillas and place 1 Base.")
                        } else {
                            format!(
                                "R 3.3.1, 4.5.2. {returns} both Guerrillas, place 1 Base and move all affected Cash together."
                            )
                        }
                    } else {
                        format!("R 3.3.1. Needs 1 {name} Resource.")
                    };
                    choices.push(
                        self.offer(
                            &rally.id(COMMIT),
                            rally.commit(),
                            can_pay,
                            RULE,
                            Said::words(format!(
                                "{} · {}{cash}.",
                                space.name,
                                pending.action().description(),
                            ))
                            .line(payment),
                        )
                        .at(&pending.space, true)
                        .stopped_by_cost(!can_pay),
                    );
                    if !summary.is_empty() {
                        choices.push(self.offer(
                            &rally.id(RECHOOSE),
                            plural_dest,
                            true,
                            RULE,
                            "Reopen Cash destination selection without cancelling the Base exchange (R 4.5.2).",
                        ));
                    }
                }
            },
        }
        choices.push(self.offer(
            &rally.id(CANCEL),
            "Cancel Base exchange",
            true,
            RULE,
            "Discard the pending Base exchange and its Cash destination choices. No Resources, pieces or Cash move.",
        ));
        choices
    }

    /// Why `space` is in its map state while a Base exchange is open.
    pub(super) fn exchange_space_reason(&self, space: &Space) -> Option<String> {
        let (rally, pending) = (self.exchanging()?, self.pending_exchange()?);
        if pending.space != space.id {
            return Some("Pending exchange open.".into());
        }
        let walk = self.walk_pending_exchange(pending, pending.holders.len());
        Some(match walk.map(|walk| walk.stage) {
            Err(_) => "Pending exchange obsolete.".into(),
            Ok(DestinationStage::Obsolete { .. }) => "Cash destination obsolete.".into(),
            Ok(DestinationStage::Unassigned(_)) => "Choose Cash destination.".into(),
            Ok(DestinationStage::Walked) if self.resources[rally.faction.index()] < rally.cost => {
                format!("Needs 1 {} Resource.", rally.faction.name())
            }
            Ok(DestinationStage::Walked) => "Confirm Base exchange.".into(),
        })
    }

    /// Takes `step` of the open Rally's Base exchange.
    pub(super) fn apply_exchange_step(&mut self, step: ExchangeStep) -> Result<(), String> {
        match step {
            ExchangeStep::Open {
                space,
                underground,
                holders,
            } => self.open_exchange(space, underground, holders),
            ExchangeStep::Cash { slot, destination } => {
                self.choose_exchange_cash(slot, destination)
            }
            ExchangeStep::Rechoose => {
                let pending = self.pending_exchange_mut().ok_or(NOT_OPEN)?;
                for holder in &mut pending.as_mut().ok_or(NOT_PENDING)?.holders {
                    holder.ask_again();
                }
                Ok(())
            }
            ExchangeStep::Cancel => {
                let pending = self.pending_exchange_mut().ok_or(NOT_OPEN)?;
                pending.take().map(|_| ()).ok_or(NOT_PENDING.into())
            }
            ExchangeStep::Commit => self.commit_exchange(),
        }
    }

    fn open_exchange(
        &mut self,
        space_id: &str,
        underground: u8,
        holder_specs: Vec<(State, u8)>,
    ) -> Result<(), String> {
        let faction = self.exchanging().ok_or(NOT_OPEN)?.faction;
        let active = 2 - underground;
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == space_id)
            .ok_or("Unknown Rally space.")?;
        let eff = self.effective_space(space);
        let there =
            |&(state, k): &(State, u8)| eff.holder_index(guerrilla(faction, state), k).is_some();
        if !holder_specs.iter().all(there) {
            return Err("Selected Cash holder is not on the board (R 4.5.2).".into());
        }
        let holders = holder_specs.into_iter();
        let holders = holders
            .map(|(state, k)| PendingHolderCash::new(guerrilla(faction, state), k))
            .collect();
        let pending = PendingExchange {
            space: space_id.into(),
            underground,
            active,
            holders,
        };
        self.walk_pending_exchange(&pending, 0)?;
        *self.pending_exchange_mut().expect("Rally is open") = Some(pending);
        Ok(())
    }

    fn choose_exchange_cash(&mut self, slot: usize, slug: &str) -> Result<(), String> {
        let pending = self.pending_exchange().ok_or(NOT_PENDING)?;
        if slot >= pending.holders.len() {
            return Err("Unknown holder slot in pending Base exchange.".into());
        }
        let dest = CashDestination::parse(&pending.space, slug)
            .ok_or("Bases and Casinos cannot hold Cash, and Cash must stay in the same space or return to Available (R 1.4, 4.5.2).")?;
        let walk = self.walk_pending_exchange(pending, slot)?;
        let earlier = "Choose the earlier holder's Cash destination first (R 4.5.2).";
        if let Some(reason) = walk_refusal(&walk, earlier) {
            return Err(reason);
        }
        if !destinations(&walk.space).contains(&dest) {
            return Err(
                "Cash must move to a surviving Guerrilla or cube in the same space, or to Cash Available (R 4.5.2)."
                    .into(),
            );
        }
        let pending = self.pending_exchange_mut().and_then(Option::as_mut);
        let pending = pending.expect("Pending exchange is open");
        pending.holders[slot].destination = Some(dest);
        pending.holders[slot].destination_obsolete = false;
        // Changing an earlier holder clears any later holder's destination so it re-evaluates
        // against the updated surviving space.
        for later in &mut pending.holders[(slot + 1)..] {
            later.ask_again();
        }
        Ok(())
    }

    fn commit_exchange(&mut self) -> Result<(), String> {
        let Exchanging { faction, cost, .. } = self.exchanging().ok_or(NOT_OPEN)?;
        if self.resources[faction.index()] < cost {
            return Err(format!("R 3.3.1. Needs 1 {} Resource.", faction.name()));
        }
        let pending = self.pending_exchange().ok_or(NOT_PENDING)?.clone();
        let walk = self.validate_pending_commit(&pending)?;
        let space_name = self.space_named(&pending.space).name.clone();
        let cash_moves = (pending.holders.iter().zip(&walk.cash))
            .map(|(holder, &cash)| ReturnedCash {
                space: space_name.clone(),
                cash,
                owner: faction,
                kind: Kind::Guerrilla,
                destination: (holder.destination.clone()).expect("a walked slot has one"),
            })
            .collect();
        let step = RallyResolution {
            space: pending.space.clone(),
            action: pending.action(),
            paid: if self.operations.free() {
                0
            } else {
                paid_rally::COST
            },
            cash_moves,
            carried_cash: 0,
        };
        // The pieces change first, since that can still be refused.
        self.change_rally_pieces(faction, &step)?;
        let mut spaces = self.spaces.iter_mut();
        let space = spaces.find(|space| space.id == pending.space);
        space.expect("Validated Rally space").cash = walk.space.cash;
        *self.pending_exchange_mut().expect("Rally is open") = None;
        if let Some(rally) = self.operations.rally_mut() {
            let paid_before = rally.ahead.take().is_some();
            rally.resolutions.push(step);
            if !paid_before {
                self.operations.pay(cost, &mut self.resources);
            }
        } else {
            self.record_free_rally(step);
        }
        Ok(())
    }

    /// Why a step of a Base exchange that is not offered was refused, or an exchange that would
    /// replace a holder without asking about its Cash (for `Game::submit` fallback messages).
    pub(super) fn exchange_refusal(&self, action: &str) -> Option<String> {
        let faction = self.exchanging()?.faction;
        let step = ExchangeStep::parse(action);
        if let Some(ExchangeStep::Cash {
            slot,
            destination: slug,
        }) = step
        {
            let pending = self.pending_exchange()?;
            if slug.contains(":base") || slug.contains("casino") {
                return Some("Bases and Casinos cannot hold Cash (R 1.4, 4.5.2).".into());
            }
            if slot >= pending.holders.len() {
                return Some("Unknown holder slot in pending Base exchange (R 4.5.2).".into());
            }
            if CashDestination::parse(&pending.space, slug).is_none() {
                return Some("Bases and Casinos cannot hold Cash, and Cash must move to a surviving Guerrilla or cube in the same space or to Available (R 1.4, 4.5.2).".into());
            }
            return Some("Cash must move to a surviving Guerrilla or cube in the same space, or to Cash Available (R 4.5.2).".into());
        }
        if step == Some(ExchangeStep::Commit) {
            return self.validate_pending_commit(self.pending_exchange()?).err();
        }
        if let Some((
            space_id,
            RallyAction::ReplaceWithBase {
                underground,
                active,
            },
        )) = action
            .strip_prefix(self.exchanging()?.ids)
            .and_then(rally::procedure)
        {
            let space = self.effective_space(self.spaces.iter().find(|s| s.id == space_id)?);
            let replaced = [
                (guerrilla(faction, State::Underground), underground),
                (guerrilla(faction, State::Active), active),
            ];
            if replaced.iter().all(|&(piece, n)| space.count(piece) >= n)
                && replaced.iter().any(|&(piece, n)| space.free(piece) < n)
            {
                return Some(
                    "R 4.5.2: choose the Cash-holding Guerrilla(s) to return and where their Cash goes."
                        .into(),
                );
            }
        }
        None
    }

    /// Keeps a pending Base exchange with the Guerrillas that it chose once Cash has moved in its
    /// space.
    pub(in crate::game) fn rally_follows(&mut self, moved: &CashMoved) {
        let Some(Exchanging { faction, .. }) = self.exchanging() else {
            return;
        };
        let space = self.space_named(&moved.from.space).clone();
        if let Some(Some(pending)) = self.pending_exchange_mut()
            && pending.space == space.id
        {
            let returns = pending.returns(faction);
            exchange_follows(&mut pending.holders, returns, &space, moved);
        }
    }

    /// Notes for a voluntary-removal preview during Rally when removing pieces
    /// would make a pending Base exchange or its chosen Cash destination obsolete.
    pub(super) fn exchange_removal_notes(&self, after: &Game) -> Vec<String> {
        let (Some(before_pending), Some(after_pending)) =
            (self.pending_exchange(), after.pending_exchange())
        else {
            return vec![];
        };
        let space_name = &after.space_named(&after_pending.space).name;
        // The faction that returns its pieces need not be the one that Rallies: the Event's
        // executor returns its own during the free Rally.
        let whose = self.exchanging().map_or("", |rally| rally.faction.name());
        let holders_were_ok = self.walk_pending_exchange(before_pending, 0).is_ok();
        let holders_now_ok = after.walk_pending_exchange(after_pending, 0).is_ok();
        if holders_were_ok && !holders_now_ok {
            return vec![format!(
                "After Done, {whose}'s pending Base exchange in {space_name} will be obsolete and must be cancelled."
            )];
        }
        let commit_was_ok = self.validate_pending_commit(before_pending).is_ok();
        let commit_now_ok = after.validate_pending_commit(after_pending).is_ok();
        if commit_was_ok && !commit_now_ok {
            return vec![format!(
                "After Done, {whose}'s chosen Cash destination for its pending Base exchange in {space_name} will be obsolete and must be replaced or cancelled."
            )];
        }
        vec![]
    }

    /// Each returned holder's Cash and chosen destination for an exchange's commit (R 4.5.2).
    fn exchanged_holders(&self, action: &str) -> Option<(&str, Vec<(u8, CashDestination)>)> {
        if ExchangeStep::parse(action)? != ExchangeStep::Commit {
            return None;
        }
        let pending = self.pending_exchange()?;
        let walk = self.validate_pending_commit(pending).ok()?;
        let to = pending.holders.iter().map(|holder| &holder.destination);
        let holders = (walk.cash.into_iter().zip(to))
            .filter_map(|(cash, to)| Some((cash, to.clone()?)))
            .collect();
        Some((&pending.space, holders))
    }

    /// The Cash that an exchange's commit moves, holder by holder, and where each goes
    /// (R 4.5.2).
    pub(super) fn exchanged_cash(&self, after: &Game, action: &str) -> Option<ExchangedCash> {
        let (_, holders) = self.exchanged_holders(action)?;
        Some(ExchangedCash {
            holders,
            available: [self.cash_available(), after.cash_available()],
        })
    }

    /// Per-holder Cash movement ON COMMIT items for an exchange's commit (spec #353,
    /// R 4.5.2). `Game::on_commit` appends the combined Cash Available balance change once.
    pub(super) fn exchange_cash_items(&self, action: &str) -> Vec<ResultItem> {
        let Some((space, holders)) = self.exchanged_holders(action) else {
            return vec![];
        };
        let name = &self.space_named(space).name;
        (holders.iter())
            .map(|(cash, to)| results::cash_item(name, *cash, to))
            .collect()
    }

    /// Rule notes for the Cash that an exchange's commit moves (R 4.5.2).
    pub(super) fn exchange_notes(&self) -> Vec<String> {
        let mut notes = vec![CASH_MOVES.to_owned()];
        // Walking no slot gives the space after the exchange's removals alone.
        if let Some(Exchanging { faction, .. }) = self.exchanging()
            && let Some(pending) = self.pending_exchange()
            && let Ok(walk) = self.walk_pending_exchange(pending, 0)
            && destinations(&walk.space).len() > 1
        {
            notes.extend(no_own_holder_left(&walk.space, faction));
        }
        notes
    }
}
