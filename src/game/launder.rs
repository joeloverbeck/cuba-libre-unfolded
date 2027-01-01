//! Launder (R 2.3.6, 4.5.2): a 1st or 2nd Eligible faction that pays Resources for an Operation
//! and uses no Special Activity may remove 1 of its Cash markers to play an additional, free,
//! Limited Operation at once.
//!
//! Government plays it inside its Operation, at any point after that has paid (#806). Its first
//! Operation waits below the free one in [`Operations`](super::operation::Operations) and goes
//! on where it stopped. The marker stays where it is until the free Operation's first effect,
//! so Government may go back until then. The insurgents are only told of their Launder, after a
//! paid Rally.
use super::paid_rally::{DECLINE_LAUNDER, LAUNDER_OTHER, LAUNDER_OWN};
use super::*;

/// The rules a Launder falls under: Launder after an Operation without a Special Activity
/// (2.3.6), with a Cash marker (4.5.2).
const LAUNDER_RULE: &str = "R 2.3.6, 4.5.2";
const BACK_RULE: &str = "R 2.3.6 · local policy";
const POLICY: &str = "local policy, #806";

/// Opens Government's Launder in its Operation.
pub(crate) const OPEN: &str = "launder";
/// `launder:assault:<space>`: pays for that space of an Assault, and opens it before the space
/// is resolved.
pub(crate) const ASSAULT: &str = "launder:assault:";
/// Closes it again, before the free Operation is chosen.
pub(crate) const BACK: &str = "launder:back";
/// `launder:cash:<space>:<holder>`: the piece whose Cash pays for it.
pub(crate) const CASH: &str = "launder:cash:";

const FACTION: Faction = Faction::Government;

/// The Launder of an Operation, as far as it has gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Launder {
    /// Its faction chooses which of its Cash markers leaves.
    ChoosingCash,
    /// The marker is chosen and still on the map. The free Operation is being chosen, or is
    /// open and has had no effect yet.
    Chosen(LaunderedCash),
    /// The free Operation has had its first effect, and the marker has left with it.
    Spent(LaunderedCash),
}

/// The Cash marker that a Launder removes: the piece that holds it, and how much Cash that
/// piece holds before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunderedCash {
    pub from: CashPlacement,
    pub held: u8,
}

/// What a Launder is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LaunderPhase {
    ChoosingCash,
    ChoosingOperation,
    /// The free Operation is open.
    Playing,
    /// The free Operation has finished.
    Done,
}

/// Government's Launder, from its opening until the card turns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaunderView {
    /// The Operation that it interrupts.
    pub operation: Operation,
    pub phase: LaunderPhase,
    /// The marker that pays for it, once chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash: Option<LaunderedCash>,
    /// Whether that marker has left the map, which it does with the free Operation's first
    /// effect.
    pub spent: bool,
    /// The free Operation, once it has finished.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played: Option<FinishedOperationView>,
    /// The space of a finished free Assault.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assault_paid: Vec<AssaultResolution>,
}

impl LaunderView {
    /// Whether its faction chooses the marker or the free Operation.
    pub fn choosing(&self) -> bool {
        matches!(
            self.phase,
            LaunderPhase::ChoosingCash | LaunderPhase::ChoosingOperation
        )
    }
}

#[cfg(feature = "tabletop")]
impl Observation {
    /// The open menu of a Launder.
    pub(crate) fn launder_menu(&self) -> Option<&LaunderView> {
        self.launder.as_ref().filter(|launder| launder.choosing())
    }

    /// The Operation that an open free one of a Launder interrupts.
    pub(crate) fn laundering_within(&self) -> Option<Operation> {
        let launder = self.launder.as_ref()?;
        (launder.phase == LaunderPhase::Playing).then_some(launder.operation)
    }

    /// The space whose Cash no transfer changes now: the one of an open Cash question, or the
    /// one whose marker a Launder is to remove.
    pub(crate) fn paused_cash(&self) -> Option<&str> {
        let question = self.cash_question.as_ref();
        let launder = self.launder.as_ref().filter(|launder| !launder.spent);
        let marked = launder.and_then(|launder| launder.cash.as_ref());
        question
            .map(|question| question.space.as_str())
            .or(marked.map(|cash| cash.from.space.as_str()))
    }

    /// What Government pays for the next space of its Operation: nothing in the free one of a
    /// Launder.
    pub(crate) fn government_rate(&self) -> u8 {
        match self.laundering_within() {
            Some(_) => 0,
            None => self.alliance.coin_cost(),
        }
    }
}

impl LaunderedCash {
    /// What the free Operation's first effect does with the marker: "Launder · Havana: 1 Cash
    /// leaves Government's Troops for Available".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "Launder · {space}: 1 Cash leaves {}'s {} for Available",
            self.from.faction.name(),
            cash::holder_kind(self.from.kind)
        )
    }

    /// The same as an ON COMMIT or a DONE item, drawn as the marker that goes to Available.
    pub(super) fn item(&self, space: &str) -> ResultItem {
        let line = PieceLine::cash(space, 1, &CashDestination::Available);
        ResultItem::new(self.sentence(space)).drawn(line.say("Launder"))
    }
}

impl Launder {
    /// Whether its faction still chooses the marker or the free Operation.
    fn choosing(&self) -> bool {
        !matches!(self, Self::Spent(_))
    }

    fn cash(&self) -> Option<&LaunderedCash> {
        match self {
            Self::ChoosingCash => None,
            Self::Chosen(cash) | Self::Spent(cash) => Some(cash),
        }
    }
}

/// What Government pays for a step of its Operation as it resolves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Price {
    Pays(u8),
    /// It paid before, and a Launder could come between the two (R 2.3.6).
    Paid,
    /// The Operation is free (R 3.1.2).
    Free,
}

impl Price {
    /// The Resources that the step still costs.
    pub(super) fn due(self) -> u8 {
        match self {
            Self::Pays(cost) => cost,
            Self::Paid | Self::Free => 0,
        }
    }

    /// As a commit's label ends: "pay 3 Resources", "already paid" or "free".
    pub(super) fn label(self) -> String {
        match self {
            Self::Pays(cost) => format!("pay {}", resources(cost)),
            Self::Paid => "already paid".into(),
            Self::Free => "free".into(),
        }
    }

    /// As a sentence that opens a commit's explanation, with what stays of `balance`.
    pub(super) fn sentence(self, balance: u8) -> String {
        match self {
            Self::Pays(cost) => format!(
                "Government pays {} ({balance} → {}).",
                resources(cost),
                balance - cost
            ),
            Self::Paid => "Government has already paid.".into(),
            Self::Free => "The Operation is free (R 3.1.2).".into(),
        }
    }
}

/// What a space or an Operation paid, as its record says it: "paid 3 Resources", or "free" for
/// the free Operation of a Launder. No Government Operation costs 0 otherwise (R 6.3.1).
pub(super) fn paid_words(paid: u8) -> String {
    match paid {
        0 => "free".into(),
        paid => format!("paid {}", resources(paid)),
    }
}

/// The same in a drawn line: "paid 3".
pub(super) fn paid_brief(paid: u8) -> String {
    match paid {
        0 => "free".into(),
        paid => format!("paid {paid}"),
    }
}

impl Operations {
    /// The Launder that the Operation in progress has open, before its free Operation opens.
    pub(super) fn open_launder(&self) -> Option<&Launder> {
        self.current()?
            .launder()
            .filter(|launder| launder.choosing())
    }

    /// The marker of a Launder that its free Operation has not had a first effect for yet.
    fn unspent_cash(&self) -> Option<&LaunderedCash> {
        let interrupted = self.waiting().or(self.current())?;
        match interrupted.launder()? {
            Launder::Chosen(cash) => Some(cash),
            Launder::ChoosingCash | Launder::Spent(_) => None,
        }
    }

    /// Whether the Operation in progress is free (R 3.1.2).
    pub(super) fn free(&self) -> bool {
        self.current().is_some_and(OperationInProgress::free)
    }

    /// Whether the Operation in progress is the free one of a Launder.
    pub(super) fn laundered(&self) -> bool {
        self.current().is_some_and(OperationInProgress::laundered)
    }
}

impl Game {
    /// What Government's Operation in progress costs per payment: the US Alliance rate
    /// (R 6.3.1), or nothing when it is free (R 3.1.2).
    pub(super) fn operation_cost(&self) -> u8 {
        if self.operations.free() {
            0
        } else {
            self.coin_cost()
        }
    }

    /// What a step of the Operation in progress costs, whose payment may have come before it.
    pub(super) fn price(&self, paid_before: bool) -> Price {
        if paid_before {
            Price::Paid
        } else if self.operations.free() {
            Price::Free
        } else {
            Price::Pays(self.coin_cost())
        }
    }

    /// What paying ahead would cost where the open step has something to pay for and resolve
    /// later: the whole Garrison, the selected Sweep spaces, or the space being Trained in. The
    /// spaces of an Assault are paid for on the map.
    fn payable_ahead(&self) -> Option<u8> {
        if self.transfer.is_some() || self.removal.is_some() || !self.launder_possible() {
            return None;
        }
        let spaces = match self.operations.current()?.steps() {
            Steps::Train(train) => match train.phase {
                train::TrainPhase::PlacingCubes { paid: false, .. } => 1,
                _ => 0,
            },
            // A move that is half chosen is finished or cancelled first.
            _ if !self.government_steps_open() => 0,
            Steps::Garrison(garrison) if garrison.paid.is_none() => 1,
            Steps::Sweep(sweep) if sweep.paid.is_none() => sweep.destinations.len(),
            _ => 0,
        };
        let cost = u8::try_from(spaces)
            .ok()?
            .checked_mul(self.operation_cost())?;
        (cost > 0 && self.resources[FACTION.index()] >= cost).then_some(cost)
    }

    /// The choice in `space`'s own steps that pays `cost` for it and Launders before its Assault.
    pub(super) fn launder_before_assault(&self, space: &Space, cost: u8) -> Option<Choice> {
        let payable = cost > 0 && self.resources[FACTION.index()] >= cost;
        (payable && self.launder_possible()).then(|| {
            self.offer(
                &format!("{ASSAULT}{}", space.id),
                format!("Pay {cost}, then Launder"),
                true,
                LAUNDER_RULE,
                self.launder_words(Some((cost, &space.name))),
            )
            .at(&space.id, true)
        })
    }

    /// What a Launder does, and then what the card no longer allows.
    fn launder_does(&self) -> [String; 2] {
        let operation = self.operations.current().expect("an open Operation");
        [
            format!(
                "Remove 1 of Government's Cash markers to play an additional, free Limited Operation now. {} then goes on where it stopped",
                operation.operation().name()
            ),
            "No Special Activity can be used on this card afterwards.".into(),
        ]
    }

    /// The same, as the rule note of a commit that pays first ([`Self::launder_pays`]): its list
    /// names only the payment.
    pub(super) fn launder_note(&self) -> String {
        self.launder_does().join(". ")
    }

    /// What a Launder does, and what it first pays and for what.
    fn launder_words(&self, pays: Option<(u8, &str)>) -> Said {
        let balance = self.resources[FACTION.index()];
        let pays = pays.map_or(String::new(), |(cost, what)| {
            format!(
                "Pay {} ({balance} → {}) for {what}, which is resolved after the Launder. ",
                resources(cost),
                balance - cost
            )
        });
        let [does, closes] = self.launder_does();
        Said::words(pays + &does).cites().then(closes)
    }

    /// Whether `action` opens a Launder by paying for a step that is resolved after it.
    pub(super) fn launder_pays(&self, action: &str) -> bool {
        action.starts_with(ASSAULT) || action == OPEN && self.payable_ahead().is_some()
    }

    /// Whether Government's Operation in progress may still lead to a Launder once it has paid:
    /// then its payment can be made apart from what it pays for.
    pub(super) fn launder_possible(&self) -> bool {
        self.launder_refusal().is_none_or(|(unpaid, _)| unpaid)
    }

    /// Why Government cannot Launder in its Operation in progress, and whether that is only
    /// because it has paid nothing yet.
    fn launder_refusal(&self) -> Option<(bool, String)> {
        let operation = self.operations.current()?;
        let name = operation.operation().name();
        if operation.laundered() {
            return Some((
                false,
                "This Operation is free, so it leads to no second Launder.".into(),
            ));
        }
        if operation.launder().is_some() {
            return Some((
                false,
                "Government has already used Launder on this card, where it may benefit from 1 Cash marker.".into(),
            ));
        }
        if let Some(activity) = operation.special_activity() {
            return Some((
                false,
                format!(
                    "{name} has used {}, and Launder needs an Operation without a Special Activity.",
                    activity.name()
                ),
            ));
        }
        if self.cash_holdings_of(FACTION).0 == 0 {
            return Some((false, "No Government cube holds Cash.".into()));
        }
        (operation.paid() == 0)
            .then(|| (true, format!("Government has paid nothing for {name} yet.")))
    }

    /// Government's Launder row in its open Operation, with the reason while it is closed. Where
    /// the step has something to pay for, the row pays for it first.
    pub(super) fn launder_offer(&self) -> Option<Choice> {
        if let Some(cost) = self.payable_ahead() {
            let what = match self.operations.current()?.steps() {
                Steps::Garrison(_) => "Garrison",
                Steps::Sweep(sweep) if sweep.destinations.len() > 1 => "the selected spaces",
                _ => "the selected space",
            };
            return Some(self.offer(
                OPEN,
                format!("Launder · pay {cost} first"),
                true,
                LAUNDER_RULE,
                self.launder_words(Some((cost, what))),
            ));
        }
        if !self.government_steps_open() {
            return None;
        }
        Some(match self.launder_refusal() {
            Some((unpaid, why)) => self
                .offer(
                    OPEN,
                    "Launder",
                    false,
                    LAUNDER_RULE,
                    Said::words(why).cites(),
                )
                .refused_as(if unpaid {
                    Refusal::PayFirst
                } else {
                    Refusal::Rules
                }),
            None => self.offer(
                OPEN,
                "Launder",
                true,
                LAUNDER_RULE,
                self.launder_words(None),
            ),
        })
    }

    /// A Special Activity's row in an Operation that has used Launder (R 2.3.6).
    pub(super) fn closed_by_launder(&self, open: &str, name: &str) -> Option<Choice> {
        self.operations.current()?.launder()?;
        Some(
            self.offer(
                open,
                name,
                false,
                "R 2.3.6",
                "Launder needs an Operation without a Special Activity, and this one has used Launder.",
            )
            .refused_as(Refusal::Rules),
        )
    }

    /// The choices of an open Launder: whose Cash leaves, then which Operation it pays for.
    pub(super) fn open_launder_choices(&self, launder: &Launder) -> Vec<Choice> {
        let mut choices = match launder {
            Launder::ChoosingCash => self.launder_cash_choices(),
            Launder::Chosen(_) => vec![
                self.train_opening(true),
                self.garrison_opening(true),
                self.sweep_opening(true),
                self.assault_opening(),
            ],
            Launder::Spent(_) => unreachable!("a spent Launder is not open"),
        };
        let name = self.interrupted_name();
        choices.push(self.offer(
            BACK,
            format!("Back to {name}"),
            true,
            BACK_RULE,
            format!(
                "Return to {name} without using Launder. The Cash stays where it is ({POLICY})."
            ),
        ));
        choices
    }

    /// The name of the Operation that an open Launder interrupts.
    fn interrupted_name(&self) -> &'static str {
        let operation = self.operations.waiting().or(self.operations.current());
        operation
            .expect("a Launder interrupts an Operation")
            .operation()
            .name()
    }

    /// Each of Government's cubes that holds Cash, by the Cash it holds: those alike leave the
    /// same position.
    fn launder_cash(&self) -> Vec<LaunderedCash> {
        let mut found: Vec<LaunderedCash> = vec![];
        for (from, held) in self.spaces.iter().flat_map(Space::holders) {
            let alike = |one: &LaunderedCash| {
                (&one.from.space, one.from.piece(), one.held) == (&from.space, from.piece(), held)
            };
            if from.faction == FACTION && !found.iter().any(alike) {
                found.push(LaunderedCash { from, held });
            }
        }
        found
    }

    fn launder_cash_choices(&self) -> Vec<Choice> {
        let choice = |cash: LaunderedCash| {
            let space = self.space_named(&cash.from.space);
            let piece = cash::held_piece(cash.from.piece());
            self.offer(
                &format!("{CASH}{}:{}", space.id, cash.from.slug()),
                format!("{piece} in {}", space.name),
                true,
                LAUNDER_RULE,
                Said::words(format!(
                    "1 Cash of this piece pays for the free Limited Operation. It leaves {} with that Operation's first effect",
                    space.name
                ))
                .cites(),
            )
            .picking(Some(&format!("holding {}", cash::cash_words(cash.held))))
            .at(&space.id, true)
        };
        self.launder_cash().into_iter().map(choice).collect()
    }

    /// Opens, changes or closes Government's Launder.
    pub(super) fn apply_launder(&mut self, action: &str) -> Result<(), String> {
        if let Some(space) = action.strip_prefix(ASSAULT) {
            self.operations.pay(self.coin_cost(), &mut self.resources);
            let assault = self
                .operations
                .assault_mut()
                .ok_or("Assault is not open.")?;
            assault.ahead = Some(space.to_owned());
        } else if self.launder_pays(action) {
            match self.operations.current().map(OperationInProgress::steps) {
                Some(Steps::Train(_)) => self.pay_for_train()?,
                Some(Steps::Garrison(_)) => self.pay_for_garrison()?,
                _ => self.pay_for_sweep()?,
            }
        }
        let launder = match action {
            _ if action == OPEN || action.starts_with(ASSAULT) => {
                let mut cash = self.launder_cash();
                // With one piece to choose there is nothing to ask.
                match (cash.pop(), cash.is_empty()) {
                    (Some(only), true) => Some(Launder::Chosen(only)),
                    _ => Some(Launder::ChoosingCash),
                }
            }
            BACK => None,
            _ => {
                let named = action.strip_prefix(CASH);
                let (space, slug) = named
                    .and_then(|rest| rest.split_once(':'))
                    .ok_or("Unknown Launder choice.")?;
                let from = CashPlacement::from_slug(space, slug).ok_or("Unknown Cash holder.")?;
                let held = self.space_named(space).held_by(&from);
                if held == 0 {
                    return Err("That piece holds no Cash (R 4.5.2).".into());
                }
                Some(Launder::Chosen(LaunderedCash { from, held }))
            }
        };
        self.operations.set_launder(launder);
        Ok(())
    }

    /// The row that opens `operation` as the free Limited Operation of a Launder, which does
    /// what `does` says.
    pub(super) fn launder_opening(
        &self,
        operation: Operation,
        open: &str,
        rule: &'static str,
        does: &str,
    ) -> Choice {
        let name = self.interrupted_name();
        self.offer(
            open,
            format!("{} · Limited Operation", operation.name()),
            true,
            rule,
            format!(
                "Free (R 3.1.2). {does} No Special Activity. Until its first effect, Government may go back and keep its Cash ({POLICY}). {name} then goes on where it stopped."
            ),
        )
        .opens(operation)
    }

    /// Back from a Launder's free Operation, which has had no effect yet.
    pub(super) fn laundered_back_choice(&self, back: &str) -> Choice {
        let withdrawal = if self.transfer.is_some() {
            " Withdraw the pending request."
        } else {
            ""
        };
        let mut choice = self.offer(
            back,
            "Back to Launder",
            true,
            BACK_RULE,
            format!("Leave before the free Operation's first effect.{withdrawal} {TRANSFERS_STAND} The Cash stays where it is. Government may choose another free Operation, or none ({POLICY})."),
        );
        choice.owner = FACTION;
        choice
    }

    /// Why Government may not remove its own pieces yet in a Launder's free Operation: the
    /// piece that holds the Cash stays until its marker leaves.
    pub(super) fn laundered_removal_refusal(&self) -> Option<Choice> {
        (self.operations.laundered() && !self.operations.committed()).then(|| {
            self.offer(
                actions::REMOVE,
                "Remove own pieces",
                false,
                "R 1.4.1, 2.3.6",
                Said::words("Government's Cash leaves with the free Operation's first effect. Remove pieces after it, or go back first")
                    .cites()
                    .then(format!("({POLICY}).")),
            )
            .refused_as(Refusal::Rules)
        })
    }

    /// The space whose Cash stays as it is until the free Operation's first effect.
    pub(super) fn laundering_in(&self) -> Option<&str> {
        let cash = self.operations.unspent_cash()?;
        Some(&cash.from.space)
    }

    /// Applies `action`. The first effect of a Launder's free Operation takes the marker off
    /// the map with it (R 2.3.6).
    pub(super) fn apply_with_launder(
        &mut self,
        action: &str,
        next_revision: u64,
    ) -> Result<(), String> {
        let interrupted = self.operations.waiting().is_some();
        let before = interrupted.then(|| self.spaces.clone());
        if self.operations.laundered() && !self.operations.committed() {
            let mut tried = self.clone();
            tried.apply_decision(action, next_revision)?;
            if tried.operations.laundered() && tried.operations.committed() {
                self.spend_laundered_cash();
            }
        }
        self.apply_decision(action, next_revision)?;
        if let Some(before) = before {
            self.update_interrupted_operation(&before);
        }
        Ok(())
    }

    /// Removes the chosen marker to Available, with the free Operation's first effect.
    fn spend_laundered_cash(&mut self) {
        let interrupted = self.operations.waiting().expect("a Launder interrupts one");
        let Some(Launder::Chosen(cash)) = interrupted.launder().cloned() else {
            unreachable!("the free Operation has had no effect yet")
        };
        let progress = interrupted.progress();
        let holder = cash.from.holder.expect("a piece that holds Cash");
        let space = self.spaces.iter_mut().find(|s| s.id == cash.from.space);
        let space = space.expect("the Cash's space");
        space.take_each(&[(cash.from.piece(), holder)]);
        let (piece, held) = (cash.from.piece(), cash.held);
        // The piece may be among those that the free Operation moves with this very step.
        let alike = (space.holders_of(piece).into_iter())
            .filter(|&left| left == held)
            .count();
        let free = self.operations.current_mut().expect("the free Operation");
        let moves = free.planned_cash(&cash.from.space, cash.from.kind);
        let mut planned: Vec<&mut Vec<u8>> = moves.filter(|cash| cash.contains(&held)).collect();
        let count = |cash: &&mut Vec<u8>| cash.iter().filter(|one| **one == held).count();
        if planned.iter().map(count).sum::<usize>() > alike {
            let carried = &mut *planned[0];
            let at = carried.iter().position(|one| *one == held);
            let at = at.expect("a planned holder");
            if held > 1 {
                carried[at] -= 1;
                carried.sort_unstable();
            } else {
                carried.remove(at);
            }
        }
        let interrupted = self.operations.waiting_mut().expect("a waiting Operation");
        interrupted.spend_launder(cash, progress);
    }

    /// What the free Operation's first effect says of the marker that leaves with it, as ON
    /// COMMIT items.
    pub(super) fn launder_items(&self, after: &Game) -> Vec<ResultItem> {
        let (Some(cash), None) = (
            self.operations.unspent_cash(),
            after.operations.unspent_cash(),
        ) else {
            return vec![];
        };
        if !after.operations.laundered() {
            return vec![];
        }
        vec![cash.item(&self.space_named(&cash.from.space).name)]
    }

    /// Checks what is left of the Operation that a Launder interrupts against the board that the
    /// free one leaves (R 2.3.6). `before` is the board before its last step.
    fn update_interrupted_operation(&mut self, before: &[Space]) {
        let changed: Vec<String> = (before.iter().zip(&self.spaces))
            .filter(|(was, is)| (&was.pieces, &was.cash) != (&is.pieces, &is.cash))
            .map(|(was, _)| was.id.clone())
            .collect();
        // Its planned moves out of a space that changed are planned again.
        if let Some(interrupted) = self.operations.waiting_mut() {
            interrupted.clear_plans_in(&changed);
            return;
        }
        // It goes on now: what it still has to resolve is read from the board.
        self.update_garrison_after_activity(false);
        self.update_sweep_after_activity(false);
        self.train_within_available();
    }

    /// Government's Launder for the table and the seats.
    pub(super) fn launder_view(&self) -> Option<LaunderView> {
        let mut operations = self.operations.newest_first();
        let operation = operations.find(|operation| operation.launder().is_some())?;
        let launder = operation.launder()?;
        let free = self.operations.laundered_by(operation);
        let phase = match (launder, free) {
            (Launder::ChoosingCash, _) => LaunderPhase::ChoosingCash,
            (_, None) => LaunderPhase::ChoosingOperation,
            (_, Some(free)) if free.is_finished() => LaunderPhase::Done,
            _ => LaunderPhase::Playing,
        };
        let played = free.filter(|free| free.is_finished());
        Some(LaunderView {
            operation: operation.operation(),
            phase,
            cash: launder.cash().cloned(),
            spent: matches!(launder, Launder::Spent(_)),
            played: played.and_then(OperationInProgress::finished_view),
            assault_paid: match played.map(OperationInProgress::steps) {
                Some(Steps::Assault(assault)) => assault.paid.clone(),
                _ => vec![],
            },
        })
    }
}

/// The insurgents' Launder, which this build names after a paid Rally and does not play.
impl Game {
    /// At Finish, the supported route supplies whether it actually paid Resources.
    pub(super) fn launder_opportunity(&self, paid: bool) -> bool {
        paid && self.cash_available() < CASH_MARKERS
    }

    /// Cash markers currently owned by `faction` on the map, and the distinct space
    /// names where those markers sit (in map order).
    fn cash_holdings_of(&self, faction: Faction) -> (u8, Vec<&str>) {
        let mut count = 0u8;
        let mut spaces = Vec::new();
        for space in &self.spaces {
            let here = space.cash_of(faction);
            if here > 0 {
                count += here;
                spaces.push(space.name.as_str());
            }
        }
        (count, spaces)
    }

    /// Offers the committed decline under `decline_rule`, the applicable Launder
    /// inspections, and Cash transfer inspection.
    pub(super) fn launder_choices(
        &self,
        faction: Faction,
        decline_rule: &'static str,
        decline_explanation: String,
    ) -> Vec<Choice> {
        let name = faction.name();
        let mut choices = vec![self.offer(
            DECLINE_LAUNDER,
            "Finish without laundering",
            true,
            decline_rule,
            decline_explanation,
        )];
        let (own_count, own_spaces) = self.cash_holdings_of(faction);
        if own_count > 0 {
            let places = own_spaces.join(", ");
            choices.push(self.offer(
                LAUNDER_OWN,
                format!("Launder · {name} Cash"),
                false,
                LAUNDER_RULE,
                Said::colon(format!(
                    "{name} holds {own_count} Cash in {places} and paid Resources for Rally without a Special Activity, so it may remove 1 of its own Cash markers to immediately execute 1 additional, free Limited Operation of any type except Construct (R 3.3.5; at most 1 Cash marker per card). Taking Launder is not executable in this build."
                )),
            )
            .refused_as(Refusal::NotBuilt));
        }
        let others: Vec<(Faction, u8, Vec<&str>)> = Faction::ALL
            .into_iter()
            .filter(|&f| f != faction)
            .filter_map(|f| {
                let (count, spaces) = self.cash_holdings_of(f);
                (count > 0).then_some((f, count, spaces))
            })
            .collect();
        if !others.is_empty() {
            let label = match others.as_slice() {
                [(faction, ..)] => format!("Launder · {} Cash", faction.name()),
                _ => "Launder · other factions' Cash".into(),
            };
            let holdings: Vec<String> = others
                .iter()
                .map(|(faction, count, spaces)| {
                    format!(
                        "{} holds {count} Cash in {}",
                        faction.name(),
                        spaces.join(", ")
                    )
                })
                .collect();
            let summary = results::either_and(&holdings);
            choices.push(self.offer(
                LAUNDER_OTHER,
                label,
                false,
                LAUNDER_RULE,
                Said::colon(format!(
                    "{summary}. Another faction may remove 1 of its own Cash markers to enable {name} to immediately execute 1 additional, free Limited Operation of any type except Construct (R 3.3.5; at most 1 Cash marker per card). Authorizing another faction's Cash and taking Launder are not executable in this build."
                )),
            )
            .refused_as(Refusal::NotBuilt));
        }
        choices
    }
}
