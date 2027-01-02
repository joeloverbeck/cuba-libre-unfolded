//! Launder (R 2.3.6, 4.5.2): a 1st or 2nd Eligible faction that pays Resources for an Operation
//! and uses no Special Activity may remove 1 of its Cash markers to play an additional, free,
//! Limited Operation at once (any type except Construct, R 3.3.5).
//!
//! Each faction plays it inside its Operation, at any point after that has paid (#806 for
//! Government, #807 for the insurgents). Its first Operation waits below the free one in
//! [`Operations`](super::operation::Operations) and goes on where it stopped. The marker stays
//! where it is until the free Operation's first effect, so the faction may go back until then.
//!
//! Instead of its own marker, the faction may ask another for one of its (#808). The asked
//! faction then decides: it chooses the marker, or declines.
use super::*;

/// The rules a Launder falls under: Launder after an Operation without a Special Activity
/// (2.3.6), with a Cash marker (4.5.2).
const LAUNDER_RULE: &str = "R 2.3.6, 4.5.2";
const BACK_RULE: &str = "R 2.3.6 · local policy";
const POLICY: &str = "local policy, #806, #807";
const ASK_RULE: &str = "R 1.5.1, 2.3.6, 4.5.2";
const ASK_POLICY: &str = "local policy, #808";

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
/// `launder:cash:<space>:<holder>`: the piece whose Cash pays for it, chosen by its owner.
pub(crate) const CASH: &str = "launder:cash:";
/// `launder:ask:<faction>`: asks that faction to spend a marker of its own.
pub(crate) const ASK: &str = "launder:ask:";
/// The asked faction's answer that it spends none.
pub(crate) const DECLINE: &str = "launder:decline";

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
    /// Its faction chooses which of its Cash markers leaves, or which faction to ask for one.
    ChoosingCash,
    /// This other faction chooses which of its own Cash markers leaves, or declines.
    Asking(Faction),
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

/// The factions asked for Cash at one point of an Operation. None is asked there a second time,
/// whatever it answered: only once the Operation goes on or Resources move (local policy, #808).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CashRequests {
    progress: OperationProgress,
    resources: [u8; 4],
    asked: Vec<Faction>,
}

/// What a Launder is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LaunderPhase {
    ChoosingCash,
    /// Another faction decides whether to spend its Cash.
    Asking,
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
    /// The faction that decides whether to spend its Cash, while it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Faction>,
    /// The marker that pays for it, once chosen, of whichever faction.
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

    /// Whether the marker or the free Operation is being chosen.
    pub fn choosing(&self) -> bool {
        matches!(
            self.phase,
            LaunderPhase::ChoosingCash | LaunderPhase::Asking | LaunderPhase::ChoosingOperation
        )
    }
}

/// The open Launder decision governing the Operation in progress, published on
/// [`Observation::operation_decision`] (`CODING_STANDARDS.md`, "One authority"; #917).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "tabletop"), allow(dead_code))]
pub(crate) enum LaunderMenu {
    ChoosingCash {
        faction: Faction,
        operation: Operation,
    },
    Asking {
        faction: Faction,
        operation: Operation,
        asked: Faction,
    },
    ChoosingOperation {
        faction: Faction,
        operation: Operation,
    },
}

#[cfg(feature = "tabletop")]
impl LaunderMenu {
    /// The faction whose Launder is open.
    pub(crate) fn faction(self) -> Faction {
        match self {
            Self::ChoosingCash { faction, .. }
            | Self::Asking { faction, .. }
            | Self::ChoosingOperation { faction, .. } => faction,
        }
    }
}

#[cfg(feature = "tabletop")]
impl Observation {
    /// Who asks for Cash to Launder with, and whom, while that faction decides.
    pub(crate) fn cash_request(&self) -> Option<(Faction, Faction)> {
        match self.operation_decision {
            Some(OperationDecision::Launder(LaunderMenu::Asking { faction, asked, .. })) => {
                Some((faction, asked))
            }
            _ => None,
        }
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
    /// Whether the marker or the free Operation is still being chosen.
    pub(super) fn choosing(&self) -> bool {
        !matches!(self, Self::Spent(_))
    }

    fn cash(&self) -> Option<&LaunderedCash> {
        match self {
            Self::ChoosingCash | Self::Asking(_) => None,
            Self::Chosen(cash) | Self::Spent(cash) => Some(cash),
        }
    }
}

impl Operations {
    /// The marker of a Launder that its free Operation has not had a first effect for yet.
    fn unspent_cash(&self) -> Option<&LaunderedCash> {
        let interrupted = self.waiting().or(self.current())?;
        match interrupted.launder()? {
            Launder::Chosen(cash) => Some(cash),
            Launder::ChoosingCash | Launder::Asking(_) | Launder::Spent(_) => None,
        }
    }

    /// The marker of a Launder that its free Operation has already spent.
    fn spent_cash(&self) -> Option<&LaunderedCash> {
        let interrupted = self.waiting().or(self.current())?;
        match interrupted.launder()? {
            Launder::Spent(cash) => Some(cash),
            Launder::ChoosingCash | Launder::Asking(_) | Launder::Chosen(_) => None,
        }
    }

    /// The faction that is asked to spend its Cash for an open Launder.
    pub(super) fn asked_for_cash(&self) -> Option<Faction> {
        match self.governing()? {
            CurrentOperation::Launder {
                launder: Launder::Asking(asked),
                ..
            } => Some(*asked),
            _ => None,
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

    /// The faction that is asked to spend its Cash for an open Launder.
    #[cfg(feature = "tabletop")]
    pub(crate) fn asked_for_cash(&self) -> Option<Faction> {
        self.operations.asked_for_cash()
    }

    /// `space`, with the chosen Launder marker removed while the free Operation has not had its
    /// first effect yet: Base exchange, Terror holder picks and Assault's removals read this so
    /// the spent marker is never offered for custody, activation or removal (R 2.3.6, 4.5.2).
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

    /// What a Launder does, and then what the card no longer allows. One that `pays` first may
    /// ask each owner of Cash again.
    fn launder_does(&self, pays: bool) -> [String; 2] {
        let operation = self.operations.current().expect("an open Operation");
        let faction = operation.faction();
        let own = self.cash_holdings_of(faction).0 > 0;
        let others = if pays {
            self.other_cash_owners(faction).next().is_some()
        } else {
            self.may_ask_for_cash(faction)
        };
        let name = faction.name();
        let remove = match (own, others) {
            (true, false) => format!("Remove 1 of {name}'s Cash markers"),
            (true, true) => format!(
                "Remove 1 of {name}'s Cash markers, or ask another faction to remove 1 of its own,"
            ),
            (false, _) => "Ask another faction to remove 1 of its own Cash markers".into(),
        };
        [
            format!(
                "{remove} to play an additional, free Limited Operation now. {} then goes on where it stopped.",
                operation.operation().name()
            ),
            "No Special Activity can be used on this card afterwards.".into(),
        ]
    }

    /// The same, as the rule note of a commit that pays first ([`Self::launder_pays`]): its list
    /// names only the payment.
    pub(super) fn launder_note(&self) -> String {
        self.launder_does(true).join(" ")
    }

    /// What a Launder does, and what it first pays and for what.
    fn launder_words(&self, pays: Option<(u8, &str)>) -> Said {
        let faction = self
            .operations
            .current()
            .expect("an open Operation")
            .faction();
        let balance = self.resources[faction.index()];
        let [does, closes] = self.launder_does(pays.is_some());
        let pays = pays.map_or(String::new(), |(cost, what)| {
            format!(
                "Pay {} ({balance} → {}) for {what}, which is resolved after the Launder. ",
                resources(cost),
                balance - cost
            )
        });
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
            .is_none_or(|(refusal, _)| matches!(refusal, Refusal::PayFirst | Refusal::EarlierStep))
    }

    /// Why the acting faction cannot Launder in its Operation in progress: `PayFirst` where it
    /// has only paid nothing yet, and `EarlierStep` where it owns no Cash and has asked each
    /// owner at this point.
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
        let owns_none = self.cash_holdings_of(faction).0 == 0;
        let owners: Vec<&str> = (self.other_cash_owners(faction))
            .map(Faction::name)
            .collect();
        if owns_none && owners.is_empty() {
            return Some((Refusal::Rules, "No piece on the map holds Cash.".into()));
        }
        if operation.paid() == 0 {
            return Some((
                Refusal::PayFirst,
                format!("{actor} has paid nothing for {name} yet."),
            ));
        }
        (owns_none && !self.may_ask_for_cash(faction)).then(|| {
            (
                Refusal::EarlierStep,
                format!(
                    "{actor} owns no Cash, and has asked {} already. {}.",
                    said::and_list(&owners),
                    self.may_ask_again("Each owner")
                ),
            )
        })
    }

    /// The factions beside `faction` that own Cash on the map.
    fn other_cash_owners(&self, faction: Faction) -> impl Iterator<Item = Faction> {
        Faction::ALL
            .into_iter()
            .filter(move |&other| other != faction && self.cash_holdings_of(other).0 > 0)
    }

    /// Whether `faction`, whose Operation is in progress, has an owner of Cash left to ask at
    /// this point of it.
    fn may_ask_for_cash(&self, faction: Faction) -> bool {
        self.other_cash_owners(faction)
            .any(|owner| !self.asked_already(owner))
    }

    /// The factions asked for Cash at this point of the Operation in progress.
    fn cash_requests_here(&self) -> Option<&CashRequests> {
        let operation = self.operations.current()?;
        operation.cash_requests().filter(|requests| {
            requests.progress == operation.progress() && requests.resources == self.resources
        })
    }

    fn asked_already(&self, owner: Faction) -> bool {
        self.cash_requests_here()
            .is_some_and(|requests| requests.asked.contains(&owner))
    }

    /// When `who` can be asked a second time.
    fn may_ask_again(&self, who: &str) -> String {
        format!(
            "{who} can be asked again once {} goes on or Resources move ({ASK_POLICY})",
            self.interrupted_name()
        )
    }

    /// Closes the request that the asked faction has answered or its asker withdrawn.
    fn close_cash_request(&mut self, asked: Faction) {
        let mut requests = self.cash_requests_here().cloned().unwrap_or_else(|| {
            let operation = self.operations.current().expect("an open Operation");
            CashRequests {
                progress: operation.progress(),
                resources: self.resources,
                asked: vec![],
            }
        });
        requests.asked.push(asked);
        self.operations.set_cash_requests(requests);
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
        let name = self.interrupted_name();
        let mut choices = match launder {
            Launder::ChoosingCash => {
                let mut choices = self.launder_cash_choices(faction);
                let owners = self.other_cash_owners(faction);
                choices.extend(owners.map(|owner| self.ask_for_cash_choice(owner)));
                choices
            }
            Launder::Asking(asked) => return self.cash_request_choices(faction, *asked),
            Launder::Chosen(_) => match faction {
                Faction::Government => vec![
                    self.train_launder_opening(),
                    self.garrison_launder_opening(),
                    self.sweep_launder_opening(),
                    self.assault_launder_opening(),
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
        let asked = (launder.cash())
            .map(|cash| cash.from.faction)
            .filter(|&owner| owner != faction)
            .map_or(String::new(), |owner| {
                let name = owner.name();
                format!(" {name} keeps it. {}.", self.may_ask_again(name))
            });
        choices.push(self.offer(
            BACK,
            format!("Back to {name}"),
            true,
            BACK_RULE,
            format!(
                "Return to {name} without using Launder. The Cash stays where it is ({POLICY}).{asked}"
            ),
        ));
        choices
    }

    /// The row that asks `owner` to spend a marker of its own.
    fn ask_for_cash_choice(&self, owner: Faction) -> Choice {
        let name = owner.name();
        let asked = self.asked_already(owner);
        let (cash, spaces) = self.cash_holdings_of(owner);
        let said = if asked {
            Said::words(format!("{name} was asked at this point already."))
                .cites()
                .then(format!("{}.", self.may_ask_again("It")))
        } else {
            Said::words(format!(
                "{name} owns {} in {}. It chooses a marker to remove for this Launder, or declines, which costs nothing.",
                cash::cash_words(cash),
                said::and_list(&spaces)
            ))
            .cites()
        };
        let row = self.offer(
            &format!("{ASK}{}", owner.slug()),
            format!("Ask {name}"),
            !asked,
            ASK_RULE,
            said,
        );
        if asked {
            row.refused_as(Refusal::EarlierStep)
        } else {
            row
        }
    }

    /// The choices while `asked` decides whether to spend its Cash for `faction`: each of its
    /// markers, or none. The asker may withdraw.
    fn cash_request_choices(&self, faction: Faction, asked: Faction) -> Vec<Choice> {
        let (asker, name) = (faction.name(), self.interrupted_name());
        let mut choices = self.launder_cash_choices(asked);
        choices.push(
            self.offer(
                DECLINE,
                format!("{} declines", asked.name()),
                true,
                ASK_RULE,
                Said::words(format!(
                    "{} keeps its Cash, and {asker} goes on with {name}: a request binds no one.",
                    asked.name()
                ))
                .cites(),
            ),
        );
        let mut after = self.clone();
        after.leave_cash_request(asked);
        let continues = match after.operations.governing() {
            Some(CurrentOperation::Launder { .. }) => "Launder",
            _ => name,
        };
        let mut withdraw = self.offer(
            actions::WITHDRAW,
            format!("Withdraw request · continue {continues}"),
            true,
            WITHDRAW_RULE,
            format!(
                "{} keeps its Cash. {}.",
                asked.name(),
                self.may_ask_again("It")
            ),
        );
        withdraw.owner = faction;
        choices.push(withdraw);
        choices
    }

    /// Where the play stands while another faction is asked for its Cash.
    pub(super) fn cash_request_status(&self) -> Option<String> {
        let asked = self.operations.asked_for_cash()?;
        let asker = self.laundering_faction()?;
        Some(format!(
            "{} decides whether to spend Cash for {}'s Launder",
            asked.name(),
            asker.name()
        ))
    }

    /// Ends the request to `asked` without a marker. Its asker chooses again, or goes on with
    /// its Operation where no Cash is left to choose or ask for.
    pub(super) fn leave_cash_request(&mut self, asked: Faction) {
        self.close_cash_request(asked);
        let faction = self.laundering_faction().expect("a Launder's Operation");
        let left = self.cash_holdings_of(faction).0 > 0 || self.may_ask_for_cash(faction);
        self.operations
            .set_launder(left.then_some(Launder::ChoosingCash));
    }

    /// The name of the Operation that an open Launder interrupts.
    fn interrupted_name(&self) -> &'static str {
        let operation = self.operations.waiting().or(self.operations.current());
        operation
            .expect("a Launder interrupts an Operation")
            .operation()
            .name()
    }

    /// Each of `faction`'s pieces that holds Cash, by the Cash it holds: those alike leave the
    /// same position.
    fn launder_cash(&self, faction: Faction) -> Vec<LaunderedCash> {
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

    /// Which of `owner`'s markers leaves: for its own Launder, or for that of the faction that
    /// asks it.
    fn launder_cash_choices(&self, owner: Faction) -> Vec<Choice> {
        let faction = self.laundering_faction().expect("a Launder's Operation");
        let asker = (faction != owner).then(|| faction.name());
        let whose = asker.map_or("the".to_owned(), |asker| format!("{asker}'s"));
        let stays = asker.map_or(String::new(), |asker| {
            format!("It stays if {asker} goes back before that ({ASK_POLICY}).")
        });
        let choice = |cash: LaunderedCash| {
            let space = self.space_named(&cash.from.space);
            let piece = cash::held_piece(cash.from.piece());
            self.offer(
                &format!("{CASH}{}:{}", space.id, cash.from.slug()),
                format!("{piece} in {}", space.name),
                true,
                LAUNDER_RULE,
                Said::words(format!(
                    "1 Cash of this piece pays for {whose} free Limited Operation. It leaves {} with that Operation's first effect.",
                    space.name
                ))
                .cites()
                .then(&stays),
            )
            .picking(Some(&format!("holding {}", cash::cash_words(cash.held))))
            .at(&space.id, true)
        };
        self.launder_cash(owner).into_iter().map(choice).collect()
    }

    /// Applies `action` while an open Launder governs the Operation in progress: choosing Cash,
    /// asking or answering a Cash request, going Back, or opening the free Limited Operation.
    pub(super) fn apply_launder_decision(&mut self, action: &str) -> Result<(), String> {
        match action {
            BACK | DECLINE => return self.apply_launder(action),
            _ if action.starts_with(CASH) || action.starts_with(ASK) => {
                return self.apply_launder(action);
            }
            train::OPEN => self
                .operations
                .open_free(true, Steps::Train(train::Train::default())),
            garrison::OPEN => self
                .operations
                .open_free(true, Steps::Garrison(garrison::Garrison::default())),
            sweep::OPEN => self
                .operations
                .open_free(true, Steps::Sweep(sweep::Sweep::default())),
            assault::OPEN => self
                .operations
                .open_free(true, Steps::Assault(assault::Assault::default())),
            "rally" => self
                .operations
                .open_free(true, Steps::Rally(PaidRally::new(Faction::M26))),
            paid_rally::START | paid_rally::LIMITED => self
                .operations
                .open_free(true, Steps::Rally(PaidRally::new(Faction::Directorio))),
            paid_rally::SYNDICATE_START | paid_rally::SYNDICATE_LIMITED => self
                .operations
                .open_free(true, Steps::Rally(PaidRally::new(Faction::Syndicate))),
            "march" => self
                .operations
                .open_free(true, Steps::March(March::open(Faction::M26))),
            "directorio:march" => self
                .operations
                .open_free(true, Steps::March(March::open(Faction::Directorio))),
            march::SYNDICATE_MARCH => self
                .operations
                .open_free(true, Steps::March(March::open(Faction::Syndicate))),
            terror::M26_TERROR => self
                .operations
                .open_free(true, Steps::Terror(Terror::open(Faction::M26))),
            terror::DIRECTORIO_TERROR => self
                .operations
                .open_free(true, Steps::Terror(Terror::open(Faction::Directorio))),
            terror::SYNDICATE_TERROR => self
                .operations
                .open_free(true, Steps::Terror(Terror::open_syndicate(true))),
            "attack" => self
                .operations
                .open_free(true, Steps::Attack(Attack::open(Faction::M26))),
            attack::DIRECTORIO_ATTACK => self
                .operations
                .open_free(true, Steps::Attack(Attack::open(Faction::Directorio))),
            _ => return Err("Unknown Launder choice.".into()),
        }
        Ok(())
    }

    /// Opens, changes or closes the acting faction's Launder, or answers its request.
    pub(super) fn apply_launder(&mut self, action: &str) -> Result<(), String> {
        let asked = self.operations.asked_for_cash();
        if action == DECLINE {
            self.leave_cash_request(asked.ok_or("No faction is asked for Cash.")?);
            return Ok(());
        }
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
                let faction = self.laundering_faction().ok_or("No Operation is open.")?;
                let mut cash = self.launder_cash(faction);
                // With one piece to choose, and nobody to ask, there is nothing to choose.
                match (cash.pop(), cash.is_empty()) {
                    (Some(only), true) if !self.may_ask_for_cash(faction) => {
                        Some(Launder::Chosen(only))
                    }
                    _ => Some(Launder::ChoosingCash),
                }
            }
            BACK => None,
            _ if let Some(owner) = action.strip_prefix(ASK) => {
                let owner = Faction::ALL.into_iter().find(|one| one.slug() == owner);
                Some(Launder::Asking(owner.ok_or("Unknown faction.")?))
            }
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
        if let Some(asked) = asked {
            self.close_cash_request(asked);
        }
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
        let actor = faction.name();
        let keeps = match self.operations.unspent_cash().map(|cash| cash.from.faction) {
            Some(owner) if owner != faction => {
                format!("{actor} may go back, and {} keeps its Cash", owner.name())
            }
            _ => format!("{actor} may go back and keep its Cash"),
        };
        self.offer(
            open,
            format!("{} · Limited Operation", operation.name()),
            true,
            rule,
            format!(
                "Free (R 3.1.2). {does} No Special Activity. Until its first effect, {keeps} ({POLICY}). {name} then goes on where it stopped."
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
    /// Operation: a removal is no effect of that Operation, and the piece that holds the Cash
    /// stays until its marker leaves.
    pub(super) fn laundered_removal_refusal(&self) -> Option<Choice> {
        let operation = self.operations.current()?;
        let cash = self.operations.unspent_cash()?;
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
                    cash.from.faction.name()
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

    /// When `self` to `after` is the free Operation's first effect and spends the chosen
    /// marker, returns the position without that marker (for movement previews) and its
    /// ON COMMIT item (R 2.3.6).
    pub(super) fn launder_payment(&self, after: &Game) -> Option<(Game, ResultItem)> {
        if !self.operations.laundered() || after.operations.spent_cash().is_none() {
            return None;
        }
        let cash = self.operations.unspent_cash()?;
        let mut spent = self.clone();
        spent.spend_laundered_cash();
        let item = cash.item(&self.space_named(&cash.from.space).name);
        Some((spent, item))
    }

    /// Checks what is left of the Operation that a Launder interrupts against the board that the
    /// free one leaves (R 2.3.6). `before` is the board before its last step.
    fn update_interrupted_operation(&mut self, free_op: Operation, before: &[Space]) {
        // Another faction's Cash moves with none of its pieces.
        let faction = self.laundering_faction();
        let own_cash = |space: &Space| -> Vec<CashHolder> {
            let held = space.cash.iter().cloned();
            held.filter(|held| Some(held.faction) == faction).collect()
        };
        let changed: Vec<String> = (before.iter().zip(&self.spaces))
            .filter(|(was, is)| was.pieces != is.pieces || own_cash(was) != own_cash(is))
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
            (Launder::Asking(_), _) => LaunderPhase::Asking,
            (_, None) => LaunderPhase::ChoosingOperation,
            (_, Some(free)) if free.is_finished() => LaunderPhase::Done,
            _ => LaunderPhase::Playing,
        };
        let played = free.filter(|free| free.is_finished());
        Some(LaunderView {
            faction: operation.faction(),
            operation: operation.operation(),
            phase,
            asked: match launder {
                Launder::Asking(asked) => Some(*asked),
                _ => None,
            },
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::targets::space_targets;

    fn submit(game: &mut Game, action: &str) {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|c| c.supported && c.action() == action)
            .unwrap_or_else(|| {
                let open: Vec<&str> = view
                    .choices
                    .iter()
                    .filter(|c| c.supported)
                    .map(Choice::action)
                    .collect();
                panic!("expected supported choice `{action}`; offered: {open:?}");
            });
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|err| panic!("failed submitting `{action}`: {err}"));
    }

    fn card_17_directorio_cash() -> Game {
        let mut start = Start {
            current_card: 17,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        start.resources = [20; 4];
        for space_id in ["las-villas", "camaguey-province"] {
            let space = start.spaces.iter_mut().find(|s| s.id == space_id).unwrap();
            let piece = (Faction::Directorio, Kind::Guerrilla, State::Underground);
            if !space.pieces.iter().any(|p| p.piece() == piece) {
                space.pieces.push(Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    count: 1,
                });
            }
            space.cash.push(CashHolder {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
        }
        start.game().unwrap()
    }

    #[test]
    fn operation_decision_follows_cash_request_free_march_and_resumed_rally() {
        let mut game = card_17_directorio_cash();
        submit(&mut game, "rally");
        submit(&mut game, "paid-rally:oriente:place:1");

        let rally_view = game.observe();
        assert_eq!(
            rally_view.operation_decision(),
            Some(OperationDecision::Operation(ActiveOperation::PaidRally))
        );
        assert_eq!(
            rally_view.active_operation(),
            Some(ActiveOperation::PaidRally)
        );

        // Open Launder with no own Cash: ChoosingCash governs, map stays unveiled.
        submit(&mut game, "launder");
        let choosing = game.observe();
        assert_eq!(
            choosing.operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingCash {
                faction: Faction::M26,
                operation: Operation::Rally,
            }))
        );
        assert_eq!(choosing.active_operation(), None);
        assert!(choosing.space_reasons.is_empty());
        assert!(space_targets(&choosing).is_none());
        assert!(choosing.paid_rally.is_some());
        assert_eq!(choosing.operation, "26July executes Rally");
        let json = serde_json::to_value(&choosing).unwrap();
        assert!(json.get("operation_decision").is_none());
        assert!(json.get("paid_rally").is_some());
        assert!(json.get("launder").is_some());

        // Ask Directorio: Asking governs, Directorio owns Cash choices, map reasons exclude holders.
        submit(&mut game, "launder:ask:directorio");
        let asking = game.observe();
        assert_eq!(
            asking.operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::Asking {
                faction: Faction::M26,
                operation: Operation::Rally,
                asked: Faction::Directorio,
            }))
        );
        assert_eq!(asking.active_operation(), None);
        assert_eq!(asking.owner, Faction::Directorio);
        assert!(
            !asking
                .space_reasons
                .iter()
                .any(|r| r.space == "las-villas" || r.space == "camaguey-province")
        );
        assert!(
            asking
                .space_reasons
                .iter()
                .all(|r| r.reason == "No Directorio Cash here")
        );
        assert_eq!(asking.space_reasons.len(), 11);

        // Directorio agrees: ChoosingOperation governs, map unveiled.
        submit(
            &mut game,
            "launder:cash:las-villas:directorio:underground:1",
        );
        let choose_op = game.observe();
        assert_eq!(
            choose_op.operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingOperation {
                faction: Faction::M26,
                operation: Operation::Rally,
            }))
        );
        assert_eq!(choose_op.active_operation(), None);
        assert!(choose_op.space_reasons.is_empty());
        assert!(space_targets(&choose_op).is_none());

        // Free Limited March takes over, then paid Rally resumes.
        submit(&mut game, "march");
        let free_march = game.observe();
        assert_eq!(
            free_march.operation_decision(),
            Some(OperationDecision::Operation(ActiveOperation::March))
        );
        assert_eq!(free_march.active_operation(), Some(ActiveOperation::March));
        submit(&mut game, "march:origin:oriente");
        submit(&mut game, "march:destination:camaguey-province");
        submit(&mut game, "march:group:1:0");
        submit(&mut game, "march:finish");

        let resumed = game.observe();
        assert_eq!(
            resumed.operation_decision(),
            Some(OperationDecision::Operation(ActiveOperation::PaidRally))
        );
        assert_eq!(
            resumed.launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::Done)
        );
        assert!(!resumed.committed_steps.is_empty());
    }

    #[test]
    fn operation_decision_handles_decline_withdraw_and_free_rally_inside_paid_rally() {
        // Two other owners (Directorio and Syndicate): declining/withdrawing the first returns to
        // ChoosingCash; declining/withdrawing the last resumes Paid Rally immediately.
        let mut start = Start {
            current_card: 17,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        start.resources = [20; 4];
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for faction in [Faction::Directorio, Faction::Syndicate] {
            let piece = (faction, Kind::Guerrilla, State::Underground);
            if !havana.pieces.iter().any(|p| p.piece() == piece) {
                havana.pieces.push(Group {
                    faction,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    count: 1,
                });
            }
            havana.cash.push(CashHolder {
                faction,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
        }

        for answer in ["launder:decline", "withdraw-request"] {
            let mut game = start.game().unwrap();
            submit(&mut game, "rally");
            submit(&mut game, "paid-rally:oriente:place:1");
            submit(&mut game, "launder");
            submit(&mut game, "launder:ask:directorio");
            submit(&mut game, answer);
            assert_eq!(
                game.observe().operation_decision(),
                Some(OperationDecision::Launder(LaunderMenu::ChoosingCash {
                    faction: Faction::M26,
                    operation: Operation::Rally,
                })),
                "after first {answer}"
            );
            submit(&mut game, "launder:ask:syndicate");
            submit(&mut game, answer);
            assert_eq!(
                game.observe().operation_decision(),
                Some(OperationDecision::Operation(ActiveOperation::PaidRally)),
                "after last {answer}"
            );
        }

        // One own Cash holder: direct ChoosingOperation -> Free Limited Rally -> resumed Paid Rally.
        let mut own = Start::prepared(5);
        own.resources = [15; 4];
        let santiago = own.spaces.iter_mut().find(|s| s.id == "santiago").unwrap();
        santiago.cash.push(CashHolder {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        let mut game = own.game().unwrap();
        submit(&mut game, "rally");
        submit(&mut game, "paid-rally:sierra-maestra:place:1");
        submit(&mut game, "launder");
        assert_eq!(
            game.observe().operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingOperation {
                faction: Faction::M26,
                operation: Operation::Rally,
            }))
        );
        submit(&mut game, "rally");
        let free_rally = game.observe();
        assert_eq!(
            free_rally.operation_decision(),
            Some(OperationDecision::Operation(ActiveOperation::PaidRally))
        );
        assert_eq!(
            free_rally.launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::Playing)
        );
        submit(&mut game, "paid-rally:sierra-maestra:place:1");
        submit(&mut game, "paid-rally:finish");
        let resumed = game.observe();
        assert_eq!(
            resumed.operation_decision(),
            Some(OperationDecision::Operation(ActiveOperation::PaidRally))
        );
        assert_eq!(
            resumed.launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::Done)
        );
    }

    #[test]
    fn cash_question_during_free_assault_stays_distinct_from_cash_request() {
        let mut start = Start {
            current_card: 6,
            draw_deck: vec![1],
            ..Start::standard(1)
        };
        start.resources = [20; 4];
        for space in &mut start.spaces {
            space.pieces.clear();
            space.cash.clear();
        }
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.pieces.extend([
            Group {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                count: 2,
            },
            Group {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 1,
            },
        ]);
        havana.cash.push(CashHolder {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1,
        });
        let la_habana = start
            .spaces
            .iter_mut()
            .find(|s| s.id == "la-habana")
            .unwrap();
        la_habana.pieces.extend([
            Group {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                count: 1,
            },
            Group {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 1,
            },
            Group {
                faction: Faction::Syndicate,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
        ]);
        la_habana.cash.push(CashHolder {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state: State::Active,
            cash: 1,
        });

        let mut game = start.game().unwrap();
        submit(&mut game, "government:assault");
        submit(&mut game, "launder:assault:havana");
        // Syndicate owns Cash too, so ChoosingCash opens before ChoosingOperation.
        assert_eq!(
            game.observe().operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingCash {
                faction: Faction::Government,
                operation: Operation::Assault,
            }))
        );
        submit(&mut game, "launder:cash:havana:government:troops:1");
        assert_eq!(
            game.observe().operation_decision(),
            Some(OperationDecision::Launder(LaunderMenu::ChoosingOperation {
                faction: Faction::Government,
                operation: Operation::Assault,
            }))
        );
        submit(&mut game, "government:assault");
        submit(&mut game, "assault:la-habana:syndicate");

        let question = game.observe();
        assert_eq!(question.owner, Faction::Syndicate);
        assert!(question.cash_question.is_some());
        assert_eq!(
            question.operation_decision(),
            Some(OperationDecision::Operation(
                ActiveOperation::GovernmentAssault
            ))
        );
        assert!(question.space_reasons.is_empty());
        assert!(space_targets(&question).is_none());
    }
}
