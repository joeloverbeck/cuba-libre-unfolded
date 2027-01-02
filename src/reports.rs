//! Action reports (#207): what each faction's action did, as committed facts. A report is
//! derived, with no window, from the committed positions and their decision results.
//! A faction seat's view gives the match's reports as its recent results, and an
//! edition prints one.
//!
//! An action belongs to the faction whose action it is, a Pass too (which is not
//! executing), even while another faction decides inside it: a giver its Resource
//! transfer, or 26July the free Rally that Directorio's Event grants it. Turning the card
//! is in no action.
//!
//! [`Reports::since`] reports what followed a revision, so a report starts where the
//! previous one ended and nothing is told twice. The words are fixed per kind of action
//! (`words`): they state what changed and judge nothing.
//!
//! Resource transfers within Construct are reported as they occurred, alongside payments.
//! Other actions gather transfers by direction, and voluntary removals by faction.

mod words;

/// The table's notices list as the reports do.
#[cfg(feature = "tabletop")]
pub(crate) use words::listing;

use crate::game::{Infiltrated, Subverted, manifesto::ManifestoOutcome};
use crate::{
    ActionChoice, AssaultResolution, CapturedGoods, Choice, ConstructPlan, ConstructResolution,
    Eligibility, EventOutcome, EventProgress, Faction, FangioView, Flip, Game, Group, Kidnap, Kind,
    Manifesto, ManifestoPlacement, Next, Observation, PaidRallyView, Rally, RallyAction, Removal,
    Space, Standing, State, TerrorView, Transfer, title,
};
use crate::{FangioShadedView, TwelveView};
use serde::Serialize;

/// Which action a report is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// No action is chosen: 26July went back to its action choice.
    Undecided,
    Pass,
    Terror,
    Attack,
    March,
    EventUnshaded,
    EventShaded,
    Manifesto,
    PaidRally,
    Train,
    Garrison,
    Sweep,
    Assault,
    Construct,
}
impl From<crate::Operation> for Action {
    fn from(operation: crate::Operation) -> Self {
        use crate::Operation;
        match operation {
            Operation::Attack => Self::Attack,
            Operation::March => Self::March,
            Operation::Terror => Self::Terror,
            Operation::Train => Self::Train,
            Operation::Garrison => Self::Garrison,
            Operation::Sweep => Self::Sweep,
            Operation::Assault => Self::Assault,
            Operation::Rally => Self::PaidRally,
            Operation::Construct => Self::Construct,
        }
    }
}

/// What one faction's action did between two revisions of the match.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The faction whose action it is.
    pub faction: Faction,
    pub action: Action,
    pub card: u8,
    pub card_title: &'static str,
    /// The faction's role on the card as the action began: "1st Eligible" or "2nd Eligible".
    pub role: &'static str,
    /// The Sequence of Play box the action is recorded in, once it is.
    pub recorded: Option<&'static str>,
    /// Construct's name on this card, from the rules state: "Limited Construct" after
    /// a 1st Eligible Operation, otherwise "Construct" (R 2.3.4–5).
    #[serde(skip)]
    pub construct: &'static str,
    /// The revision it starts after, where the previous report ended.
    pub from_revision: u64,
    pub to_revision: u64,
    /// Whether an earlier report told the action's beginning.
    pub continues: bool,
    /// Whether the action has ended.
    pub complete: bool,
    /// The names of the spaces where something happened, each once.
    pub spaces: Vec<String>,
    pub headline: String,
    pub summary: Option<String>,
    /// What happened. Repeated transfers and voluntary removals may be grouped.
    pub articles: Vec<Article>,
    /// Every faction's Resources and victory standing, changed or not.
    pub standings: Vec<Row>,
    /// What else differs between the two revisions: Control, Available Forces, markers,
    /// victory totals and eligibility, each only if it changed.
    pub notes: Vec<Article>,
}

/// A title and its sentences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Article {
    pub title: String,
    pub lines: Vec<String>,
    /// The die it tells of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub die: Option<u8>,
}

/// One faction's row of the standings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Row {
    pub faction: Faction,
    pub resources: FromTo,
    /// The total its victory counts (R 7.2); the Syndicate's is its open Casinos.
    pub score: FromTo,
    pub margin: FromTo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FromTo {
    pub from: i16,
    pub to: i16,
}

/// The match's committed positions.
#[derive(Clone, Debug)]
pub struct Reports {
    moments: Vec<Moment>,
}

impl Reports {
    /// The reports of a match that stands at `seen`: none yet.
    pub fn new(seen: &Observation) -> Self {
        Self {
            moments: vec![Moment::of(seen)],
        }
    }

    /// Takes in the position one committed decision made.
    pub fn record(&mut self, seen: &Observation) {
        self.moments.push(Moment::of(seen));
    }

    /// Records the accepted decision when two choices can lead to the same position.
    pub fn record_decision(&mut self, seen: &Observation, action: &str) {
        let mut moment = Moment::of(seen);
        moment.withdrawn_request = action == crate::game::actions::WITHDRAW;
        // Back from a Launder's free Operation leads to its Launder, and undoes nothing.
        moment.went_back = action == crate::game::actions::BACK_TO_CHOICE
            && !self.moments.last().is_some_and(Moment::laundering);
        moment.returned_cash = self.moments.last().and_then(|before| {
            crate::game::returned_cash(&before.spaces, before.executing?, action)
        });
        moment.cash_transfer = self
            .moments
            .last()
            .and_then(|before| crate::game::transferred_cash(&before.spaces, action));
        self.moments.push(moment);
    }

    /// The reports and final observation of a match replayed from its opening by
    /// `decisions`, each a choice's action without the revision.
    pub(crate) fn replayed(mut game: Game, decisions: &[String]) -> (Self, Observation) {
        let mut seen = game.observe();
        let mut reports = Self::new(&seen);
        for decision in decisions {
            game.apply(decision)
                .expect("An admitted save's decisions replay");
            seen = game.observe();
            reports.record_decision(&seen, decision);
        }
        (reports, seen)
    }

    /// A report of each action so far, whole, in order. The last may be in progress.
    pub fn all(&self) -> Vec<Report> {
        self.since(0)
    }

    /// The reports of what followed `revision`, one for each action, in order. The first
    /// may continue an action already reported up to `revision`, and the last may be in
    /// progress. An action in which nothing was done yet is not reported.
    pub fn since(&self, revision: u64) -> Vec<Report> {
        let mut at = self
            .moments
            .iter()
            .rposition(|moment| moment.revision <= revision)
            .unwrap_or_default();
        let mut reports = vec![];
        while at + 1 < self.moments.len() {
            let opened = &self.moments[at];
            let Some(faction) = opened.actor else {
                at += 1;
                continue;
            };
            let end = (at + 1..self.moments.len())
                .find(|&later| !self.moments[later].in_action_of(opened))
                .unwrap_or(self.moments.len() - 1);
            let continues = at
                .checked_sub(1)
                .is_some_and(|before| self.moments[before].in_action_of(opened));
            reports.extend(span(&self.moments[at..=end], faction, continues));
            at = end;
        }
        reports
    }
}

/// A committed Profit, as a report reads it.
#[derive(Clone, Debug)]
struct CommittedProfit {
    /// The spaces it acted in, by id, in map order.
    spaces: Vec<String>,
    /// Each item as the authority states it.
    lines: Vec<String>,
}

/// What a report reads of one committed position.
#[derive(Clone, Debug)]
struct Moment {
    revision: u64,
    card: u8,
    preview_card: Option<u8>,
    /// The faction whose action is open, or none while only the card is to be turned.
    actor: Option<Faction>,
    executing: Option<Faction>,
    action: ActionChoice,
    attack: Option<crate::Attack>,
    march: Option<crate::March>,
    event_executor: Option<Faction>,
    event: Option<EventProgress>,
    manifesto: Option<Manifesto>,
    paid_rally: Option<PaidRallyView>,
    the_twelve: Option<TwelveView>,
    fangio_shaded: Option<FangioShadedView>,
    fangio: Option<FangioView>,
    eligibility: Eligibility,
    next: Option<Next>,
    passed: [bool; 4],
    resources: [u8; 4],
    spaces: Vec<Space>,
    available: Vec<Group>,
    markers_available: u8,
    standings: Vec<Standing>,
    transfer: Option<Transfer>,
    /// The decision withdrew a request and nothing else, which the position alone does not
    /// tell from a decline.
    withdrawn_request: bool,
    /// Whether the decision that led here left an Operation for the choice of action.
    went_back: bool,
    /// Where the Cash of a holder this decision returned went (R 4.5.2).
    returned_cash: Option<crate::ReturnedCash>,
    /// The Cash transfer this decision made (R 4.5.2).
    cash_transfer: Option<crate::CashTransfer>,
    removal: Option<Removal>,
    kidnap: Option<Kidnap>,
    ransom: Option<crate::Ransom>,
    /// This executing Operation's committed Infiltrate (R 4.3.1), read from
    /// [`Observation::committed_steps`] while Infiltrate is this Operation's committed
    /// Special Activity.
    infiltrated: Option<Infiltrated>,
    /// This executing Operation's committed Subvert (R 4.4.1), read from
    /// [`Observation::committed_steps`] while Subvert is this Operation's committed
    /// Special Activity.
    subverted: Option<Subverted>,
    transport_outcome: Option<crate::TransportOutcome>,
    air_strike_outcome: Option<crate::AirStrikeOutcome>,
    reprisal_outcome: Option<crate::ReprisalOutcome>,
    terror: Option<TerrorView>,
    assassination: Option<crate::game::Assassination>,
    train: Option<crate::TrainView>,
    garrison: Option<crate::GarrisonView>,
    sweep: Option<crate::SweepView>,
    assault_paid: Vec<AssaultResolution>,
    assault_ahead: Option<String>,
    /// A faction's Launder (R 2.3.6), from its opening until the card turns.
    launder: Option<crate::LaunderView>,
    construct_paid: Vec<ConstructResolution>,
    construct_ahead: Option<String>,
    /// This action's committed Profit (R 4.5.1–4.5.2).
    profit: Option<CommittedProfit>,
    /// This action's committed Muscle (R 4.5.3).
    muscle: Option<crate::MuscleView>,
    /// This action's committed Bribe (R 4.5.4).
    bribe: Option<crate::BribeView>,
    cash_available: u8,
}

impl Moment {
    fn of(seen: &Observation) -> Self {
        let event_open = seen.event.as_ref().is_some_and(|event| event.pending());
        let actor = if event_open {
            seen.event_executor
        } else if seen.executing.is_some() {
            seen.executing
        } else if seen.card_complete() || seen.choices.iter().any(Choice::turns_the_card) {
            None
        } else {
            Some(seen.owner)
        };
        Self {
            revision: seen.revision,
            card: seen.current_card,
            preview_card: seen.preview_card,
            actor,
            executing: seen.executing,
            action: seen.action,
            terror: seen.terror.clone(),
            assassination: seen.assassination.clone(),
            attack: seen.attack.clone(),
            march: seen.march.clone(),
            event_executor: seen.event_executor,
            event: seen.event.clone(),
            manifesto: seen.manifesto.clone(),
            paid_rally: seen.paid_rally.clone(),
            the_twelve: seen.the_twelve.clone(),
            fangio_shaded: seen.fangio_shaded.clone(),
            fangio: seen.fangio.clone(),
            eligibility: seen.eligibility.clone(),
            next: seen.next.clone(),
            passed: seen.passed,
            resources: seen.resources,
            spaces: seen.spaces.clone(),
            available: seen.available.clone(),
            markers_available: seen.marker_supply.available,
            standings: seen.standings.clone(),
            transfer: seen.transfer.clone(),
            withdrawn_request: false,
            went_back: false,
            returned_cash: None,
            cash_transfer: None,
            removal: seen.removal.clone(),
            kidnap: seen.kidnap.clone(),
            ransom: seen.ransom.clone(),
            infiltrated: seen.committed_infiltrate().cloned(),
            subverted: seen.committed_subvert().cloned(),
            transport_outcome: seen.transport.as_ref().and_then(|t| t.outcome.clone()),
            air_strike_outcome: seen.air_strike.as_ref().and_then(|a| a.outcome.clone()),
            reprisal_outcome: seen.reprisal.as_ref().and_then(|r| r.outcome.clone()),
            train: seen.train.clone(),
            garrison: seen.garrison.clone(),
            sweep: seen.sweep.clone(),
            assault_paid: seen.assault_paid.clone(),
            assault_ahead: seen.assault_ahead.clone(),
            launder: seen.launder.clone(),
            construct_paid: seen.construct_paid.clone(),
            construct_ahead: seen.construct_ahead.clone(),
            profit: seen
                .profit
                .as_ref()
                .filter(|profit| profit.committed)
                .map(|profit| {
                    let mut spaces: Vec<String> = profit
                        .placements
                        .iter()
                        .map(|p| p.space.clone())
                        .chain(profit.closings.iter().map(|c| c.space.clone()))
                        .collect();
                    spaces.dedup();
                    CommittedProfit {
                        spaces,
                        lines: profit.record.clone(),
                    }
                }),
            muscle: seen.muscle.clone().filter(|muscle| muscle.committed),
            bribe: seen.bribe.clone().filter(|bribe| bribe.committed),
            cash_available: seen.cash_available,
        }
    }

    /// Whether the action open at `other` is open here too.
    fn in_action_of(&self, other: &Self) -> bool {
        (self.actor, self.card) == (other.actor, other.card)
    }

    /// The faction that is asked to spend its Cash for a Launder.
    fn asked_for_cash(&self) -> Option<Faction> {
        self.launder.as_ref()?.asked
    }

    /// The open free Operation of a Launder, whose steps this position tells.
    fn laundering(&self) -> bool {
        self.launder
            .as_ref()
            .is_some_and(crate::LaunderView::playing)
    }

    /// Which action `faction` has chosen on this card.
    fn action_of(&self, faction: Faction) -> Action {
        if self.passed[faction.index()] {
            return Action::Pass;
        }
        if self.event_executor == Some(faction) {
            return match &self.event {
                _ if self.manifesto.is_some() => Action::Manifesto,
                _ if self.the_twelve.is_some() || self.fangio_shaded.is_some() => {
                    Action::EventShaded
                }
                _ if self.fangio.is_some() => Action::EventUnshaded,
                None => Action::Undecided,
                Some(
                    EventProgress::ExecuteShaded
                    | EventProgress::Complete(EventOutcome::Shaded { .. }),
                ) => Action::EventShaded,
                Some(_) => Action::EventUnshaded,
            };
        }
        // A completed Operation is read from the card's action record (#522).
        let mut done = self.eligibility.card_actions.iter();
        let done = done.find(|action| action.faction == faction);
        if let Some(operation) = done.and_then(|action| action.kind.operation()) {
            return operation.into();
        }
        match faction {
            // What a Launder plays is part of the Operation that it interrupts.
            f if self
                .launder
                .as_ref()
                .is_some_and(|launder| launder.faction == f) =>
            {
                self.launder
                    .as_ref()
                    .map_or(Action::Undecided, |launder| launder.operation.into())
            }
            f if self.paid_rally.as_ref().is_some_and(|r| r.faction == f) => Action::PaidRally,
            f if self.attack.as_ref().is_some_and(|a| a.faction() == f) => Action::Attack,
            f if self.march.as_ref().is_some_and(|m| m.faction() == f) => Action::March,
            f if self.terror.as_ref().is_some_and(|t| t.faction == f) => Action::Terror,
            Faction::M26 => match self.action {
                ActionChoice::Open => Action::Undecided,
                ActionChoice::Pass => Action::Pass,
            },
            Faction::Government if self.train.is_some() => Action::Train,
            Faction::Government if self.garrison.is_some() => Action::Garrison,
            Faction::Government if self.sweep.is_some() => Action::Sweep,
            Faction::Government if self.executing == Some(faction) => Action::Assault,
            Faction::Syndicate if self.executing == Some(faction) => Action::Construct,
            _ => Action::Undecided,
        }
    }

    fn rally(&self) -> Option<&Rally> {
        match &self.event {
            Some(
                EventProgress::Rally(rally)
                | EventProgress::Complete(EventOutcome::Unshaded(rally)),
            ) => Some(rally),
            _ => None,
        }
    }

    fn event_ended(&self) -> bool {
        self.event.as_ref().is_some_and(|event| !event.pending())
    }

    fn flips(&self) -> Option<&[Flip]> {
        match self.event.as_ref().and_then(EventProgress::outcome) {
            Some(EventOutcome::Shaded { flips }) => Some(flips),
            _ => None,
        }
    }

    /// The pending Transfer request: its giver, its recipient and the amount asked.
    fn request(&self) -> Option<(Faction, Faction, u8)> {
        match self.transfer {
            Some(Transfer::Authorizing {
                giver,
                recipient,
                amount,
                ..
            }) => Some((giver, recipient, amount)),
            _ => None,
        }
    }

    fn space(&self, id: &str) -> &Space {
        self.spaces
            .iter()
            .find(|space| space.id == id)
            .expect("A space of the map")
    }

    fn resources(&self, faction: Faction) -> u8 {
        self.resources[faction.index()]
    }
}

/// A faction's Resources before and after one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Balance {
    from: u8,
    to: u8,
}

/// One origin of a committed Muscle relocation, for the Action report.
struct MuscleOrigin {
    space: String,
    count: u8,
    cash: u8,
    cubes: (u8, u8),
}

/// One thing an action did. A `space` is a space's name.
enum Item {
    AttackPayment {
        space: String,
        paid: u8,
    },
    March {
        destinations: Vec<String>,
        groups: Vec<String>,
        paid: u8,
    },
    AttackResolution {
        space: String,
        face: Option<u8>,
        strength: u8,
        activated: u8,
    },
    /// The Guerrilla that a 1 or an Ambush places, or that none was Available.
    AttackGoods {
        space: String,
        placed: bool,
    },
    AttackTarget {
        space: String,
        group: Group,
    },
    /// Where the Cash of pieces that an Attack or an Ambush removed in this space went.
    AttackCash {
        space: String,
        cash: Vec<crate::CashDisposition>,
    },
    WentBack {
        /// The giver of the request it withdrew.
        request: Option<Faction>,
    },
    Pass(Balance),
    Transfers(Transfers),
    Removed {
        faction: Faction,
        /// A space and a group that left it.
        groups: Vec<(String, Group)>,
        /// Where each returned holder's Cash went, then the Cash Available before and
        /// after, when it changed (R 4.5.2).
        cash: Vec<String>,
    },
    ManagedCasinos {
        space: String,
        group: Group,
        closed_in_place: bool,
        effects: CasinoEffects,
    },
    Infiltrate {
        space: String,
        cube: Kind,
        replaced: bool,
        cash: Vec<crate::CashDisposition>,
    },
    Subvert {
        space: String,
        /// The Province's level before Subvert set it to Neutral (R 1.6).
        level: i8,
        /// The Resources Directorio gained, capped at 49 (R 1.8, 4.4.1).
        gained: u8,
        resources: FromTo,
    },
    Transport {
        origin: String,
        destination: String,
        troops: u8,
        cash: u8,
    },
    /// Government's committed Air Strike, with its space's display name.
    AirStrike {
        space: String,
        outcome: crate::AirStrikeOutcome,
    },
    /// Government's committed Reprisal, with its space's and any destination's display
    /// names.
    Reprisal {
        space: String,
        destination: Option<String>,
        outcome: crate::ReprisalOutcome,
    },
    Kidnap {
        space: String,
        kidnap: Kidnap,
    },
    /// A Kidnap that took 1 Cash marker instead of rolling.
    Ransom {
        space: String,
        ransom: crate::Ransom,
    },
    Terror {
        space: String,
        paid: u8,
        balance: Balance,
        activated: u8,
        markers: u8,
        sabotage: bool,
        support: Option<(i8, i8)>,
    },
    Assassinate {
        space: String,
        outcome: crate::game::Assassination,
    },
    Assault {
        space: String,
        paid: u8,
        balance: Balance,
        /// The pieces that left the space.
        removed: Vec<Group>,
        /// The Casinos that closed.
        closed: u8,
        cash: Vec<crate::CashDisposition>,
    },
    Construct {
        space: String,
        paid: u8,
        balance: Balance,
        plan: ConstructPlan,
        effects: CasinoEffects,
    },
    /// A Cash owner's transfer: the space, both pieces and the Cash (R 4.5.2).
    CashTransfer {
        space: String,
        transfer: crate::CashTransfer,
    },
    /// What came of asking `owner` to spend its Cash for a Launder (R 2.3.6).
    CashRequest {
        owner: Faction,
        status: CashRequestStatus,
    },
    /// The Cash marker that a Launder removed, and the Cash Available before and after
    /// (R 2.3.6).
    Launder {
        space: String,
        cash: crate::LaunderedCash,
        available: (u8, u8),
    },
    /// A step of the free Operation that a Launder played.
    Laundered(Box<Item>),
    /// What a faction paid ahead for `what`, which it resolves later.
    PaidAhead {
        what: String,
        paid: u8,
        balance: Balance,
    },
    /// Profit's committed result: the spaces it acted in, each Cash placed with its
    /// holder and owner or each Casino closed and Cash removed, the Cash Available and
    /// Syndicate's Resources before and after (R 4.5.1–4.5.2).
    Profit {
        spaces: Vec<String>,
        lines: Vec<String>,
        available: (u8, u8),
        resources: Balance,
    },
    /// Muscle's committed result: each origin with the cubes it gave, any carried Cash and those
    /// before and after, then the destination's (R 4.5.3, 4.5.2).
    Muscle {
        destination: String,
        kind: Kind,
        from: Vec<MuscleOrigin>,
        there: (u8, u8),
    },
    /// Bribe's committed result: its space, what Syndicate paid, and the pieces it returned
    /// or flipped, as they stood before (R 4.5.4).
    Bribe {
        space: String,
        paid: u8,
        balance: Balance,
        pieces: Vec<crate::BribedPieces>,
        cash: Vec<crate::CashDisposition>,
    },
    Shaded {
        /// A space and the Guerrillas Activated there.
        flips: Vec<(String, u8)>,
    },
    DeclinedPlacement(Faction),
    PlacedManifesto {
        space: String,
        placement: ManifestoPlacement,
    },
    /// The shaded Event of The Twelve: the groups it returned from one space, or no
    /// space and no group when no Guerrilla was on the map.
    TwelveReturn {
        space: Option<String>,
        groups: Vec<Group>,
        cash: Vec<crate::CashDisposition>,
    },
    /// The shaded Event of Fangio: spaces acted in, each opened Casino or placed Cash
    /// sentence, and Cash Available before and after.
    FangioShaded {
        spaces: Vec<String>,
        lines: Vec<String>,
        available: (u8, u8),
    },
    /// Unshaded Fangio (card 21): the City chosen and its Support/Opposition before and after.
    FangioShift {
        space: String,
        from: i8,
        to: i8,
        has_m26: bool,
    },
    Granted(Faction),
    Rally {
        faction: Faction,
        space: String,
        action: RallyAction,
        payment: Option<Balance>,
        cash_moves: Vec<crate::ReturnedCash>,
        carried_cash: u8,
        cash_available: (u8, u8),
    },
    NoRally(Faction),
    TrainPlace {
        space: String,
        paid: u8,
        balance: Balance,
        troops: u8,
        police: u8,
    },
    TrainBase {
        space: String,
        troops: u8,
        police: u8,
        cash_moves: Vec<crate::ReturnedCash>,
        cash_available: (u8, u8),
    },
    TrainCivicAction {
        space: String,
        paid: u8,
        balance: Balance,
        removed_terror: bool,
        support_from: i8,
        support_to: i8,
    },
    GarrisonMoves {
        paid: u8,
        balance: Balance,
        moves: Vec<String>,
        destinations: Vec<String>,
    },
    GarrisonActivate {
        space: String,
        activated: Vec<(Faction, u8)>,
    },
    GarrisonAssault {
        space: String,
        removed: Vec<(Faction, u8)>,
        cash: Vec<crate::CashDisposition>,
    },
    SweepMoves {
        paid: u8,
        balance: Balance,
        moves: Vec<String>,
        destinations: Vec<String>,
    },
    SweepActivate {
        space: String,
        activated: Vec<(Faction, u8)>,
    },
}

/// Standing and Control changes at the decision that changed a Casino.
struct CasinoEffects {
    open: Option<FromTo>,
    control: Option<(Option<Faction>, Option<Faction>)>,
}

impl CasinoEffects {
    fn between(before: &Moment, after: &Moment, was: &Space, is: &Space) -> Self {
        let syndicate = Faction::Syndicate.index();
        let from = before.standings[syndicate].score;
        let to = after.standings[syndicate].score;
        let control = (was.control(), is.control());
        Self {
            open: (from != to).then_some(FromTo { from, to }),
            control: (control.0 != control.1).then_some(control),
        }
    }
}

/// What has come of a Cash request: nothing yet, or its end.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CashRequestStatus {
    Pending,
    Agreed,
    Declined,
    Withdrawn,
}

/// What was asked and given between one giver and one recipient.
struct Transfers {
    giver: Faction,
    recipient: Faction,
    /// The amount first asked, and how many times the recipient asked.
    asked: Option<u8>,
    asks: u16,
    moves: u16,
    given: u16,
    /// The giver's and the recipient's balances around the last one that moved.
    balances: Option<(Balance, Balance)>,
    /// Requests answered with nothing.
    unmet: u16,
    withdrawn: u16,
    /// The amount the recipient asks for and the giver has not decided.
    pending: Option<u8>,
}

/// The report of one action's `moments`, or none if there is nothing to tell.
fn span(moments: &[Moment], faction: Faction, continues: bool) -> Option<Report> {
    let (first, last) = (moments.first()?, moments.last()?);
    let complete = !last.in_action_of(first);
    let mut items = vec![];
    for step in moments.windows(2) {
        happened(&step[0], &step[1], continues, &mut items);
    }
    let action = last.action_of(faction);
    let told = !items.is_empty() || complete || (!continues && action != Action::Undecided);
    let again = continues && first.action_of(faction) == action;
    let first_eligible = first.eligibility.first == faction;
    let summary = words::summary(faction, &items);
    told.then(|| Report {
        faction,
        action,
        card: first.card,
        card_title: title(first.card),
        role: if first_eligible {
            "1st Eligible"
        } else {
            "2nd Eligible"
        },
        recorded: (last.eligibility.recorded_box(faction)).map(crate::SequenceBox::name),
        construct: first.eligibility.construct_name(),
        from_revision: first.revision,
        to_revision: last.revision,
        continues,
        complete,
        spaces: spaces(&items),
        headline: words::headline(
            faction,
            action,
            first.eligibility.construct_name(),
            again,
            complete,
            &items,
        ),
        summary,
        articles: words::articles(faction, action, &items),
        standings: standings(first, last),
        notes: words::notes(first, last, faction),
    })
}

fn standings(first: &Moment, last: &Moment) -> Vec<Row> {
    first
        .standings
        .iter()
        .zip(&last.standings)
        .map(|(was, is)| Row {
            faction: is.faction,
            resources: FromTo {
                from: first.resources(is.faction).into(),
                to: last.resources(is.faction).into(),
            },
            score: FromTo {
                from: was.score,
                to: is.score,
            },
            margin: FromTo {
                from: was.margin,
                to: is.margin,
            },
        })
        .collect()
}

/// Adds what one committed decision did. A decision that only opens or closes a step does
/// nothing.
fn happened(before: &Moment, after: &Moment, continues: bool, items: &mut Vec<Item>) {
    if after.went_back {
        // Back is offered only before the first Operation effect. No Operation's
        // transfer is one (#530, #531), so a Resource that moved stays told: a
        // Resource transfer is never erased (R 1.5.1). Requests that moved nothing are
        // undone with the rest.
        items.retain_mut(|item| match item {
            Item::Transfers(told) if told.moves > 0 => {
                told.pending = None;
                true
            }
            _ => false,
        });
        if continues {
            items.push(Item::WentBack {
                request: before.request().map(|(giver, ..)| giver),
            });
        }
        return;
    }
    // Opening a Launder's free Operation changes nothing on the board. Exiting one commits at
    // most a free March's Finish (which moves its planned groups and spends the Cash marker in
    // one step); never re-diff the resumed waiting Operation's already-recorded steps.
    if !before.laundering() && after.laundering() {
        transferred(before, after, items);
        return;
    }
    if before.laundering() && !after.laundering() {
        let name = |id: &str| after.space(id).name.clone();
        let spent = |moment: &Moment| moment.launder.as_ref().is_some_and(|launder| launder.spent);
        let spent_cash = (!spent(before) && spent(after))
            .then(|| after.launder.as_ref().and_then(|l| l.cash.clone()))
            .flatten();
        if let Some(cash) = spent_cash.clone() {
            items.push(Item::Launder {
                space: name(&cash.from.space),
                cash,
                available: (before.cash_available, after.cash_available),
            });
        }
        if spent(after)
            && let Some(march) = &before.march
            && march.destinations().next().is_some()
        {
            let faction = march.faction();
            let groups = march.group_texts(&before.spaces);
            items.push(Item::Laundered(Box::new(Item::March {
                destinations: march.destinations().map(name).collect(),
                groups,
                paid: before.resources(faction) - after.resources(faction),
            })));
        }
        transferred(before, after, items);
        return;
    }
    if after.laundering() {
        let earlier = items.len();
        happened_on_the_board(before, after, items);
        // Its Operation's own steps are told as the Launder's.
        let steps = items.split_off(earlier);
        items.extend(steps.into_iter().map(|item| match item {
            Item::TrainPlace { .. }
            | Item::TrainBase { .. }
            | Item::TrainCivicAction { .. }
            | Item::GarrisonMoves { .. }
            | Item::GarrisonActivate { .. }
            | Item::GarrisonAssault { .. }
            | Item::SweepMoves { .. }
            | Item::SweepActivate { .. }
            | Item::Assault { .. }
            | Item::March { .. }
            | Item::AttackPayment { .. }
            | Item::AttackResolution { .. }
            | Item::AttackTarget { .. }
            | Item::AttackCash { .. }
            | Item::AttackGoods { .. }
            | Item::Terror { .. }
            | Item::Rally { .. } => Item::Laundered(Box::new(item)),
            other => other,
        }));
        return;
    }
    happened_on_the_board(before, after, items);
}

/// Adds what one decision changed, besides going back.
fn happened_on_the_board(before: &Moment, after: &Moment, items: &mut Vec<Item>) {
    cash_requested(before, after, items);
    let name = |id: &str| after.space(id).name.clone();
    let spent = |moment: &Moment| moment.launder.as_ref().is_some_and(|launder| launder.spent);
    if before.laundering()
        && !spent(before)
        && spent(after)
        && let Some(cash) = (after.launder.as_ref()).and_then(|launder| launder.cash.clone())
    {
        items.push(Item::Launder {
            space: name(&cash.from.space),
            cash,
            available: (before.cash_available, after.cash_available),
        });
    }
    let paid_ahead = |faction: Faction, what: String| {
        let balance = balance(before, after, faction);
        Item::PaidAhead {
            what,
            paid: balance.from - balance.to,
            balance,
        }
    };
    if before.assault_ahead.is_none()
        && let Some(space) = &after.assault_ahead
    {
        items.push(paid_ahead(Faction::Government, name(space)));
    }
    if before.construct_ahead.is_none()
        && let Some(space) = &after.construct_ahead
    {
        items.push(paid_ahead(Faction::Syndicate, name(space)));
    }
    if before
        .paid_rally
        .as_ref()
        .is_none_or(|rally| rally.ahead.is_none())
        && let Some(rally) = &after.paid_rally
        && let Some(space) = &rally.ahead
    {
        items.push(paid_ahead(rally.faction, name(space)));
    }
    if before
        .terror
        .as_ref()
        .is_none_or(|terror| terror.ahead.is_none())
        && let Some(terror) = &after.terror
        && let Some(space) = &terror.ahead
    {
        items.push(paid_ahead(terror.faction, name(space)));
    }
    if let (Some(was), Some(is)) = (&before.march, &after.march)
        && was.paid_destinations().len() < is.paid_destinations().len()
    {
        let added: Vec<String> = is.paid_destinations()[was.paid_destinations().len()..]
            .iter()
            .map(|id| name(id))
            .collect();
        items.push(paid_ahead(is.faction(), added.join(", ")));
    }
    let placing = |moment: &Moment| {
        moment
            .train
            .as_ref()
            .and_then(|train| train.placing.clone())
    };
    if placing(before).is_some_and(|placing| !placing.paid)
        && let Some(placing) = placing(after).filter(|placing| placing.paid)
    {
        items.push(paid_ahead(Faction::Government, name(&placing.space)));
    }
    if let (Some(was), Some(is)) = (&before.garrison, &after.garrison)
        && was.paid.is_none()
        && is.paid.is_some()
        && !is.moved
    {
        items.push(paid_ahead(Faction::Government, "Garrison".into()));
    }
    if let (Some(was), Some(is)) = (&before.sweep, &after.sweep)
        && was.paid.is_none()
        && is.paid.is_some()
        && !is.moved
    {
        let spaces: Vec<String> = is.destinations.iter().map(|id| name(id)).collect();
        items.push(paid_ahead(Faction::Government, spaces.join(", ")));
    }
    if let Some(march) = &before.march
        && (after.march.is_none()
            || (before.laundering() && !after.laundering())
            || after
                .march
                .as_ref()
                .is_some_and(|next| next.resolved_group_count() > march.resolved_group_count()))
        && march.destinations().next().is_some()
    {
        let faction = march.faction();
        items.push(Item::March {
            destinations: march.destinations().map(name).collect(),
            groups: march.group_texts(&before.spaces),
            paid: before.resources(faction) - after.resources(faction),
        });
    }
    for faction in Faction::ALL {
        if after.passed[faction.index()] && !before.passed[faction.index()] {
            items.push(Item::Pass(balance(before, after, faction)));
        }
    }
    if let (None, Some(kidnap)) = (&before.kidnap, &after.kidnap) {
        items.push(Item::Kidnap {
            space: name(&kidnap.space),
            kidnap: kidnap.clone(),
        });
    }
    if let (None, Some(ransom)) = (&before.ransom, &after.ransom) {
        items.push(Item::Ransom {
            space: name(ransom.space()),
            ransom: ransom.clone(),
        });
    }
    if before.infiltrated.is_none()
        && let Some(done) = &after.infiltrated
    {
        items.push(Item::Infiltrate {
            space: name(&done.space),
            cube: done.cube,
            replaced: done.replaced,
            cash: done.cash.clone(),
        });
    }
    if before.subverted.is_none()
        && let Some(done) = &after.subverted
    {
        let index = Faction::Directorio.index();
        items.push(Item::Subvert {
            space: name(&done.space),
            level: before.space(&done.space).support,
            gained: done.gained,
            resources: FromTo {
                from: i16::from(before.resources[index]),
                to: i16::from(after.resources[index]),
            },
        });
    }
    if before.transport_outcome.is_none()
        && let Some(outcome) = &after.transport_outcome
    {
        items.push(Item::Transport {
            origin: name(&outcome.origin),
            destination: name(&outcome.destination),
            troops: outcome.troops,
            cash: outcome.cash_total(),
        });
    }
    if before.air_strike_outcome.is_none()
        && let Some(outcome) = &after.air_strike_outcome
    {
        items.push(Item::AirStrike {
            space: name(&outcome.space),
            outcome: outcome.clone(),
        });
    }
    if before.reprisal_outcome.is_none()
        && let Some(outcome) = &after.reprisal_outcome
    {
        items.push(Item::Reprisal {
            space: name(&outcome.space),
            destination: outcome.relocated.as_ref().map(|m| name(&m.destination)),
            outcome: outcome.clone(),
        });
    }
    if let Some(attack) = &after.attack {
        let earlier = before
            .attack
            .as_ref()
            .map_or(&[][..], crate::Attack::spaces);
        for (at, now) in attack.spaces().iter().enumerate() {
            let was = earlier.get(at);
            if was == Some(now) {
                continue;
            }
            let space = name(&now.space);
            if was.is_none() {
                items.push(Item::AttackPayment {
                    space: space.clone(),
                    paid: now.paid,
                });
            }
            let was = was.and_then(|was| was.result.as_ref());
            let Some(result) = &now.result else {
                continue;
            };
            if was.is_none() {
                items.push(Item::AttackResolution {
                    space: space.clone(),
                    face: result.face,
                    strength: result.strength,
                    activated: result.activated,
                });
            }
            for group in &result.removed {
                let alike = |taken: &&Group| taken.piece() == group.piece();
                let before = was.and_then(|was| was.removed.iter().find(alike));
                let count = group.count - before.map_or(0, |before| before.count);
                if count > 0 {
                    items.push(Item::AttackTarget {
                        space: space.clone(),
                        group: Group {
                            count,
                            ..group.clone()
                        },
                    });
                }
            }
            let told = was.map_or(0, |was| was.cash.len());
            if result.cash.len() > told {
                items.push(Item::AttackCash {
                    space: space.clone(),
                    cash: result.cash[told..].to_vec(),
                });
            }
            let goods = result.captured_goods;
            if was.is_none_or(|was| was.captured_goods != goods)
                && matches!(goods, CapturedGoods::Placed | CapturedGoods::NoneAvailable)
            {
                items.push(Item::AttackGoods {
                    space,
                    placed: goods == CapturedGoods::Placed,
                });
            }
        }
    }
    if let Some(terror) = &after.terror {
        let faction = terror.faction;
        let previous = before.terror.as_ref().map_or(0, |was| was.resolved.len());
        for resolved in terror.resolved.iter().skip(previous) {
            let (was, is) = (before.space(&resolved.space), after.space(&resolved.space));
            items.push(Item::Terror {
                space: is.name.clone(),
                paid: resolved.paid,
                balance: balance(before, after, faction),
                activated: lost(was, is)
                    .iter()
                    .filter(|group| group.faction == faction && group.state == State::Underground)
                    .map(|group| group.count)
                    .sum(),
                markers: is.terror - was.terror,
                sabotage: !was.sabotage && is.sabotage,
                support: (was.support != is.support).then_some((was.support, is.support)),
            });
        }
    }
    if before.assassination.is_none()
        && let Some(outcome) = &after.assassination
    {
        items.push(Item::Assassinate {
            space: name(&outcome.space),
            outcome: outcome.clone(),
        });
    }
    if let Some(after_train) = &after.train {
        let before_paid = before.train.as_ref().map_or(0, |t| t.paid.len());
        for paid in after_train.paid.iter().skip(before_paid) {
            items.push(Item::TrainPlace {
                space: name(&paid.space),
                paid: paid.paid,
                balance: balance(before, after, Faction::Government),
                troops: paid.troops,
                police: paid.police,
            });
        }
        if before
            .train
            .as_ref()
            .and_then(|t| t.base_outcome.as_ref())
            .is_none()
            && let Some(outcome) = &after_train.base_outcome
        {
            items.push(Item::TrainBase {
                space: name(&outcome.space),
                troops: outcome.troops,
                police: outcome.police,
                cash_moves: outcome.cash_moves.clone(),
                cash_available: (before.cash_available, after.cash_available),
            });
        }
        let before_civic_steps = before
            .train
            .as_ref()
            .and_then(|t| t.civic_action.as_ref())
            .map_or(0, |c| c.steps.len());
        if let Some(civic) = &after_train.civic_action {
            for step in civic.steps.iter().skip(before_civic_steps) {
                items.push(Item::TrainCivicAction {
                    space: name(&civic.space),
                    paid: 4,
                    balance: balance(before, after, Faction::Government),
                    removed_terror: step.removed_terror,
                    support_from: step.support_from,
                    support_to: step.support_to,
                });
            }
        }
    }
    if let Some(after_garrison) = &after.garrison {
        if !before.garrison.as_ref().is_some_and(|g| g.moved)
            && after_garrison.moved
            && let Some(paid) = after_garrison.paid
        {
            let moves: Vec<String> = after_garrison
                .moves
                .iter()
                .map(|m| m.summary(&name(&m.origin), &name(&m.destination)))
                .collect();
            let mut destinations: Vec<String> = Vec::new();
            for m in &after_garrison.moves {
                let dest = name(&m.destination);
                if !destinations.contains(&dest) {
                    destinations.push(dest);
                }
            }
            items.push(Item::GarrisonMoves {
                paid,
                balance: balance(before, after, Faction::Government),
                moves,
                destinations,
            });
        }
        let before_acts = before.garrison.as_ref().map_or(0, |g| g.activations.len());
        for act in after_garrison.activations.iter().skip(before_acts) {
            items.push(Item::GarrisonActivate {
                space: name(&act.space),
                activated: act.activated.clone(),
            });
        }
        if before
            .garrison
            .as_ref()
            .and_then(|g| g.assault_outcome.as_ref())
            .is_none()
            && let Some(outcome) = &after_garrison.assault_outcome
        {
            items.push(Item::GarrisonAssault {
                space: name(&outcome.space),
                removed: outcome.removed.clone(),
                cash: outcome.cash.clone(),
            });
        }
    }
    if let Some(after_sweep) = &after.sweep {
        if !before.sweep.as_ref().is_some_and(|s| s.moved)
            && after_sweep.moved
            && let Some(paid) = after_sweep.paid
        {
            let moves: Vec<String> = after_sweep
                .moves
                .iter()
                .map(|m| m.summary(&name(&m.origin), &name(&m.destination)))
                .collect();
            let destinations: Vec<String> =
                after_sweep.destinations.iter().map(|id| name(id)).collect();
            items.push(Item::SweepMoves {
                paid,
                balance: balance(before, after, Faction::Government),
                moves,
                destinations,
            });
        }
        let before_acts = before.sweep.as_ref().map_or(0, |s| s.activations.len());
        for act in after_sweep.activations.iter().skip(before_acts) {
            items.push(Item::SweepActivate {
                space: name(&act.space),
                activated: act.activated.clone(),
            });
        }
    }
    for paid in after.assault_paid.iter().skip(before.assault_paid.len()) {
        let (was, is) = (before.space(&paid.space), after.space(&paid.space));
        // An Assault closes an open Casino and removes every other piece (R 1.4.5).
        let (closed, removed): (Vec<_>, Vec<_>) = lost(was, is)
            .into_iter()
            .partition(|group| group.state == State::Open);
        // Payment commits when the space is chosen, before any Cash question (R 3.2.4, 4.5.2);
        // no Resource transfer is possible while Cash disposal waits, so the balance before it is
        // `after_gov + paid.paid`, unless the space was paid for by an earlier decision.
        let after_gov = after.resources[Faction::Government.index()];
        let ahead = before.assault_ahead.as_ref() == Some(&paid.space);
        items.push(Item::Assault {
            space: is.name.clone(),
            paid: paid.paid,
            balance: Balance {
                from: after_gov + if ahead { 0 } else { paid.paid },
                to: after_gov,
            },
            removed,
            closed: closed.iter().map(|group| group.count).sum(),
            cash: paid.cash.clone(),
        });
    }
    for paid in after
        .construct_paid
        .iter()
        .skip(before.construct_paid.len())
    {
        let (was, is) = (before.space(&paid.space), after.space(&paid.space));
        items.push(Item::Construct {
            space: is.name.clone(),
            paid: paid.paid,
            balance: balance(before, after, Faction::Syndicate),
            plan: paid.plan,
            effects: CasinoEffects::between(before, after, was, is),
        });
    }
    if before.profit.is_none()
        && let Some(CommittedProfit { spaces, lines }) = &after.profit
    {
        items.push(Item::Profit {
            spaces: spaces.iter().map(|space| name(space)).collect(),
            lines: lines.clone(),
            available: (before.cash_available, after.cash_available),
            resources: balance(before, after, Faction::Syndicate),
        });
    }
    if let Some(transfer) = &after.cash_transfer {
        items.push(Item::CashTransfer {
            space: name(&transfer.from.space),
            transfer: transfer.clone(),
        });
    }
    if before.muscle.is_none()
        && let Some(muscle) = &after.muscle
        && let (Some(destination), Some(kind)) = (&muscle.destination, muscle.kind)
    {
        let cubes = |moment: &Moment, id: &str| {
            moment
                .spaces
                .iter()
                .find(|space| space.id == id)
                .map_or(0, |space| {
                    crate::game::total(&space.pieces, Faction::Government, kind)
                })
        };
        let change = |id: &str| (cubes(before, id), cubes(after, id));
        items.push(Item::Muscle {
            destination: name(destination),
            kind,
            from: muscle
                .from
                .iter()
                .map(|from| MuscleOrigin {
                    space: name(&from.space),
                    count: from.count,
                    cash: from.cash_total(),
                    cubes: change(&from.space),
                })
                .collect(),
            there: change(destination),
        });
    }
    if before.bribe.is_none()
        && let Some(bribe) = &after.bribe
        && let (Some(space), Some((from, to))) = (&bribe.space, bribe.paid)
    {
        items.push(Item::Bribe {
            space: name(space),
            paid: crate::game::bribe::COST,
            balance: Balance { from, to },
            pieces: bribe.pieces.clone(),
            cash: bribe.cash.clone(),
        });
    }
    if let (None, Some(flips)) = (before.flips(), after.flips()) {
        items.push(Item::Shaded {
            flips: flips
                .iter()
                .map(|flip| (name(&flip.space), flip.count))
                .collect(),
        });
    }
    if let Some(manifesto) = &after.manifesto {
        items.extend(
            manifesto
                .outcomes_since(before.manifesto.as_ref())
                .iter()
                .map(|outcome| match outcome {
                    ManifestoOutcome::Declined(faction) => Item::DeclinedPlacement(*faction),
                    ManifestoOutcome::Placed(placement) => Item::PlacedManifesto {
                        space: name(&placement.space),
                        placement: placement.clone(),
                    },
                }),
        );
    }
    if let Some(fangio) = after.fangio_shaded.as_ref().filter(|event| event.committed)
        && before
            .fangio_shaded
            .as_ref()
            .is_none_or(|event| !event.committed)
    {
        let mut spaces: Vec<String> = fangio
            .selections
            .iter()
            .map(|effect| name(effect.space()))
            .collect();
        spaces.dedup();
        items.push(Item::FangioShaded {
            spaces,
            lines: fangio.record.iter().map(|item| item.text.clone()).collect(),
            available: (before.cash_available, after.cash_available),
        });
    }
    if let Some(removal) = after
        .the_twelve
        .as_ref()
        .and_then(|event| event.removal.as_ref())
        && before
            .the_twelve
            .as_ref()
            .is_none_or(|event| event.removal.is_none())
    {
        items.push(Item::TwelveReturn {
            space: removal.space.as_deref().map(name),
            groups: removal.pieces.clone(),
            cash: removal.cash.clone(),
        });
    }
    if let Some(shift) = after.fangio.as_ref().and_then(|event| event.shift.as_ref())
        && before
            .fangio
            .as_ref()
            .is_none_or(|event| event.shift.is_none())
    {
        items.push(Item::FangioShift {
            space: name(&shift.space),
            from: shift.from,
            to: shift.to,
            has_m26: shift.has_m26,
        });
    }
    rallied(before, after, items);
    transferred(before, after, items);
    if let (Some(_), Some(_), Some(faction)) = (&before.removal, &after.removal, before.executing) {
        removed(before, after, faction, items);
    }
}

fn balance(before: &Moment, after: &Moment, faction: Faction) -> Balance {
    Balance {
        from: before.resources(faction),
        to: after.resources(faction),
    }
}

/// The groups `is` holds fewer of than `was`, by how many fewer.
fn lost(was: &Space, is: &Space) -> Vec<Group> {
    was.pieces
        .iter()
        .filter_map(|group| {
            let left = is
                .pieces
                .iter()
                .find(|other| {
                    (other.faction, other.kind, other.state)
                        == (group.faction, group.kind, group.state)
                })
                .map_or(0, |other| other.count);
            (left < group.count).then(|| Group {
                count: group.count - left,
                ..group.clone()
            })
        })
        .collect()
}

/// What the ordinary paid Rally and the free Rally of the Event's unshaded text did. A card can
/// have had both.
fn rallied(before: &Moment, after: &Moment, items: &mut Vec<Item>) {
    if let Some(rally) = &after.paid_rally {
        let faction = rally.faction;
        // A Rally begun by another faction in the same slot has paid nothing yet.
        let done = before
            .paid_rally
            .as_ref()
            .filter(|r| r.faction == faction)
            .map_or(0, |r| r.resolutions.len());
        for step in rally.resolutions.iter().skip(done) {
            items.push(Item::Rally {
                faction,
                space: after.space(&step.space).name.clone(),
                action: step.action,
                payment: (step.paid > 0).then(|| balance(before, after, faction)),
                cash_moves: step.cash_moves.clone(),
                carried_cash: step.carried_cash,
                cash_available: (before.cash_available, after.cash_available),
            });
        }
    }
    let Some(rally) = after.rally() else {
        return;
    };
    let faction = rally.beneficiary;
    let done = before.rally().map_or_else(
        || {
            items.push(Item::Granted(faction));
            0
        },
        |rally| rally.resolutions.len(),
    );
    for step in rally.resolutions.iter().skip(done) {
        items.push(Item::Rally {
            faction,
            space: after.space(&step.space).name.clone(),
            action: step.action,
            payment: None,
            cash_moves: step.cash_moves.clone(),
            carried_cash: step.carried_cash,
            cash_available: (before.cash_available, after.cash_available),
        });
    }
    if after.event_ended() && !before.event_ended() && rally.resolutions.is_empty() {
        items.push(Item::NoRally(faction));
    }
}

fn cash_requested(before: &Moment, after: &Moment, items: &mut Vec<Item>) {
    let (owner, status) = match (before.asked_for_cash(), after.asked_for_cash()) {
        (None, Some(owner)) => (owner, CashRequestStatus::Pending),
        (Some(owner), None) if after.withdrawn_request => (owner, CashRequestStatus::Withdrawn),
        (Some(owner), None) => {
            let launder = after.launder.as_ref();
            let agreed = launder.is_some_and(|launder| launder.cash.is_some());
            let status = if agreed {
                CashRequestStatus::Agreed
            } else {
                CashRequestStatus::Declined
            };
            (owner, status)
        }
        _ => return,
    };
    // An answer takes the place of its request, where this report tells that too.
    if status != CashRequestStatus::Pending {
        items.retain(|item| {
            !matches!(
                item,
                Item::CashRequest {
                    status: CashRequestStatus::Pending,
                    ..
                }
            )
        });
    }
    items.push(Item::CashRequest { owner, status });
}

fn transferred(before: &Moment, after: &Moment, items: &mut Vec<Item>) {
    let gather = before.executing != Some(Faction::Syndicate);
    match (before.request(), after.request()) {
        (None, Some((giver, recipient, amount))) => {
            let told = between(items, giver, recipient, gather);
            told.asked.get_or_insert(amount);
            told.asks += 1;
            told.pending = Some(amount);
        }
        (Some((giver, recipient, _)), None) => {
            let told = between(items, giver, recipient, true);
            told.pending = None;
            let leaves = after.executing.is_none() || before.laundering() != after.laundering();
            if leaves || after.withdrawn_request {
                told.withdrawn += 1;
            } else if before.resources == after.resources {
                told.unmet += 1;
            } else {
                moved(before, after, told);
            }
        }
        (None, None) if before.transfer.is_some() && before.resources != after.resources => {
            let holds = |order: std::cmp::Ordering| {
                Faction::ALL
                    .into_iter()
                    .find(|&f| after.resources(f).cmp(&before.resources(f)) == order)
            };
            if let (Some(giver), Some(recipient)) = (
                holds(std::cmp::Ordering::Less),
                holds(std::cmp::Ordering::Greater),
            ) {
                moved(before, after, between(items, giver, recipient, gather));
            }
        }
        _ => {}
    }
}

fn moved(before: &Moment, after: &Moment, told: &mut Transfers) {
    let giver = balance(before, after, told.giver);
    told.moves += 1;
    told.given += u16::from(giver.from - giver.to);
    told.balances = Some((giver, balance(before, after, told.recipient)));
}

/// The last transfer in this direction if it is being continued, or a new entry.
fn between(
    items: &mut Vec<Item>,
    giver: Faction,
    recipient: Faction,
    continue_previous: bool,
) -> &mut Transfers {
    let known = continue_previous
        .then(|| {
            items.iter().rposition(|item| {
                matches!(item, Item::Transfers(told) if (told.giver, told.recipient) == (giver, recipient))
            })
        })
        .flatten();
    let at = known.unwrap_or_else(|| {
        items.push(Item::Transfers(Transfers {
            giver,
            recipient,
            asked: None,
            asks: 0,
            moves: 0,
            given: 0,
            balances: None,
            unmet: 0,
            withdrawn: 0,
            pending: None,
        }));
        items.len() - 1
    });
    match &mut items[at] {
        Item::Transfers(told) => told,
        _ => unreachable!("Found or made as Transfers"),
    }
}

/// `faction`'s own pieces that went to its Available Forces (R 1.4.1), told together.
fn removed(before: &Moment, after: &Moment, faction: Faction, items: &mut Vec<Item>) {
    for (was, is) in before.spaces.iter().zip(&after.spaces) {
        for group in lost(was, is)
            .into_iter()
            .filter(|group| group.faction == faction)
        {
            if group.kind == Kind::Casino {
                let closed = |space: &Space| {
                    space
                        .pieces
                        .iter()
                        .find(|piece| piece.kind == Kind::Casino && piece.state == State::Closed)
                        .map_or(0, |piece| piece.count)
                };
                items.push(Item::ManagedCasinos {
                    space: is.name.clone(),
                    closed_in_place: closed(is) > closed(was),
                    group,
                    effects: CasinoEffects::between(before, after, was, is),
                });
                continue;
            }
            let known = items
                .iter()
                .position(|item| matches!(item, Item::Removed { faction: f, .. } if *f == faction));
            let at = known.unwrap_or_else(|| {
                items.push(Item::Removed {
                    faction,
                    groups: vec![],
                    cash: vec![],
                });
                items.len() - 1
            });
            let Item::Removed { groups, .. } = &mut items[at] else {
                unreachable!("Found or made as Removed");
            };
            match groups.iter_mut().find(|(space, known)| {
                *space == is.name && (known.kind, known.state) == (group.kind, group.state)
            }) {
                Some((_, known)) => known.count += group.count,
                None => groups.push((is.name.clone(), group)),
            }
        }
    }
    if let Some(returned) = &after.returned_cash
        && let Some(Item::Removed { cash, .. }) = items
            .iter_mut()
            .find(|item| matches!(item, Item::Removed { faction: f, .. } if *f == faction))
    {
        cash.push(words::returned_cash(returned));
        if before.cash_available != after.cash_available {
            cash.push(format!(
                "Cash Available {} → {}.",
                before.cash_available, after.cash_available
            ));
        }
    }
}

/// The names of the spaces where `items` happened, in order, each once.
fn spaces(items: &[Item]) -> Vec<String> {
    let mut names: Vec<String> = vec![];
    for item in items {
        let item = match item {
            Item::Laundered(step) => step,
            item => item,
        };
        let here: Vec<&String> = match item {
            Item::Laundered(_) => unreachable!("a Launder plays no Launder"),
            Item::AttackPayment { space, .. }
            | Item::AttackResolution { space, .. }
            | Item::AttackGoods { space, .. }
            | Item::AttackTarget { space, .. }
            | Item::AttackCash { space, .. }
            | Item::Infiltrate { space, .. }
            | Item::Subvert { space, .. }
            | Item::Kidnap { space, .. }
            | Item::Ransom { space, .. }
            | Item::Terror { space, .. }
            | Item::Assassinate { space, .. }
            | Item::TrainPlace { space, .. }
            | Item::TrainBase { space, .. }
            | Item::TrainCivicAction { space, .. }
            | Item::GarrisonActivate { space, .. }
            | Item::GarrisonAssault { space, .. }
            | Item::SweepActivate { space, .. }
            | Item::Assault { space, .. }
            | Item::Construct { space, .. }
            | Item::ManagedCasinos { space, .. }
            | Item::PlacedManifesto { space, .. }
            | Item::FangioShift { space, .. }
            | Item::CashTransfer { space, .. }
            | Item::Launder { space, .. }
            | Item::Rally { space, .. } => vec![space],
            Item::TwelveReturn { space, .. } => space.iter().collect(),
            Item::Removed { groups, .. } => groups.iter().map(|(space, _)| space).collect(),
            Item::Shaded { flips } => flips.iter().map(|(space, _)| space).collect(),
            Item::Profit { spaces, .. } | Item::FangioShaded { spaces, .. } => {
                spaces.iter().collect()
            }
            Item::WentBack { .. }
            | Item::Pass(_)
            | Item::PaidAhead { .. }
            | Item::DeclinedPlacement(_)
            | Item::CashRequest { .. }
            | Item::Transfers(_)
            | Item::Granted(_)
            | Item::NoRally(_) => vec![],
            Item::March { destinations, .. }
            | Item::GarrisonMoves { destinations, .. }
            | Item::SweepMoves { destinations, .. } => destinations.iter().collect(),
            Item::Transport {
                origin,
                destination,
                ..
            } => vec![origin, destination],
            Item::Muscle {
                destination, from, ..
            } => from
                .iter()
                .map(|origin| &origin.space)
                .chain([destination])
                .collect(),
            Item::AirStrike { space, .. } | Item::Bribe { space, .. } => vec![space],
            Item::Reprisal {
                space, destination, ..
            } => std::iter::once(space).chain(destination).collect(),
        };
        for space in here {
            if !names.contains(space) {
                names.push(space.clone());
            }
        }
    }
    names
}

/// A piece's kind in words, for one piece or several.
fn kind_name(kind: Kind, count: u8) -> &'static str {
    match (kind, count) {
        (Kind::Troops, 1) => "Troop",
        (Kind::Troops, _) => "Troops",
        (Kind::Police, 1) => "Police cube",
        (Kind::Police, _) => "Police cubes",
        (Kind::Guerrilla, 1) => "Guerrilla",
        (Kind::Guerrilla, _) => "Guerrillas",
        (Kind::Base, 1) => "Base",
        (Kind::Base, _) => "Bases",
        (Kind::Casino, 1) => "Casino",
        (Kind::Casino, _) => "Casinos",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    /// #503 review fix: after 26July executes card 17's opening shaded Event (before
    /// Directorio acts), `Moment::action_of(Faction::Directorio)` must return
    /// `Action::Undecided`, not `Action::EventShaded`.
    #[test]
    fn action_of_directorio_is_undecided_after_26july_opening_shaded_event() {
        let mut game = Game::opening_with_seed(5);
        game.apply("event:shaded").unwrap();
        game.apply("resolve-shaded").unwrap();
        let moment = Moment::of(&game.observe());
        assert_eq!(moment.action_of(Faction::M26), Action::EventShaded);
        assert_eq!(moment.action_of(Faction::Directorio), Action::Undecided);
        assert_eq!(moment.action_of(Faction::Government), Action::Undecided);
        assert_eq!(moment.action_of(Faction::Syndicate), Action::Undecided);
    }
}
