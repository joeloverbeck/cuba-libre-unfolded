//! Launder (R 2.3.6, 4.5.2): a 1st or 2nd Eligible faction that pays Resources for an Operation
//! and uses no Special Activity may remove 1 of its Cash markers to play an additional, free,
//! Limited Operation at once (any type except Construct, R 3.3.5).
//!
//! Each faction plays it inside its Operation, at any point after that has paid (#806 for
//! Government, #807 for the insurgents). Its first Operation waits below the free one in
//! [`Operations`](super::operation::Operations) and goes on where it stopped. The marker stays
//! where it is until the free Operation's first effect, so the faction may go back until then.
use super::*;

/// The rules a Launder falls under: Launder after an Operation without a Special Activity
/// (2.3.6), with a Cash marker (4.5.2).
const LAUNDER_RULE: &str = "R 2.3.6, 4.5.2";
const BACK_RULE: &str = "R 2.3.6 · local policy";
const POLICY: &str = "local policy, #806, #807";

/// Opens a faction's Launder in its Operation.
pub(crate) const OPEN: &str = "launder";
/// `launder:assault:<space>`: pays for that space of an Assault, and opens Launder before the
/// space is resolved.
pub(crate) const ASSAULT: &str = "launder:assault:";
/// `launder:rally:<space>`: pays for that space of a Rally, and opens Launder before the space
/// is resolved.
pub(crate) const RALLY: &str = "launder:rally:";
/// `launder:terror:<space>`: pays for that space of a Terror (City or Province), and opens
/// Launder before the space is resolved.
pub(crate) const TERROR: &str = "launder:terror:";
/// `launder:construct:<space>`: pays for that space of a Construct, and opens Launder before
/// the space is resolved.
pub(crate) const CONSTRUCT: &str = "launder:construct:";
/// Closes Launder again, before the free Operation is chosen.
pub(crate) const BACK: &str = "launder:back";
/// `launder:cash:<space>:<holder>`: the piece whose Cash pays for it.
pub(crate) const CASH: &str = "launder:cash:";

/// The prefixes of map-space choices that pay for one space ahead of a Launder.
pub(super) const PAY_AHEAD_PREFIXES: [&str; 4] = [ASSAULT, RALLY, TERROR, CONSTRUCT];

/// Whether `action` is a space choice that pays ahead for a space before opening a Launder.
#[cfg(feature = "tabletop")]
pub(crate) fn pays_ahead(action: &str) -> bool {
    PAY_AHEAD_PREFIXES
        .iter()
        .any(|prefix| action.starts_with(prefix))
}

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

/// A faction's Launder, from its opening until the card turns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaunderView {
    /// The faction that Launders.
    pub faction: Faction,
    /// The Operation that it interrupts.
    pub operation: Operation,
    pub phase: LaunderPhase,
    /// The marker that pays for it, once chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash: Option<LaunderedCash>,
    /// Whether that marker has left the map, which it does with the free Operation's first
    /// effect.
    pub spent: bool,
    /// The free Operation, once it has finished (Government Operations only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played: Option<FinishedOperationView>,
    /// The space of a finished free Assault.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assault_paid: Vec<AssaultResolution>,
}

impl LaunderView {
    /// Whether its free Operation is open.
    pub(crate) fn playing(&self) -> bool {
        self.phase == LaunderPhase::Playing
    }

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
        launder.playing().then_some(launder.operation)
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
    /// The faction of the Operation that has a Launder open or waiting.
    pub(super) fn laundering_faction(&self) -> Option<Faction> {
        self.operations
            .waiting()
            .or(self.operations.current())
            .map(OperationInProgress::faction)
    }

    /// `space`, with the chosen Launder marker removed while the free Operation has not had its
    /// first effect yet: Base exchange and Terror holder picks read this so the spent marker is
    /// never offered for custody or activation (R 2.3.6, 4.5.2).
    pub(super) fn effective_space(&self, space: &Space) -> Space {
        let mut effective = space.clone();
        if self.operations.laundered()
            && !self.operations.committed()
            && let Some(cash) = self.operations.unspent_cash()
            && cash.from.space == space.id
            && let Some(holder) = cash.from.holder
        {
            effective.take_each(&[(cash.from.piece(), holder)]);
        }
        effective
    }

    /// What paying ahead would cost where the open step has something to pay for and resolve
    /// later: the whole Garrison, the selected Sweep spaces, the space being Trained in, or the
    /// unpaid planned destinations of a March that has paid nothing yet. Spaces of Assault,
    /// Rally, Terror and Construct are paid for on the map.
    fn payable_ahead(&self) -> Option<u8> {
        if self.transfer.is_some() || self.removal.is_some() || !self.launder_possible() {
            return None;
        }
        let operation = self.operations.current()?;
        let faction = operation.faction();
        let cost = match operation.steps() {
            Steps::Train(train) => match train.phase {
                train::TrainPhase::PlacingCubes { paid: false, .. } => self.operation_cost(),
                _ => 0,
            },
            Steps::Garrison(garrison)
                if self.government_steps_open() && garrison.paid.is_none() =>
            {
                self.operation_cost()
            }
            Steps::Sweep(sweep) if self.government_steps_open() && sweep.paid.is_none() => {
                u8::try_from(sweep.destinations.len())
                    .ok()?
                    .checked_mul(self.operation_cost())?
            }
            Steps::March(march) if march.at_origin() && operation.paid() == 0 => {
                self.march_cost(march)
            }
            _ => 0,
        };
        (cost > 0 && self.resources[faction.index()] >= cost).then_some(cost)
    }

    /// The choice in `space`'s own steps that pays `cost` for it and Launders before resolving it.
    pub(super) fn launder_before_space(
        &self,
        prefix: &str,
        space: &Space,
        cost: u8,
    ) -> Option<Choice> {
        let faction = self.operations.current()?.faction();
        let payable = cost > 0 && self.resources[faction.index()] >= cost;
        (payable && self.launder_possible()).then(|| {
            self.offer(
                &format!("{prefix}{}", space.id),
                format!("Pay {cost}, then Launder"),
                true,
                LAUNDER_RULE,
                self.launder_words(Some((cost, &space.name))),
            )
            .at(&space.id, true)
        })
    }

    /// The choice in `space`'s own steps that pays `cost` for it and Launders before its Assault.
    pub(super) fn launder_before_assault(&self, space: &Space, cost: u8) -> Option<Choice> {
        self.launder_before_space(ASSAULT, space, cost)
    }

    /// What a Launder does, and then what the card no longer allows.
    fn launder_does(&self) -> [String; 2] {
        let operation = self.operations.current().expect("an open Operation");
        let name = operation.faction().name();
        [
            format!(
                "Remove 1 of {name}'s Cash markers to play an additional, free Limited Operation now. {} then goes on where it stopped",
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
        let faction = self
            .operations
            .current()
            .expect("an open Operation")
            .faction();
        let balance = self.resources[faction.index()];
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
        PAY_AHEAD_PREFIXES
            .iter()
            .any(|prefix| action.starts_with(prefix))
            || action == OPEN && self.payable_ahead().is_some()
    }

    /// Whether the Operation in progress may still lead to a Launder once it has paid:
    /// then its payment can be made apart from what it pays for.
    pub(super) fn launder_possible(&self) -> bool {
        self.launder_refusal()
            .is_none_or(|(refusal, _)| refusal == Refusal::PayFirst)
    }

    /// Why the acting faction cannot Launder in its Operation in progress: `PayFirst` where it
    /// has only paid nothing yet.
    fn launder_refusal(&self) -> Option<(Refusal, String)> {
        let operation = self.operations.current()?;
        let faction = operation.faction();
        let actor = faction.name();
        let name = operation.operation().name();
        if operation.laundered() {
            return Some((
                Refusal::Rules,
                "This Operation is free, so it leads to no second Launder.".into(),
            ));
        }
        if operation.launder().is_some() {
            return Some((
                Refusal::Rules,
                format!(
                    "{actor} has already used Launder on this card, where it may benefit from 1 Cash marker."
                ),
            ));
        }
        if let Some(activity) = operation.special_activity() {
            return Some((
                Refusal::Rules,
                format!(
                    "{name} has used {}, and Launder needs an Operation without a Special Activity.",
                    activity.name()
                ),
            ));
        }
        if self.cash_holdings_of(faction).0 == 0 {
            let piece = if faction == Faction::Government {
                "cube"
            } else {
                "Guerrilla"
            };
            return Some((Refusal::Rules, format!("No {actor} {piece} holds Cash.")));
        }
        (operation.paid() == 0).then(|| {
            (
                Refusal::PayFirst,
                format!("{actor} has paid nothing for {name} yet."),
            )
        })
    }

    /// Whether the open Operation's steps menu is showing, and no half-made choice holds it.
    fn operation_steps_open_for_launder(&self) -> bool {
        if self.transfer.is_some() || self.removal.is_some() {
            return false;
        }
        let Some(operation) = self.operations.current() else {
            return false;
        };
        match operation.steps() {
            Steps::Train(_) | Steps::Garrison(_) | Steps::Sweep(_) | Steps::Assault(_) => {
                self.government_steps_open()
            }
            Steps::Rally(rally) => rally.pending_exchange.is_none(),
            Steps::March(march) => march.at_origin(),
            Steps::Attack(attack) => attack.open_space().is_none_or(|open| open.result.is_none()),
            Steps::Terror(terror) => !terror.kidnap_open() && !terror.assassinate_open(),
            Steps::Construct(_) => true,
            Steps::EventRally(_) => false,
        }
    }

    /// The acting faction's Launder row in its open Operation, with the reason while it is
    /// closed. Where the step has something to pay for, the row pays for it first.
    pub(super) fn launder_offer(&self) -> Option<Choice> {
        if let Some(cost) = self.payable_ahead() {
            let what = match self.operations.current()?.steps() {
                Steps::Garrison(_) => "Garrison",
                Steps::Sweep(sweep) if sweep.destinations.len() > 1 => "the selected spaces",
                Steps::March(_) if cost > 1 => "the planned March destinations",
                Steps::March(_) => "the planned March destination",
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
        if !self.operation_steps_open_for_launder() {
            return None;
        }
        Some(match self.launder_refusal() {
            Some((refusal, why)) => self
                .offer(
                    OPEN,
                    "Launder",
                    false,
                    LAUNDER_RULE,
                    Said::words(why).cites(),
                )
                .refused_as(refusal),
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
        let faction = self
            .laundering_faction()
            .expect("a Launder belongs to an Operation");
        let mut choices = match launder {
            Launder::ChoosingCash => self.launder_cash_choices(),
            Launder::Chosen(_) => match faction {
                Faction::Government => vec![
                    self.train_opening(true),
                    self.garrison_opening(true),
                    self.sweep_opening(true),
                    self.assault_opening(),
                ],
                Faction::M26 => vec![
                    self.rally_launder_opening(Faction::M26),
                    self.march_launder_opening(Faction::M26),
                    self.attack_launder_opening(Faction::M26),
                    self.terror_launder_opening(Faction::M26),
                ],
                Faction::Directorio => vec![
                    self.rally_launder_opening(Faction::Directorio),
                    self.march_launder_opening(Faction::Directorio),
                    self.attack_launder_opening(Faction::Directorio),
                    self.terror_launder_opening(Faction::Directorio),
                ],
                Faction::Syndicate => vec![
                    self.rally_launder_opening(Faction::Syndicate),
                    self.march_launder_opening(Faction::Syndicate),
                    self.terror_launder_opening(Faction::Syndicate),
                    self.construct_launder_refusal(),
                ],
            },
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

    /// Each of the acting faction's pieces that holds Cash, by the Cash it holds: those alike
    /// leave the same position.
    fn launder_cash(&self) -> Vec<LaunderedCash> {
        let Some(faction) = self.laundering_faction() else {
            return vec![];
        };
        let mut found: Vec<LaunderedCash> = vec![];
        for (from, held) in self.spaces.iter().flat_map(Space::holders) {
            let alike = |one: &LaunderedCash| {
                (&one.from.space, one.from.piece(), one.held) == (&from.space, from.piece(), held)
            };
            if from.faction == faction && !found.iter().any(alike) {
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

    /// Opens, changes or closes the acting faction's Launder.
    pub(super) fn apply_launder(&mut self, action: &str) -> Result<(), String> {
        if let Some(space) = action.strip_prefix(ASSAULT) {
            self.operations.pay(self.coin_cost(), &mut self.resources);
            let assault = self
                .operations
                .assault_mut()
                .ok_or("Assault is not open.")?;
            assault.ahead = Some(space.to_owned());
        } else if let Some(space) = action.strip_prefix(RALLY) {
            self.operations.pay(paid_rally::COST, &mut self.resources);
            let rally = self
                .operations
                .rally_mut()
                .ok_or("Paid Rally is not open.")?;
            rally.ahead = Some(space.to_owned());
        } else if let Some(space) = action.strip_prefix(TERROR) {
            self.operations.pay(1, &mut self.resources);
            let terror = self.operations.terror_mut().ok_or("Terror is not open.")?;
            terror.ahead = Some(space.to_owned());
        } else if let Some(space) = action.strip_prefix(CONSTRUCT) {
            self.operations.pay(CONSTRUCT_COST, &mut self.resources);
            let construct = self
                .operations
                .construct_mut()
                .ok_or("Construct is not open.")?;
            construct.ahead = Some(space.to_owned());
        } else if self.launder_pays(action) {
            match self.operations.current().map(OperationInProgress::steps) {
                Some(Steps::Train(_)) => self.pay_for_train()?,
                Some(Steps::Garrison(_)) => self.pay_for_garrison()?,
                Some(Steps::Sweep(_)) => self.pay_for_sweep()?,
                Some(Steps::March(_)) => self.pay_for_march()?,
                _ => return Err("Nothing to pay ahead for Launder.".into()),
            }
        }
        let opens = action == OPEN
            || PAY_AHEAD_PREFIXES
                .iter()
                .any(|prefix| action.starts_with(prefix));
        let launder = match action {
            _ if opens => {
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
        let faction = self
            .laundering_faction()
            .expect("a Launder interrupts an Operation");
        let name = self.interrupted_name();
        self.offer(
            open,
            format!("{} · Limited Operation", operation.name()),
            true,
            rule,
            format!(
                "Free (R 3.1.2). {does} No Special Activity. Until its first effect, {} may go back and keep its Cash ({POLICY}). {name} then goes on where it stopped.",
                faction.name()
            ),
        )
        .opens(operation)
    }

    /// Back from a Launder's free Operation, which has had no effect yet.
    pub(super) fn laundered_back_choice(&self, back: &str) -> Choice {
        let faction = self
            .operations
            .current()
            .expect("a free Operation is open")
            .faction();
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
            format!(
                "Leave before the free Operation's first effect.{withdrawal} {TRANSFERS_STAND} The Cash stays where it is. {} may choose another free Operation, or none ({POLICY}).",
                faction.name()
            ),
        );
        choice.owner = faction;
        choice
    }

    /// Why the acting faction may not remove or manage its own pieces yet in a Launder's free
    /// Operation: the piece that holds the Cash stays until its marker leaves.
    pub(super) fn laundered_removal_refusal(&self) -> Option<Choice> {
        let operation = self.operations.current()?;
        (operation.laundered() && !operation.committed()).then(|| {
            let faction = operation.faction();
            let (label, rule, verb) = if faction == Faction::Syndicate {
                ("Manage own pieces", "R 1.4.1, 1.4.5, 2.3.6", "Manage")
            } else {
                ("Remove own pieces", "R 1.4.1, 2.3.6", "Remove")
            };
            self.offer(
                actions::REMOVE,
                label,
                false,
                rule,
                Said::words(format!(
                    "{}'s Cash leaves with the free Operation's first effect. {verb} pieces after it, or go back first",
                    faction.name()
                ))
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
        let free_op = interrupted
            .then(|| {
                self.operations
                    .current()
                    .map(OperationInProgress::operation)
            })
            .flatten();
        let unspent_free = (self.operations.laundered() && !self.operations.committed())
            .then(|| self.operations.current_index())
            .flatten();
        if let Some(at) = unspent_free {
            let mut spent = self.clone();
            spent.spend_laundered_cash();
            if spent.apply_decision(action, next_revision).is_ok()
                && spent.operations.is_committed_laundered_at(at)
            {
                if let (Some(free_op), Some(before)) = (free_op, before) {
                    spent.update_interrupted_operation(free_op, &before);
                }
                *self = spent;
                return Ok(());
            }
        }
        self.apply_decision(action, next_revision)?;
        if let (Some(free_op), Some(before)) = (free_op, before) {
            self.update_interrupted_operation(free_op, &before);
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
        let moves = free.planned_cash(&cash.from.space, piece);
        let mut planned: Vec<&mut Vec<u8>> = moves.filter(|cash| cash.contains(&held)).collect();
        let count = |cash: &&mut Vec<u8>| cash.iter().filter(|one| **one == held).count();
        if planned.iter().map(count).sum::<usize>() > alike {
            let carried = &mut *planned[0];
            let at = carried.iter().position(|one| *one == held);
            let at = at.expect("a planned holder");
            if held > 1 {
                carried[at] -= 1;
                // Largest first, as each group lists its Cash.
                carried.sort_unstable_by(|one, other| other.cmp(one));
            } else {
                carried.remove(at);
            }
        }
        let interrupted = self.operations.waiting_mut().expect("a waiting Operation");
        interrupted.spend_launder(cash, progress);
    }

    /// The position as the free Operation's first effect finds it, without the marker.
    pub(super) fn with_laundered_cash_spent(&self) -> Self {
        let mut spent = self.clone();
        spent.spend_laundered_cash();
        spent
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
        if !self.operations.laundered() {
            return vec![];
        }
        vec![cash.item(&self.space_named(&cash.from.space).name)]
    }

    /// Checks what is left of the Operation that a Launder interrupts against the board that the
    /// free one leaves (R 2.3.6). `before` is the board before its last step.
    fn update_interrupted_operation(&mut self, free_op: Operation, before: &[Space]) {
        let changed: Vec<String> = (before.iter().zip(&self.spaces))
            .filter(|(was, is)| (&was.pieces, &was.cash) != (&is.pieces, &is.cash))
            .map(|(was, _)| was.id.clone())
            .collect();
        // Its planned moves out of a space that changed are planned again, and an interrupted
        // March keeps its already-moved Guerrilla counts within what remains on the board.
        if let Some(interrupted) = self.operations.waiting_mut() {
            interrupted.clear_plans_in(&changed);
            interrupted.reconcile_waiting(free_op, before, &self.spaces);
            return;
        }
        if let Some(resumed) = self.operations.current_mut() {
            resumed.clear_plans_in(&changed);
            resumed.reconcile_waiting(free_op, before, &self.spaces);
        }
        // It goes on now: what it still has to resolve is read from the board.
        self.update_garrison_after_activity(false);
        self.update_sweep_after_activity(false);
        self.train_within_available();
    }

    /// The current (or most recent non-free) Operation's Launder for the table and the seats.
    /// Does not fall back to an earlier faction's finished Launder once a new Operation opens.
    pub(super) fn launder_view(&self) -> Option<LaunderView> {
        let newest = self
            .operations
            .newest_first()
            .find(|operation| !operation.laundered());
        let operation = self.operations.waiting().or(newest)?;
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
            faction: operation.faction(),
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
}
