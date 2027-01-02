//! Cuba-owned rules from the accepted deacd635 tactical handoff (R 1.3–1.8, 2.3, 7).
use serde::{Deserialize, Serialize};
use unfolded_random::SeededRandom;

pub(crate) mod assault;
pub(crate) mod attack;
pub use attack::{Attack, AttackResult, AttackedSpace, CapturedGoods};
pub(crate) mod bribe;
pub use bribe::{BribeEffect, BribeView, BribedPieces};
mod activation;
mod cards;
pub(crate) mod cash;
mod cash_transfer;
pub(crate) use cash_transfer::transferred_cash;
pub use cash_transfer::{CashTransfer, CashTransferOffer, CashTransferOutcome};
mod committed;
pub(crate) use committed::CommittedStep;
mod construct;
mod counts;
mod enemy_piece;
pub(crate) mod fangio;
pub(crate) mod fangio_shaded;
mod infiltrate;
pub(crate) use infiltrate::Infiltrated;
pub(crate) mod launder;
mod operation;
use operation::{Activity, CurrentOperation, OperationInProgress, Operations, Steps};
use terror::Terror;
pub(crate) mod manifesto;
pub(crate) mod muscle;
pub use muscle::{CubesFrom, MuscleMove, MuscleView};
pub(crate) mod march;
mod subvert;
pub(crate) use subvert::Subverted;
mod syndicate_activity;
pub use march::March;
use syndicate_activity::{NO_LIMITED_ACTIVITY, SyndicateActivity};
pub(crate) mod garrison;
pub(crate) mod paid_rally;
mod pass;
mod payment;
mod piece_lines;
mod pile_facts;
mod played;
mod rally;
mod rally_exchange;
#[cfg(test)]
mod raul;
mod refusal;
mod results;
mod role;
mod said;
mod sequence;
mod start;
pub use start::Start;
pub(crate) mod sweep;
pub(crate) mod terror;
#[cfg(all(test, feature = "tabletop"))]
pub(crate) use terror::tests::prepare_cash_and_casinos;
pub(crate) use terror::{AssassinatePhase, Assassination};
pub use terror::{Ransom, TerrorView};
pub(crate) mod the_twelve;
mod titles;
pub(crate) mod train;
pub(crate) mod transport;
pub use transport::{TransportOutcome, TransportPhaseView, TransportView};
pub(crate) mod air_strike;
pub use air_strike::{AirStrikeOutcome, AirStrikePhaseView, AirStrikeTarget, AirStrikeView};
pub(crate) mod reprisal;
pub use reprisal::{Relocation, ReprisalOutcome, ReprisalPhaseView, ReprisalView};
pub(crate) mod government_activity;
#[cfg(feature = "tabletop")]
pub(crate) mod special_activities;
mod turning;
pub use government_activity::{FinishedOperationView, OperationProgress};
pub(crate) use launder::LaunderMenu;
pub use launder::{LaunderPhase, LaunderView, LaunderedCash};

/// Shared cross-operation action identifiers consumed by both `game` and `tabletop`
/// (#552 retrospective: keeps UI dispatch from drifting onto invented string literals).
pub(crate) mod actions {
    pub(crate) const BACK_TO_CHOICE: &str = "back-to-choice";
    pub(crate) const TRANSFER: &str = "transfer";
    pub(crate) const REMOVE: &str = "remove";
    /// Card 17's Event executor, while another faction makes the free Rally (#737).
    pub(crate) const EXECUTOR_TRANSFER: &str = "executor:transfer";
    pub(crate) const EXECUTOR_REMOVE: &str = "executor:remove";
    /// Closes the asker's own pending Transfer request, and nothing else, where Back is not
    /// offered (#757), or its pending Cash request (#808).
    pub(crate) const WITHDRAW: &str = "withdraw-request";

    /// Whether `action`, offered while a Transfer request or a Cash request waits, is the
    /// withdrawal that the authority gives the asker: the open Operation's Back, or [`WITHDRAW`].
    #[cfg(feature = "tabletop")]
    pub(crate) fn withdraws_request(action: &str) -> bool {
        matches!(action, BACK_TO_CHOICE | WITHDRAW)
    }

    /// Whether `action` opens a Resource transfer (R 1.5.1).
    pub(crate) fn opens_transfer(action: &str) -> bool {
        matches!(action, TRANSFER | EXECUTOR_TRANSFER)
    }

    /// Whether `action` opens voluntary removal (R 1.4.1).
    pub(crate) fn opens_removal(action: &str) -> bool {
        matches!(action, REMOVE | EXECUTOR_REMOVE)
    }
    pub(crate) const DONE_REMOVAL: &str = "done-removal";
}
pub use assault::AssaultResolution;
pub use cards::{
    CardFacts, CardWords, DECK_CARDS, EVENT_CARDS, EventKind, EventStatement, EventStatus,
    EventText, LastingBox, LastingEffect, PROPAGANDA_CARDS, Piles, Role, ShownCards, is_propaganda,
    printed_order,
};
use cards::{FANGIO_SHADED, FANGIO_UNSHADED, MANIFESTO, THE_TWELVE_SHADED};
pub(crate) use cash::returned_cash;
pub use cash::{
    CashDestination, CashDisposition, CashPlacement, CashQuestionAction, CashQuestionPhase,
    CashQuestionView, HeldCash, PendingHolderCash, ReturnedCash, Taking,
};
use cash::{CashRemoval, Pick};
pub(crate) use construct::construct_name;
#[cfg(feature = "tabletop")]
pub(crate) use construct::places_under_a_holder;
pub use construct::{
    CONSTRUCT_COST, CloseItem, CloseTag, CloseTarget, ConstructPlan, ConstructResolution,
    HolderRow, ProfitSide, ProfitView, Selection,
};
pub use enemy_piece::EnemyPiece;
pub use fangio::{Fangio, FangioCity, FangioShift, FangioView};
pub use fangio_shaded::{FangioShaded, FangioShadedRow, FangioShadedView, ShadedEffect};
pub use garrison::{
    GarrisonActivation, GarrisonAssaultOutcome, GarrisonMove, GarrisonPhaseView, GarrisonPlanning,
    GarrisonView,
};
pub use manifesto::{AvailableForcesChange, Manifesto, ManifestoPlacement};
#[cfg(all(test, feature = "tabletop"))]
pub(crate) use paid_rally::CAMAGUEY_RALLY_ACTIONS;
use paid_rally::PaidRally;
pub use paid_rally::PaidRallyView;
pub use piece_lines::{PieceLine, Shown, Token};
pub use pile_facts::{
    DeckFacts, DeckWords, NextPropaganda, PlayedCard, PlayedPile, PlayedWords, next_propaganda,
    next_propaganda_words,
};
pub use played::Played;
pub use rally::{Rally, RallyAction, RallyResolution};
pub(crate) use rally_exchange::ExchangeStep;
pub use rally_exchange::PendingExchange;
pub use refusal::Refusal;
pub use results::{ResultItem, next_card_item};
pub use said::{Gist, Lead, Note, NoteKind, Said};
pub(crate) use sequence::Offered;
pub use sequence::{CardAction, CardActionKind, Operation, SpecialActivity, recorded_box};
use sequence::{EventEligibility, Sequence};
pub use sweep::{SweepActivation, SweepMove, SweepPhaseView, SweepPlanning, SweepView};
pub use the_twelve::{TheTwelve, TwelveGroup, TwelveRemoval, TwelveTarget, TwelveView};
pub use titles::title;
pub use train::{
    CivicActionOutcome, CivicActionStep, PendingTrainBase, TrainBaseOutcome, TrainPhaseView,
    TrainPlacing, TrainResolution, TrainSelection, TrainView,
};
#[cfg(feature = "tabletop")]
pub(crate) use turning::EVENT;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Faction {
    Government,
    M26,
    Directorio,
    Syndicate,
}
impl Faction {
    pub const ALL: [Self; 4] = [
        Self::Government,
        Self::M26,
        Self::Directorio,
        Self::Syndicate,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Government => "Government",
            Self::M26 => "26July",
            Self::Directorio => "Directorio",
            Self::Syndicate => "Syndicate",
        }
    }
    /// The lower-case word decisions, seat names and file names spell it with.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Government => "government",
            Self::M26 => "26july",
            Self::Directorio => "directorio",
            Self::Syndicate => "syndicate",
        }
    }
    /// The faction of this name, in either case: "26July", or `M26` as states spell it.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|faction| {
            faction.name().eq_ignore_ascii_case(name)
                || format!("{faction:?}").eq_ignore_ascii_case(name)
        })
    }
    /// Choice action identifier for this faction's Pass (R 2.3.3).
    pub(crate) fn pass_action(self) -> &'static str {
        match self {
            Self::M26 => "pass",
            Self::Directorio => "directorio:pass",
            Self::Government => "government:pass",
            Self::Syndicate => "syndicate:pass",
        }
    }
    /// The faction whose Pass choice this action identifier names, if any.
    pub(crate) fn from_pass_action(action: &str) -> Option<Self> {
        match action {
            "pass" => Some(Self::M26),
            "directorio:pass" => Some(Self::Directorio),
            "government:pass" => Some(Self::Government),
            "syndicate:pass" => Some(Self::Syndicate),
            _ => None,
        }
    }
}
/// The US Alliance track, best level first (R 6.3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsAlliance {
    Firm,
    Reluctant,
    Embargoed,
}
impl UsAlliance {
    pub const ALL: [Self; 3] = [Self::Firm, Self::Reluctant, Self::Embargoed];
    pub fn name(self) -> &'static str {
        match self {
            Self::Firm => "Firm",
            Self::Reluctant => "Reluctant",
            Self::Embargoed => "Embargoed",
        }
    }
    /// Resources each Government COIN Operation costs per space; Garrison pays it
    /// once in total (R 6.3.1).
    pub fn coin_cost(self) -> u8 {
        match self {
            Self::Firm => 2,
            Self::Reluctant => 3,
            Self::Embargoed => 4,
        }
    }
    /// Embargoed forbids Air Strike (R 4.2.2, R 6.3.1).
    pub fn allows_air_strike(self) -> bool {
        self != Self::Embargoed
    }
}
/// The game's Cash markers; any others are spares (R 4.5.2).
pub const CASH_MARKERS: u8 = 4;
/// The Terror and Sabotage markers the two kinds share: a marker is placed only from
/// the marker supply, and with all of them on the map Terror places none (R 3.3.4).
pub const MARKER_SUPPLY: u8 = 20;
/// The marker supply (R 3.3.4): the shared Terror and Sabotage markers not on the map,
/// and those on it by kind. `available` is [`MARKER_SUPPLY`] less the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MarkerSupply {
    pub available: u8,
    pub terror_on_map: u8,
    pub sabotage_on_map: u8,
}
impl MarkerSupply {
    /// The supply left by the markers on the map. Nothing in this build places more
    /// than the supply holds, but a count past it shows none available, never a wrap.
    pub fn left_by(terror_on_map: u8, sabotage_on_map: u8) -> Self {
        Self {
            available: MARKER_SUPPLY
                .saturating_sub(terror_on_map)
                .saturating_sub(sabotage_on_map),
            terror_on_map,
            sabotage_on_map,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Troops,
    Police,
    Guerrilla,
    Base,
    Casino,
}
/// The Available Forces chart (rules, p. 20): every piece of each kind a faction
/// has, on the map or Available, before setup. It limits the pieces in play (R 1.4.1);
/// the Syndicate's Bases are its Casinos. The opening's Available Forces are these
/// less the pieces it sets up on the map.
pub const INVENTORY: [(Faction, Kind, u8); 9] = [
    (Faction::Government, Kind::Troops, 15),
    (Faction::Government, Kind::Police, 15),
    (Faction::Government, Kind::Base, 2),
    (Faction::M26, Kind::Guerrilla, 15),
    (Faction::M26, Kind::Base, 4),
    (Faction::Directorio, Kind::Guerrilla, 15),
    (Faction::Directorio, Kind::Base, 4),
    (Faction::Syndicate, Kind::Guerrilla, 6),
    (Faction::Syndicate, Kind::Casino, 10),
];
/// How many pieces of `kind` `faction` has in all (`INVENTORY`): 0 for a kind the
/// chart does not give it.
pub fn inventory(faction: Faction, kind: Kind) -> u8 {
    INVENTORY
        .iter()
        .find(|&&(f, k, _)| f == faction && k == kind)
        .map_or(0, |&(_, _, total)| total)
}
/// How many Underground Guerrillas `faction` has in `space`.
fn underground(space: &Space, faction: Faction) -> u8 {
    space
        .pieces
        .iter()
        .filter(|group| group.piece() == (faction, Kind::Guerrilla, State::Underground))
        .map(|group| group.count)
        .sum()
}
/// How many pieces of `kind` `faction` these groups hold, in any state.
pub(crate) fn total<'a>(
    groups: impl IntoIterator<Item = &'a Group>,
    faction: Faction,
    kind: Kind,
) -> u8 {
    groups
        .into_iter()
        .filter(|group| group.faction == faction && group.kind == kind)
        .map(|group| group.count)
        .sum()
}
/// The kinds a hand-built position holds in the wrong number, each as "26July
/// Guerrilla: 12 Available + 5 on the map, of 15". Every piece of the chart is
/// Available or on the map (R 1.4.1), and no other piece exists, so a position the
/// rules reach has none. In unit tests `Game::observe` refuses a position that has
/// one; a test that edits an observation by hand asserts this itself.
#[cfg(test)]
pub(crate) fn inventory_breaches(available: &[Group], spaces: &[Space]) -> Vec<String> {
    let on_map = || spaces.iter().flat_map(|space| &space.pieces);
    let mut kinds: Vec<(Faction, Kind)> = INVENTORY.iter().map(|&(f, k, _)| (f, k)).collect();
    for group in available.iter().chain(on_map()) {
        if !kinds.contains(&(group.faction, group.kind)) {
            kinds.push((group.faction, group.kind));
        }
    }
    kinds
        .into_iter()
        .filter_map(|(faction, kind)| {
            let in_available = total(available, faction, kind);
            let on_the_map = total(on_map(), faction, kind);
            let chart = inventory(faction, kind);
            (u16::from(in_available) + u16::from(on_the_map) != u16::from(chart)).then(|| {
                format!(
                    "{} {kind:?}: {in_available} Available + {on_the_map} on the map, of {chart}",
                    faction.name()
                )
            })
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Ordinary,
    Underground,
    Active,
    Open,
    Closed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    pub count: u8,
}
impl Group {
    /// The faction, kind and face its pieces share.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.faction, self.kind, self.state)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    City,
    Forest,
    Grassland,
    Mountain,
    EconomicCenter,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub terrain: Terrain,
    pub population: u8,
    pub economy: u8,
    pub support: i8,
    pub pieces: Vec<Group>,
    pub terror: u8,
    /// Economic centers hold at most one Sabotage marker (R 3.3.4).
    pub sabotage: bool,
    /// The pieces here that hold Cash, each one individual Troop, Police or Guerrilla
    /// of one of the groups in `pieces` (R 1.4, 4.5.2). Holders of the same faction,
    /// kind and face are told apart by their order here.
    pub cash: Vec<CashHolder>,
}
/// One piece holding Cash (R 4.5.2): an individual Troop, Police or Guerrilla of its
/// space's group of this faction, kind and face. Its faction owns the Cash it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashHolder {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// The Cash markers it holds, 1 to [`CASH_MARKERS`].
    pub cash: u8,
}
impl CashHolder {
    /// The holding piece's faction, kind and face.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.faction, self.kind, self.state)
    }
    /// Whether this piece is one of `group`'s.
    pub fn of(&self, group: &Group) -> bool {
        self.piece() == group.piece()
    }
}
#[derive(Debug, PartialEq, Eq)]
enum CasinoFlipError {
    MissingSource,
    InvalidQuantity,
}

impl Space {
    fn casino_count(&self, face: State) -> u8 {
        self.pieces
            .iter()
            .filter(|p| p.piece() == (Faction::Syndicate, Kind::Casino, face))
            .map(|p| p.count)
            .sum()
    }

    fn open_casinos(&mut self, count: u8) -> Result<(), CasinoFlipError> {
        self.flip_casinos(State::Closed, State::Open, count)
    }

    fn close_casinos(&mut self, count: u8) -> Result<(), CasinoFlipError> {
        self.flip_casinos(State::Open, State::Closed, count)
    }

    /// Turns Casinos over in place (R 1.4.4), keeping surviving groups in order.
    fn flip_casinos(&mut self, from: State, to: State, count: u8) -> Result<(), CasinoFlipError> {
        let source = self
            .pieces
            .iter()
            .position(|p| p.piece() == (Faction::Syndicate, Kind::Casino, from))
            .ok_or(CasinoFlipError::MissingSource)?;
        if count == 0 {
            return Err(CasinoFlipError::InvalidQuantity);
        }
        let remaining = self.pieces[source]
            .count
            .checked_sub(count)
            .ok_or(CasinoFlipError::InvalidQuantity)?;
        let destination_piece = (Faction::Syndicate, Kind::Casino, to);
        if let Some(destination) = self
            .pieces
            .iter_mut()
            .find(|p| p.piece() == destination_piece)
        {
            destination.count = destination
                .count
                .checked_add(count)
                .ok_or(CasinoFlipError::InvalidQuantity)?;
        } else {
            self.pieces.push(Group {
                faction: Faction::Syndicate,
                kind: Kind::Casino,
                state: to,
                count,
            });
        }
        if remaining == 0 {
            self.pieces.remove(source);
        } else {
            self.pieces[source].count = remaining;
        }
        Ok(())
    }

    /// Remaining ordinary non-Casino Base slots in this space (R 1.4.2).
    ///
    /// Cities and Provinces share two non-Casino Base slots across Government,
    /// 26July, and Directorio; economic centers have none. Casinos occupy
    /// separate slots. Events that expressly override stacking (such as
    /// *Sinatra*, R 1.4.2, 5.1.1) apply their own text outside this query.
    pub fn ordinary_base_capacity(&self) -> u8 {
        if self.terrain == Terrain::EconomicCenter {
            return 0;
        }
        let bases = self
            .pieces
            .iter()
            .filter(|p| p.kind == Kind::Base)
            .map(|p| p.count)
            .sum::<u8>();
        2u8.saturating_sub(bases)
    }

    /// The opinion level after a shift of `steps` levels toward Active Opposition (R 1.6.1).
    fn support_shifted_toward_active_opposition(&self, steps: i8) -> i8 {
        self.support.saturating_sub(steps).max(-2)
    }

    /// This space's R 1.6.3 population-weighted contribution to Total Support and
    /// Total Opposition at its current opinion level.
    pub fn opinion_contribution(&self) -> OpinionContribution {
        self.opinion_contribution_at(self.support)
    }

    /// This space's R 1.6.3 population-weighted contribution to Total Support and
    /// Total Opposition at a proposed opinion `level`. Economic centers carry
    /// neither Population nor Support/Opposition (R 1.6) and contribute zero.
    pub fn opinion_contribution_at(&self, level: i8) -> OpinionContribution {
        if self.terrain == Terrain::EconomicCenter {
            return OpinionContribution {
                support_multiplier: 0,
                support: 0,
                opposition_multiplier: 0,
                opposition: 0,
            };
        }
        opinion_contribution(self.population, level)
    }

    /// The Cash markers held here.
    pub fn held_cash(&self) -> u8 {
        self.cash.iter().map(|held| held.cash).sum()
    }
    pub fn control(&self) -> Option<Faction> {
        if self.terrain == Terrain::EconomicCenter {
            return None;
        }
        let mut counts = [0u16; 4];
        for p in &self.pieces {
            if p.state != State::Closed {
                counts[p.faction.index()] += p.count as u16;
            }
        }
        Faction::ALL
            .into_iter()
            .find(|f| counts[f.index()] * 2 > counts.iter().sum())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub faction: Faction,
    pub score: i16,
    pub margin: i16,
    pub threshold: String,
    pub extra: String,
    pub contributions: Vec<String>,
}
/// 26July's decision as 1st Eligible (R 2.3.2–2.3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionChoice {
    /// At the action choice, or while a separately tracked Operation is open.
    /// A paid Rally leaves the choice `Open`; it is
    /// read from `paid_rally` and the card's action record.
    Open,
    /// R 2.3.3: +1 Resource up to the cap, 26July stays Eligible, and the next
    /// Eligible faction in card order becomes 1st Eligible.
    Pass,
}
/// The Sequence of Play box a faction's cylinder occupies once its action is recorded
/// (R 2.3, record steps; R 2.3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SequenceBox {
    Pass,
    OperationOnly,
    OperationWithSpecialActivity,
    LimitedOperation,
    /// The 2nd Eligible's, after an Operation with a Special Activity.
    LimitedOperationOrEvent,
    /// The 2nd Eligible's Operation after the Event, with or without a Special Activity.
    OperationAfterEvent,
    Event,
}
impl SequenceBox {
    /// The box's name as `GLOSSARY.md` gives it: "Operation + Special Activity" is the
    /// rules' "Op & Special Activity" box (R 2.3.4). "Operation with Special Activity"
    /// describes the action, never the box (#591).
    pub fn name(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Event => "Event",
            Self::OperationOnly => "Operation Only",
            Self::LimitedOperation => "Limited Operation",
            Self::OperationWithSpecialActivity => "Operation + Special Activity",
            Self::LimitedOperationOrEvent => "Limited Operation or Event",
            Self::OperationAfterEvent => "Operation after the Event",
        }
    }
    /// Whether the box is the 2nd Eligible's after an action that left it a choice, whose name
    /// is the box's and no action's.
    fn is_named_as_a_box(self) -> bool {
        matches!(
            self,
            Self::LimitedOperationOrEvent | Self::OperationAfterEvent
        )
    }
    /// What a Finish records, as its text says after "Finish to record": the box's name, or "it
    /// in the Operation after the Event box" where that is no action's name.
    pub fn record_words(self) -> String {
        if self.is_named_as_a_box() {
            format!("it in the {} box", self.name())
        } else {
            self.name().into()
        }
    }
    /// The rule that records an action in this box.
    pub fn rule(self) -> &'static str {
        match self {
            Self::Pass => "R 2.3.3",
            Self::LimitedOperation => "R 2.3.4–5",
            Self::Event
            | Self::OperationOnly
            | Self::OperationWithSpecialActivity
            | Self::LimitedOperationOrEvent
            | Self::OperationAfterEvent => "R 2.3.4",
        }
    }
}
/// The current card's Eligibility record (R 2.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Eligibility {
    /// The printed faction order, left to right (R 2.3.2).
    pub order: [Faction; 4],
    /// Eligibility on the track, indexed like `Faction::ALL`. After adjustment
    /// these cylinders govern the next card.
    pub eligible: [bool; 4],
    /// The 1st Eligible faction. A Pass gives this role to the next Eligible faction.
    pub first: Faction,
    pub second: Option<Faction>,
    /// The box 26July's cylinder occupies, once its action is recorded.
    pub m26_box: Option<SequenceBox>,
    /// The box Government's cylinder occupies, once its action is recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub government_box: Option<SequenceBox>,
    /// The box Syndicate's cylinder occupies, once its action is recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syndicate_box: Option<SequenceBox>,
    /// The box Directorio's cylinder occupies, once its action is recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directorio_box: Option<SequenceBox>,
    /// Completed faction actions on the current card in chronological play order (R 2.3).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub card_actions: Vec<CardAction>,
    /// Whether 26July is Eligible for the next card, once its action is recorded:
    /// a Pass leaves it Eligible (R 2.3.3); an Operation makes it Ineligible when
    /// cylinders are adjusted after the card (R 2.3.7).
    pub m26_next_card: Option<bool>,
    /// The same of each faction that has acted, in [`Faction::ALL`]'s order, for its Action
    /// report.
    #[serde(skip)]
    pub(crate) after_acting: [Option<bool>; 4],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_card: Option<[CardEndEligibility; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_restriction: Option<EligibilityRestriction>,
}
impl Eligibility {
    /// Syndicate's Construct on this card, named as the Limited Operation that it is after
    /// another faction's Operation (R 2.3.4–5).
    pub(crate) fn construct_name(&self) -> &'static str {
        construct_name(self.construct_limited())
    }

    pub(crate) fn construct_limited(&self) -> bool {
        self.follows_first_operation(Faction::Syndicate)
    }

    /// Whether `faction`'s Operation on this card follows another faction's 1st
    /// Eligible Operation, and so is a Limited Operation (R 2.3.4–5), read from the
    /// card's action record.
    pub(crate) fn follows_first_operation(&self, faction: Faction) -> bool {
        sequence::follows_first_operation(&self.card_actions, faction)
    }

    /// The Sequence of Play box recorded for `faction` on the current card.
    pub(crate) fn recorded_box(&self, faction: Faction) -> Option<SequenceBox> {
        match faction {
            Faction::Government => self.government_box,
            Faction::M26 => self.m26_box,
            Faction::Directorio => self.directorio_box,
            Faction::Syndicate => self.syndicate_box,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CardEndEligibility {
    pub faction: Faction,
    pub eligible: bool,
    pub reason: EligibilityReason,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EligibilityReason {
    NoOperationOrEvent,
    Passed,
    ExecutedAttack,
    ExecutedTerror,
    ExecutedMarch,
    ExecutedEvent,
    ExecutedTrain,
    ExecutedGarrison,
    ExecutedSweep,
    ExecutedAssault,
    ExecutedConstruct,
    ExecutedRally,
    EventRetainsEligibility,
    EventMakesIneligible,
}
impl EligibilityReason {
    pub fn text(self) -> &'static str {
        match self {
            Self::NoOperationOrEvent => "took no Operation or Event",
            Self::Passed => "Passed",
            Self::ExecutedAttack => "executed Attack",
            Self::ExecutedTerror => "executed Terror",
            Self::ExecutedMarch => "executed March",
            Self::ExecutedEvent => "executed the Event",
            Self::ExecutedTrain => "executed Train",
            Self::ExecutedGarrison => "executed Garrison",
            Self::ExecutedSweep => "executed Sweep",
            Self::ExecutedAssault => "executed Assault",
            Self::ExecutedConstruct => "executed Construct",
            Self::ExecutedRally => "executed Rally",
            Self::EventRetainsEligibility => "the Manifesto keeps its executor Eligible",
            Self::EventMakesIneligible => "shaded Alberto Bayo keeps it Ineligible",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EligibilityRestriction {
    pub faction: Faction,
    pub through_card: u8,
}
/// A count of Resources in words: "1 Resource", "3 Resources".
pub fn resources(n: u8) -> String {
    format!("{n} Resource{}", if n == 1 { "" } else { "s" })
}
/// Card 17's unshaded text from the admitted card face (Playbook p. 33).
pub(crate) const CARD_17_UNSHADED: &str =
    "26July or DR free Rallies in each space it has a Base (as if spaces Neutral).";
/// Card 17's shaded text from the admitted card face (Playbook p. 33).
pub const CARD_17_SHADED: &str =
    "All 26July Guerrillas Active. 26July Ineligible through next card.";
/// A faction's Resources never exceed 49 (R 1.8); excess is lost.
const RESOURCE_CAP: u8 = 49;
const GOVERNMENT_PASS_INCOME: u8 = 3;
/// The remedy of a choice that another faction's Resources would make supported.
const TRANSFER_REMEDY: &str = "Request a Resource transfer";
/// The rules a Resource transfer falls under, whoever executes it: a negotiated
/// transfer (1.5.1) only to or from a faction executing (1.8).
pub(crate) const TRANSFER_RULE: &str = "R 1.5.1, 1.8";
/// What an Operation's Back says of transfers made before it: they moved and stay
/// moved; nothing is refunded (R 1.5.1; owner's decisions of 2026-12-10, #530, #531).
const TRANSFERS_STAND: &str = "Resource transfers already made stay (R 1.5.1; #530, #531).";
/// The rule Back from a Limited Operation falls under: leaving it before its first effect,
/// by the local policy of Leaving Limited Construct extended to Limited Assault and
/// Limited Rally (R 2.3.5; #215, #530).
const LIMITED_BACK_RULE: &str = "R 2.3.5 · local policy";
/// Why an ordinary Operation's Finish waits for an executed space: a faction that
/// executes nothing in any space has executed no Operation (R 2.3.4, 3.1, 4.1, as GMT
/// developer Oerjan Ariander clarified; owner's decision of 2026-12-11, #563).
const NEEDS_A_SPACE: &str = "R 2.3.4, 3.1, 4.1; developer clarification, #563";
/// The rule a refused ordinary Finish falls under, whose words then cite only
/// [`NEEDS_A_SPACE_SOURCE`].
const NEEDS_A_SPACE_RULE: &str = "R 2.3.4, 3.1, 4.1";
/// The source of [`NEEDS_A_SPACE_RULE`]'s reading, cited in the words under it.
const NEEDS_A_SPACE_SOURCE: &str = "developer clarification, #563";
/// The rule Back from an ordinary Operation falls under: leaving it before its first
/// effect, as a Limited Operation may, so that one that cannot pay for a space is never
/// stranded (R 2.3.3; local policy, #563).
const ORDINARY_BACK_RULE: &str = "R 2.3.3 · local policy";
/// The rule that `actions::WITHDRAW`, and Back from a Rally that is not Limited, fall under: a
/// request binds no one, a transfer is not an effect, and those made stay (R 1.5.1; local
/// policy, #284, #757). Every other Back keeps its own rule while a request waits, as a
/// Limited Rally's keeps `LIMITED_BACK_RULE`. A Cash request is withdrawn under it too (#808).
const WITHDRAW_RULE: &str = "R 1.5.1 · local policy";
/// The local policies that keep an ordinary Operation from being stranded: Back before
/// its first effect, and a removal that waits until the faction can pay for a space.
const ORDINARY_POLICY: &str = "local policy, #563";
/// The remedy of a Terror that a Kidnap roll would fund.
const KIDNAP_REMEDY: &str = "Kidnap here first";
/// The remedy of a Finish Terror refused before Terror has resolved a space (#563).
const TERROR_SPACE_REMEDY: &str = "Resolve Terror in one space";
/// What would open a space blocked with `remedies`, as one line of its tag (#170).
fn remedy_line(remedies: &[String]) -> String {
    let named = |remedy: &str| remedies.iter().any(|r| r == remedy);
    match (named(KIDNAP_REMEDY), named(TRANSFER_REMEDY)) {
        (true, true) => "Kidnap or a transfer opens it",
        (true, false) => "Kidnap here first opens it",
        _ => "A Resource transfer opens it",
    }
    .into()
}
/// The choice that makes the next card current.
pub(crate) const ADVANCE_CARD: &str = "advance-card";
/// The random state of `Game::opening`.
const OPENING_SEED: u64 = 17;
/// Card 17's order: 26July, Directorio, Government, Syndicate (rules baseline).
pub const CARD_17_ORDER: [Faction; 4] = printed_order(17);
/// How far card 17's Event has come. The shaded text carries the applied effect so its result
/// and printed eligibility restriction survive restart. The unshaded text's free Rally is an
/// Operation, so its steps are in the match's [`Operations`] ([`Game::event_progress`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum EventStep {
    ExecuteShaded,
    Shaded { flips: Vec<Flip> },
    ChooseRallyBeneficiary,
    Rally,
}
/// Card 17's Event as [`Observation::event`] publishes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum EventProgress {
    ExecuteShaded,
    ChooseRallyBeneficiary,
    Rally(Rally),
    Complete(EventOutcome),
}
impl EventProgress {
    pub fn outcome(&self) -> Option<&EventOutcome> {
        match self {
            Self::Complete(outcome) => Some(outcome),
            _ => None,
        }
    }
    pub(crate) fn pending(&self) -> bool {
        self.outcome().is_none()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum EventOutcome {
    Shaded { flips: Vec<Flip> },
    Unshaded(Rally),
}

pub(crate) const MANIFESTO_DECLINE: &str = "manifesto:decline";

/// The match's position. A saved position decodes only in this shape: every field is
/// required, an `Option` included, and an unknown field is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub(crate) revision: u64,
    pub(crate) resources: [u8; 4],
    pub(crate) spaces: Vec<Space>,
    pub(crate) available: Vec<Group>,
    pub(crate) random: u64,
    /// The faction that the last card's Event keeps Ineligible on this one: 26July, after
    /// *Alberto Bayo*'s shaded text (R 5.2).
    #[serde(deserialize_with = "Option::deserialize")]
    held_ineligible: Option<Faction>,
    /// The cards played before the current one, in play order.
    played: Vec<u8>,
    /// The draw deck from its top.
    pub(crate) draw_deck: Vec<u8>,
    current_card: u8,
    /// Whether the game started from the prepared test position. Recorded at the start, since the
    /// deck that tells it lies face down.
    prepared: bool,
    /// The current card's Sequence of Play: its opening Eligibility and completed
    /// faction actions in play order (R 2.3).
    sequence: Sequence,
    #[serde(deserialize_with = "Option::deserialize")]
    manifesto: Option<Manifesto>,
    /// The card's Operations: the one in progress, one that waits for it and the finished ones.
    operations: Operations,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) transfer: Option<Transfer>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) removal: Option<Removal>,
    /// Pieces that an action removes and whose Cash a faction decides about (R 4.5.2). They leave
    /// after the last answer, and nothing else of the action goes on before that.
    #[serde(deserialize_with = "Option::deserialize")]
    cash_removal: Option<CashRemoval>,
    pub(crate) action: ActionChoice,
    /// Set by the first real effect: 26July's Pass, a resolved Terror, a committed Kidnap
    /// or a removal. A Resource transfer is not one (R 1.5.1; #531). `effected` reads it while no
    /// Operation but the Event's free Rally is in progress and no paid Rally is shown.
    pub(crate) effect: bool,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) event: Option<EventStep>,
    /// The faction that opened the current card's Event (R 5.1, 5.2).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) event_executor: Option<Faction>,
    /// The shaded Event of The Twelve on card 20, once a faction selects it.
    #[serde(deserialize_with = "Option::deserialize")]
    the_twelve: Option<TheTwelve>,
    /// The shaded Event of Fangio on card 21, once a faction selects it.
    #[serde(deserialize_with = "Option::deserialize")]
    fangio_shaded: Option<FangioShaded>,
    /// Fangio's Event on card 21, once a faction selects its unshaded text.
    #[serde(deserialize_with = "Option::deserialize")]
    fangio: Option<Fangio>,
    /// The US Alliance level (R 6.3.1): the start's, which no Operation or Event of this
    /// build shifts.
    pub(crate) alliance: UsAlliance,
    /// Aid (R 1.8): the start's, which nothing in this build changes.
    pub(crate) aid: u8,
}

/// Removal mode (#73): open from "Remove own pieces" until Done. Each decision in it
/// returns a chosen quantity of `faction`'s group to Available (R 1.4.1). It names the
/// faction because card 17's free Rally has two that may open it (#737).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Removal {
    Selecting { faction: Faction },
}
/// A removal choice's group, as its id names it: `remove:<space>:<group>:<quantity>`.
pub fn removal_group(kind: Kind, state: State) -> &'static str {
    match (kind, state) {
        (Kind::Troops, _) => "troops",
        (Kind::Police, _) => "police",
        (Kind::Base, _) => "base",
        (Kind::Casino, State::Open) => "open-casino",
        (Kind::Casino, State::Closed) => "closed-casino",
        (_, State::Active) => "active",
        _ => "underground",
    }
}
/// The kind and state named by a supported voluntary removal group.
pub fn removal_piece(group: &str) -> Option<(Kind, State)> {
    match group {
        "troops" => Some((Kind::Troops, State::Ordinary)),
        "police" => Some((Kind::Police, State::Ordinary)),
        "base" => Some((Kind::Base, State::Ordinary)),
        "open-casino" => Some((Kind::Casino, State::Open)),
        "closed-casino" => Some((Kind::Casino, State::Closed)),
        "active" => Some((Kind::Guerrilla, State::Active)),
        "underground" => Some((Kind::Guerrilla, State::Underground)),
        _ => None,
    }
}
/// The committed die and its actual proceeds. Balances at the roll remain
/// inspectable even when subsequent Terror or Resource transfers change current balances.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kidnap {
    pub die: u8,
    pub proceeds: u8,
    pub space: String,
    pub target: Faction,
    pub target_before: u8,
    pub m26_before: u8,
    pub closed_casino: bool,
    pub random_before: u64,
    /// The match revision this roll created (#74). The die presentation chooses its
    /// tumble from it, independently of the die.
    pub revision: u64,
}

/// The table sees the result, never the state from which it could recover the draw deck.
fn kidnap_without_random_state<S: serde::Serializer>(
    kidnap: &Option<Kidnap>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Shown<'a> {
        space: &'a str,
        target: Faction,
        die: u8,
        proceeds: u8,
        target_before: u8,
        m26_before: u8,
        closed_casino: bool,
        revision: u64,
    }
    kidnap
        .as_ref()
        .map(|k| Shown {
            space: &k.space,
            target: k.target,
            die: k.die,
            proceeds: k.proceeds,
            target_before: k.target_before,
            m26_before: k.m26_before,
            closed_casino: k.closed_casino,
            revision: k.revision,
        })
        .serialize(serializer)
}
impl Kidnap {
    pub fn target_after(&self) -> u8 {
        self.target_before - self.proceeds
    }
    /// 26July's Resources after it received the proceeds, which stop at 49 (R 1.8).
    pub fn m26_after(&self) -> u8 {
        self.m26_before
            .saturating_add(self.proceeds)
            .min(RESOURCE_CAP)
    }
    /// Excess is lost after the target pays (R 4.3.3).
    pub fn lost(&self) -> u8 {
        self.m26_before + self.proceeds - self.m26_after()
    }

    pub fn done(&self, space: &str) -> ResultItem {
        let mut result = format!(
            "rolled {} · {} paid {}",
            self.die,
            self.target.name(),
            resources(self.proceeds)
        );
        if self.lost() > 0 {
            result += &format!(" · {} lost", self.lost());
        }
        let text = format!("Kidnap in {space} · {result}");
        if self.closed_casino {
            ResultItem::new(format!("{text} · closed 1 Casino"))
                .drawn(PieceLine::closed(space, 1).say(format!("Kidnap · {result}")))
        } else {
            ResultItem::new(text)
        }
    }
}
/// A Resource transfer in progress (R 1.5.1). `Selecting` is the transfer modal open for
/// `faction`'s choice of "Give to" or "Ask from"; `Authorizing` is a Transfer request
/// awaiting its giver, whose `amount` is the amount asked, which prefills the giver's
/// decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Transfer {
    Selecting {
        faction: Faction,
    },
    Authorizing {
        giver: Faction,
        recipient: Faction,
        amount: u8,
        /// Wait set the giver's decision aside (#75): the request stays pending, its
        /// tab in the top band reopens the decision, and a restart shows it so.
        waited: bool,
    },
}
impl Transfer {
    /// The faction that opened it: a request is always put by its recipient.
    pub fn opener(&self) -> Faction {
        match *self {
            Transfer::Selecting { faction } => faction,
            Transfer::Authorizing { recipient, .. } => recipient,
        }
    }

    /// The same transfer, as if Wait had never set its decision aside.
    pub fn without_wait(&self) -> Self {
        match self {
            Transfer::Authorizing {
                giver,
                recipient,
                amount,
                ..
            } => Transfer::Authorizing {
                giver: *giver,
                recipient: *recipient,
                amount: *amount,
                waited: false,
            },
            Transfer::Selecting { faction } => Transfer::Selecting { faction: *faction },
        }
    }
}
/// Which limit sets a transfer's maximum. The seat observation names it by variant
/// alone, as before #563 split the payment reserves by scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "&'static str")]
pub enum Bound {
    /// The giver's balance.
    Balance,
    /// The recipient's 49 cap (R 1.8).
    Cap,
    /// The Resource a faction keeps for the Terror that its early Special Activity owes
    /// (accepted commitment policy, local).
    Reserve,
    /// The Resources Syndicate keeps for the Construct payment that managing its
    /// pieces committed: a Limited Construct's one space or an ordinary one's first.
    ConstructPayment { limited: bool },
    /// The Resource kept for a legal Attack space once a voluntary removal commits it.
    AttackPayment,
    /// A voluntary removal has committed a March that needs a paid destination.
    MarchPayment,
    /// The Resources Government keeps for the Train payment that a removal
    /// committed: a Limited Train's one space or an ordinary one's first.
    TrainPayment { limited: bool },
    /// The Resources Government keeps for the Garrison payment that a removal committed.
    GarrisonPayment { limited: bool },
    /// The Resources Government keeps for the Sweep payment that a removal committed:
    /// a Limited Sweep's one space or an ordinary Sweep's first space.
    SweepPayment { limited: bool },
    /// The Resources Government keeps for the Assault payment that a removal
    /// committed: a Limited Assault's one space or an ordinary one's first.
    AssaultPayment { limited: bool },
    /// The Resource a faction keeps for Terror's first space after a removal committed
    /// the Terror (local policy, #563).
    TerrorPayment,
    /// Syndicate's committed Special Activity waits for its Operation's first executed
    /// space or move (local policy, #346, #556, #558, #559, #798).
    SpecialActivity {
        activity: SpecialActivity,
        operation: Operation,
    },
    /// The Resource the Rallying faction keeps for the Rally payment that a removal
    /// committed: a Limited Rally's one space or an ordinary one's first.
    RallyPayment { limited: bool },
}

impl From<Bound> for &'static str {
    fn from(bound: Bound) -> Self {
        match bound {
            Bound::Balance => "Balance",
            Bound::Cap => "Cap",
            Bound::Reserve => "Reserve",
            Bound::ConstructPayment { .. } => "ConstructPayment",
            Bound::AttackPayment => "AttackPayment",
            Bound::MarchPayment => "MarchPayment",
            Bound::TrainPayment { .. } => "TrainPayment",
            Bound::GarrisonPayment { .. } => "GarrisonPayment",
            Bound::SweepPayment { .. } => "SweepPayment",
            Bound::AssaultPayment { .. } => "AssaultPayment",
            Bound::TerrorPayment => "TerrorPayment",
            Bound::SpecialActivity {
                activity,
                operation,
            } => match (activity, operation) {
                (SpecialActivity::Bribe, Operation::Rally) => "BribeRally",
                (SpecialActivity::Bribe, Operation::March) => "BribeMarch",
                (SpecialActivity::Bribe, Operation::Terror) => "BribeTerror",
                (SpecialActivity::Bribe, Operation::Construct) => "BribeConstruct",
                (SpecialActivity::Muscle, Operation::Rally) => "MuscleRally",
                (SpecialActivity::Muscle, Operation::March) => "MuscleMarch",
                (SpecialActivity::Muscle, Operation::Construct) => "MuscleConstruct",
                (SpecialActivity::Profit, Operation::Rally) => "ProfitRally",
                (SpecialActivity::Profit, Operation::March) => "ProfitMarch",
                (SpecialActivity::Profit, Operation::Construct) => "ProfitConstruct",
                (other, op) => {
                    unreachable!("{} leaves no space owed for {}", other.name(), op.name())
                }
            },
            Bound::RallyPayment { .. } => "RallyPayment",
        }
    }
}

/// The part of the transfer terms that sets the maximum.
#[cfg(feature = "tabletop")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TransferLimitKind {
    Balance,
    Cap,
    Reserve,
}

/// The terms of one transfer direction now: what the giver holds, how much room the
/// recipient has, what is reserved and how much the giver may authorize. An
/// authorized amount moves at once (R 1.5.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TransferTerms {
    pub giver: Faction,
    pub recipient: Faction,
    /// The giver's Resources.
    pub balance: u8,
    /// The recipient's Resources.
    pub held: u8,
    /// What the recipient can receive before it holds 49 (R 1.8).
    pub room: u8,
    /// Kept by the giver for a payment a committed effect owes.
    pub reserved: u8,
    /// The largest amount the giver can authorize given the balance, reserve and recipient cap.
    pub limit: u8,
    /// The limit that binds.
    pub bound: Bound,
}
impl TransferTerms {
    /// Which part of the transfer terms accounts for the binding reason.
    #[cfg(feature = "tabletop")]
    pub(crate) fn binding_kind(&self) -> TransferLimitKind {
        match self.bound {
            Bound::Balance => TransferLimitKind::Balance,
            Bound::Cap => TransferLimitKind::Cap,
            Bound::Reserve
            | Bound::ConstructPayment { .. }
            | Bound::AttackPayment
            | Bound::MarchPayment
            | Bound::TrainPayment { .. }
            | Bound::GarrisonPayment { .. }
            | Bound::SweepPayment { .. }
            | Bound::AssaultPayment { .. }
            | Bound::TerrorPayment
            | Bound::SpecialActivity { .. }
            | Bound::RallyPayment { .. } => TransferLimitKind::Reserve,
        }
    }

    /// Why the giver cannot authorize `amount`, or `None` when the amount is allowed.
    /// The rules authority refuses with the same words.
    pub fn refusal(&self, amount: u8) -> Option<String> {
        if amount <= self.limit {
            return None;
        }
        let why = match self.bound {
            Bound::Balance => format!("{} has {}", self.giver.name(), resources(self.balance)),
            Bound::Cap => format!(
                "{} holds {} of at most {RESOURCE_CAP} Resources",
                self.recipient.name(),
                self.held
            ),
            Bound::Reserve => format!(
                "the Terror that {} owes needs {} of its {}",
                self.giver.name(),
                self.reserved,
                resources(self.balance)
            ),
            Bound::ConstructPayment { limited } => {
                let (operation, space, policy) = if limited {
                    (
                        "Limited Construct",
                        "a legal space",
                        construct::LIMITED_POLICY,
                    )
                } else {
                    ("Construct", "a legal first space", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. Managing its pieces committed this {operation}, which needs {space} and 5 Resources. Pay first to give more ({policy}).",
                    self.limit,
                ));
            }
            Bound::RallyPayment { limited } => {
                let (operation, space, policy) = if limited {
                    ("Limited Rally", "its one space", paid_rally::LIMITED_POLICY)
                } else {
                    ("Rally", "its first space", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. A removal committed this {operation}, which needs 1 Resource for {space}. Pay first to give more ({policy}).",
                    self.limit,
                ));
            }
            Bound::MarchPayment => "Local policy keeps 1 Resource for a March destination after a voluntary removal committed the Operation.".into(),
            Bound::AttackPayment => {
                "local policy reserves 1 Resource for the committed Attack's first space".into()
            }
            Bound::TrainPayment { limited } => {
                let (operation, space, policy) = if limited {
                    ("Limited Train", "its one space", train::LIMITED_POLICY)
                } else {
                    ("Train", "its first space", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. A removal committed this {operation}, which needs {} for {space}. Pay first to give more ({policy}).",
                    self.limit,
                    resources(self.reserved),
                ));
            }
            Bound::GarrisonPayment { limited } => {
                let (operation, policy) = if limited {
                    ("Limited Garrison", garrison::LIMITED_POLICY)
                } else {
                    ("Garrison", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. A removal committed this {operation}, which needs {} total. Pay first to give more ({policy}).",
                    self.limit,
                    resources(self.reserved),
                ));
            }
            Bound::SweepPayment { limited } => {
                let (operation, space, policy) = if limited {
                    ("Limited Sweep", "its one space", sweep::LIMITED_POLICY)
                } else {
                    ("Sweep", "its first space", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. A removal committed this {operation}, which needs {} for {space}. Pay first to give more ({policy}).",
                    self.limit,
                    resources(self.reserved),
                ));
            }
            Bound::AssaultPayment { limited } => {
                let (operation, space, policy) = if limited {
                    ("Limited Assault", "its one space", assault::LIMITED_POLICY)
                } else {
                    ("Assault", "its first space", ORDINARY_POLICY)
                };
                return Some(format!(
                    "{amount} is more than {}. A removal committed this {operation}, which needs {} for {space}. Pay first to give more ({policy}).",
                    self.limit,
                    resources(self.reserved),
                ));
            }
            Bound::TerrorPayment => {
                return Some(format!(
                    "{amount} is more than {}. A removal committed this Terror, which needs {} for its first space. Pay first to give more ({ORDINARY_POLICY}).",
                    self.limit,
                    resources(self.reserved),
                ));
            }
            Bound::SpecialActivity {
                activity,
                operation,
            } => {
                return Some(format!(
                    "{amount} is more than {}. {} Pay first to give more.",
                    self.limit,
                    syndicate_activity::owed_policy(activity, operation)
                ));
            }
        };
        Some(format!("{amount} is more than {}: {why}.", self.limit))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Observation {
    pub revision: u64,
    /// The faction for the current decision context.
    pub owner: Faction,
    /// 26July's action choice: open, Pass or Terror.
    pub action: ActionChoice,
    /// The faction executing the current Operation or Event. During card 17's free Rally two
    /// may execute (R 3.1.2, 5.5): this is then the one making the Rally, or the Event's
    /// executor while its own removal or transfer is open, and `also_executing` the other.
    pub executing: Option<Faction>,
    /// The faction that executes the card's Event. On card 17 that stays so while another
    /// faction makes the free Rally.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_executor: Option<Faction>,
    /// The other faction executing at the same time (R 3.1.2, 5.5; #737). While a faction
    /// other than the Event's executor makes card 17's free Rally, `executing` and this name
    /// the two; the one in `executing` changes when the executor's own removal or transfer
    /// opens or closes. `None` whenever one faction or none executes.
    pub also_executing: Option<Faction>,
    pub eligibility: Eligibility,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<EventProgress>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "manifesto::serialize_observation"
    )]
    pub manifesto: Option<Manifesto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_rally: Option<PaidRallyView>,
    /// The open Attack of 26July or Directorio: each space paid for, and what it did there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<Attack>,
    /// The current March plan, while the faction is still choosing its groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub march: Option<March>,
    /// The shaded Event of The Twelve on card 20 once selected: the spaces tied for
    /// the most Guerrillas with each one's quota and groups, and the committed return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub the_twelve: Option<TwelveView>,
    /// The shaded Event of Fangio on card 21 once a faction selects it: editable
    /// Casino/Cash selections while open, then the committed effects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fangio_shaded: Option<FangioShadedView>,
    /// Fangio's Event on card 21 once selected: the Cities and shift previews while
    /// unshaded is open, and the committed shift once resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fangio: Option<FangioView>,
    pub resources: [u8; 4],
    pub spaces: Vec<Space>,
    pub available: Vec<Group>,
    pub map_piece_count: u16,
    pub available_piece_count: u16,
    pub standings: Vec<Standing>,
    pub current_card: u8,
    /// The draw deck's top card, or `None` once the last card is current.
    pub preview_card: Option<u8>,
    pub played_cards: Vec<u8>,
    pub draw_count: usize,
    /// The current and the preview card: their printed facts and where each Event
    /// stands, as the card tag shows them.
    pub cards: ShownCards,
    /// The count on each pile and the Propaganda cards played (R 2.2, 2.4.1). The
    /// played pile counts the current card and the draw deck the preview, so the two
    /// account for every card in the deck.
    pub piles: Piles,
    /// Every card in the played pile, most recent first, as its tag lists them (R 2.2).
    pub played_pile: PlayedPile,
    /// The draw deck's public facts, among them how soon the next Propaganda card can
    /// come, as its tag shows them. Derived without the face-down order.
    pub deck: DeckFacts,
    pub eligible: [bool; 4],
    pub passed: [bool; 4],
    pub aid: u8,
    pub alliance: UsAlliance,
    pub cash_available: u8,
    /// The marker supply and the markers on the map by kind (R 3.3.4).
    pub marker_supply: MarkerSupply,
    pub capabilities: Vec<String>,
    pub momentum: Vec<String>,
    /// True once the 26July action shown here is recorded. Card-end Eligibility
    /// is in `eligibility.next_card`.
    pub finished: bool,
    pub choices: Vec<Choice>,
    /// The next faction to act, its role, and its options after a recorded action
    /// (R 2.3.3–2.3.4). `None` while a faction executes.
    pub next: Option<Next>,
    pub operation: String,
    /// What Government paid in each space it Assaulted on this card and what was
    /// removed or closed there, in the order paid (#169). Empty outside an Assault.
    pub assault_paid: Vec<AssaultResolution>,
    /// The space that Government has paid for in its open Assault and not Assaulted yet, so
    /// that a Launder may come between the two (R 2.3.6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assault_ahead: Option<String>,
    /// Open Government Train Operation state (R 3.2.1), present only while Train is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<TrainView>,
    /// Open Government Garrison Operation state (R 3.2.2), present only while Garrison is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub garrison: Option<GarrisonView>,
    /// Open Government Sweep Operation state (R 3.2.3), present only while Sweep is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sweep: Option<SweepView>,
    /// Paid Construct spaces in order, with the Casino action that each payment resolved.
    pub construct_paid: Vec<ConstructResolution>,
    /// The space that Syndicate has paid for in its open Construct and not resolved yet, so that
    /// a Launder may come between the two (R 2.3.6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub construct_ahead: Option<String>,
    /// The Sequence of Play box Construct's Finish records, while Construct is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub construct_box: Option<SequenceBox>,
    /// The last card has settled and the draw deck is empty, so the game has ended. This
    /// build names no winner.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ended: bool,
    /// The Special Activity the executing faction has committed in its Operation (R 4.1), from
    /// the commit until `eligibility.card_actions` records that Operation and names it there.
    pub special_activity: Option<String>,
    pub owed_terror: Option<String>,
    pub transfer: Option<Transfer>,
    /// The terms of each transfer the executing faction may make now: all six directions while the
    /// transfer modal is open, the pending request's while it awaits its giver, and
    /// none otherwise.
    pub transfer_terms: Vec<TransferTerms>,
    #[serde(serialize_with = "kidnap_without_random_state")]
    pub kidnap: Option<Kidnap>,
    /// The Kidnap that took 1 Cash marker instead of rolling (R 4.3.3 "Cash ransom").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ransom: Option<Ransom>,
    /// Kidnap has a selected target until a roll, a Cash Ransom or a cancellation.
    pub kidnap_open: bool,
    /// Infiltrate is open and awaits a map decision or Back to Operation.
    pub infiltrate_open: bool,
    /// Subvert is open and awaits a map decision or Back to Operation.
    pub subvert_open: bool,
    /// Government's Transport state while selecting or once committed in an open Operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<TransportView>,
    /// Government's Air Strike state while selecting or once committed in an open Operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_strike: Option<AirStrikeView>,
    /// Government's Reprisal state while choosing its space and relocation or once
    /// committed in an open Operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reprisal: Option<ReprisalView>,
    /// Open Cash-removal question while another faction's action removes piece(s) holding Cash
    /// (R 4.5.2, 3.2.4, 4.2.2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_question: Option<CashQuestionView>,
    /// Government's finished Operation and its Special Activity, from its
    /// Finish until the card turns, even when another faction acts next (#656).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_operation: Option<FinishedOperationView>,
    /// A faction's Launder, from its opening until the card turns (R 2.3.6, #806, #807).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launder: Option<LaunderView>,
    /// What Government's Operation in progress costs per payment, 0 when it is free, for the
    /// table.
    #[serde(skip)]
    pub operation_cost: u8,
    /// The Terror in progress and the spaces where it resolved.
    pub terror: Option<TerrorView>,
    /// What the card's newest Operation has done, in the order it happened (R 4.1), whether it
    /// is open or finished. The panels list Construct, free Rally and Syndicate's Special
    /// Activities separately. A seat does not get this internal list.
    #[serde(skip_serializing)]
    pub(crate) committed_steps: Vec<CommittedStep>,
    #[serde(skip_serializing)]
    pub(crate) assassinate_phase: Option<AssassinatePhase>,
    #[serde(skip_serializing)]
    pub(crate) assassination: Option<Assassination>,
    /// Whether an open Launder or the Operation in progress currently governs choices, map
    /// reasons, and tabletop presentation: decided once by `Operations::governing` and published
    /// here via [`Game::operation_decision`] (`CODING_STANDARDS.md`, "One authority"; #550
    /// retrospective, #917).
    #[serde(skip_serializing)]
    pub(crate) operation_decision: Option<OperationDecision>,
    /// The Sequence of Play status of the currently open Operation (1st Eligible, 2nd Eligible
    /// after Event, Limited Operation, or free Limited Operation of a Launder), decided once by
    /// `Game` (`CODING_STANDARDS.md`, "One authority").
    #[serde(skip_serializing)]
    pub(crate) operation_sequence: Option<OperationSequence>,
    pub removal: Option<Removal>,
    /// Whether card 17's Event or the Manifesto is open (`Game::event_pending`).
    #[serde(skip_serializing)]
    pub(crate) event_pending: bool,
    /// Whether the first effect has happened in the open Operation: in Terror, a
    /// resolved Terror, a committed Kidnap or a removal; in another Operation, a paid space,
    /// a removal or a Casino change. A Resource transfer is not one (R 1.5.1; #530,
    /// #531). Until then the executor may go back to its action choice (local policy,
    /// #58), so a step that waits says whether it still can.
    pub effected: bool,
    /// The committed balance change of each Pass recorded on the current card, in play
    /// order (R 1.8, 2.3.3).
    pub recorded_resources: Vec<ResourceChange>,
    /// The standings those recorded Passes changed through their Resources, such as
    /// Syndicate's margin (R 7.2): what each Pass's ON COMMIT list promised.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recorded_standings: Vec<StandingChange>,
    /// Stakes for 26July's selected or sole target if supported. Absent for a
    /// refused target or while choosing among multiple targets.
    pub kidnap_stakes: Option<KidnapStakes>,
    /// While a decision offers choices that act on map spaces, why each space that
    /// needs one is in its state, in the map's space order (#170): what a paid or
    /// resolved space paid, an owed Terror, what would open a blocked space, or why
    /// nothing acts there. During Rally this also explains the map after the last
    /// space is paid. The space tag draws these words as they are.
    pub space_reasons: Vec<SpaceReason>,
    /// Profit in Syndicate's Rally, March or Construct unless that takes Muscle or Bribe (R 4.5.1): Profit mode and its selection, or
    /// what it committed, and where it can or cannot place Cash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit: Option<ProfitView>,
    /// Muscle in Syndicate's open or finished Operation (R 4.5.3): `None` where
    /// it may take no Special Activity or takes another.
    pub muscle: Option<MuscleView>,
    /// Bribe in Syndicate's open or finished Operation (R 4.5.4): `None` where
    /// it may take no Special Activity or takes another.
    pub bribe: Option<BribeView>,
}
/// The Sequence of Play status of the open Operation, decided once by
/// [`Game::operation_sequence`] and published on [`Observation`] (`CODING_STANDARDS.md`,
/// "One authority").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "tabletop"), allow(dead_code))]
pub(crate) enum OperationSequence {
    FirstEligible,
    SecondEligibleAfterEvent,
    Limited,
    FreeLimited,
}

/// What currently governs the Operation in progress, decided once by `Operations::governing`
/// and published on [`Observation`] via [`Game::operation_decision`]
/// (`CODING_STANDARDS.md`, "One authority"; #917). While an open Launder pauses its
/// Operation, this is [`Self::Launder`] rather than the paused Operation so callers
/// matching this decision cannot fall through into the paused Operation's branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "tabletop"), allow(dead_code))]
pub(crate) enum OperationDecision {
    Launder(LaunderMenu),
    Operation(ActiveOperation),
}

/// Which Operation currently governs choices, published inside [`OperationDecision::Operation`]
/// (`CODING_STANDARDS.md`, "One authority"; #550 retrospective, #917). Exhaustive matching
/// replaces negative boolean chains across game and tabletop logic so adding a future
/// Operation fails at compile time wherever a surface does not handle it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActiveOperation {
    Terror,
    Attack,
    March,
    PaidRally,
    GovernmentTrain,
    GovernmentGarrison,
    GovernmentSweep,
    GovernmentAssault,
    SyndicateConstruct,
}

#[cfg(feature = "tabletop")]
impl ActiveOperation {
    /// The Operation of R 3 that it is, whichever faction executes it.
    pub(crate) fn operation(self) -> Operation {
        match self {
            Self::Terror => Operation::Terror,
            Self::Attack => Operation::Attack,
            Self::March => Operation::March,
            Self::PaidRally => Operation::Rally,
            Self::GovernmentTrain => Operation::Train,
            Self::GovernmentGarrison => Operation::Garrison,
            Self::GovernmentSweep => Operation::Sweep,
            Self::GovernmentAssault => Operation::Assault,
            Self::SyndicateConstruct => Operation::Construct,
        }
    }
}

impl Observation {
    /// Display name of the space with id `id`, falling back to `id`.
    pub(crate) fn space_name<'a>(&'a self, id: &'a str) -> &'a str {
        self.spaces
            .iter()
            .find(|s| s.id == id)
            .map_or(id, |s| s.name.as_str())
    }

    /// The executing Operation's committed Infiltrate (R 4.3.1), if Infiltrate is the
    /// Special Activity committed in the currently executing Operation.
    pub(crate) fn committed_infiltrate(&self) -> Option<&Infiltrated> {
        self.committed_activity(SpecialActivity::Infiltrate, |step| match step {
            CommittedStep::Infiltrate(done) => Some(done),
            _ => None,
        })
    }

    /// The executing Operation's committed Subvert (R 4.4.1), if Subvert is the Special
    /// Activity committed in the currently executing Operation.
    pub(crate) fn committed_subvert(&self) -> Option<&Subverted> {
        self.committed_activity(SpecialActivity::Subvert, |step| match step {
            CommittedStep::Subvert(done) => Some(done),
            _ => None,
        })
    }

    /// The executing Operation's committed Special Activity step, gated on
    /// [`Self::special_activity`] so finished Operations' retained [`Self::committed_steps`]
    /// stay out of later moments.
    fn committed_activity<T>(
        &self,
        activity: SpecialActivity,
        read: impl Fn(&CommittedStep) -> Option<&T>,
    ) -> Option<&T> {
        (self.special_activity.as_deref() == Some(activity.name()))
            .then(|| self.committed_steps.iter().find_map(read))
            .flatten()
    }

    /// The other executing faction, while the authority offers it a removal or a transfer of
    /// its own beside the decision of `executing` (R 1.4.1, 1.5.1; #737).
    pub(crate) fn also_may_act(&self) -> Option<Faction> {
        self.also_executing.filter(|&faction| {
            self.choices.iter().any(|choice| {
                let action = choice.action();
                let opens = actions::opens_transfer(action) || actions::opens_removal(action);
                choice.supported && choice.owner == faction && opens
            })
        })
    }

    /// Whether an open Launder or the Operation in progress currently governs, as published
    /// by [`Game::operation_decision`].
    #[cfg_attr(not(feature = "tabletop"), allow(dead_code))]
    pub(crate) fn operation_decision(&self) -> Option<OperationDecision> {
        self.operation_decision
    }

    /// The Operation currently governing choices, or `None` while an open Launder pauses it
    /// or no Operation executes.
    #[cfg_attr(not(feature = "tabletop"), allow(dead_code))]
    pub(crate) fn active_operation(&self) -> Option<ActiveOperation> {
        match self.operation_decision {
            Some(OperationDecision::Operation(op)) => Some(op),
            Some(OperationDecision::Launder(_)) | None => None,
        }
    }

    /// Whether Government executes Assault (and no open Launder pauses it).
    #[cfg(feature = "tabletop")]
    pub(crate) fn government_assaults(&self) -> bool {
        self.active_operation() == Some(ActiveOperation::GovernmentAssault)
    }

    /// Whether Syndicate executes Construct (and no open Launder pauses it).
    #[cfg(feature = "tabletop")]
    pub(crate) fn syndicate_constructs(&self) -> bool {
        self.active_operation() == Some(ActiveOperation::SyndicateConstruct)
    }

    /// Whether a Special Activity of Syndicate's pauses its Operation: Profit, Muscle or
    /// Bribe mode is open.
    #[cfg(feature = "tabletop")]
    pub(crate) fn syndicate_activity_mode(&self) -> bool {
        self.profit.as_ref().is_some_and(|profit| profit.mode)
            || self.muscle.as_ref().is_some_and(|muscle| muscle.mode)
            || self.bribe.as_ref().is_some_and(|bribe| bribe.mode)
    }

    /// Whether the current card has ended: its Eligibility is adjusted.
    pub(crate) fn card_complete(&self) -> bool {
        self.eligibility.next_card.is_some()
    }

    /// What a notice says once the card has settled: "Eligibility for card 18 recorded."
    #[cfg(feature = "tabletop")]
    pub(crate) fn settled_words(&self) -> String {
        match self.preview_card {
            Some(next) => format!("Eligibility for card {next} recorded."),
            None => turning::LAST_CARD.to_owned(),
        }
    }
}
/// The rules authority's reason for one space's state in the open decision (#170).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpaceReason {
    pub space: String,
    pub reason: String,
}
/// A space where the open Operation's Terror resolved, the Resources it paid there, whether
/// it placed a marker (R 3.3.4), how many Guerrillas it Activated (1 normally, or 0 if a
/// space paid ahead before Launder had no Underground Guerrilla left on resume), and the
/// space's Support/Opposition level immediately after this Terror.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolved {
    pub space: String,
    pub paid: u8,
    pub marker: bool,
    pub activated: u8,
    pub support: i8,
}
/// The rules authority's statement of where a choice acts on the map (#169).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Site {
    /// The id of the space the choice acts on.
    pub space: String,
    /// Whether the choice changes anything on the map there: an Assault plan that
    /// removes or closes at least one piece (R 3.2.4, 1.4.5), a Terror (R 3.3.4) or
    /// opening Kidnap (R 4.3.3). False for the Assault plan that removes nothing.
    pub effect: bool,
    /// Whether only its cost stops the choice: it is refused, nothing in this task can
    /// pay for it, and no remedy is named (#180). The map lets such a space open.
    pub unpayable: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
    pub supported: bool,
    /// What the choice does, or why it is refused, in the rules authority's words: `said`
    /// composed with `rule`.
    pub explanation: String,
    /// The rule the choice falls under, such as "R 4.1, 4.4.1" for Directorio's Subvert:
    /// the citation every table surface that heads the choice with a rule shows (#508).
    pub rule: &'static str,
    /// The explanation as the authority composed it: whether it opens with `rule`, and
    /// its parts. A surface reads a part by what it states, never by its words.
    #[serde(skip)]
    pub said: Said,
    /// The faction that may submit it. Usually the observation's owner; while a Transfer
    /// request or a Cash request awaits its answer, the faction that asked may withdraw it.
    pub owner: Faction,
    /// The Operation named by this row when Government or Syndicate lists its
    /// alternatives on Back. Support is decided separately, including Cash refusals.
    #[serde(skip)]
    pub back_operation: Option<Operation>,
    /// What selecting this Train space would do, even if its cost blocks the choice.
    #[serde(skip)]
    pub train_selection: Option<TrainSelection>,
    /// For a Special Activity listed at the action choice, the id of the Operation
    /// it accompanies (R 4.1).
    pub accompanies: Option<String>,
    /// For an unsupported choice, the actions possible in this task that would make
    /// it supported, such as "Kidnap here first"; empty when nothing here can.
    pub remedies: Vec<String>,
    /// Why an unsupported choice is refused, for the decision panel (#755). Each refused one
    /// that panel lists states its refusal; one that only the map lists may state none.
    #[serde(skip)]
    pub refusal: Option<Refusal>,
    /// Where on the map the choice acts and whether it changes anything there, for a
    /// choice that acts on one space. The map and the space popover read this
    /// statement, and never a label, an id or an explanation (#169).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<Site>,
    /// The consequences of an irreversible step, computed by applying it to a copy of
    /// the match, including Pass, Terror and Assault effects, and voluntary removal.
    pub preview: Option<Preview>,
    /// The rule notes that follow the commit's ON COMMIT list (`Preview::on_commit`),
    /// for Profit's, Muscle's and Bribe's commits, the Passes, Finish Assault, Construct and Rally, the
    /// card 17 shaded Event, a Launder that pays first, and any commit that turns pieces with
    /// their Cash (`Game::commit_notes`). The explanation or the preview states the same facts.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rule_notes: Vec<String>,
    /// What tells the pieces that it takes from others of their kind by their Cash, where it is one
    /// of several such choices: "no Cash", "holding 2 Cash". Its label ends with it.
    #[serde(skip)]
    pub pick: Option<String>,
    /// The enemy piece that a choice of Attack, Ambush or Assassinate removes, or refuses to.
    #[serde(skip)]
    pub enemy: Option<EnemyPiece>,
    /// The voluntary Cash transfer that this choice offers or refuses (R 4.5.2, #918).
    #[serde(skip)]
    pub cash_transfer: Option<CashTransferOffer>,
}
impl Choice {
    /// This choice for the pieces that `words` tell from others of their kind.
    fn picking(mut self, words: Option<&str>) -> Self {
        if let Some(words) = words {
            self.label += &format!(" · {words}");
            self.pick = Some(words.to_owned());
        }
        self
    }
    /// The same, for a label that names the piece whole and would not stay on one line with them:
    /// "Remove Directorio Underground Guerrilla · 1 Cash".
    fn picking_in_brief(self, words: Option<&str>) -> Self {
        let mut choice = self.picking(words);
        choice.label = choice.label.replace(" · holding ", " · ");
        choice
    }
    fn opens(mut self, operation: Operation) -> Self {
        self.back_operation = Some(operation);
        self
    }

    /// Words the choice gives under `rule`, composing its explanation from them.
    pub fn explain(&mut self, rule: &'static str, said: impl Into<Said>) {
        self.said = said.into();
        self.rule = rule;
        self.explanation = self.said.compose(rule);
    }
    /// The explanation without its rule, where it opens with it or a part cites it, for
    /// a surface that heads the choice with its rule already.
    pub fn words(&self) -> String {
        let words = self.said.words_alone();
        // A surface headed by the rule draws these words under it, so they never cite
        // the rule again: a part that cites it says so (`Said::cites`). Every library
        // test that draws a choice's words checks this; play never stops for it.
        #[cfg(test)]
        assert!(
            !words.contains(&format!("({})", self.rule)),
            "{} cites its own rule {} in its words: {words:?}",
            self.id,
            self.rule
        );
        words
    }
    /// The explanation's first line, as its author broke it.
    pub fn first_line(&self) -> String {
        self.said.first_line(self.rule)
    }
    /// The words of the explanation's part that states `gist`.
    pub fn part(&self, gist: Gist) -> Option<&str> {
        self.said.part_of(gist)
    }
    /// The explanation without the part that states `gist`.
    pub fn without(&self, gist: Gist) -> String {
        self.said.without(self.rule, gist)
    }
    /// What committing the choice does, its preview's ON COMMIT list in the rules
    /// authority's words (`Preview::on_commit`); empty without a preview.
    pub fn on_commit(&self) -> &[ResultItem] {
        self.preview
            .as_ref()
            .map_or(&[], |p| p.on_commit.as_slice())
    }
    #[cfg(feature = "tabletop")]
    pub(crate) fn paid_rally_action(&self) -> Option<RallyAction> {
        paid_rally::payment(self.action())
            .map(|(_, action)| action)
            .or_else(|| self.exchange_step()?.opens())
    }

    /// Its Guerrillas that hold Cash, where it opens a Base exchange that returns such.
    #[cfg(feature = "tabletop")]
    pub(crate) fn exchange_holders(&self) -> Option<Vec<(State, u8)>> {
        match self.exchange_step()? {
            ExchangeStep::Open { holders, .. } => Some(holders),
            _ => None,
        }
    }

    /// The step of a Rally's Base exchange that it takes, where the exchange returns Cash holders.
    #[cfg(feature = "tabletop")]
    pub(crate) fn exchange_step(&self) -> Option<ExchangeStep<'_>> {
        ExchangeStep::parse(self.action())
    }

    /// Where it sends the Cash of a Guerrilla that a Base exchange returns.
    #[cfg(feature = "tabletop")]
    pub(crate) fn exchange_cash(&self) -> Option<CashDestination> {
        match self.exchange_step()? {
            ExchangeStep::Cash { destination, .. } => {
                CashDestination::parse(self.space()?, destination)
            }
            _ => None,
        }
    }

    /// The action without its match revision: `terror:santiago:opposition` for the id
    /// `3:terror:santiago:opposition`.
    pub fn action(&self) -> &str {
        Self::action_of(&self.id)
    }
    /// The action in the choice id `id`, without its match revision.
    pub(crate) fn action_of(id: &str) -> &str {
        id.split_once(':').map_or(id, |(_, action)| action)
    }
    /// Whether the choice only makes the next card current. The human does that at the
    /// table, whichever faction the authority names for it (#197).
    pub fn turns_the_card(&self) -> bool {
        self.action() == ADVANCE_CARD
    }
    /// The text of the current card's Event that this choice executes: one of a dual-use
    /// Event's two (R 5.2), or `Some(None)` for a single text.
    pub fn event_text(&self) -> Option<Option<EventText>> {
        match self.action() {
            "event:unshaded" => Some(Some(EventText::Unshaded)),
            "event:shaded" => Some(Some(EventText::Shaded)),
            turning::EVENT => Some(None),
            _ => None,
        }
    }
    /// The space named by this choice's site, where the table offers it.
    pub fn space(&self) -> Option<&str> {
        self.site.as_ref().map(|site| site.space.as_str())
    }
    /// States the space this choice acts on and whether it changes anything there.
    fn at(mut self, space: &str, effect: bool) -> Self {
        self.site = Some(Site {
            space: space.to_owned(),
            effect,
            unpayable: false,
        });
        self
    }
    /// States whether only its cost stops a choice on the map ([`Site::unpayable`]).
    fn stopped_by_cost(mut self, unpayable: bool) -> Self {
        if let Some(site) = &mut self.site {
            site.unpayable = unpayable;
        }
        self
    }
    /// For a voluntary return in removal mode: its space, group and quantity.
    pub fn removal(&self) -> Option<(&str, &str, u8)> {
        piece_selection(cash::plain_return(self.action()).strip_prefix("remove:")?)
    }
    /// Whether this is a return of a piece holding Cash (R 4.5.2), with or without its
    /// Cash's destination.
    pub fn returns_holder(&self) -> bool {
        cash::plain_return(self.action()) != self.action()
    }
    /// For a return of a piece holding Cash: where its Cash goes (R 4.5.2).
    pub fn cash_destination(&self) -> Option<CashDestination> {
        cash::destination(self.action())
    }
    /// For a voluntary Casino closure: its space, open group and quantity.
    pub fn casino_closure(&self) -> Option<(&str, &str, u8)> {
        piece_selection(self.action().strip_prefix("close-casino:")?)
    }
    /// For a transfer decision: its direction, the other faction and the amount.
    pub fn transfer(&self) -> Option<TransferChoice> {
        let action = self.action();
        let (verb, rest) = action.split_once(':')?;
        let other_and_amount = || {
            let (other, n) = rest.split_once(':')?;
            let other = *Faction::ALL.get(other.parse::<usize>().ok()?)?;
            Some((other, n.parse().ok()?))
        };
        match verb {
            "give" => other_and_amount()
                .map(|(recipient, amount)| TransferChoice::Give { recipient, amount }),
            "ask" => {
                other_and_amount().map(|(giver, amount)| TransferChoice::Ask { giver, amount })
            }
            "authorize" => rest
                .parse()
                .ok()
                .map(|amount| TransferChoice::Authorize { amount }),
            _ => None,
        }
    }
}
/// A transfer decision, as its choice id names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferChoice {
    /// `give:<recipient>:<amount>`: the executing faction's Resources move at once.
    Give { recipient: Faction, amount: u8 },
    /// `ask:<giver>:<amount>`: a Transfer request; nothing moves yet.
    Ask { giver: Faction, amount: u8 },
    /// `authorize:<amount>`: the giver's decision on the pending request.
    Authorize { amount: u8 },
}
impl TransferChoice {
    /// The amount the decision names.
    pub fn amount(self) -> u8 {
        match self {
            Self::Give { amount, .. } | Self::Ask { amount, .. } | Self::Authorize { amount } => {
                amount
            }
        }
    }
    /// The same direction and faction with no amount: what a transfer's amounts share.
    pub fn direction(self) -> Self {
        match self {
            Self::Give { recipient, .. } => Self::Give {
                recipient,
                amount: 0,
            },
            Self::Ask { giver, .. } => Self::Ask { giver, amount: 0 },
            Self::Authorize { .. } => Self::Authorize { amount: 0 },
        }
    }
}
/// What one step would change. The rules authority computes it by applying the step
/// to a copy of the match; reading it changes neither the match nor its randomness.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Preview {
    pub resources: Vec<ResourceChange>,
    /// Pieces that change state in place, such as an Underground Guerrilla flipped to
    /// Active (Activate, R 1.4.3).
    pub flips: Vec<Flip>,
    /// Pieces returned to Available Forces by this decision.
    pub removed: Vec<Returned>,
    /// The map pieces added and the Available Forces they come from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub placement_available_forces: Vec<AvailableForcesChange>,
    /// Spaces that receive a Terror marker.
    pub terror: Vec<String>,
    pub support: Vec<SupportShift>,
    pub control: Vec<ControlChange>,
    pub standings: Vec<StandingChange>,
    /// Choices offered now that the step would leave unavailable, with the reason
    /// they would then give.
    pub unavailable: Vec<Unavailable>,
    /// The box the active faction's action would record, when the step ends it.
    pub records: Option<SequenceBox>,
    /// Whether 26July would be Eligible for the next card, when the step ends its
    /// action (R 2.3.3, 2.3.7).
    pub m26_next_card: Option<bool>,
    /// The adjusted Eligibility when this decision completes the card (R 2.3.7).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_card: Option<[CardEndEligibility; 4]>,
    /// The next decision's owner, role and options, when the step hands over play.
    pub next: Option<Next>,
    /// What a Kidnap could take, for opening it, for its roll and for its ransom. A roll's
    /// result is never previewed.
    pub kidnap: Option<KidnapStakes>,
    /// What paying for an Assault space states besides its computed changes, for an
    /// Assault payment only. The payment itself is in `resources`.
    pub assault: Option<AssaultPreview>,
    /// Supply and Construct options after the selected piece-management decision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub management: Option<ManagementPreview>,
    /// What committing the step does, the one ON COMMIT list in the rules authority's
    /// words, one effect per item (spec #353): the changes above worded as items
    /// (`Game::preview_items`), then what they do not show, such as the box recorded,
    /// the Eligibility the commit settles, 26July's Ineligibility after Finish Terror or
    /// the proceeds a Kidnap roll can take; for Profit's commit, its selection's
    /// outcome (`Game::on_commit`). The decision panel, the briefings,
    /// the space and piece popovers and the seats all read it; the notes never repeat
    /// it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub on_commit: Vec<ResultItem>,
    /// The Cash that a paid Rally's Base exchange moves (R 4.5.2), for the grid that shows the
    /// exchange. Not serialized: `on_commit` words it.
    #[serde(skip)]
    pub exchanged_cash: Option<ExchangedCash>,
    /// Facts with rule references, such as a Resource reserve note, each with what it
    /// tells. They serialize as `notes`, their words, and `note_kinds` (#508).
    #[serde(flatten, serialize_with = "said::notes_with_kinds")]
    pub notes: Vec<Note>,
}

/// The Cash that a paid Rally's Base exchange moves (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangedCash {
    /// Each removed holder's Cash and where it goes.
    pub holders: Vec<(u8, CashDestination)>,
    /// Cash Available before and after.
    pub available: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ManagementPreview {
    pub casinos_available: [u8; 2],
    /// Legal Construct plans that change after Done, and any retained payment.
    pub construct_options: Vec<String>,
}
/// The parts of an Assault payment's preview that its computed changes do not show,
/// each stated by name (R 3.2.4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AssaultPreview {
    /// The capacity arithmetic: the cubes that count in the space's terrain.
    pub arithmetic: String,
    /// Whom the plan can affect, and what protects the rest.
    pub affects: String,
    /// What the plan removes or closes, or that it affects no piece.
    pub effect: String,
}
/// What a Kidnap could take (R 4.3.3): Resources by a roll, from current Resources only, or 1 Cash
/// marker where the target holds Cash in the space.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KidnapStakes {
    pub space: String,
    pub target: Faction,
    /// The target's current Resources.
    pub target_resources: u8,
    /// The target's Cash in the space. With any, 26July takes 1 marker of it as Cash Ransom and
    /// rolls nothing.
    pub cash: u8,
    /// What leaves the target on rolls of 1–6, in ascending order, before the 49 limit. Empty for a
    /// Cash Ransom.
    pub proceeds: Vec<u8>,
    pub minimum: u8,
    /// Kidnapping now commits 26July to Terror here.
    pub owes_terror: bool,
    pub closes_casino: bool,
}
impl KidnapStakes {
    /// Whether Kidnap takes 1 Cash marker instead of rolling.
    pub fn ransom(&self) -> bool {
        self.cash > 0
    }

    /// What Kidnap takes, as an ON COMMIT item (spec #353): "26July takes 1–6 Resources from
    /// Government by the die, at least 1", or "26July takes 1 Cash from Government instead of
    /// rolling" (R 4.3.3).
    pub fn result_item(&self) -> ResultItem {
        if self.ransom() {
            return ResultItem::new(format!(
                "26July takes 1 Cash from {} instead of rolling",
                self.target.name()
            ));
        }
        ResultItem::new(format!(
            "26July takes {} from {} by the die, at least {}",
            self.range(),
            self.target.name(),
            self.minimum
        ))
    }
    /// The proceeds the die can take, from the target on rolls of 1–6: "1–N
    /// Resources" while the target has N ≥ 2 (at most 6), "1 Resource" at 1, and
    /// "0 Resources" at 0.
    pub fn range(&self) -> String {
        match self.proceeds[..] {
            [low, .., high] => format!("{low}–{high} Resources"),
            [only] => resources(only),
            [] => unreachable!("a roll's stakes map all six faces"),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResourceChange {
    pub faction: Faction,
    pub from: u8,
    pub to: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flip {
    pub space: String,
    pub faction: Faction,
    pub kind: Kind,
    pub from: State,
    pub to: State,
    pub count: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Returned {
    pub space: String,
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    pub count: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SupportShift {
    pub space: String,
    pub from: i8,
    pub to: i8,
    /// For example "Neutral → Passive Opposition".
    pub label: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ControlChange {
    pub space: String,
    pub from: Option<Faction>,
    pub to: Option<Faction>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StandingChange {
    pub faction: Faction,
    pub score_from: i16,
    pub score_to: i16,
    pub margin_from: i16,
    pub margin_to: i16,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unavailable {
    /// The choice id without its revision prefix, such as "kidnap".
    pub choice: String,
    pub label: String,
    pub reason: String,
}
/// The next faction's role and options once 26July's action is recorded (R 2.3.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Next {
    pub faction: Faction,
    /// "1st Eligible" after a Pass, otherwise "2nd Eligible".
    pub role: String,
    pub options: Vec<String>,
}
/// A support level's name (R 1.6).
pub fn support_level(level: i8) -> &'static str {
    match level {
        2 => "Active Support",
        1 => "Passive Support",
        0 => "Neutral",
        -1 => "Passive Opposition",
        _ => "Active Opposition",
    }
}
/// One space's R 1.6.3 population-weighted contribution to Total Support and
/// Total Opposition.
///
/// Passive counts Population once (`×1`), Active counts it twice (`×2`), and
/// Neutral contributes zero to both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpinionContribution {
    /// Population multiplier for Total Support (`0`, `1`, or `2`).
    pub support_multiplier: u8,
    /// Population-weighted contribution to Total Support (`population × support_multiplier`).
    pub support: i16,
    /// Population multiplier for Total Opposition (`0`, `1`, or `2`).
    pub opposition_multiplier: u8,
    /// Population-weighted contribution to Total Opposition (`population × opposition_multiplier`).
    pub opposition: i16,
}
/// Population-weighted Total Support and Total Opposition contribution for one
/// space's `population` at an actual or proposed opinion `level` (R 1.6.3).
pub fn opinion_contribution(population: u8, level: i8) -> OpinionContribution {
    let clamped = level.clamp(-2, 2);
    let support_multiplier = clamped.max(0) as u8;
    let opposition_multiplier = (-clamped).max(0) as u8;
    OpinionContribution {
        support_multiplier,
        support: i16::from(population) * i16::from(support_multiplier),
        opposition_multiplier,
        opposition: i16::from(population) * i16::from(opposition_multiplier),
    }
}
/// Total Support across `spaces` (R 1.6.3).
pub fn total_support(spaces: &[Space]) -> i16 {
    spaces
        .iter()
        .map(|space| space.opinion_contribution().support)
        .sum()
}
/// Total Opposition across `spaces` (R 1.6.3).
pub fn total_opposition(spaces: &[Space]) -> i16 {
    spaces
        .iter()
        .map(|space| space.opinion_contribution().opposition)
        .sum()
}
fn group(faction: Faction, kind: Kind, count: u8) -> Group {
    Group {
        faction,
        kind,
        count,
        state: match kind {
            Kind::Guerrilla => State::Underground,
            Kind::Casino => State::Open,
            _ => State::Ordinary,
        },
    }
}
impl Game {
    pub(crate) fn current_card(&self) -> u8 {
        self.current_card
    }
    /// Every card that has been current since `start`, in play order: its own card first,
    /// this one's current card last.
    pub(crate) fn cards_since(&self, start: &Start) -> Vec<u8> {
        let turned = self.played.iter().skip(start.played.len()).copied();
        turned.chain([self.current_card]).collect()
    }

    /// Standard deployment for reading the map and roles before a session opens.
    /// A new session deals its own deck from a fresh seed.
    pub(crate) fn standard_deployment() -> Self {
        Start::standard(0).game().expect("standard deployment")
    }

    /// The opening position: the prepared start ([`Start::prepared`]) at 26July's 1st
    /// Eligible action choice, at revision 0, with the given random state.
    pub fn opening_with_seed(seed: u64) -> Self {
        Start::prepared(seed)
            .game()
            .expect("the prepared start keeps the rules")
    }
    pub fn observe(&self) -> Observation {
        // A unit test that builds its position by hand keeps the chart (p. 20).
        #[cfg(test)]
        {
            let breaches = inventory_breaches(&self.available, &self.spaces);
            assert!(
                breaches.is_empty(),
                "this position breaks the Available Forces chart: {breaches:?}"
            );
        }
        let current_card = self.current_card();
        let eligibility = self.eligibility();
        let paid_rally = self.paid_rally_view();
        let piles = Piles::new(&self.played, current_card, self.draw_deck.len());
        let played_pile = pile_facts::played_pile(&self.played, current_card);
        // Only the deck's number, how many Propaganda cards it was given and its face-up top
        // card are public (R 2.2, 2.3.8, Deck Preparation).
        let deck = pile_facts::deck_facts(
            &played_pile,
            piles.deck,
            self.draw_deck
                .iter()
                .filter(|card| is_propaganda(**card))
                .count() as u8,
            self.preview_card(),
        );
        // No Capability or Momentum is in effect in this build.
        let capabilities: Vec<String> = vec![];
        let momentum: Vec<String> = vec![];
        let standings = self.standings();
        let standing_scores: [(Faction, i16, i16); 4] = Faction::ALL.map(|f| {
            let s = &standings[f.index()];
            (s.faction, s.score, s.margin)
        });
        let choices: Vec<Choice> = self
            .choices()
            .into_iter()
            .map(|mut choice| {
                choice.preview = self.preview_with_scores(&choice, &standing_scores);
                self.commit_notes(&mut choice);
                choice
            })
            .collect();
        let space_reasons = self.space_reasons(&choices);
        Observation {
            revision: self.revision,
            owner: self.owner(),
            action: self.action,
            executing: self.executing(),
            also_executing: self.also_executing(),
            event_executor: self.event_executor,
            manifesto: self.manifesto.clone(),
            event_pending: self.event_pending(),
            the_twelve: self.twelve_view(),
            fangio_shaded: self.fangio_shaded_view(),
            fangio: self.fangio_view(),
            paid_rally: paid_rally.clone(),
            attack: self.operations.attack().cloned(),
            march: self.operations.march().cloned(),
            eligible: eligibility.eligible,
            eligibility,
            event: self.event_progress(),
            resources: self.resources,
            spaces: self.spaces.clone(),
            available: self.available.clone(),
            map_piece_count: self
                .spaces
                .iter()
                .flat_map(|s| &s.pieces)
                .map(|p| p.count as u16)
                .sum(),
            available_piece_count: self.available.iter().map(|p| p.count as u16).sum(),
            standings,
            current_card,
            preview_card: self.preview_card(),
            played_cards: self.played.clone(),
            draw_count: self.draw_deck.len(),
            cards: self.shown_cards(current_card, self.preview_card(), &capabilities, &momentum),
            piles,
            played_pile,
            deck,
            passed: Faction::ALL.map(|f| self.sequence.passed(f)),
            aid: self.aid,
            alliance: self.alliance,
            cash_available: self.cash_available(),
            marker_supply: self.marker_supply(),
            capabilities,
            momentum,
            finished: self.sequence.acted(Faction::M26),
            choices,
            next: self.next(),
            operation: self.status(),
            assault_paid: self.assault_paid(),
            assault_ahead: self.assault_ahead(),
            train: self.train_view(),
            garrison: self.garrison_view(),
            sweep: self.sweep_view(),
            construct_paid: self.construct_paid().to_vec(),
            construct_ahead: self.construct_ahead(),
            construct_box: self.construct_is_open().then(|| self.construct_box()),
            ended: self.ended(),
            special_activity: self
                .executing_operation()
                .and_then(OperationInProgress::special_activity)
                .map(|activity| activity.name().into()),
            profit: self.profit_view(),
            muscle: self.muscle_view(),
            bribe: self.bribe_view(),
            owed_terror: self.owed_terror().map(str::to_owned),
            transfer: self.transfer.clone(),
            transfer_terms: self.transfer_terms(),
            kidnap: self.kidnap().cloned(),
            ransom: self.ransom().cloned(),
            kidnap_open: self.operations.terror().is_some_and(Terror::kidnap_open),
            infiltrate_open: self.selecting_infiltrate(),
            terror: self.terror_view(),
            committed_steps: self.committed_steps(),
            assassinate_phase: self.assassinate_phase(),
            assassination: self.assassination().cloned(),
            operation_decision: self.operation_decision(),
            operation_sequence: self.operation_sequence(),
            subvert_open: self.selecting_subvert(),
            transport: self.transport_view(),
            air_strike: self.air_strike_view(),
            reprisal: self.reprisal_view(),
            cash_question: self.cash_question_view(),
            finished_operation: self.finished_operation_view(),
            launder: self.launder_view(),
            operation_cost: self.operation_cost(),
            removal: self.removal.clone(),
            effected: if let Some(operation) = self
                .operations
                .current()
                // What an Event's free Operation does is the effect of that Event.
                .filter(|operation| !operation.free() || operation.laundered())
            {
                operation.committed()
            } else {
                self.effect
            },
            recorded_resources: self.recorded_resources(),
            recorded_standings: self.recorded_standings(),
            kidnap_stakes: self.current_kidnap_stakes(),
            space_reasons,
        }
    }
    /// Where the play stands: who executes what, or who decides next and why.
    fn status(&self) -> String {
        self.card_status()
    }

    /// Why each space is in its map state while `choices`, the open decision's, act on
    /// map spaces (#170). In Rally, the map still explains which spaces are paid
    /// or excluded when no procedure remains.
    fn space_reasons(&self, choices: &[Choice]) -> Vec<SpaceReason> {
        if self.cash_removal.is_some() {
            return vec![];
        }
        if let Some(CurrentOperation::Launder { operation, launder }) = self.operations.governing()
        {
            let owner = match launder {
                launder::Launder::ChoosingCash => Some(operation.faction()),
                launder::Launder::Asking(asked) => Some(*asked),
                launder::Launder::Chosen(_) | launder::Launder::Spent(_) => None,
            };
            let Some(owner) = owner else {
                return vec![];
            };
            if choices.iter().all(|c| c.site.is_none()) {
                return vec![];
            }
            return self
                .spaces
                .iter()
                .filter(|space| choices.iter().all(|c| c.space() != Some(space.id.as_str())))
                .map(|space| SpaceReason {
                    space: space.id.clone(),
                    reason: format!("No {} Cash here", owner.name()),
                })
                .collect();
        }
        let rally = self
            .operations
            .rally()
            .filter(|_| self.transfer.is_none() && self.removal.is_none());
        if !self.selecting_infiltrate()
            && !self.selecting_subvert()
            && !self.selecting_transport()
            && !self.selecting_air_strike()
            && !self.selecting_reprisal()
            && rally.is_none()
            && choices.iter().all(|c| c.site.is_none())
        {
            return vec![];
        }
        self.spaces
            .iter()
            .filter_map(|space| {
                let here: Vec<&Choice> = choices
                    .iter()
                    .filter(|c| c.space() == Some(space.id.as_str()))
                    .collect();
                let reason = if self.selecting_infiltrate() {
                    Some(self.infiltrate_reason(space))
                } else if self.selecting_subvert() {
                    Some(self.subvert_reason(space))
                } else if self.selecting_transport() {
                    Some(self.transport_reason(space))
                } else if self.selecting_air_strike() {
                    Some(self.air_strike_reason(space))
                } else if self.selecting_reprisal() {
                    Some(self.reprisal_reason(space))
                } else if self.profit_mode() {
                    Some(self.profit_reason(space))
                } else if self.muscle_mode() {
                    Some(self.muscle_reason(space))
                } else if self.bribe_mode() {
                    Some(self.bribe_reason(space))
                } else if let Some(terror) = self.operations.terror()
                    && self.removal.is_none()
                {
                    self.terror_reason(terror, space, &here)
                } else if let Some(rally) = rally {
                    Some(self.paid_rally_space_reason(rally, space, &here))
                } else if let Some(attack) = self.operations.attack()
                    && attack.open_space().is_none()
                    && self.removal.is_none()
                {
                    Some(self.attack_space_reason(attack, space))
                } else if let Some(march) = self.operations.march() {
                    Some(self.march_space_reason(march, &here))
                } else if self.fangio_shaded_open() {
                    Some(self.fangio_shaded_reason(space))
                } else if self.fangio_open() {
                    Some(self.fangio_space_reason(space, &here))
                } else if self.the_twelve_open() {
                    Some(self.the_twelve_space_reason(space, &here))
                } else if self.manifesto_open() {
                    Some(self.manifesto_space_reason(space, &here))
                } else if self.construct_is_open() {
                    Some(self.construct_reason(space, &here))
                } else if self.train_open() {
                    self.train_reason(space, &here)
                } else if self.garrison_open() {
                    self.garrison_reason(space, &here)
                } else if self.sweep_open() {
                    self.sweep_reason(space, &here)
                } else if self.assault_open() {
                    self.assault_reason(space, &here)
                } else {
                    let free_rally = self.operations.event_rally();
                    free_rally.map(|rally| self.free_rally_space_reason(rally, space, &here))
                };
                reason.map(|reason| SpaceReason {
                    space: space.id.clone(),
                    reason,
                })
            })
            .collect()
    }
    /// The standings the recorded Passes changed: each faction's standing with the
    /// recorded balances as they were before, against now (R 7.2).
    fn recorded_standings(&self) -> Vec<StandingChange> {
        let recorded = self.recorded_resources();
        if recorded.is_empty() {
            return vec![];
        }
        let mut before = self.clone();
        for change in &recorded {
            before.resources[change.faction.index()] = change.from;
        }
        before
            .standings()
            .into_iter()
            .zip(self.standings())
            .filter(|(was, is)| (was.score, was.margin) != (is.score, is.margin))
            .map(|(was, is)| StandingChange {
                faction: was.faction,
                score_from: was.score,
                score_to: is.score,
                margin_from: was.margin,
                margin_to: is.margin,
            })
            .collect()
    }
    /// Balance changes from Passes recorded on the current card, in play order.
    fn recorded_resources(&self) -> Vec<ResourceChange> {
        self.sequence.pass_changes()
    }
    /// The next faction's role and options after the acting faction records a
    /// decision (R 2.3.3–2.3.4). While a faction executes, nobody is next.
    fn next(&self) -> Option<Next> {
        if self.executing().is_some() {
            return None;
        }
        if self.card_settled() || self.sequence.actions().is_empty() {
            return None;
        }
        let offered = self.sequence.offered();
        Some(Next {
            faction: self.sequence.deciding(self.printed_order())?,
            role: offered.role().into(),
            options: offered.options(),
        })
    }
    /// Submits `action` as the faction the game offers it to, at the current match
    /// revision, through the checked submission play uses. A save replays its
    /// decisions this way (`crate::save`).
    pub(crate) fn apply(&mut self, action: &str) -> Result<(), String> {
        let id = format!("{}:{action}", self.revision);
        let owner = self
            .choices()
            .into_iter()
            .find(|c| c.id == id)
            .ok_or("Stale or unknown choice identity.")?
            .owner;
        self.submit(owner, self.revision, &id)
    }
    fn marker_supply(&self) -> MarkerSupply {
        MarkerSupply::left_by(
            self.spaces.iter().map(|space| space.terror).sum(),
            self.spaces.iter().filter(|space| space.sabotage).count() as u8,
        )
    }
    /// The consequences of an irreversible choice, from a copy of the match. Kidnap's
    /// roll is never applied to a copy, so no future die result can show: opening it
    /// and its roll preview the stakes from current Resources instead.
    #[cfg(test)]
    fn preview(&self, choice: &Choice) -> Option<Preview> {
        let scores = self.standing_scores();
        self.preview_with_scores(choice, &scores)
    }
    fn preview_with_scores(
        &self,
        choice: &Choice,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Option<Preview> {
        if !choice.supported {
            return None;
        }
        let action = choice.action();
        match action {
            attack::ROLL => return None, // A preview cannot disclose an uncommitted face.
            _ if choice.opens_kidnap() || terror::commits_kidnap(action) => {
                return self.kidnap_preview(action, before_scores);
            }
            // Opening The Twelve's or Fangio's Event changes nothing: each resolution
            // previews its own consequences.
            turning::SHADED if matches!(self.current_card, 20 | 21) => return None,
            // Choosing card 17's shaded Event only opens it: Resolve shaded Event
            // is the commit that flips and ends the card (OPS-4 resume, item 1).
            "resolve-shaded" | "event:shaded" | march::FINISH | march::RESOLVE_PLAN => {}
            _ if action == fangio_shaded::COMMIT
                || fangio::resolves(action)
                || the_twelve::resolves(action)
                || Faction::from_pass_action(action).is_some()
                || action.starts_with(terror::PREFIX)
                || action.starts_with(attack::PREFIX)
                || action.starts_with(terror::ASSASSINATE_PREFIX)
                || (action.starts_with(rally::PREFIX)
                    && self.operations.event_rally().is_some()
                    && ExchangeStep::parse(action).is_none())
                // Choosing a beneficiary with no qualifying space, or the last
                // decline, completes the Event: its card-end results are listed.
                || action.starts_with("rally:beneficiary:")
                || action == MANIFESTO_DECLINE
                || Self::assault_payment_space(action).is_some()
                || cash::answers_cash_question(action)
                || action == assault::FINISH
                || choice.resolves_train_space()
                || action == train::BASE_COMMIT
                || action == train::CIVIC_STEP
                || action == train::FINISH
                || action == garrison::COMMIT_MOVES
                || action == garrison::FINISH
                || action.starts_with(garrison::ACTIVATE_PREFIX)
                || action.starts_with(garrison::ASSAULT_PREFIX)
                || action == sweep::COMMIT
                || action == sweep::FINISH
                || self.launder_pays(action)
                || action.starts_with(sweep::ACTIVATE_PREFIX)
                || Self::base_mix_commits_immediately(action)
                || action.starts_with(train::CIVIC_SPACE_PREFIX)
                || Self::is_construct_action(action)
                || paid_rally::payment(action).is_some()
                || ExchangeStep::parse(action) == Some(ExchangeStep::Commit)
                || action == paid_rally::FINISH
                || cash_transfer::is_transfer(action)
                || manifesto::is_placement(action)
                || action.starts_with("infiltrate:") && action != infiltrate::CANCEL
                || subvert::resolves(action)
                || transport::resolves(action)
                || air_strike::resolves(action)
                || reprisal::resolves(action)
                || choice.removal().is_some()
                || choice.casino_closure().is_some() => {}
            _ => return None,
        }
        // This choice came from the position we're copying. Rebuilding every offer
        // for each preview would repeat all the Cash refusals and remedies.
        let mut after = self.clone();
        after.apply_offered(choice).ok()?;
        Some(self.consequences(&after, choice, before_scores))
    }
    /// Whether committing `action` can move `faction`'s pieces of `kind` from space to space, as
    /// these seven commits do (R 3.2.2, 3.2.3, 3.3.2, 4.2.1, 4.2.3, 4.5.3). A moved piece stays
    /// on the map: the commit's own items name its move, and the preview lists it as neither
    /// returned, flipped nor placed. Piece counts alone cannot tell a move: an Underground and an
    /// Active Guerrilla that March past each other change no count and read as two flips.
    fn moves(&self, action: &str, faction: Faction, kind: Kind) -> bool {
        let government = faction == Faction::Government;
        match action {
            march::FINISH | march::RESOLVE_PLAN => {
                kind == Kind::Guerrilla
                    && self
                        .operations
                        .march()
                        .is_some_and(|march| march.faction() == faction)
            }
            garrison::COMMIT_MOVES | muscle::COMMIT => {
                government && matches!(kind, Kind::Troops | Kind::Police)
            }
            sweep::COMMIT => government && kind == Kind::Troops,
            _ if transport::resolves(action) => government && kind == Kind::Troops,
            // Reprisal changes no Guerrilla but the one it relocates, of any faction.
            _ => reprisal::resolves(action) && kind == Kind::Guerrilla,
        }
    }
    /// The observable changes on the board, including Control and victory standings.
    fn board_changes(
        &self,
        after: &Game,
        action: &str,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Preview {
        let mut preview = Preview::default();
        for f in Faction::ALL {
            let (from, to) = (self.resources[f.index()], after.resources[f.index()]);
            if from != to {
                preview.resources.push(ResourceChange {
                    faction: f,
                    from,
                    to,
                });
            }
        }
        // One Guerrilla removed and one flipped would read here as two removed, so Bribe's
        // own selection states its returns and flips.
        let bribing = action == bribe::COMMIT;
        if bribing {
            (preview.removed, preview.flips) = self.bribe_changes(after);
        }
        let mut spaces_changed = false;
        for (before, now) in self.spaces.iter().zip(&after.spaces) {
            if before == now {
                continue;
            }
            spaces_changed = true;
            let id = || before.id.clone();
            if before.pieces != now.pieces && !bribing {
                for f in Faction::ALL {
                    for kind in [
                        Kind::Troops,
                        Kind::Police,
                        Kind::Guerrilla,
                        Kind::Base,
                        Kind::Casino,
                    ] {
                        if self.moves(action, f, kind) {
                            continue;
                        }
                        let count = |space: &Space, state: Option<State>| -> u8 {
                            space
                                .pieces
                                .iter()
                                .filter(|p| {
                                    p.faction == f
                                        && p.kind == kind
                                        && state.is_none_or(|s| s == p.state)
                                })
                                .map(|p| p.count)
                                .sum()
                        };
                        let total = (count(before, None), count(now, None));
                        let states = [
                            State::Ordinary,
                            State::Underground,
                            State::Active,
                            State::Open,
                            State::Closed,
                        ];
                        if total.1 < total.0 {
                            for state in states {
                                let (was, is) =
                                    (count(before, Some(state)), count(now, Some(state)));
                                if is < was {
                                    preview.removed.push(Returned {
                                        space: id(),
                                        faction: f,
                                        kind,
                                        state,
                                        count: was - is,
                                    });
                                }
                            }
                        } else if total.0 == total.1 {
                            let lost = states
                                .into_iter()
                                .find(|&s| count(now, Some(s)) < count(before, Some(s)));
                            let gained = states
                                .into_iter()
                                .find(|&s| count(now, Some(s)) > count(before, Some(s)));
                            if let (Some(from), Some(to)) = (lost, gained) {
                                preview.flips.push(Flip {
                                    space: id(),
                                    faction: f,
                                    kind,
                                    from,
                                    to,
                                    count: count(before, Some(from)) - count(now, Some(from)),
                                });
                            }
                        }
                    }
                }
            }
            // An Ambush with no piece to take turns 1 Guerrilla and places 1 in one commit, which
            // the counts alone would read as an Active Guerrilla placed.
            if let Some((faction, at)) = self.ambushed_space(action)
                && at == before.id
                && preview.flips.is_empty()
            {
                preview.flips.push(Flip {
                    space: id(),
                    faction,
                    kind: Kind::Guerrilla,
                    from: State::Underground,
                    to: State::Active,
                    count: 1,
                });
            }
            if now.terror > before.terror {
                preview.terror.push(id());
            }
            if now.support != before.support {
                preview.support.push(SupportShift {
                    space: id(),
                    from: before.support,
                    to: now.support,
                    label: format!(
                        "{} → {}",
                        support_level(before.support),
                        support_level(now.support)
                    ),
                });
            }
            if now.control() != before.control() {
                preview.control.push(ControlChange {
                    space: id(),
                    from: before.control(),
                    to: now.control(),
                });
            }
        }
        if spaces_changed
            || self.resources[Faction::Syndicate.index()]
                != after.resources[Faction::Syndicate.index()]
        {
            for (&(faction, score_from, margin_from), (_, score_to, margin_to)) in
                before_scores.iter().zip(after.standing_scores())
            {
                if (score_from, margin_from) != (score_to, margin_to) {
                    preview.standings.push(StandingChange {
                        faction,
                        score_from,
                        score_to,
                        margin_from,
                        margin_to,
                    });
                }
            }
        }
        preview
    }

    fn consequences(
        &self,
        after: &Game,
        choice: &Choice,
        before_scores: &[(Faction, i16, i16); 4],
    ) -> Preview {
        let action = choice.action();
        let mut preview = self.board_changes(after, action, before_scores);
        self.project_sequence(after, &mut preview);
        if manifesto::is_placement(action) {
            preview.placement_available_forces = self.manifesto_available_forces_preview(after);
        } else if let Some((_, rally_action)) = paid_rally::payment(action) {
            preview.placement_available_forces = self.paid_rally_placement(after, rally_action);
        } else if ExchangeStep::parse(action) == Some(ExchangeStep::Commit) {
            if let Some(pending) = self.pending_exchange() {
                preview.placement_available_forces =
                    self.paid_rally_placement(after, pending.action());
            }
        } else if self.lists_unavailable(choice) {
            preview.unavailable = self.unavailable_after(after, action);
        }
        preview.assault = self.assault_preview(after, action);
        if self.construct_is_open() {
            preview.management = self.management_preview(after, action);
        } else if self.executing() == Some(Faction::Syndicate) {
            preview.management = self.syndicate_event_management_preview(after, action);
        }
        preview.notes = self.notes(after, choice);
        let carried = self.turned_cash(after, &preview.flips);
        preview.notes.extend(carried);
        preview.on_commit = self.on_commit(after, &preview, action);
        preview.exchanged_cash = self.exchanged_cash(after, action);
        preview
    }
    /// The card action this step completes: the one `after` has recorded beyond this
    /// match's record, on the same card, or `None`.
    fn completed_action(&self, after: &Game) -> Option<CardAction> {
        if after.current_card != self.current_card {
            return None;
        }
        after
            .sequence
            .actions()
            .get(self.sequence.actions().len())
            .copied()
    }

    /// The Sequence of Play a step settles, on any card (R 2.3), read from the action
    /// record before and after it. When the step completes a faction's action: the box
    /// that action records, 26July's Eligibility for the next card when it is 26July's,
    /// the card's adjustment when the action settles the card (R 2.3.7), and the next
    /// decision's owner, role and options (R 2.3.3–2.3.4).
    fn project_sequence(&self, after: &Game, preview: &mut Preview) {
        let Some(done) = self.completed_action(after) else {
            return;
        };
        let eligibility = after.eligibility();
        preview.records = eligibility.recorded_box(done.faction);
        if done.faction == Faction::M26 {
            preview.m26_next_card = eligibility.m26_next_card;
        }
        preview.next_card = eligibility.next_card;
        preview.next = after.next();
    }

    /// Whether `faction` stays Eligible for the next card once its recorded action is
    /// adjusted (R 2.3.7): after a Pass, or an Event that keeps its executor Eligible,
    /// unless the card's Event keeps it Ineligible.
    fn eligible_next_card(&self, faction: Faction) -> bool {
        let event = self.event_eligibility();
        event != EventEligibility::MakesIneligible(faction)
            && self.sequence.action_of(faction).is_some_and(|kind| {
                kind.is_pass()
                    || (event == EventEligibility::RetainsExecutor
                        && matches!(kind, CardActionKind::Event(_)))
            })
    }

    /// Whether a step's preview lists the choices it would leave unavailable: a removal, or a
    /// step inside 26July's Operation or Event, that is not itself its payment, placement or
    /// completion. A payment states its shortfall in its notes instead (R 3.1), and a
    /// completed action's next decision is the projection's.
    fn lists_unavailable(&self, choice: &Choice) -> bool {
        let action = choice.action();
        let returns = action.starts_with("remove:") || action.starts_with("close-casino:");
        let acting = self.executing().unwrap_or_else(|| self.owner());
        let own_steps = acting == Faction::M26;
        !Self::commits_itself(choice) && (returns || own_steps)
    }

    /// The payments, placements and completions whose preview states their own result
    /// (their notes or the projected Sequence of Play) instead of listing what they
    /// leave unavailable. `action_lists_tests` checks each is previewed and stated.
    fn commits_itself(choice: &Choice) -> bool {
        let action = choice.action();
        manifesto::is_placement(action)
            || action == MANIFESTO_DECLINE
            || action == fangio_shaded::COMMIT
            || fangio::resolves(action)
            || the_twelve::resolves(action)
            || action.starts_with("rally:")
            || action.starts_with(attack::PREFIX) && action != attack::ROLL
            || action.starts_with(terror::PREFIX)
            || action.starts_with("infiltrate:") && action != infiltrate::CANCEL
            || cash_transfer::is_transfer(action)
            || subvert::resolves(action)
            || transport::resolves(action)
            || air_strike::resolves(action)
            || reprisal::resolves(action)
            || paid_rally::payment(action).is_some()
            || Faction::from_pass_action(action).is_some()
            || choice.resolves_train_space()
            || matches!(
                action,
                assault::FINISH
                    | train::BASE_COMMIT
                    | train::CIVIC_STEP
                    | train::FINISH
                    | garrison::COMMIT_MOVES
                    | garrison::FINISH
                    | sweep::COMMIT
                    | sweep::FINISH
                    | "event:shaded"
                    | "resolve-shaded"
                    | construct::FINISH
                    | paid_rally::FINISH
            )
            || ExchangeStep::parse(action) == Some(ExchangeStep::Commit)
            || Self::base_mix_commits_immediately(action)
            || action.starts_with(train::CIVIC_SPACE_PREFIX)
            || action.starts_with(garrison::ACTIVATE_PREFIX)
            || action.starts_with(garrison::ASSAULT_PREFIX)
            || action.starts_with(sweep::ACTIVATE_PREFIX)
            || Self::assault_payment_space(action).is_some()
            || cash::answers_cash_question(action)
    }

    /// The Operation choices offered now that `action` would leave unavailable, with the
    /// reason each would then give. The Operation menus are compared, so removal mode's
    /// own menu does not count: a removal leaves the mode open, but what it changes is
    /// what the Operation offers after Done.
    fn unavailable_after(&self, after: &Game, action: &str) -> Vec<Unavailable> {
        let mut menu = self.clone();
        menu.removal = None;
        let mut later = after.clone();
        if later.removal.is_some() {
            later.apply("done-removal").ok();
        }
        // Transfers of Cash belong to its owners, not to the Operation.
        let later = later.decision_choices();
        let mut unavailable = vec![];
        for choice in menu.decision_choices().iter().filter(|c| c.supported) {
            let name = choice.action();
            if name == action {
                continue;
            }
            // Removing the last Guerrilla elsewhere can leave a single Kidnap row.
            let now = later.iter().find(|c| {
                c.action() == name
                    || (choice.opens_kidnap()
                        && c.action() == terror::KIDNAP
                        && c.space() == choice.space())
            });
            if now.is_none_or(|c| !c.supported) {
                unavailable.push(Unavailable {
                    choice: name.to_owned(),
                    label: self.unavailable_label(choice),
                    reason: now
                        .map_or_else(|| "No longer offered.".into(), |c| c.explanation.clone()),
                });
            }
        }
        unavailable
    }

    /// How a preview names a choice it would leave unavailable. Assault and
    /// Construct plan labels omit the space name, so it is added here.
    fn unavailable_label(&self, choice: &Choice) -> String {
        let action = choice.action();
        let space = choice
            .site
            .as_ref()
            .and_then(|site| self.spaces.iter().find(|s| s.id == site.space));
        match space {
            Some(space) if Self::assault_payment_space(action).is_some() => {
                format!("Assault in {} · {}", space.name, choice.label)
            }
            Some(space) if Self::is_construct_action(action) || choice.opens_kidnap() => {
                format!("{} in {}", choice.label, space.name)
            }
            _ => choice.label.clone(),
        }
    }
    /// The facts a preview states besides its computed changes, with rule references.
    /// Each decision family states its own, and a step no family claims states none.
    fn notes(&self, after: &Game, choice: &Choice) -> Vec<Note> {
        let action = choice.action();
        if action == fangio_shaded::COMMIT {
            return self
                .fangio_shaded_notes(after)
                .into_iter()
                .map(Note::from)
                .collect();
        }
        let mut notes = said::Notes::default();
        if let Some(removal) = &after.cash_removal {
            notes.push(after.cash_question_note(removal));
        } else if manifesto::is_placement(action) {
            notes.extend(self.manifesto_placement_notes(after));
        } else if action.starts_with(attack::REMOVE) {
            notes.extend(after.second_piece_note());
        } else if let Some(faction) = Faction::from_pass_action(action) {
            notes.extend(self.pass_notes(faction, after));
        } else if matches!(action, "event:shaded" | "resolve-shaded") {
            notes.extend(self.shaded_event_notes(after, action));
        } else if action.starts_with(rally::PREFIX) {
            if ExchangeStep::parse(action) == Some(ExchangeStep::Commit) {
                notes.extend(self.exchange_notes());
            }
            notes.push("The free Rally adds no eligibility penalty (R 5.5).");
            if let Some(next) = after.next() {
                notes.push(format!(
                    "{} becomes {} (Pass or Operation with or without a Special Activity; R 2.3.4).",
                    next.faction.name(),
                    next.role
                ));
            }
        } else if after.infiltrated() && !self.infiltrated() {
            if after.rally_payment_owed() {
                notes.push("26July still owes a paid Rally space (R 4.1).");
            } else if after
                .operations
                .march()
                .is_some_and(|march| !march.has_moved())
            {
                notes.push("26July still owes a March destination (R 4.1).");
            }
        } else if after.subverted() && !self.subverted() {
            if after.rally_payment_owed() {
                notes.push("Directorio still owes a paid Rally space (R 4.1).");
            } else if after
                .operations
                .march()
                .is_some_and(|march| !march.has_moved())
            {
                notes.push("Directorio still owes a March destination (R 4.1).");
            }
        } else if after.government_special_activity().is_some()
            && self.government_special_activity().is_none()
        {
            if let Some(owed) = after.government_activity_owed_note() {
                notes.push(owed);
            }
        } else if let Some(terror) = self.terror_notes(action) {
            notes.extend(terror);
        } else if let Some(rally) = self.paid_rally_notes(after, action) {
            notes.extend(rally);
        } else if let Some(construct) = self.construct_notes(after, action) {
            notes.extend(construct);
        } else if let Some(train) = self.train_notes(after, choice) {
            notes.extend(train);
        } else if let Some(garrison) = self.garrison_notes(after, action) {
            notes.extend(garrison);
        } else if let Some(sweep) = self.sweep_notes(after, action) {
            notes.extend(sweep);
        } else if let Some(assault) = self.assault_notes(after, action) {
            notes.extend(assault);
        } else if let Some(fangio) = self.fangio_notes(after, action) {
            notes.extend(fangio);
        } else if let Some(twelve) = self.twelve_notes(after, action) {
            notes.extend(twelve);
        } else if let Some(note) = self.manifesto_removal_note(after, action) {
            notes.push(note);
        } else if let Some(note) = self.return_note(action) {
            notes.push(note);
            notes.extend(self.exchange_removal_notes(after));
        }
        notes.into_vec()
    }

    /// The notes of a Manifesto placement (card 19): the stacking limit, a single piece
    /// and its cost (R 1.4, 5.1, 5.1.3).
    fn manifesto_placement_notes(&self, after: &Game) -> Vec<String> {
        let placement = after
            .manifesto
            .as_ref()
            .and_then(Manifesto::placement_in_last_outcome)
            .expect("A previewed placement has a record");
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == placement.space)
            .expect("A previewed placement has a space");
        let mut notes = vec![];
        if let Some(stacking) = self.manifesto_base_limit(space, placement.faction) {
            notes.push(stacking.to_owned());
        }
        if placement.pieces.iter().map(|p| p.count).sum::<u8>() == 1 {
            notes.push("Only one piece can be placed (R 5.1.3).".to_owned());
        }
        notes.push("0 Resources · Card 19, R 1.4, 5.1".to_owned());
        notes
    }

    /// That a removal during the Manifesto leaves a space unqualified for the pending
    /// faction's placement.
    fn manifesto_removal_note(&self, after: &Game, action: &str) -> Option<String> {
        let faction = self.manifesto.as_ref().and_then(Manifesto::pending)?;
        let (id, ..) = action.strip_prefix("remove:").and_then(piece_selection)?;
        let space = after.spaces.iter().find(|s| s.id == id)?;
        (self.executing() == Some(faction)
            && manifesto::qualifying_pieces(space, faction)
                .next()
                .is_none())
        .then(|| {
            format!(
                "{} no longer qualifies for {}'s placement.",
                space.name,
                faction.name()
            )
        })
    }

    /// Card 17's shaded Event: its text, its cost and the next decision once resolved.
    fn shaded_event_notes(&self, after: &Game, action: &str) -> Vec<String> {
        let mut notes = vec![CARD_17_SHADED.to_owned()];
        if action == "event:shaded" {
            notes.push("The Event costs 0 Resources.".into());
        } else if let Some(next) = after.next() {
            notes.push(format!(
                "The Event costs 0 Resources. {} becomes {} (Pass or Operation with or without a Special Activity; R 2.3.4).",
                next.faction.name(),
                next.role
            ));
        } else {
            notes.push(match self.preview_card() {
                Some(next) => format!(
                    "The Event costs 0 Resources. After eligibility is adjusted (R 2.3.7), card {next} stays in preview."
                ),
                None => format!("The Event costs 0 Resources. {}", turning::LAST_CARD),
            });
        }
        notes
    }

    /// A return of own pieces outside the Operations whose families state
    /// their own notes in [`Game::notes`] (paid Rally, Construct, Assault): an open Casino
    /// closing in place, or a removal during card 17's Event (R 1.4.1, 1.4.5).
    fn return_note(&self, action: &str) -> Option<&'static str> {
        if action.starts_with("close-casino:") {
            return Some(
                "R 1.4.1, 1.4.5: the open Casino closes in place and no longer counts for Control or Syndicate's open Casinos.",
            );
        }
        if !action.starts_with("remove:") {
            return None;
        }
        self.event
            .is_some()
            .then_some("R 1.4.1: the returned pieces go to Available Forces.")
    }
    /// The faction whose voluntary removal or Resource transfer is open (R 1.4.1, 1.5.1).
    fn side_decision(&self) -> Option<Faction> {
        match (&self.removal, &self.transfer) {
            (Some(Removal::Selecting { faction }), _) => Some(*faction),
            (None, transfer) => transfer.as_ref().map(Transfer::opener),
        }
    }

    /// The Event's executor, while another faction makes the free Rally it granted on card
    /// 17. Both are executing (R 3.1.2, 5.5), so each may remove its own pieces and open
    /// Resource transfers (R 1.4.1, 1.5.1).
    fn free_rally_executor(&self) -> Option<Faction> {
        let rally = self.operations.event_rally()?;
        self.event_executor
            .filter(|&executor| executor != rally.beneficiary)
    }

    /// The other faction executing while `executing` does, if there are two.
    pub(crate) fn also_executing(&self) -> Option<Faction> {
        let executor = self.free_rally_executor()?;
        let rally = self.operations.event_rally()?;
        Some(if self.executing() == Some(executor) {
            rally.beneficiary
        } else {
            executor
        })
    }

    /// The Operation that its faction executes now. Who executes and which Special Activity is
    /// committed both read it (`CODING_STANDARDS.md`, "One authority").
    fn executing_operation(&self) -> Option<&OperationInProgress> {
        self.operations.current()
    }

    /// The faction executing now: an Operation's or an open Event's.
    pub(crate) fn executing(&self) -> Option<Faction> {
        self.executing_operation()
            .map(|operation| self.acting_in(operation))
            .or_else(|| self.executing_event())
    }

    /// Who acts in `operation`: its faction, or the executor of the Event that granted card
    /// 17's free Rally while its own removal or transfer is open (#737).
    fn acting_in(&self, operation: &OperationInProgress) -> Faction {
        match operation.steps() {
            Steps::EventRally(_) => self.side_decision(),
            _ => None,
        }
        .unwrap_or(operation.faction())
    }

    /// Card 17's Event as it is published, with the free Rally that its unshaded text grants.
    fn event_progress(&self) -> Option<EventProgress> {
        Some(match self.event.as_ref()? {
            EventStep::ExecuteShaded => EventProgress::ExecuteShaded,
            EventStep::ChooseRallyBeneficiary => EventProgress::ChooseRallyBeneficiary,
            EventStep::Shaded { flips } => EventProgress::Complete(EventOutcome::Shaded {
                flips: flips.clone(),
            }),
            EventStep::Rally => {
                let rally = self.operations.latest(|steps| match steps {
                    Steps::EventRally(rally) => Some(rally.clone()),
                    _ => None,
                })?;
                if self.event_pending() {
                    EventProgress::Rally(rally)
                } else {
                    EventProgress::Complete(EventOutcome::Unshaded(rally))
                }
            }
        })
    }

    /// The text that the current card's Event runs, once a faction has chosen it. `None` before
    /// that, and on a card that prints one text.
    pub(super) fn event_text(&self) -> Option<EventText> {
        if self.the_twelve.is_some() || self.fangio_shaded.is_some() {
            return Some(EventText::Shaded);
        }
        if let Some(fangio) = &self.fangio {
            return Some(fangio.text());
        }
        self.event.as_ref().map(|event| match event {
            EventStep::ExecuteShaded | EventStep::Shaded { .. } => EventText::Shaded,
            EventStep::ChooseRallyBeneficiary | EventStep::Rally => EventText::Unshaded,
        })
    }

    /// Whether the current card's Event is open: chosen and not yet completed.
    pub(crate) fn event_pending(&self) -> bool {
        if let Some(manifesto) = &self.manifesto {
            return !manifesto.complete();
        }
        if self.the_twelve_open() || self.fangio_open() || self.fangio_shaded_open() {
            return true;
        }
        match self.event {
            Some(EventStep::ExecuteShaded | EventStep::ChooseRallyBeneficiary) => true,
            Some(EventStep::Rally) => self.operations.event_rally().is_some(),
            Some(EventStep::Shaded { .. }) | None => false,
        }
    }

    /// The faction executing the open Event, before any Operation that it grants.
    fn executing_event(&self) -> Option<Faction> {
        self.event_executor.filter(|_| self.event_pending())
    }
    /// The order the current card prints (R 2.3.2).
    fn printed_order(&self) -> [Faction; 4] {
        printed_order(self.current_card)
    }

    /// How the current card's Event changes the R 2.3.7 adjustment: card 19's Manifesto
    /// keeps its executor Eligible, and card 17's shaded text keeps 26July Ineligible.
    fn event_eligibility(&self) -> EventEligibility {
        match self.current_card {
            17 if self.card_17_shaded() => EventEligibility::MakesIneligible(Faction::M26),
            19 => EventEligibility::RetainsExecutor,
            _ => EventEligibility::Ordinary,
        }
    }

    /// Whether card 17's shaded Event has completed.
    fn card_17_shaded(&self) -> bool {
        matches!(self.event, Some(EventStep::Shaded { .. }))
    }

    /// The current card's R 2.3.7 adjustment once its Sequence of Play has settled.
    fn card_adjustment(&self) -> Option<[CardEndEligibility; 4]> {
        self.sequence
            .adjustment(self.printed_order(), self.event_eligibility())
    }

    /// Opens the Operation with these steps for its faction, in the role that the card's
    /// Sequence of Play gives it: a Limited Operation after another faction's Operation
    /// (R 2.3.4–5). Launder opens its additional, free, Limited Operation through
    /// [`Self::apply_launder_decision`] (R 2.3.6).
    fn begin_operation(&mut self, steps: Steps) {
        let limited = self.sequence.next_is_limited();
        self.operations.open(limited, steps);
    }

    /// Back: the Operation in progress and any pending request are withdrawn. Resources already
    /// transferred stay where they moved (R 1.5.1; #530).
    fn leave_operation(&mut self) {
        self.operations.leave();
        self.transfer = None;
    }

    /// Finishes the Operation in progress and records it in its box, with the Special Activity
    /// it took (R 2.3.4, 4.1). The card's Sequence of Play gives the box.
    fn finish_operation(&mut self) {
        let activity = self
            .operations
            .current()
            .and_then(|op| op.special_activity());
        self.finish_with(activity);
    }

    /// Also used to forecast a Special Activity before it has committed a die.
    fn finish_with(&mut self, activity: Option<SpecialActivity>) {
        let finished = self
            .operations
            .current()
            .expect("an Operation is in progress");
        let faction = finished.faction();
        let kind = self.sequence.completed(finished.operation(), activity);
        let laundered = finished.laundered();
        self.operations.finish();
        // The Operation that it interrupted is the one in the box (R 2.3.6).
        if laundered {
            self.transfer = None;
            return;
        }
        // No Operation finishes without an effect.
        self.effect = true;
        self.sequence.record(faction, kind);
        self.transfer = None;
    }

    /// The match as finishing the Operation in progress would leave it, recorded where the
    /// current card's Sequence of Play puts it. Its [`Game::next`] is the decision that Finish
    /// hands over.
    fn as_finished(&self) -> Game {
        let mut after = self.clone();
        after.finish_operation();
        after
    }

    /// The same for an Operation not yet opened, with the steps that it opens with.
    fn as_begun_and_finished(&self, opened: Steps) -> Game {
        let mut after = self.clone();
        after.begin_operation(opened);
        after.as_finished()
    }

    /// The paid Rally that the card shows: the currently executing one, or the last
    /// non-laundered one finished. A paused Rally waiting underneath a Launder's free Operation
    /// and a finished Launder free Rally are excluded (`CODING_STANDARDS.md`, "One authority";
    /// #900).
    fn paid_rally_view(&self) -> Option<PaidRallyView> {
        self.operations
            .current()
            .into_iter()
            .chain(
                self.operations
                    .newest_first()
                    .filter(|operation| operation.is_finished() && !operation.laundered()),
            )
            .find_map(|operation| match operation.steps() {
                Steps::Rally(rally) => {
                    Some(rally.view(operation.side_effect(), operation.is_finished()))
                }
                _ => None,
            })
    }

    /// Records a completed Event on the current card (R 5.1–5.2).
    fn record_event(&mut self, faction: Faction, text: Option<EventText>) {
        self.sequence.record(faction, CardActionKind::Event(text));
    }

    /// Whether the Manifesto is chosen and a faction still owes its decision.
    fn manifesto_open(&self) -> bool {
        self.manifesto
            .as_ref()
            .is_some_and(|event| !event.complete())
    }

    /// Opens the text of the current card's Event that `action` names, for the faction that
    /// decides now.
    fn open_event(&mut self, action: &str) -> Result<(), String> {
        let executor = self.owner();
        match (self.current_card, action) {
            (17, turning::SHADED) => self.event = Some(EventStep::ExecuteShaded),
            (17, turning::UNSHADED) => self.event = Some(EventStep::ChooseRallyBeneficiary),
            (19, turning::EVENT) => self.manifesto = Some(Manifesto::default()),
            (20, turning::SHADED) => self.the_twelve = Some(TheTwelve::default()),
            (21, turning::SHADED) => self.fangio_shaded = Some(FangioShaded::default()),
            (21, turning::UNSHADED) => self.fangio = Some(Fangio::unshaded()),
            _ => return Err("This build does not play this Event.".into()),
        }
        self.event_executor = Some(executor);
        Ok(())
    }

    /// Records the Event for its executor once nothing of it is left to decide.
    fn record_event_if_complete(&mut self) {
        if !self.event_pending() {
            let executor = self.event_executor.expect("the Event has an executor");
            self.record_event(executor, self.event_text());
        }
    }

    /// Records a Pass with its committed balances (R 1.8, 2.3.3).
    fn record_pass(&mut self, faction: Faction, from: u8) {
        let to = self.resources[faction.index()];
        self.sequence
            .record(faction, CardActionKind::Pass { from, to });
    }

    /// A Pass's rule: its income up to the Resource cap (R 1.8, 2.3.3), and the card's
    /// end when no faction follows (R 2.3.7).
    pub(crate) const fn pass_rule(ends_card: bool) -> &'static str {
        if ends_card {
            "R 1.8, 2.3.3, 2.3.7"
        } else {
            "R 1.8, 2.3.3"
        }
    }
    /// The rule of `faction` removing its own pieces (R 1.4.1). The Syndicate's include
    /// open Casinos, which close in place (R 1.4.5).
    fn removal_rule(faction: Faction) -> &'static str {
        if faction == Faction::Syndicate {
            "R 1.4.1, 1.4.5"
        } else {
            "R 1.4.1"
        }
    }
    /// The balance after Pass income and the Resource cap (R 2.3.3, 1.8).
    fn pass_balance(faction: Faction, balance: u8) -> u8 {
        let income = if faction == Faction::Government {
            GOVERNMENT_PASS_INCOME
        } else {
            1
        };
        balance.saturating_add(income).min(RESOURCE_CAP)
    }

    /// The faction a Pass by `faction` would hand its role to: the next Eligible
    /// faction yet to act (R 2.3.3).
    fn pass_successor(&self, faction: Faction) -> Option<Faction> {
        self.sequence
            .remaining(self.printed_order())
            .find(|&f| f != faction)
    }

    /// Whether nothing is left to decide on the current card: its Sequence of Play has settled.
    pub(crate) fn card_settled(&self) -> bool {
        self.sequence.settled(self.printed_order())
    }

    pub(crate) fn eligibility(&self) -> Eligibility {
        let card = self.current_card;
        let order = self.printed_order();
        let (first, second) = self.sequence.roles(order);
        let next_card = self.card_adjustment();
        let event = self.event_eligibility();
        let box_of = |faction| self.sequence.sequence_box(faction);
        // Card 17's shaded text keeps 26July Ineligible through the next card (R 5.2), if
        // there is one, and that card shows it until it settles.
        let event_restriction = if card == 17 && self.card_17_shaded() {
            self.preview_card().map(|next| EligibilityRestriction {
                faction: Faction::M26,
                through_card: next,
            })
        } else {
            self.held_ineligible
                .filter(|_| next_card.is_none())
                .map(|faction| EligibilityRestriction {
                    faction,
                    through_card: card,
                })
        };
        Eligibility {
            order,
            eligible: next_card.map_or(self.sequence.opening(), |results| {
                results.map(|r| r.eligible)
            }),
            first,
            second,
            m26_box: box_of(Faction::M26),
            government_box: box_of(Faction::Government),
            syndicate_box: box_of(Faction::Syndicate),
            directorio_box: box_of(Faction::Directorio),
            card_actions: self.sequence.actions().to_vec(),
            m26_next_card: if event == EventEligibility::MakesIneligible(Faction::M26) {
                Some(false)
            } else {
                self.sequence
                    .action_of(Faction::M26)
                    .map(|_| self.eligible_next_card(Faction::M26))
            },
            after_acting: Faction::ALL.map(|faction| {
                self.sequence
                    .action_of(faction)
                    .map(|_| self.eligible_next_card(faction))
            }),
            next_card,
            event_restriction,
        }
    }
    /// One faction's R 7.2/7.3 victory score and margin, optionally recording its
    /// contribution strings so `standings` and `standing_scores` share one authority.
    fn faction_score_and_margin(
        &self,
        f: Faction,
        mut contributions: Option<&mut Vec<String>>,
    ) -> (i16, i16) {
        let mut score = 0i16;
        for s in &self.spaces {
            let opinion = s.opinion_contribution();
            let (multiplier, value) = match f {
                Faction::Government => (opinion.support_multiplier, opinion.support),
                Faction::M26 => (opinion.opposition_multiplier, opinion.opposition),
                Faction::Directorio => {
                    if s.control() == Some(f) {
                        (1, i16::from(s.population))
                    } else {
                        (0, 0)
                    }
                }
                Faction::Syndicate => (0, 0),
            };
            if value > 0 {
                score += value;
                if let Some(lines) = contributions.as_deref_mut() {
                    lines.push(format!(
                        "{}: {} × {} = {}",
                        s.name, s.population, multiplier, value
                    ));
                }
            }
            for p in &s.pieces {
                if p.faction == f
                    && ((matches!(f, Faction::M26 | Faction::Directorio) && p.kind == Kind::Base)
                        || (f == Faction::Syndicate
                            && p.kind == Kind::Casino
                            && p.state == State::Open))
                {
                    score += i16::from(p.count);
                    if let Some(lines) = contributions.as_deref_mut() {
                        lines.push(format!(
                            "{}: {} {:?} = {}",
                            s.name, p.count, p.kind, p.count
                        ));
                    }
                }
            }
        }
        let margin = match f {
            Faction::Government => score - 18,
            Faction::M26 => score - 15,
            Faction::Directorio => score - 9,
            Faction::Syndicate => {
                let resources = i16::from(self.resources[Faction::Syndicate.index()]);
                if let Some(lines) = contributions {
                    lines.push(format!("Resources: {resources}"));
                }
                (score - 7).min(resources - 30)
            }
        };
        (score, margin)
    }

    /// Numeric `(faction, score, margin)` for each faction without formatting
    /// contribution strings, used by preview diffs.
    fn standing_scores(&self) -> [(Faction, i16, i16); 4] {
        Faction::ALL.map(|f| {
            let (score, margin) = self.faction_score_and_margin(f, None);
            (f, score, margin)
        })
    }

    pub fn standings(&self) -> Vec<Standing> {
        Faction::ALL
            .into_iter()
            .map(|f| {
                let mut contributions = vec![];
                let (score, margin) = self.faction_score_and_margin(f, Some(&mut contributions));
                let (threshold, extra) = match f {
                    Faction::Government => {
                        let cities = self
                            .spaces
                            .iter()
                            .filter(|s| s.terrain == Terrain::City && s.support == 2)
                            .count();
                        (
                            "Support >18 and all Cities at Active Support".into(),
                            format!(
                                "Active Support cities {cities}/3 ({})",
                                if cities == 3 { "met" } else { "not met" }
                            ),
                        )
                    }
                    Faction::M26 => (
                        "Opposition + Bases >15".into(),
                        "Opposition plus Bases".into(),
                    ),
                    Faction::Directorio => (
                        "Controlled population + Bases >9".into(),
                        "Controlled population plus Bases".into(),
                    ),
                    Faction::Syndicate => {
                        let resources = i16::from(self.resources[Faction::Syndicate.index()]);
                        (
                            "Open Casinos >7 AND Resources >30".into(),
                            format!("Resources {resources}/>30 (not met)"),
                        )
                    }
                };
                Standing {
                    faction: f,
                    score,
                    margin,
                    threshold,
                    extra,
                    contributions,
                }
            })
            .collect()
    }
    fn cash_question_view(&self) -> Option<CashQuestionView> {
        self.cash_removal.as_ref().map(CashRemoval::view)
    }

    /// Who decides now: a pending giver, a faction asked to spend its Cash, the executor of a
    /// Manifesto side decision, the faction placing under the Manifesto, or the owner of
    /// another open action.
    pub(crate) fn owner(&self) -> Faction {
        if let Some(Transfer::Authorizing { giver, .. }) = self.transfer {
            giver
        } else if let Some(removal) = &self.cash_removal {
            removal.owner()
        } else if let Some(asked) = self.operations.asked_for_cash() {
            asked
        } else if let Some(operation) = self.operations.current() {
            self.acting_in(operation)
        } else if self.event_pending() {
            let executor = self
                .event_executor
                .expect("a pending Event has an executor");
            // The Manifesto asks each faction in turn, while its executor keeps its own removals
            // and transfers.
            self.side_decision()
                .or_else(|| self.manifesto.as_ref().and_then(Manifesto::pending))
                .unwrap_or(executor)
        } else {
            let e = self.eligibility();
            if self.sequence.first_non_pass().is_some() {
                e.second.unwrap_or(e.first)
            } else {
                e.first
            }
        }
    }
    /// A choice under `rule`, its explanation composed from `said` (#508).
    fn offer(
        &self,
        id: &str,
        label: impl Into<String>,
        supported: bool,
        rule: &'static str,
        said: impl Into<Said>,
    ) -> Choice {
        let said = said.into();
        Choice {
            id: format!("{}:{id}", self.revision),
            label: label.into(),
            supported,
            explanation: said.compose(rule),
            rule,
            said,
            owner: self.owner(),
            back_operation: None,
            train_selection: None,
            accompanies: None,
            remedies: vec![],
            refusal: None,
            site: None,
            preview: None,
            rule_notes: vec![],
            pick: None,
            enemy: None,
            cash_transfer: None,
        }
    }
}

/// What 26July's Terror opens when no Eligible faction follows.
const NO_EVENT_AFTER_26JULY: &str = "No Event: no Eligible faction follows 26July (R 2.3.4).";

impl Game {
    /// `faction`'s Pass, which hands `role` to the next Eligible faction or ends the card
    /// (R 1.8, 2.3.3, 2.3.7).
    fn pass_choice(&self, faction: Faction, role: &str) -> Choice {
        let next = self.pass_successor(faction);
        let card = self.current_card;
        let balance = self.resources[faction.index()];
        let after_pass = Self::pass_balance(faction, balance);
        let gain = if faction == Faction::Government {
            format!("{GOVERNMENT_PASS_INCOME} Resources")
        } else {
            "1 Resource".into()
        };
        let id = faction.pass_action();
        let then = match next {
            Some(successor) => format!("{} becomes {role}.", successor.name()),
            None => {
                let without = if self.event_executor.is_some() {
                    ""
                } else {
                    " without an Event"
                };
                match self.preview_card() {
                    Some(next) => format!(
                        "Card {card} ends{without} and Eligibility is adjusted for {}.",
                        titles::title(next)
                    ),
                    None => format!("Card {card} ends{without}. {}", turning::LAST_CARD),
                }
            }
        };
        self.offer(
            id,
            format!(
                "Pass · +{} ({balance} → {after_pass})",
                resources(after_pass - balance)
            ),
            true,
            Self::pass_rule(next.is_none()),
            Said::words(format!(
                "{} gains {gain} up to the cap of {RESOURCE_CAP} ({balance} → {after_pass}) and stays Eligible. {then}",
                faction.name()
            ))
            .cites(),
        )
    }

    pub(super) fn directorio_operations_and_activities(&self, offered: Offered) -> [Choice; 7] {
        let [march, attack, terror] = self.directorio_other_operations(false);
        [
            self.directorio_rally_choice(offered),
            march,
            attack,
            terror,
            self.directorio_subvert_preview(),
            self.ambush_row(Faction::Directorio),
            self.directorio_assassinate_offer(false),
        ]
    }

    /// Subvert at Directorio's action choice: chosen from within Rally or March, so the
    /// row's explanation and remedy name both Operations (R 4.1, 4.4.1). It sets no
    /// `accompanies` link, which names a single Operation.
    fn directorio_subvert_preview(&self) -> Choice {
        self.offer(
            "directorio:subvert",
            "Subvert · Special Activity",
            false,
            "R 4.1, 4.4.1",
            Said::colon("choose Rally or March, then Subvert before, during or after it in 1 Directorio-Controlled Province, adding its Population to Directorio Resources and setting it to Neutral."),
        )
        .after_step("Choose Rally or March")
    }

    /// Directorio’s March, Attack and Terror offers in the earned role.
    fn directorio_other_operations(&self, limited: bool) -> [Choice; 3] {
        [
            self.march_offer(Faction::Directorio, limited),
            self.attack_offer(Faction::Directorio, limited),
            self.terror_offer(Faction::Directorio, limited),
        ]
    }

    /// Turning the next card, which a settled card with one after it offers.
    fn advance_choice(&self) -> Choice {
        let title = titles::title(self.preview_card().expect("a card follows"));
        if self.at_prepared_end() {
            return self.offer(
                ADVANCE_CARD,
                format!("Advance to {title}"),
                false,
                "R 2.3.8",
                turning::PREPARED_END,
            );
        }
        self.offer(
            ADVANCE_CARD,
            format!("Advance to {title}"),
            true,
            "R 2.3.8",
            Said::words(if self.draw_deck.len() > 1 {
                format!(
                    "Make {title} current and reveal the draw deck's top card as the new preview."
                )
            } else {
                format!(
                    "Make {title} current. It is the last card, so the draw deck is then empty."
                )
            })
            .cites(),
        )
    }

    /// The open removal's or transfer's own menu, which takes the place of every other choice
    /// until it closes.
    fn open_side_menu(&self) -> Option<Vec<Choice>> {
        if self.removal.is_some() {
            return Some(self.removal_menu());
        }
        self.transfer_choices()
    }

    /// Government's or Syndicate's alternatives on Back, in menu order. Read the
    /// choices as Back leaves them, after transfers and final Cash refusals.
    pub(super) fn back_options(left: &Game, faction: Faction) -> String {
        let mut offered = left
            .choices()
            .into_iter()
            .filter(|c| c.owner == faction && c.supported)
            .peekable();
        let limited = left.sequence.next_is_limited();
        let mut options = vec![];
        while let Some(choice) = offered.next() {
            if choice.action() == faction.pass_action() {
                options.push("Pass".to_owned());
            } else if let Some(text) = choice.event_text() {
                // A dual-use Event's two rows are consecutive in the role menu.
                options.push(match text {
                    None => "the Event".into(),
                    Some(_) if offered.next_if(|c| c.event_text().is_some()).is_some() => {
                        "either Event text".into()
                    }
                    Some(side) => format!("the {} Event", side.name()),
                });
            } else if let Some(operation) = choice.back_operation {
                options.push(if limited {
                    format!("Limited {}", operation.name())
                } else {
                    operation.name().to_owned()
                });
            }
        }
        match options.as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
        }
    }

    /// Every choice offered now: the open decision's, then each Cash owner's transfers.
    pub(crate) fn choices(&self) -> Vec<Choice> {
        let mut choices = self.decision_choices();
        choices.extend(self.cash_transfer_choices());
        choices
    }

    /// The open decision's own choices, and any another faction may take beside it.
    fn decision_choices(&self) -> Vec<Choice> {
        if let Some(removal) = &self.cash_removal {
            return removal.choices(self);
        }
        if let Some(current) = self.operations.governing() {
            return self.operation_choices(current);
        }
        if self.card_settled() {
            let turns = self.preview_card().is_some();
            return turns.then(|| self.advance_choice()).into_iter().collect();
        }
        if self.executing().is_none() {
            return self.role_choices();
        }
        if let Some(manifesto) = &self.manifesto {
            return self.manifesto_menu(manifesto);
        }
        if self.the_twelve_open() {
            return self.with_side_choices(|| self.the_twelve_resolutions());
        }
        if self.fangio_open() {
            return self.with_side_choices(|| self.fangio_unshaded_resolutions());
        }
        if self.fangio_shaded_open() {
            return self.with_side_choices(|| self.fangio_shaded_choices());
        }
        self.with_side_choices(|| match &self.event {
            Some(EventStep::ExecuteShaded) => vec![self.offer(
                "resolve-shaded",
                "Resolve shaded Event",
                true,
                "R 5.1, 5.2",
                match self.preview_card() {
                    Some(next) => format!(
                        "Activate the remaining Underground 26July Guerrillas and record 26July's restriction through card {next} (R 5.1)."
                    ),
                    None => "Activate the remaining Underground 26July Guerrillas (R 5.1).".into(),
                },
            )],
            Some(EventStep::ChooseRallyBeneficiary) => self.rally_beneficiary_choices(),
            Some(EventStep::Shaded { .. } | EventStep::Rally) | None => vec![],
        })
    }

    /// The choices of the Operation in progress: an open Launder taking over its choices, its
    /// open Special Activity, or the Operation's own steps.
    fn operation_choices(&self, current: CurrentOperation<'_>) -> Vec<Choice> {
        let operation = match current {
            CurrentOperation::Launder { launder, .. } => return self.open_launder_choices(launder),
            CurrentOperation::Steps(operation) => operation,
        };
        if self.selecting_transport() {
            return self.transport_choices();
        }
        if self.selecting_air_strike() {
            return self.air_strike_choices();
        }
        if self.selecting_reprisal() {
            return self.reprisal_choices();
        }
        if self.selecting_infiltrate() {
            return self.infiltrate_choices();
        }
        if self.selecting_subvert() {
            return self.subvert_choices();
        }
        match operation.steps() {
            Steps::Construct(_) => self.construct_choices(),
            Steps::Train(_) => self.train_choices(),
            Steps::Garrison(_) => self.garrison_choices(),
            Steps::Sweep(_) => self.sweep_choices(),
            Steps::Assault(_) => self.assault_choices(),
            Steps::Rally(rally) => self.open_paid_rally_choices(rally),
            Steps::EventRally(rally) => self.with_side_choices(|| self.rally_choices(rally)),
            Steps::Terror(terror) if terror.kidnap_open() => self.open_kidnap_choices(terror),
            Steps::Terror(terror) => self
                .open_syndicate_activity_choices()
                .or_else(|| self.assassination_choices())
                .unwrap_or_else(|| self.with_side_choices(|| self.terror_choices(terror))),
            Steps::March(march) => self
                .open_syndicate_activity_choices()
                .unwrap_or_else(|| self.with_side_choices(|| self.march_choices(march))),
            Steps::Attack(attack) => self.with_side_choices(|| self.attack_choices(attack)),
        }
    }

    /// The `own` choices of an Operation or Event that takes its side decisions in one menu: an
    /// open removal or transfer in their place, and otherwise the rows that open one (R 1.4.1,
    /// 1.5.1) among them.
    fn with_side_choices(&self, own: impl FnOnce() -> Vec<Choice>) -> Vec<Choice> {
        if let Some(choices) = self.open_side_menu() {
            return choices;
        }
        let mut choices = own();
        let executor = self.executing().unwrap();
        let remove_choice = if let Some(refused) = self.laundered_removal_refusal() {
            refused
        } else if self.operations.march().is_some() {
            let minimum = self.march_minimum_cost(executor, None);
            let can_pay = self.operations.free()
                || self.operations.march().is_some_and(March::committed)
                || minimum.is_some_and(|cost| cost <= self.resources[executor.index()]);
            let (label, rule, ok_words, wait_words) = if executor == Faction::Syndicate {
                (
                    "Manage own pieces",
                    "R 1.4.1, 1.4.5; local policy",
                    "Close open Casinos or return pieces to Available. Managing a piece commits March and clears planned groups. Moves can be planned again after Done.",
                    "Managing pieces commits March. Keep at least one affordable move before managing pieces.",
                )
            } else {
                (
                    "Remove own pieces",
                    "R 1.4.1; local policy",
                    "Returning a piece commits March and clears the planned groups. Moves can be planned again after Done.",
                    "A removal commits March. Keep at least one affordable move before returning a piece.",
                )
            };
            let mut choice = self
                .offer(
                    "remove",
                    label,
                    can_pay,
                    rule,
                    if can_pay { ok_words } else { wait_words },
                )
                .refused_as(Refusal::Rules);
            if minimum
                .is_some_and(|cost| !can_pay && cost <= self.balance_after_transfers(executor))
            {
                choice.needs_transfer();
            }
            choice
        } else if !self.operations.free()
            && self.attack_owes_space()
            && self.resources[executor.index()] == 0
        {
            let mut choice = self.offer("remove", "Remove own pieces", false, "R 1.4.1, 3.3.3; local policy, #543",
                "Under local policy, a voluntary removal commits Attack. Obtain 1 Resource first, for the Attack's first space.")
            .refused_as(Refusal::Rules);
            if self.balance_after_transfers(executor) > 0 {
                choice.needs_transfer();
            }
            choice
        } else if let Some(refusal) =
            (self.operations.terror()).and_then(|terror| self.terror_removal_refusal(terror))
        {
            refusal
        } else if executor == Faction::Syndicate {
            self.syndicate_manage_choice()
        } else {
            self.offer(
                "remove",
                "Remove own pieces",
                true,
                "R 1.4.1",
                Self::removal_words(executor),
            )
        };
        let mut side_choices = vec![self.transfer_choice(executor), remove_choice];
        if let Some(event_executor) = self.free_rally_executor() {
            side_choices.iter_mut().for_each(Self::label_with_owner);
            side_choices.extend(self.executor_side_choices(event_executor));
        }
        // 26July's Rally and March list them after their first row. Every other decision lists them
        // last.
        let after_first = self.operations.current().is_some_and(|operation| {
            operation.faction() == Faction::M26
                && !operation.free()
                && !matches!(operation.operation(), Operation::Attack | Operation::Terror)
        });
        let at = if after_first { 1 } else { choices.len() };
        choices.splice(at..at, side_choices);
        choices
    }

    /// Opens a Resource transfer by `faction` (R 1.5.1).
    fn transfer_choice(&self, faction: Faction) -> Choice {
        self.offer(
            actions::TRANSFER,
            "Resource transfer",
            true,
            TRANSFER_RULE,
            format!("Give {}'s Resources to another faction, or request Resources that only their giver may authorize (R 1.5.1).", faction.name()),
        )
    }

    /// Which of its own pieces `faction` may remove (R 1.4.1).
    fn removal_words(faction: Faction) -> Said {
        let pieces = if faction == Faction::Government {
            "Troops, Police and Bases"
        } else {
            "Guerrillas and Bases"
        };
        Said::words("Voluntary removal:").cites().then(format!(
            "choose from {}'s {pieces} on the map.",
            faction.name()
        ))
    }

    /// What the Event's `executor` may do while another faction makes the free Rally: open a
    /// Resource transfer and remove its own pieces (R 1.4.1, 1.4.5, 1.5.1, 5.5; #737).
    fn executor_side_choices(&self, executor: Faction) -> [Choice; 2] {
        let [transfer, removal] = self.event_side_choices(executor);
        [
            (actions::EXECUTOR_TRANSFER, transfer),
            (actions::EXECUTOR_REMOVE, removal),
        ]
        .map(|(action, mut choice)| {
            choice.id = format!("{}:{action}", self.revision);
            choice.owner = executor;
            Self::label_with_owner(&mut choice);
            choice
        })
    }

    /// The rows that open a Resource transfer and a removal for the Event's `executor`.
    fn event_side_choices(&self, executor: Faction) -> [Choice; 2] {
        let transfer = self.transfer_choice(executor);
        let removal = if executor == Faction::Syndicate {
            self.syndicate_manage_choice()
        } else {
            self.offer(
                actions::REMOVE,
                "Remove own pieces",
                true,
                Self::removal_rule(executor),
                Self::removal_words(executor),
            )
        };
        [transfer, removal]
    }

    /// Names the faction whose choice it is, for a list in which two factions have the same one.
    fn label_with_owner(choice: &mut Choice) {
        choice.label = format!("{} · {}", choice.owner.name(), choice.label);
    }

    /// Government's Limited Operations as 2nd Eligible after the 1st Eligible's
    /// Operation (R 2.3.4–5), in the Operations' order. A Limited Operation takes no
    /// Special Activity.
    fn government_limited_operations(&self) -> [Choice; 4] {
        [
            self.train_opening(true),
            self.garrison_opening(true),
            self.sweep_opening(true),
            self.assault_opening(),
        ]
    }

    fn government_first_operations_and_activities(&self) -> [Choice; 7] {
        [
            self.train_opening(false),
            self.garrison_opening(false),
            self.sweep_opening(false),
            self.assault_opening(),
            self.government_transport_preview(),
            self.government_air_strike_preview(),
            self.government_reprisal_preview(),
        ]
    }

    /// Transport at Government's card-17 action choice: chosen from within Train,
    /// Garrison, Sweep or Assault (R 4.1, 4.2.1).
    fn government_transport_preview(&self) -> Choice {
        self.offer(
            "government:transport",
            "Transport · Special Activity",
            false,
            "R 4.1, 4.2.1",
            Said::colon(
                "choose Train, Garrison, Sweep or Assault, then Transport before, during or after it to move 1 to 3 Troops from 1 City or Government Base to any 1 other space.",
            ),
        )
        .after_step("Choose Train, Garrison, Sweep or Assault")
    }

    /// Air Strike at Government's card-17 action choice: chosen from within Garrison,
    /// Sweep or Assault (R 4.1, 4.2.2).
    fn government_air_strike_preview(&self) -> Choice {
        self.offer(
            "government:air-strike",
            "Air Strike · Special Activity",
            false,
            "R 4.1, 4.2.2",
            Said::colon(
                "choose Garrison, Sweep or Assault, then Air Strike before, during or after it to remove 1 Active Guerrilla, or an exposed Base or open Casino, in 1 Province or economic center.",
            ),
        )
        .after_step("Choose Garrison, Sweep or Assault")
    }

    /// Reprisal at Government's card-17 action choice: chosen from within Garrison, Sweep
    /// or Assault (R 4.1, 4.2.3).
    fn government_reprisal_preview(&self) -> Choice {
        self.offer(
            "government:reprisal",
            "Reprisal · Special Activity",
            false,
            "R 4.1, 4.2.3",
            Said::colon(
                "choose Garrison, Sweep or Assault, then Reprisal before, during or after it to place a Terror marker in 1 Government-controlled space, shift its Opposition 1 level toward Neutral and relocate 1 Guerrilla from there to an adjacent space.",
            ),
        )
        .after_step("Choose Garrison, Sweep or Assault")
    }

    /// A Special Activity at Syndicate's action choice: chosen from within the Operations
    /// that may take it (R 4.1; #558, #798).
    fn syndicate_activity_preview(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        what: &'static str,
        remedy: &'static str,
    ) -> Choice {
        self.offer(
            &format!("syndicate:{id}"),
            label,
            false,
            rule,
            Said::colon(what),
        )
        .after_step(remedy)
    }

    /// Syndicate's four Operation rows (R 3.3.1, 3.3.2, 3.3.4, 3.3.5).
    fn syndicate_operations(&self, limited: bool, rally: Choice, construct: Choice) -> [Choice; 4] {
        [
            rally.opens(Operation::Rally),
            self.march_offer(Faction::Syndicate, limited)
                .opens(Operation::March),
            self.terror_offer(Faction::Syndicate, limited)
                .opens(Operation::Terror),
            construct.opens(Operation::Construct),
        ]
    }

    /// Another faction that decides once the open removal or transfer closes: the one
    /// placing under the Manifesto, or the one making the free Rally after a side decision
    /// of the Event's executor.
    fn resumes_after_side_decision(&self) -> Option<Faction> {
        self.manifesto
            .as_ref()
            .and_then(Manifesto::pending)
            .or_else(|| {
                self.also_executing()
                    .filter(|_| self.executing() == self.event_executor)
            })
    }

    fn transfer_choices(&self) -> Option<Vec<Choice>> {
        let executor = self.executing()?;
        match self.transfer {
            // "Give to" moves the executor's own Resources at once;
            // "Ask from" creates a Transfer request that moves nothing (R 1.5.1).
            Some(Transfer::Selecting { .. }) => {
                let mut choices = vec![];
                for terms in self.transfer_terms() {
                    let (verb, other) = if terms.giver == executor {
                        ("give", terms.recipient)
                    } else {
                        ("ask", terms.giver)
                    };
                    for n in 0..=terms.limit {
                        choices.push(if verb == "give" {
                            self.offer(
                                &format!("give:{}:{n}", other.index()),
                                format!("Give {n} to {}", other.name()),
                                true,
                                TRANSFER_RULE,
                                format!("{}'s own Resource transfer moves at once (R 1.5.1).", executor.name()),
                            )
                        } else {
                            let explanation = format!("A Transfer request: nothing moves until {} decides the actual amount (R 1.5.1).", other.name());
                            self.offer(
                                &format!("ask:{}:{n}", other.index()),
                                format!("Ask {} for {n}", other.name()),
                                true,
                                TRANSFER_RULE,
                                explanation,
                            )
                        });
                    }
                }
                choices.push(self.offer(
                    "back",
                    "Cancel · nothing moves",
                    true,
                    TRANSFER_RULE,
                    "Closes the transfer without moving anything (R 1.5.1).",
                ));
                Some(choices)
            }
            Some(Transfer::Authorizing {
                giver,
                recipient,
                waited,
                ..
            }) => {
                let terms = self.terms(giver, recipient);
                // An Operation that may still go back: what the giver authorizes stays
                // with the recipient if it does (R 1.5.1; #530, #531).
                let stays = if self.operation_may_go_back() {
                    format!(
                        " It stays with {} if {} goes back to its action choice.",
                        recipient.name(),
                        recipient.name()
                    )
                } else {
                    String::new()
                };
                let mut choices: Vec<_> = (0..=terms.limit)
                    .map(|n| {
                        self.offer(
                            &format!("authorize:{n}"),
                            format!("{} authorizes {n}", giver.name()),
                            true,
                            TRANSFER_RULE,
                            if n == 0 {
                                "Authorize 0. No Resources move (R 1.5.1).".into()
                            } else {
                                format!(
                                    "{} {} from {} to {} on authorization (R 1.5.1).{stays}",
                                    resources(n),
                                    if n == 1 { "moves" } else { "move" },
                                    giver.name(),
                                    recipient.name()
                                )
                            },
                        )
                    })
                    .collect();
                let resume = self.resumes_after_side_decision();
                choices.push(self.offer(
                    "decline",
                    format!("{} declines", giver.name()),
                    true,
                    TRANSFER_RULE,
                    format!(
                        "Nothing moves, and {} decides again: a request binds no one (R 1.5.1).",
                        resume.unwrap_or(executor).name()
                    ),
                ));
                // Wait sets the decision aside and Open brings it back; each is
                // saved, so a restart shows the request as it was left (#75).
                choices.push(if waited {
                    self.offer(
                        "reopen",
                        format!("Open · {} decides", giver.name()),
                        true,
                        TRANSFER_RULE,
                        "Shows the giver's decision again; the request is unchanged, and only the giver decides it (R 1.5.1).",
                    )
                } else {
                    self.offer(
                        "wait",
                        "Wait · keep this decision",
                        true,
                        TRANSFER_RULE,
                        "The request stays pending, also across save and quit, until the giver decides it (R 1.5.1).",
                    )
                });
                choices.push(self.withdrawal_choice(recipient));
                Some(choices)
            }
            None => None,
        }
    }

    /// How `asker` withdraws its own pending Transfer request (local policy, #757): the open
    /// Operation's Back while it may still go back, and otherwise a choice that closes the
    /// request and nothing else. A request binds no one (R 1.5.1), so no giver holds an
    /// Operation or Event by leaving it unanswered.
    fn withdrawal_choice(&self, asker: Faction) -> Choice {
        let mut choice = if let Some(mut back) = self.operation_back_choice() {
            back.label = format!("{} withdraws · back to action choice", asker.name());
            back
        } else {
            let continues = self.execution_name(asker);
            self.offer(
                actions::WITHDRAW,
                format!("Withdraw request · continue {continues}"),
                true,
                WITHDRAW_RULE,
                format!("The request closes without moving Resources. Earlier {continues} effects stand (local policy, #757)."),
            )
        };
        choice.owner = asker;
        choice
    }

    /// What `faction` executes now: its open Operation, the free Rally it makes, or the Event.
    fn execution_name(&self, faction: Faction) -> &'static str {
        match self.executing_operation() {
            Some(operation)
                if self.operations.event_rally().is_none() || operation.faction() == faction =>
            {
                operation.operation().name()
            }
            _ => "Event",
        }
    }

    /// The open Operation's Back, or `None` once it may not go back.
    fn operation_back_choice(&self) -> Option<Choice> {
        if !self.operation_may_go_back() {
            return None;
        }
        Some(match self.operations.current()?.steps() {
            Steps::Attack(attack) => self.attack_back_choice(attack),
            Steps::March(march) => self.march_back_choice(march),
            Steps::Rally(rally) => self.paid_rally_back_choice(rally),
            Steps::EventRally(_) => return None,
            Steps::Terror(terror) => self.terror_back_choice(terror),
            Steps::Train(_) => self.train_back_choice(),
            Steps::Garrison(_) => self.garrison_back_choice(),
            Steps::Sweep(_) => self.sweep_back_choice(),
            Steps::Assault(_) => self.assault_back_choice(),
            Steps::Construct(_) => self.construct_back_choice(),
        })
    }

    /// How many of the executing faction's group may be removed now.
    fn removable(&self, space: &Space, group: &Group) -> u8 {
        let last_attack_group = self.attack_owes_space()
            && group.kind == Kind::Guerrilla
            && group.count == total(&space.pieces, group.faction, group.kind)
            && self
                .attack_spaces(group.faction)
                .map(|at| at.id.as_str())
                .eq([space.id.as_str()]);
        let last_march_group = self.operations.march().is_some_and(|march| {
            !march.has_moved()
                && group.kind == Kind::Guerrilla
                && group.faction == march.faction()
                && self
                    .march_minimum_cost(group.faction, Some((space, group)))
                    .is_none_or(|cost| cost > self.resources[group.faction.index()])
        });
        let keep_one = last_attack_group
            || last_march_group
            || self.terror_keeps_piece(space, group).is_some();
        group.count.saturating_sub(u8::from(keep_one))
    }
    /// Removal mode: every quantity of the executor's groups on the map (R 1.4.1). A
    /// quantity beyond what the owed-Terror protection allows is listed, refused with
    /// its reason.
    fn removal_choices(&self) -> Vec<Choice> {
        let executor = self.executing().unwrap();
        if executor == Faction::Syndicate {
            return self.syndicate_management_choices(|action| {
                self.rally_management_refusal(action)
                    .or_else(|| self.march_management_refusal(action))
                    .or_else(|| self.terror_management_refusal(action))
            });
        }
        let mut choices = vec![];
        for s in &self.spaces {
            for p in s.pieces.iter().filter(|p| p.faction == executor) {
                let group = removal_group(p.kind, p.state);
                let limit = self.removable(s, p);
                let (one, many) = match (p.kind, p.state) {
                    (Kind::Troops, _) => ("Troop", "Troops"),
                    (Kind::Police, _) => ("Police cube", "Police cubes"),
                    (Kind::Base, _) => ("Base", "Bases"),
                    (_, State::Active) => ("Active Guerrilla", "Active Guerrillas"),
                    _ => ("Underground Guerrilla", "Underground Guerrillas"),
                };
                for n in 1..=p.count {
                    let pieces = if n == 1 { one } else { many };
                    let removal_refusal = || {
                        if n <= limit {
                            None
                        } else if self.attack_owes_space() {
                            Some(Said::words(format!(
                                "Under local policy, keep one {} Guerrilla in {} until the committed Attack is paid.",
                                executor.name(),
                                s.name
                            )))
                        } else if self.operations.march().is_some() {
                            Some(Said::words(
                                "Keep a Guerrilla that can make an affordable March move after a voluntary removal.",
                            ))
                        } else {
                            self.terror_keeps_piece(s, p)
                        }
                    };
                    // Any group holding Cash uses R 4.5.2 holder-return choices so the
                    // owner chooses where the Cash goes in the same decision.
                    if !s.holders_of(p.piece()).is_empty() {
                        let label = format!("Return {n} {pieces} to Available");
                        choices.extend(
                            self.return_choices(s, p, n, &label, "R 1.4.1", |_| removal_refusal()),
                        );
                        continue;
                    }
                    let explanation = removal_refusal().unwrap_or_else(|| {
                        Said::colon(format!(
                            "return {n} {pieces} in {} to Available Forces.",
                            s.name
                        ))
                    });
                    choices.push(self.offer(
                        &format!("remove:{}:{group}:{n}", s.id),
                        format!("{} · remove {n} {pieces}", s.name),
                        n <= limit,
                        "R 1.4.1",
                        explanation,
                    ));
                }
            }
        }
        choices
    }

    /// Removal mode.
    fn removal_menu(&self) -> Vec<Choice> {
        let mut choices = self.removal_choices();
        let rally_exhausted = self
            .operations
            .event_rally()
            .is_some_and(|rally| self.rally_options(rally).is_empty());
        let event_settles = self.sequence.first_non_pass().is_some()
            || !self
                .sequence
                .remaining(self.printed_order())
                .any(|f| Some(f) != self.event_executor);
        choices.push(self.offer(
            "done-removal",
            if rally_exhausted {
                "Done · finish free Rally"
            } else {
                "Done · leave removal mode"
            },
            true,
            self.executing().map_or("R 1.4.1", Self::removal_rule),
            if rally_exhausted && event_settles {
                let recorded = self
                    .preview_card()
                    .map_or(String::new(), |next| format!(" and card {next}'s eligibility is recorded"));
                format!("No legal Rally choices remain. The removed pieces stay in Available{recorded} (R 2.3.7, 5.1.3).")
            } else if rally_exhausted {
                "No legal Rally choices remain. The removed pieces stay in Available and the unshaded Event ends (R 2.3.4, 5.1.3).".to_owned()
            } else if self.also_executing().is_some()
                && let Some(rallying) = self.resumes_after_side_decision()
            {
                format!("Returns to {}'s free Rally. The removed pieces stay in Available.", rallying.name())
            } else {
                "Returns to execution. The removed pieces stay in Available.".to_owned()
            },
        ));
        choices
    }
}

/// The target portion of a voluntary piece action.
fn piece_selection(input: &str) -> Option<(&str, &str, u8)> {
    let (space, tail) = input.split_once(':')?;
    let (group, quantity) = tail.split_once(':')?;
    removal_piece(group)?;
    Some((space, group, quantity.parse().ok()?))
}

impl Game {
    pub fn random_state(&self) -> u64 {
        self.random
    }
    /// The prepared test position with a fixed random state.
    pub fn opening() -> Self {
        Self::opening_with_seed(OPENING_SEED)
    }
    /// The Attack in progress.
    #[cfg(feature = "tabletop")]
    pub(crate) fn attack(&self) -> Option<&Attack> {
        self.operations.attack()
    }
    /// Checks and applies the offered choice.
    pub fn submit(&mut self, owner: Faction, revision: u64, choice: &str) -> Result<(), String> {
        if revision != self.revision {
            return Err("Stale match revision; observe again.".into());
        }
        let offered = self
            .choices()
            .into_iter()
            .find(|c| c.id == choice)
            .ok_or_else(|| {
                // Explain a refused transfer amount or Construct plan.
                choice
                    .split_once(':')
                    .and_then(|(seen, action)| {
                        if let Some(reason) = self.cash_transfer_refusal(action) {
                            Some(reason)
                        } else if let Some(reason) = self.transfer_refusal(action) {
                            Some(reason)
                        } else if seen.parse::<u64>() == Ok(revision) {
                            self.construct_refusal(action)
                                .or_else(|| self.exchange_refusal(action))
                                .or_else(|| self.paid_rally_refusal(action))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "Stale or unknown choice identity.".into())
            })?;
        if owner != offered.owner {
            return Err("Only the current decision owner may submit.".into());
        }
        if !offered.supported {
            // A refused submission names the remedies its offer shows (#563).
            return Err(if offered.remedies.is_empty() {
                offered.explanation
            } else {
                format!(
                    "{} Remedies: {}.",
                    offered.explanation,
                    offered.remedies.join("; ")
                )
            });
        }
        self.apply_offered(&offered)
    }

    /// Apply a supported choice from this exact position, either after checking
    /// the submission or on a copy while previewing the position's own choices.
    fn apply_offered(&mut self, offered: &Choice) -> Result<(), String> {
        debug_assert!(offered.supported);
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or("Match revision exhausted.")?;
        self.apply_with_launder(offered.action(), next_revision)?;
        self.revision = next_revision;
        // Every test that plays a route, the seat-reference explorer's included, checks
        // the recorded Cash holders against `cash_violation`'s conditions: at most four
        // Cash, no holder holding none, no Base or Casino holding, and no more holders of a
        // group than it has pieces. In #343 review found a returned holder's Cash left
        // behind by reading the code; this catches such a Cash once its group has no piece
        // left to hold it.
        debug_assert_eq!(self.cash_violation(), None, "after {}", offered.id);
        Ok(())
    }

    fn apply_pass(&mut self, faction: Faction) {
        let balance = &mut self.resources[faction.index()];
        let from = *balance;
        *balance = Self::pass_balance(faction, from);
        if faction == Faction::M26 {
            self.action = ActionChoice::Pass;
            // Its Resource is the first effect.
            self.effect = true;
        }
        self.record_pass(faction, from);
    }

    fn apply_decision(&mut self, action: &str, next_revision: u64) -> Result<(), String> {
        // R 2.3.3. Only offered at the action choice.
        if let Some(faction) = Faction::from_pass_action(action) {
            self.apply_pass(faction);
            return Ok(());
        }
        // A Cash owner's transfer leaves whatever decision is open as it is.
        if cash_transfer::is_transfer(action) {
            return self.apply_cash_transfer(action);
        }
        if self.cash_removal.is_some() {
            return self.answer_cash_question(action);
        }
        // Withdrawing a request leaves the open Operation or Event as it is, so it comes
        // before the Operations' own handlers (local policy, #757); nothing has moved.
        if action == actions::WITHDRAW {
            if let Some(asked) = self.operations.asked_for_cash() {
                self.leave_cash_request(asked);
            }
            self.transfer = None;
            return Ok(());
        }
        if matches!(
            self.operations.governing(),
            Some(CurrentOperation::Launder { .. })
        ) {
            return self.apply_launder_decision(action);
        }
        match action {
            ADVANCE_CARD => self.turn_card()?,
            turning::EVENT | turning::UNSHADED | turning::SHADED => self.open_event(action)?,
            _ if fangio_shaded::is_action(action) => {
                self.apply_fangio_shaded(action)?;
                self.record_event_if_complete();
            }
            _ if fangio::resolves(action) => {
                self.apply_fangio_shift(action)?;
                self.record_event_if_complete();
            }
            _ if the_twelve::resolves(action) => self.apply_twelve_removal(action)?,
            paid_rally::START | paid_rally::LIMITED => {
                self.begin_operation(Steps::Rally(PaidRally::new(Faction::Directorio)));
            }
            paid_rally::SYNDICATE_START => {
                let rally = PaidRally::new(Faction::Syndicate).with_activity();
                self.begin_operation(Steps::Rally(rally));
            }
            paid_rally::SYNDICATE_LIMITED => {
                self.begin_operation(Steps::Rally(PaidRally::new(Faction::Syndicate)));
            }
            _ if self.activity_operation_open() && Self::is_profit_action(action) => {
                self.apply_profit(action)?
            }
            _ if self.activity_operation_open() && Self::is_muscle_action(action) => {
                self.apply_muscle(action)?
            }
            _ if self.activity_operation_open() && Self::is_bribe_action(action) => {
                self.apply_bribe(action)?
            }
            // 26July's paid Rally (R 2.3.4, 3.3.1).
            "rally" => {
                self.begin_operation(Steps::Rally(PaidRally::new(Faction::M26)));
            }
            infiltrate::OPEN => self
                .operations
                .set_activity(Activity::Infiltrate(infiltrate::Infiltrate::Selecting)),
            infiltrate::CANCEL => self.operations.clear_activity(),
            _ if self.selecting_infiltrate() && action.starts_with("infiltrate:") => {
                self.apply_infiltrate(action)?;
            }
            subvert::OPEN => self
                .operations
                .set_activity(Activity::Subvert(subvert::Subvert::Selecting)),
            subvert::CANCEL => self.operations.clear_activity(),
            _ if self.selecting_subvert() && subvert::resolves(action) => {
                self.apply_subvert(action)?;
            }
            transport::OPEN => self.apply_transport_open()?,
            transport::CHANGE_ORIGIN => self.apply_transport_change_origin()?,
            transport::CANCEL => self.apply_transport_cancel()?,
            _ if self.selecting_transport() && action.starts_with(transport::ORIGIN_PREFIX) => {
                self.apply_transport_origin(action)?;
            }
            _ if self.selecting_transport() && transport::resolves(action) => {
                self.apply_transport_move(action)?;
            }
            air_strike::OPEN => self.apply_air_strike_open()?,
            air_strike::CANCEL => self.apply_air_strike_cancel()?,
            reprisal::OPEN => self.apply_reprisal_open()?,
            reprisal::CHANGE_SPACE => self.apply_reprisal_change_space()?,
            reprisal::CANCEL => self.apply_reprisal_cancel()?,
            _ if self.selecting_reprisal() && action.starts_with(reprisal::SPACE_PREFIX) => {
                self.apply_reprisal_space(action)?;
            }
            _ if self.selecting_reprisal() && reprisal::resolves(action) => {
                self.apply_reprisal(action)?;
            }
            _ if self.selecting_air_strike() && air_strike::resolves(action) => {
                self.apply_air_strike(action)?;
            }
            paid_rally::FINISH => {
                self.finish_operation();
                self.transfer = None;
            }
            MANIFESTO_DECLINE => {
                self.manifesto
                    .as_mut()
                    .expect("Manifesto decision")
                    .decline();
                self.record_event_if_complete();
            }
            _ if manifesto::is_placement(action) => {
                self.apply_manifesto_placement(action)?;
                self.record_event_if_complete();
            }
            _ if let Some((space, rally_action)) = paid_rally::payment(action) => {
                self.apply_paid_rally(space, rally_action)?
            }
            _ if let Some(step) = ExchangeStep::parse(action) => self.apply_exchange_step(step)?,
            launder::OPEN => {
                return self.apply_launder(action);
            }
            _ if launder::PAY_AHEAD_PREFIXES
                .iter()
                .any(|id| action.starts_with(id)) =>
            {
                return self.apply_launder(action);
            }
            construct::OPEN | construct::LIMITED => {
                return self.apply_construct(action);
            }
            assault::OPEN => return self.apply_assault(action),
            train::OPEN => return self.apply_train(action),
            garrison::OPEN => return self.apply_garrison(action),
            sweep::OPEN => return self.apply_sweep(action),
            "march" => self.begin_operation(Steps::March(March::open(Faction::M26))),
            "directorio:march" => {
                self.begin_operation(Steps::March(March::open(Faction::Directorio)));
            }
            march::SYNDICATE_MARCH => {
                let march = if self.sequence.next_is_limited() {
                    March::open(Faction::Syndicate)
                } else {
                    March::open(Faction::Syndicate).with_activity()
                };
                self.begin_operation(Steps::March(march));
            }
            terror::M26_TERROR => self.begin_operation(Steps::Terror(Terror::open(Faction::M26))),
            terror::DIRECTORIO_TERROR => {
                self.begin_operation(Steps::Terror(Terror::open(Faction::Directorio)));
            }
            terror::SYNDICATE_TERROR => {
                let limited = self.sequence.next_is_limited();
                self.begin_operation(Steps::Terror(Terror::open_syndicate(limited)));
            }
            "attack" => self.begin_operation(Steps::Attack(Attack::open(Faction::M26))),
            attack::DIRECTORIO_ATTACK => {
                self.begin_operation(Steps::Attack(Attack::open(Faction::Directorio)));
            }
            _ if self.construct_is_open() => {
                return self.apply_construct(action);
            }
            _ if self.assault_open() => {
                return self.apply_assault(action);
            }
            _ if self.train_open() => {
                return self.apply_train(action);
            }
            _ if self.garrison_open() => {
                return self.apply_garrison(action);
            }
            _ if self.sweep_open() => {
                return self.apply_sweep(action);
            }
            _ if action == terror::ASSASSINATE
                || action.starts_with(terror::ASSASSINATE_PREFIX) =>
            {
                self.apply_assassinate(action)?
            }
            _ if action == terror::KIDNAP || action.starts_with(terror::KIDNAP_PREFIX) => {
                self.apply_kidnap(action, next_revision)?
            }
            _ if action.starts_with(terror::PREFIX) => self.apply_terror(action)?,
            _ if action.starts_with("march:") => self.apply_march(action)?,
            _ if action.starts_with(attack::PREFIX) => self.apply_attack(action, next_revision)?,
            // Local policy (#58): withdraws a pending request; nothing has moved.
            "back-to-choice" => self.leave_operation(),
            "resolve-shaded" => self.execute_shaded_event(),
            _ if self.transfer.is_some()
                || self.removal.is_some()
                || actions::opens_transfer(action)
                || actions::opens_removal(action) =>
            {
                return self.execute(action);
            }
            _ if self.event == Some(EventStep::ChooseRallyBeneficiary) => {
                self.select_rally_beneficiary(action)?;
            }
            _ if self.operations.event_rally().is_some() => self.resolve_rally(action)?,
            _ => return self.execute(action),
        }
        Ok(())
    }
    /// Side decisions during execution.
    fn execute(&mut self, action: &str) -> Result<(), String> {
        // Removal mode: only its own choices are offered, so `submit` has already
        // bound the space, group and quantity to a supported removal.
        let executor = match action {
            actions::EXECUTOR_TRANSFER | actions::EXECUTOR_REMOVE => self.free_rally_executor(),
            _ => self.executing(),
        }
        .ok_or("No faction is executing.")?;
        if self.removal.is_some() {
            if action == actions::DONE_REMOVAL {
                self.removal = None;
                if self.operations.event_rally().is_some() {
                    self.continue_rally();
                }
            } else if executor == Faction::Syndicate {
                self.move_managed_piece(action)?;
                if let Some(selection) = action.strip_prefix("remove:") {
                    self.clear_march_plan_after_removal(selection);
                } else if let Some(march) = self.operations.march_mut() {
                    march.clear_plan();
                }
                self.effect = true;
                self.operations.mark_side_effect();
            } else {
                let selection = action.strip_prefix("remove:").ok_or("Unknown choice.")?;
                self.return_pieces_with_cash(executor, selection)?;
                self.clear_march_plan_after_removal(selection);
                self.effect = true;
                self.operations.mark_side_effect();
                self.update_garrison_after_removal();
                self.update_sweep_after_removal();
            }
            return Ok(());
        }
        match self.transfer.clone() {
            None if actions::opens_removal(action) => {
                self.removal = Some(Removal::Selecting { faction: executor });
            }
            None if actions::opens_transfer(action) => {
                self.transfer = Some(Transfer::Selecting { faction: executor });
            }
            None => return Err("Unknown execution choice.".into()),
            Some(_) if action == "back" || action == "decline" => self.transfer = None,
            // The request's giver can set it aside or reopen it without moving
            // Resources.
            Some(Transfer::Authorizing {
                giver,
                recipient,
                amount,
                ..
            }) if matches!(action, "wait" | "reopen") => {
                self.transfer = Some(Transfer::Authorizing {
                    giver,
                    recipient,
                    amount,
                    waited: action == "wait",
                });
            }
            Some(Transfer::Selecting { .. }) => {
                let (verb, rest) = action.split_once(':').unwrap();
                let (other, amount) = rest.split_once(':').unwrap();
                let other = Faction::ALL[other.parse::<usize>().unwrap()];
                let amount: u8 = amount.parse().unwrap();
                if verb == "give" {
                    self.move_resources(executor, other, amount);
                    self.transfer = None;
                } else {
                    self.transfer = Some(Transfer::Authorizing {
                        giver: other,
                        recipient: executor,
                        amount,
                        waited: false,
                    });
                }
            }
            Some(Transfer::Authorizing {
                giver, recipient, ..
            }) => {
                // The authorized amount moves at once and stays moved, whatever the
                // recipient then does (R 1.5.1).
                let amount = action.strip_prefix("authorize:").unwrap().parse().unwrap();
                self.move_resources(giver, recipient, amount);
                self.transfer = None;
            }
        }
        Ok(())
    }

    fn return_own_pieces(
        &mut self,
        executor: Faction,
        selection: &str,
    ) -> Result<(), &'static str> {
        let (id, group, n) = piece_selection(selection).ok_or("Unknown choice.")?;
        let (kind, state) = removal_piece(group).ok_or("Unknown choice.")?;
        let piece = (executor, kind, state);
        let space = self.spaces.iter_mut().find(|space| space.id == id);
        let space = space.filter(|space| space.count(piece) >= n);
        let space = space.ok_or("Unknown choice.")?;
        // A piece holding Cash leaves only with its Cash's destination (R 4.5.2).
        let without_cash = Pick::free(piece, n);
        space.take(&without_cash).ok_or(cash::CHOOSE_DESTINATION)?;
        self.add_available(executor, kind, n);
        Ok(())
    }
    /// Returns pieces that have left the map to `faction`'s Available Forces.
    fn add_available(&mut self, faction: Faction, kind: Kind, count: u8) {
        let mut boxes = self.available.iter_mut();
        let available = boxes.find(|group| (group.faction, group.kind) == (faction, kind));
        available.expect("every piece has an Available box").count += count;
    }
    /// An authorized Resource transfer, within the limits that offered it.
    fn move_resources(&mut self, giver: Faction, recipient: Faction, amount: u8) {
        self.resources[giver.index()] -= amount;
        self.resources[recipient.index()] += amount;
        if amount > 0 {
            self.operations.reopen_cash_requests();
        }
        // A transfer stands but is no Operation effect, in any Operation: Back stays
        // offered until the first real effect, and a Limited Operation that still
        // cannot pay is not executed (R 1.5.1, 2.3.3, 2.3.5, 3.1; owner's decisions of
        // 2026-12-10, #530 for Limited Operations and #531 for the others).
    }
    /// Whether an open Launder or the Operation in progress currently governs, published on
    /// [`Observation::operation_decision`] (`CODING_STANDARDS.md`, "One authority"; #550 retro,
    /// #917).
    pub(crate) fn operation_decision(&self) -> Option<OperationDecision> {
        match self.operations.governing()? {
            CurrentOperation::Launder { operation, launder } => {
                let (faction, operation) = (operation.faction(), operation.operation());
                let menu = match launder {
                    launder::Launder::ChoosingCash => {
                        LaunderMenu::ChoosingCash { faction, operation }
                    }
                    launder::Launder::Asking(asked) => LaunderMenu::Asking {
                        faction,
                        operation,
                        asked: *asked,
                    },
                    launder::Launder::Chosen(_) => {
                        LaunderMenu::ChoosingOperation { faction, operation }
                    }
                    launder::Launder::Spent(_) => {
                        unreachable!("a spent Launder does not govern")
                    }
                };
                Some(OperationDecision::Launder(menu))
            }
            CurrentOperation::Steps(operation) => {
                let active = match operation.steps() {
                    Steps::Terror(_) => ActiveOperation::Terror,
                    Steps::Attack(_) => ActiveOperation::Attack,
                    Steps::March(_) => ActiveOperation::March,
                    Steps::Rally(_) => ActiveOperation::PaidRally,
                    // The Event executes it: `Observation::event` publishes it.
                    Steps::EventRally(_) => return None,
                    Steps::Train(_) => ActiveOperation::GovernmentTrain,
                    Steps::Garrison(_) => ActiveOperation::GovernmentGarrison,
                    Steps::Sweep(_) => ActiveOperation::GovernmentSweep,
                    Steps::Assault(_) => ActiveOperation::GovernmentAssault,
                    Steps::Construct(_) => ActiveOperation::SyndicateConstruct,
                };
                Some(OperationDecision::Operation(active))
            }
        }
    }

    /// Whether the executing faction may still go back to its action choice from the
    /// open Operation before its first real effect. A transfer is not one (R 1.5.1;
    /// #530, #531, #550).
    pub(super) fn operation_may_go_back(&self) -> bool {
        self.executing_operation()
            .is_some_and(|operation| !operation.committed())
    }
    /// The terms of the transfers the executing faction may make now (R 1.5.1, 1.8 and the accepted
    /// commitment policy's reserve).
    fn transfer_terms(&self) -> Vec<TransferTerms> {
        let Some(executor) = self.executing() else {
            return vec![];
        };
        let pairs = match self.transfer {
            Some(Transfer::Selecting { .. }) => Faction::ALL
                .into_iter()
                .filter(|&other| other != executor)
                .flat_map(|other| [(other, executor), (executor, other)])
                .collect(),
            Some(Transfer::Authorizing {
                giver, recipient, ..
            }) => vec![(giver, recipient)],
            None => vec![],
        };
        pairs
            .into_iter()
            .map(|(giver, recipient)| self.terms(giver, recipient))
            .collect()
    }
    /// What `operation` keeps of its faction's Resources, and why: the cost of a space that it
    /// still owes once an effect has committed it (local policies, #523, #530, #556, #563). An
    /// uncommitted Operation keeps nothing, since a transfer does not commit it and it may still
    /// go back (#530).
    fn owed_reserve(&self, operation: &OperationInProgress) -> Option<(u8, Bound)> {
        let limited = operation.limited();
        let activity_owed = || {
            Some(Bound::SpecialActivity {
                activity: self.activity_owing_space()?,
                operation: operation.operation(),
            })
        };
        Some(match operation.steps() {
            Steps::Terror(terror) => self.terror_resource_reserve(terror)?,
            _ if !operation.committed() => return None,
            Steps::Attack(_) if self.attack_owes_space() => (1, Bound::AttackPayment),
            Steps::March(march)
                if !march.has_moved()
                    && self.march_minimum_cost(march.faction(), None) == Some(1) =>
            {
                (1, activity_owed().unwrap_or(Bound::MarchPayment))
            }
            Steps::Rally(rally) if rally.resolutions.is_empty() => (
                paid_rally::COST,
                activity_owed().unwrap_or(Bound::RallyPayment { limited }),
            ),
            Steps::Train(_) if self.train_payment_owed() => {
                (self.coin_cost(), Bound::TrainPayment { limited })
            }
            Steps::Garrison(_) if self.garrison_payment_owed() => {
                (self.coin_cost(), Bound::GarrisonPayment { limited })
            }
            Steps::Sweep(_) if self.sweep_payment_owed() => {
                (self.coin_cost(), Bound::SweepPayment { limited })
            }
            Steps::Assault(_) if self.assault_payment_owed() => {
                (self.coin_cost(), Bound::AssaultPayment { limited })
            }
            Steps::Construct(_) if self.construct_payment_owed() => (
                if self.can_afford_construct_payment(CONSTRUCT_COST) {
                    CONSTRUCT_COST
                } else {
                    self.resources[Faction::Syndicate.index()]
                },
                activity_owed().unwrap_or(Bound::ConstructPayment { limited }),
            ),
            Steps::Attack(_)
            | Steps::March(_)
            | Steps::Rally(_)
            | Steps::Train(_)
            | Steps::Garrison(_)
            | Steps::Sweep(_)
            | Steps::Assault(_)
            | Steps::Construct(_) => return None,
            // The Event's Rally is free.
            Steps::EventRally(_) => return None,
        })
    }
    /// What `giver` may transfer to `recipient` while one of them executes (R 1.5.1).
    fn terms(&self, giver: Faction, recipient: Faction) -> TransferTerms {
        let balance = self.resources[giver.index()];
        let held = self.resources[recipient.index()];
        let room = RESOURCE_CAP.saturating_sub(held);
        let (reserve, reserve_bound) = self
            .operations
            .current()
            .filter(|operation| operation.faction() == giver)
            .and_then(|operation| self.owed_reserve(operation))
            .unwrap_or((0, Bound::Reserve));
        let reserved = reserve.min(balance);
        let spendable = balance.saturating_sub(reserved);
        let bound = if spendable > room {
            Bound::Cap
        } else if reserved > 0 && balance > 0 {
            reserve_bound
        } else {
            Bound::Balance
        };
        TransferTerms {
            giver,
            recipient,
            balance,
            held,
            room,
            reserved,
            limit: spendable.min(room),
            bound,
        }
    }
    /// The most `recipient` could hold while it executes, if every other faction gave
    /// it all its terms allow. A transfer may be repeated, so the givers add up; a
    /// faction that does not execute cannot give to another that does not (R 1.5.1),
    /// but can give to `recipient` directly, so nothing more can reach it.
    fn balance_after_transfers(&self, recipient: Faction) -> u8 {
        let given: u16 = Faction::ALL
            .into_iter()
            .filter(|&giver| giver != recipient)
            .map(|giver| u16::from(self.terms(giver, recipient).limit))
            .sum();
        (u16::from(self.resources[recipient.index()]) + given).min(u16::from(RESOURCE_CAP)) as u8
    }
    /// Why an amount beyond its limit is refused, in the terms' own words: the executor's Resource
    /// transfer or request the modal offers, or the pending request's authorization.
    fn transfer_refusal(&self, action: &str) -> Option<String> {
        let executor = self.executing()?;
        let terms = self.transfer_terms();
        let parts: Vec<_> = action.split(':').collect();
        let (direction, amount) = match parts[..] {
            ["authorize", n] if matches!(self.transfer, Some(Transfer::Authorizing { .. })) => {
                (terms.first()?, n)
            }
            [verb @ ("give" | "ask"), other, n] => {
                let other = *Faction::ALL.get(other.parse::<usize>().ok()?)?;
                let (giver, recipient) = if verb == "give" {
                    (executor, other)
                } else {
                    (other, executor)
                };
                (
                    terms
                        .iter()
                        .find(|t| t.giver == giver && t.recipient == recipient)?,
                    n,
                )
            }
            _ => return None,
        };
        direction.refusal(amount.parse().ok()?)
    }
    fn execute_shaded_event(&mut self) {
        let executor = self
            .event_executor
            .expect("shaded card 17 Event has an executor");
        let mut flips = Vec::new();
        for space in &mut self.spaces {
            let turned = Pick::all(space, (Faction::M26, Kind::Guerrilla, State::Underground));
            let count = turned.count;
            if count == 0 {
                continue;
            }
            (space.turn(&turned, State::Active)).expect("every 26July Guerrilla there turns");
            flips.push(Flip {
                space: space.id.clone(),
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                from: State::Underground,
                to: State::Active,
                count,
            });
        }
        self.sequence
            .record(executor, CardActionKind::Event(Some(EventText::Shaded)));
        self.event = Some(EventStep::Shaded { flips });
    }
}

#[cfg(test)]
mod bound_tests {
    use super::{Bound, Operation, SpecialActivity};

    /// The seat observation keeps naming a transfer's bound by variant alone, whatever
    /// the scope a payment reserve carries (#563 review), and names each Syndicate
    /// Special Activity + Operation pair (#798).
    #[test]
    fn a_bound_serializes_as_its_bare_name() {
        let names: Vec<_> = [
            Bound::AssaultPayment { limited: true },
            Bound::ConstructPayment { limited: false },
            Bound::RallyPayment { limited: true },
            Bound::TerrorPayment,
            Bound::Balance,
            Bound::SpecialActivity {
                activity: SpecialActivity::Profit,
                operation: Operation::March,
            },
            Bound::SpecialActivity {
                activity: SpecialActivity::Muscle,
                operation: Operation::March,
            },
            Bound::SpecialActivity {
                activity: SpecialActivity::Bribe,
                operation: Operation::March,
            },
            Bound::SpecialActivity {
                activity: SpecialActivity::Bribe,
                operation: Operation::Terror,
            },
        ]
        .map(|bound| serde_json::to_value(bound).unwrap())
        .into();
        assert_eq!(
            names,
            [
                "AssaultPayment",
                "ConstructPayment",
                "RallyPayment",
                "TerrorPayment",
                "Balance",
                "ProfitMarch",
                "MuscleMarch",
                "BribeMarch",
                "BribeTerror",
            ]
        );
    }
}

#[cfg(test)]
mod pass_tests {
    use super::{Faction, Game, RESOURCE_CAP, SequenceBox};
    use crate::reports::Reports;

    /// #510, defect 2: Government's and Syndicate's Passes on card 18 state the cap
    /// first in their rule notes and in their preview notes, as every Pass does, then
    /// their income (R 1.8, 2.3.3).
    #[test]
    fn card_18_passes_state_the_resource_cap() {
        let mut game = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
        ] {
            game.apply(action).unwrap();
        }
        for (faction, action, income) in [
            (Faction::Government, "government:pass", "3 Resources"),
            (Faction::Syndicate, "syndicate:pass", "1 Resource"),
        ] {
            game.resources[faction.index()] = RESOURCE_CAP;
            let view = game.observe();
            let pass = view.choices.iter().find(|c| c.action() == action).unwrap();
            let cap = format!(
                "{} is already at the 49-Resource cap, so its balance stays at 49 (R 1.8).",
                faction.name()
            );
            assert_eq!(pass.rule_notes.len(), 2, "{action}: {:?}", pass.rule_notes);
            assert_eq!(pass.rule_notes[0], cap);
            assert!(
                pass.rule_notes[1].starts_with(&format!("Pass gains {income}, up to 49")),
                "{action}: {:?}",
                pass.rule_notes
            );
            let notes = &pass.preview.as_ref().unwrap().notes;
            assert!(notes.iter().any(|n| n.text == cap), "{action}: {notes:?}");
            game.apply(action).unwrap();
        }
    }

    #[test]
    fn opening_and_manifesto_pass_offers_show_zero_gain_at_the_resource_cap() {
        let opening = Game::opening_with_seed(2);
        let mut manifesto = crate::terror_chosen(opening.clone());
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:pass",
            "advance-card",
        ] {
            manifesto.apply(action).unwrap();
        }

        // The prepared match cannot earn 49 Resources at either of these offers.
        for mut game in [opening, manifesto] {
            game.resources[Faction::M26.index()] = 49;
            let view = game.observe();
            let pass = view.choices.iter().find(|c| c.action() == "pass").unwrap();
            assert!(pass.supported, "card {}", view.current_card);
            assert_eq!(pass.label, "Pass · +0 Resources (49 → 49)");
        }
    }

    #[test]
    fn government_pass_applies_income_only_up_to_the_resource_cap() {
        let mut opening = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
        ] {
            opening.apply(action).unwrap();
        }

        // R 2.3.3 grants 3 and R 1.8 caps balances at 49. The prepared match
        // cannot accumulate these high balances, so set them only for this rule test.
        for (from, to) in [(1, 4), (46, 49), (47, 49), (48, 49), (49, 49)] {
            let mut game = opening.clone();
            let government = Faction::Government.index();
            game.resources[government] = from;
            let before = game.observe();
            let pass = before
                .choices
                .iter()
                .find(|choice| choice.action() == "government:pass")
                .unwrap();
            let projected = pass.preview.as_ref().unwrap();
            assert_eq!(projected.records, Some(SequenceBox::Pass));
            if from == to {
                assert!(projected.resources.is_empty());
            } else {
                assert_eq!(projected.resources.len(), 1);
                assert_eq!(
                    (projected.resources[0].from, projected.resources[0].to),
                    (from, to)
                );
            }
            assert!(pass.label.contains(&format!("+{}", to - from)));
            assert_eq!(game.resources[government], from);
            game.apply("government:pass").unwrap();
            let after = game.observe();
            assert_eq!(after.resources[government], to);
            let recorded = &after.recorded_resources[0];
            assert_eq!((recorded.from, recorded.to), (from, to));
            assert_eq!(after.owner, Faction::Syndicate);
            assert!(game.apply("government:pass").is_err());
            assert_eq!(game.observe(), after);
        }
    }

    #[test]
    fn syndicate_pass_records_the_action_even_at_the_resource_cap() {
        let mut handoff = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
        ] {
            handoff.apply(action).unwrap();
        }

        // The prepared position cannot reach either balance through its offered choices.
        // R 1.8 limits the R 2.3.3 gain to 49, but the Pass always finishes the card.
        for (from, income) in [(48, 1), (49, 0)] {
            let mut game = handoff.clone();
            let syndicate = Faction::Syndicate.index();
            game.resources[syndicate] = from;
            let before = game.observe();
            let mut reports = Reports::new(&before);
            let pass = before
                .choices
                .iter()
                .find(|c| c.action() == "syndicate:pass")
                .unwrap();
            let preview = pass.preview.as_ref().unwrap();
            assert_eq!(preview.resources.len(), income);
            game.submit(Faction::Syndicate, before.revision, &pass.id)
                .unwrap();

            let after = game.observe();
            assert_eq!(after.resources[syndicate], 49);
            assert_eq!(after.eligible, [true; 4]);
            assert!(after.card_complete());
            reports.record(&after);
            let reports = reports.all();
            assert_eq!(reports.len(), 1);
            assert!(reports[0].complete);
            assert_eq!(reports[0].recorded, Some("Pass"));
            assert!(
                reports[0]
                    .summary
                    .as_deref()
                    .unwrap()
                    .contains(&format!("{income} Resource"))
            );
        }
    }

    #[test]
    fn card_17_passes_apply_income_only_up_to_the_49_resource_cap() {
        // R 2.3.3 credits +3 for Government and +1 for others, capped at 49 (R 1.8).
        // The prepared card 17 opening cannot earn 49 Resources, so set high balances
        // in memory to verify the cap boundary for every card 17 passer.
        for (from, to) in [(48, 49), (49, 49)] {
            let mut game = Game::opening_with_seed(5);
            game.resources[Faction::M26.index()] = from;
            let pass = game
                .observe()
                .choices
                .into_iter()
                .find(|c| c.action() == "pass")
                .unwrap();
            assert_eq!(
                pass.preview.as_ref().unwrap().resources.len(),
                usize::from(from < to)
            );
            game.apply("pass").unwrap();
            assert_eq!(game.resources[Faction::M26.index()], to);
            assert_eq!(game.observe().recorded_resources[0].to, to);
        }
        let mut after_m26 = Game::opening_with_seed(5);
        after_m26.apply("pass").unwrap();
        for (from, to) in [(48, 49), (49, 49)] {
            let mut game = after_m26.clone();
            game.resources[Faction::Directorio.index()] = from;
            let pass = game
                .observe()
                .choices
                .into_iter()
                .find(|c| c.action() == "directorio:pass")
                .unwrap();
            assert_eq!(
                pass.preview.as_ref().unwrap().resources.len(),
                usize::from(from < to)
            );
            game.apply("directorio:pass").unwrap();
            assert_eq!(game.resources[Faction::Directorio.index()], to);
        }
        let mut after_dr = after_m26.clone();
        after_dr.apply("directorio:pass").unwrap();
        for (from, to) in [(45, 48), (46, 49), (47, 49), (48, 49), (49, 49)] {
            let mut game = after_dr.clone();
            game.resources[Faction::Government.index()] = from;
            let pass = game
                .observe()
                .choices
                .into_iter()
                .find(|c| c.action() == "government:pass")
                .unwrap();
            assert_eq!(
                pass.preview.as_ref().unwrap().resources.len(),
                usize::from(from < to)
            );
            game.apply("government:pass").unwrap();
            assert_eq!(game.resources[Faction::Government.index()], to);
        }
        let mut after_gov = after_dr;
        after_gov.apply("government:pass").unwrap();
        for (from, to) in [(48, 49), (49, 49)] {
            let mut game = after_gov.clone();
            game.resources[Faction::Syndicate.index()] = from;
            let pass = game
                .observe()
                .choices
                .into_iter()
                .find(|c| c.action() == "syndicate:pass")
                .unwrap();
            assert_eq!(
                pass.preview.as_ref().unwrap().resources.len(),
                usize::from(from < to)
            );
            game.apply("syndicate:pass").unwrap();
            assert_eq!(game.resources[Faction::Syndicate.index()], to);
            assert!(game.observe().card_complete());
        }
    }

    /// Plays `actions` from the opening dealt with `seed`, each by the choice's owner.
    fn play(seed: u64, actions: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(seed);
        for action in actions {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            let owner = view
                .choices
                .iter()
                .find(|choice| choice.id == id)
                .unwrap_or_else(|| panic!("{id} is not offered"))
                .owner;
            game.submit(owner, view.revision, &id).unwrap();
        }
        game
    }

    /// #545: the paid Rally, Assault and Construct still held when card 17 settles are
    /// cleared by the advance to Pact of Caracas, so none reaches card 18 (R 2.3.8: the
    /// next card starts a new Sequence of Play). Its finished Operations stay until then.
    #[test]
    fn the_advance_to_pact_clears_card_17_working_state() {
        let advance = |game: &mut Game| {
            assert!(game.observe().card_complete());
            let view = game.observe();
            let [choice] = view.choices.as_slice() else {
                panic!("{:?}", view.choices);
            };
            game.submit(choice.owner, view.revision, &choice.id)
                .unwrap();
            assert_eq!(game.current_card, 18);
        };
        // 26July's paid Rally, then Directorio's Limited Attack in Camagüey Province.
        let mut game = play(
            19,
            &[
                "rally",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "paid-rally:camaguey-province:place:1",
                "paid-rally:finish",
                "directorio:attack",
                "attack:camaguey-province",
                "attack:roll",
                "attack:remove:26july:underground",
                "attack:finish",
            ],
        );
        // 26July's Rally and Directorio's Attack stay on the record until the card turns.
        assert_eq!(game.operations.finished().count(), 2);
        assert!(game.operations.current().is_none());
        advance(&mut game);
        assert_eq!(game.operations.finished().count(), 0);
        // Government's Havana Assault, then Syndicate's Limited Construct there.
        let mut game = play(
            5,
            &[
                "pass",
                "directorio:pass",
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
                "syndicate:limited-operation",
                "construct:havana:open",
                "end-construct",
            ],
        );
        assert_eq!(game.operations.finished().count(), 2);
        assert!(game.operations.current().is_none());
        advance(&mut game);
        assert_eq!(game.operations.finished().count(), 0);
        assert!(game.transfer.is_none() && game.removal.is_none());
    }
}
#[cfg(test)]
mod casino_face_tests {
    use super::*;

    #[test]
    fn invalid_casino_flips_leave_the_space_intact() {
        let before = Game::opening().space_named("havana").clone();
        let mut space = before.clone();
        assert_eq!(space.open_casinos(1), Err(CasinoFlipError::MissingSource));
        assert_eq!(space, before);
        for count in [0, 2] {
            assert_eq!(
                space.close_casinos(count),
                Err(CasinoFlipError::InvalidQuantity)
            );
            assert_eq!(space, before);
        }
    }

    #[test]
    fn casino_flips_merge_in_place_and_keep_other_groups_in_order() {
        let mut space = Game::opening().space_named("havana").clone();
        let [troops, police, guerrillas, open] = space.pieces.clone().try_into().unwrap();
        let closed = Group {
            state: State::Closed,
            ..open.clone()
        };
        let two_closed = Group {
            count: 2,
            ..closed.clone()
        };
        let two_open = Group {
            count: 2,
            ..open.clone()
        };

        space.pieces = vec![
            troops.clone(),
            open.clone(),
            police.clone(),
            closed.clone(),
            guerrillas.clone(),
        ];

        space.close_casinos(1).unwrap();
        assert_eq!(
            space.pieces,
            [
                troops.clone(),
                police.clone(),
                two_closed.clone(),
                guerrillas.clone()
            ]
        );
        space.open_casinos(1).unwrap();
        assert_eq!(
            space.pieces,
            [
                troops.clone(),
                police.clone(),
                closed,
                guerrillas.clone(),
                open
            ]
        );
        space.open_casinos(1).unwrap();
        assert_eq!(
            space.pieces,
            [troops.clone(), police.clone(), guerrillas.clone(), two_open]
        );
        space.close_casinos(2).unwrap();
        assert_eq!(space.pieces, [troops, police, guerrillas, two_closed]);
    }
}

#[cfg(test)]
mod space_reason_tests {
    use super::{Faction, Game, KIDNAP_REMEDY, TRANSFER_REMEDY, remedy_line};

    fn choose(game: &mut Game, action: &str) {
        let view = game.observe();
        game.submit(
            view.owner,
            view.revision,
            &format!("{}:{action}", view.revision),
        )
        .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    fn reason(game: &Game, space: &str) -> Option<String> {
        game.observe()
            .space_reasons
            .into_iter()
            .find(|r| r.space == space)
            .map(|r| r.reason)
    }

    /// #170: a blocked space's line names what would open it, from the remedies the
    /// authority gives its choice.
    #[test]
    fn a_blocked_space_s_line_names_its_remedies() {
        let line = |remedies: &[&str]| {
            remedy_line(&remedies.iter().map(|r| r.to_string()).collect::<Vec<_>>())
        };
        assert_eq!(line(&[TRANSFER_REMEDY]), "A Resource transfer opens it");
        assert_eq!(line(&[KIDNAP_REMEDY]), "Kidnap here first opens it");
        assert_eq!(
            line(&[KIDNAP_REMEDY, TRANSFER_REMEDY]),
            "Kidnap or a transfer opens it"
        );
    }

    /// #170: a Terror refused with no remedy while an Underground Guerrilla is there.
    /// No faction can give a Resource, so nothing in this task pays for it (R 3.3.4);
    /// once Kidnap owes Santiago's Terror, 26July's last Resource is kept for it
    /// (accepted commitment policy).
    #[test]
    fn a_terror_nothing_can_pay_for_says_why() {
        let mut game = Game::opening_with_seed(2);
        choose(&mut game, "terror");
        game.resources = [0; 4];
        // Kidnap takes nothing from Government at 0, so it is not offered either.
        assert_eq!(
            reason(&game, "santiago").as_deref(),
            Some("26July cannot pay 1 Resource")
        );
        assert_eq!(
            reason(&game, "oriente").as_deref(),
            Some("26July cannot pay 1 Resource")
        );

        let mut owed = Game::opening_with_seed(2);
        choose(&mut owed, "terror");
        choose(&mut owed, "kidnap");
        choose(&mut owed, "kidnap:roll");
        owed.resources = [0; 4];
        owed.resources[Faction::M26.index()] = 1;
        assert_eq!(
            reason(&owed, "santiago").as_deref(),
            Some("Terror is owed here")
        );
        assert_eq!(
            reason(&owed, "oriente").as_deref(),
            Some("1 Resource is kept for Santiago de Cuba")
        );
    }

    /// An Assault space whose plans would remove or close a piece, with none supported
    /// and no remedy, is unpayable (#180): veiled, but choosable to read why, last in the
    /// Tab order, and its line keeps the authority's reason. A space whose only plan
    /// removes nothing stays no effect though Government cannot pay for it (R 3.2.4,
    /// 6.3.1).
    #[test]
    fn an_assault_space_nobody_can_fund_is_unpayable_and_keeps_its_reason() {
        use crate::targets::{SpaceState, focus_order, space_targets};
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
        ] {
            choose(&mut game, action);
        }
        // Government has 1 Resource and a space costs 2 at a Firm US Alliance; no other
        // faction has a Resource to give, so no transfer can open a space.
        game.resources = [0; 4];
        game.resources[Faction::Government.index()] = 1;
        let view = game.observe();
        let targets = space_targets(&view).expect("an open Assault targets the map");
        let state = |space: &str| targets.iter().find(|t| t.space == space).unwrap().state;
        // Havana's open Casino would close and Santiago's 2 Active Guerrillas would
        // return, but nothing can pay for either.
        for space in ["havana", "santiago"] {
            let effective: Vec<_> = view
                .choices
                .iter()
                .filter(|c| c.space() == Some(space) && c.site.as_ref().unwrap().effect)
                .collect();
            assert!(!effective.is_empty(), "{space}");
            assert!(
                effective
                    .iter()
                    .all(|c| !c.supported && c.remedies.is_empty()),
                "{space}"
            );
            assert_eq!(state(space), SpaceState::Unpayable, "{space}");
            assert!(state(space).choosable(), "{space}");
            assert_eq!(state(space).drawn(), SpaceState::NotInvolved, "{space}");
            // Opening it pays for nothing: every plan there is refused.
            for plan in &effective {
                let before = game.clone();
                assert!(game.submit(view.owner, view.revision, &plan.id).is_err());
                assert_eq!(game, before, "{}", plan.id);
            }
            assert_eq!(
                reason(&game, space).as_deref(),
                Some("Government cannot pay 2 Resources"),
                "{space}"
            );
        }
        // The other 11 spaces' only plan removes nothing: still no effect.
        for target in targets
            .iter()
            .filter(|t| !["havana", "santiago"].contains(&t.space.as_str()))
        {
            assert_eq!(target.state, SpaceState::NoEffect, "{}", target.space);
        }
        assert_eq!(
            reason(&game, "matanzas").as_deref(),
            Some("No enemy pieces (R 3.2.4)")
        );
        let order = focus_order(&targets);
        // Tab reaches the 11 no-effect spaces, then the two nothing can pay for (#180).
        assert_eq!(order.len(), 13);
        assert_eq!(order[11..], ["havana", "santiago"]);
    }

    /// #180: a Terror refused for its cost alone leaves its space unpayable, whether
    /// 26July has nothing or keeps its last Resource for the owed Terror; a Terror with
    /// no Underground Guerrilla, and a resolved one, leave theirs not involved.
    #[test]
    fn a_terror_only_its_cost_stops_leaves_its_space_unpayable() {
        use crate::targets::{SpaceState, focus_order, space_targets};
        let state = |game: &Game, space: &str| {
            space_targets(&game.observe())
                .unwrap()
                .into_iter()
                .find(|t| t.space == space)
                .unwrap()
                .state
        };
        let mut game = Game::opening_with_seed(2);
        choose(&mut game, "terror");
        game.resources = [0; 4];
        assert_eq!(state(&game, "santiago"), SpaceState::Unpayable);
        assert_eq!(state(&game, "oriente"), SpaceState::Unpayable);
        let targets = space_targets(&game.observe()).unwrap();
        assert_eq!(focus_order(&targets), ["santiago", "oriente"]);
        // A giver with a Resource makes the transfer a remedy again.
        game.resources[Faction::Syndicate.index()] = 1;
        assert_eq!(state(&game, "oriente"), SpaceState::Blocked);

        let mut owed = Game::opening_with_seed(2);
        for action in ["terror", "kidnap", "kidnap:roll"] {
            choose(&mut owed, action);
        }
        owed.resources = [0; 4];
        owed.resources[Faction::M26.index()] = 1;
        assert_eq!(state(&owed, "santiago"), SpaceState::Selectable);
        assert_eq!(state(&owed, "oriente"), SpaceState::Unpayable);

        let mut gone = Game::opening_with_seed(2);
        // A removal waits for the Resource Terror's first space needs (#563).
        for action in [
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "remove",
            "remove:oriente:underground:1",
            "done-removal",
        ] {
            choose(&mut gone, action);
        }
        gone.resources = [0; 4];
        assert_eq!(state(&gone, "oriente"), SpaceState::NotInvolved);
    }

    /// The same state reached by legal decisions alone (spec #166's review, D1).
    /// After Kidnap, Santiago's Terror and the shaded Event, the four factions hold
    /// 25 Resources: 26 at setup, less the Terror's 1 (R 3.3.4). Government, executing
    /// the Assault, asks each other faction for its whole balance and each gives it
    /// (R 1.5.1): Government holds 25, the others 0. Twelve spaces paid at 2 each
    /// (R 6.3.1) leave 1. Havana is left unpaid, its open Casino still a target, and
    /// nothing can pay for it: no faction has a Resource to give.
    #[test]
    fn legal_play_reaches_an_assault_space_nobody_can_fund() {
        use crate::targets::{SpaceState, focus_order, space_targets};
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
        ] {
            choose(&mut game, action);
        }
        assert_eq!(game.observe().resources, [1, 4, 5, 15]);
        for (giver, amount) in [(1, 4), (2, 5), (3, 15)] {
            choose(&mut game, "transfer");
            choose(&mut game, &format!("ask:{giver}:{amount}"));
            choose(&mut game, &format!("authorize:{amount}"));
        }
        assert_eq!(game.observe().resources, [25, 0, 0, 0]);
        let unpaid: Vec<String> = game
            .observe()
            .spaces
            .iter()
            .map(|space| space.id.clone())
            .filter(|id| id != "havana")
            .collect();
        for space in &unpaid {
            choose(&mut game, &format!("assault:{space}:none"));
        }
        let view = game.observe();
        assert_eq!(view.resources, [1, 0, 0, 0]);
        assert_eq!(view.assault_paid.len(), 12);
        let targets = space_targets(&view).expect("the Assault is still open");
        let havana = targets.iter().find(|t| t.space == "havana").unwrap();
        // Havana's plans would close the Casino, but none is supported and none names
        // a remedy.
        let plans: Vec<_> = view
            .choices
            .iter()
            .filter(|c| c.space() == Some("havana"))
            .collect();
        assert!(plans.iter().any(|c| c.site.as_ref().unwrap().effect));
        assert!(plans.iter().all(|c| !c.supported && c.remedies.is_empty()));
        assert_eq!(havana.state, SpaceState::Unpayable);
        assert_eq!(focus_order(&targets), ["havana"]);
        assert_eq!(
            reason(&game, "havana").as_deref(),
            Some("Government cannot pay 2 Resources")
        );
    }

    /// The Assault opened after Kidnap and these Terrors, with each giver's `asked`
    /// Resources given to Government and every space but `unpaid` paid.
    fn reach(terrors: &[&str], asked: [(usize, u8); 3], unpaid: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(2);
        for action in ["terror", "kidnap", "kidnap:roll"] {
            choose(&mut game, action);
        }
        for terror in terrors {
            choose(&mut game, terror);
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
        for (giver, amount) in asked {
            choose(&mut game, "transfer");
            choose(&mut game, &format!("ask:{giver}:{amount}"));
            choose(&mut game, &format!("authorize:{amount}"));
        }
        for space in game.observe().spaces {
            if !unpaid.contains(&space.id.as_str()) {
                choose(&mut game, &format!("assault:{}:none", space.id));
            }
        }
        game
    }

    /// Q1 (spec #166's review): a Resource transfer is the remedy exactly when the
    /// transfers open to Government can raise it to the space's cost, 2 at a Firm US
    /// Alliance (R 6.3.1). While Government executes, each other faction may give it
    /// any part of its balance, as often as they agree (R 1.5.1), so what several of
    /// them hold adds up. Every position here is reached by decisions alone, and leaves
    /// Havana, whose open Casino a plan would close, unpaid. Resources leave the game
    /// only by Terror (1 each) and Assault (2 a space): 26 at setup, less one Terror
    /// and 12 spaces is 1; less two Terrors and 11 spaces is 2.
    #[test]
    fn a_resource_transfer_is_the_remedy_exactly_when_the_givers_can_reach_the_cost() {
        use crate::targets::{SpaceState, focus_order, space_targets};
        // Havana's state, the spaces Tab reaches and Havana's reason.
        let shown = |game: &Game| {
            let view = game.observe();
            let targets = space_targets(&view).expect("the Assault is open");
            let state = targets.iter().find(|t| t.space == "havana").unwrap().state;
            let stops: Vec<String> = focus_order(&targets)
                .into_iter()
                .map(str::to_owned)
                .collect();
            (state, stops, reason(game, "havana"))
        };
        let remedies = |game: &Game| -> Vec<Vec<String>> {
            game.observe()
                .choices
                .into_iter()
                .filter(|c| c.space() == Some("havana"))
                .map(|c| c.remedies)
                .collect()
        };
        let one = &["terror:santiago:opposition"][..];
        let two = &["terror:santiago:opposition", "terror:oriente:opposition"][..];

        // One short of the cost: Government 0, Syndicate 1. No transfer can make 2.
        let short = reach(one, [(1, 4), (2, 5), (3, 14)], &["havana"]);
        assert_eq!(short.observe().resources, [0, 0, 0, 1]);
        assert!(remedies(&short).iter().all(Vec::is_empty));
        assert_eq!(
            shown(&short),
            (
                SpaceState::Unpayable,
                vec!["havana".to_owned()],
                Some("Government cannot pay 2 Resources".into())
            )
        );

        // Exactly the cost, held by two givers, or by Government and one giver.
        let blocked = (
            SpaceState::Blocked,
            vec!["havana".to_owned(), "ec-oriente-sierra".to_owned()],
            Some("A Resource transfer opens it".to_owned()),
        );
        let unpaid = &["havana", "ec-oriente-sierra"][..];
        let mut givers = reach(two, [(1, 3), (2, 4), (3, 14)], unpaid);
        assert_eq!(givers.observe().resources, [0, 0, 1, 1]);
        let mut shared = reach(two, [(1, 3), (2, 5), (3, 14)], unpaid);
        assert_eq!(shared.observe().resources, [1, 0, 0, 1]);
        for game in [&givers, &shared] {
            assert!(
                remedies(game)
                    .iter()
                    .all(|r| *r == [TRANSFER_REMEDY.to_owned()])
            );
            assert_eq!(shown(game), blocked);
        }

        // The remedy is real: the transfers it names open Havana. One of the two givers'
        // is not yet enough, and the other is still the remedy.
        let give = |game: &mut Game, giver: usize| {
            choose(game, "transfer");
            choose(game, &format!("ask:{giver}:1"));
            choose(game, "authorize:1");
        };
        give(&mut givers, 2);
        assert_eq!(givers.observe().resources, [1, 0, 0, 1]);
        assert_eq!(shown(&givers), blocked);
        for game in [&mut givers, &mut shared] {
            give(game, 3);
            assert_eq!(game.observe().resources, [2, 0, 0, 0]);
            let (state, stops, reason) = shown(game);
            assert_eq!(state, SpaceState::Selectable);
            assert_eq!(reason.as_deref(), Some("Can close 1 Casino"));
            assert_eq!(stops, ["havana", "ec-oriente-sierra"]);
            choose(game, "assault:havana:syndicate");
            assert_eq!(game.observe().resources, [0; 4]);
        }
    }

    /// V1 (spec #166's review): a payment's preview points to a Resource transfer for
    /// another space only when transfers could then raise Government to its cost
    /// (R 6.3.1, 1.5.1). Positions as above, with one more space still to pay.
    #[test]
    fn a_payment_s_preview_names_a_transfer_only_when_one_could_fund_another_space() {
        let notes = |game: &Game, action: &str| {
            let view = game.observe();
            let choice = view.choices.iter().find(|c| c.action() == action).unwrap();
            choice.preview.clone().unwrap().notes
        };
        let pay = "assault:matanzas:none";
        let one = &["terror:santiago:opposition"][..];
        let two = &["terror:santiago:opposition", "terror:oriente:opposition"][..];

        // Exactly the cost afterwards: Government 2 - 2 = 0, Directorio 1, Syndicate 1.
        let unpaid = &["havana", "matanzas", "ec-oriente-sierra"][..];
        let exact = reach(two, [(1, 3), (2, 4), (3, 14)], unpaid);
        assert_eq!(exact.observe().resources, [2, 0, 1, 1]);
        assert_eq!(
            notes(&exact, pay),
            [
                "Government would have 0 Resources: another space would need a Resource transfer first (R 6.3.1)."
            ]
        );

        // One short, in another's hands: Government 2 - 2 = 0, Syndicate 1.
        let unpaid = &["havana", "matanzas"][..];
        let short = reach(one, [(1, 4), (2, 5), (3, 14)], unpaid);
        assert_eq!(short.observe().resources, [2, 0, 0, 1]);
        assert_eq!(
            notes(&short, pay),
            ["Government would have 0 Resources: it could not pay for another space (R 6.3.1)."]
        );
        // One short, in Government's own: 3 - 2 = 1, and no other faction has any.
        let alone = reach(one, [(1, 4), (2, 5), (3, 15)], unpaid);
        assert_eq!(alone.observe().resources, [3, 0, 0, 0]);
        assert_eq!(
            notes(&alone, pay),
            ["Government would have 1 Resource: it could not pay for another space (R 6.3.1)."]
        );

        // Government could still pay, 5 - 2 = 3: no note.
        let more = &["havana", "matanzas", "ec-oriente-sierra"][..];
        let funded = reach(one, [(1, 4), (2, 5), (3, 15)], more);
        assert_eq!(funded.observe().resources, [5, 0, 0, 0]);
        assert!(notes(&funded, pay).is_empty());
    }
}

#[cfg(test)]
mod base_stacking_tests {
    use super::{Faction, Game, Group, Kind, State, Terrain};

    #[test]
    fn ordinary_base_capacity_follows_r_1_4_2_for_cities_provinces_and_economic_centers() {
        let mut game = Game::opening_with_seed(1);
        for group in &mut game.available {
            if group.kind == Kind::Base {
                group.count = 0;
            }
        }
        assert!(
            game.available
                .iter()
                .filter(|g| g.kind == Kind::Base)
                .all(|g| g.count == 0)
        );

        let mut city = game
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::City)
            .unwrap()
            .clone();
        let mut forest = game
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::Forest)
            .unwrap()
            .clone();
        let mut grassland = game
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::Grassland)
            .unwrap()
            .clone();
        let mut mountain = game
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::Mountain)
            .unwrap()
            .clone();
        let mut ec = game
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::EconomicCenter)
            .unwrap()
            .clone();

        for space in [&mut city, &mut forest, &mut grassland, &mut mountain] {
            space.pieces = vec![
                Group {
                    faction: Faction::Government,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                },
                Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Casino,
                    state: State::Open,
                    count: 1,
                },
                Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Casino,
                    state: State::Closed,
                    count: 1,
                },
            ];
            // 1 non-Casino Base + 2 Casinos (open & closed) leaves 1 ordinary Base slot,
            // even with 0 Bases in Available Forces.
            assert_eq!(space.ordinary_base_capacity(), 1, "{}", space.id);

            // Adding a second faction's non-Casino Base leaves 0 slots.
            space.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            });
            assert_eq!(space.ordinary_base_capacity(), 0, "{}", space.id);

            // A single group of quantity 2 also uses both slots.
            space.pieces = vec![Group {
                faction: Faction::Directorio,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 2,
            }];
            assert_eq!(space.ordinary_base_capacity(), 0, "{}", space.id);

            // No Bases (even with 2 Casinos) leaves 2 ordinary Base slots.
            space.pieces = vec![Group {
                faction: Faction::Syndicate,
                kind: Kind::Casino,
                state: State::Open,
                count: 2,
            }];
            assert_eq!(space.ordinary_base_capacity(), 2, "{}", space.id);
        }

        // An empty economic center has 0 ordinary Base slots (R 1.4.2).
        ec.pieces.clear();
        assert_eq!(ec.ordinary_base_capacity(), 0, "{}", ec.id);
    }
}

#[cfg(test)]
mod opinion_contribution_tests {
    use super::{
        Faction, Game, OpinionContribution, Terrain, opinion_contribution, total_opposition,
        total_support,
    };

    #[test]
    fn opinion_contribution_follows_r_1_6_3_across_levels_populations_and_opening_totals() {
        for (level, sm, s, om, o) in [
            (2, 2, 12, 0, 0),
            (1, 1, 6, 0, 0),
            (0, 0, 0, 0, 0),
            (-1, 0, 0, 1, 6),
            (-2, 0, 0, 2, 12),
        ] {
            assert_eq!(
                opinion_contribution(6, level),
                OpinionContribution {
                    support_multiplier: sm,
                    support: s,
                    opposition_multiplier: om,
                    opposition: o,
                },
                "pop 6 level {level}"
            );
        }

        for (level, sm, s, om, o) in [
            (2, 2, 2, 0, 0),
            (1, 1, 1, 0, 0),
            (0, 0, 0, 0, 0),
            (-1, 0, 0, 1, 1),
            (-2, 0, 0, 2, 2),
        ] {
            assert_eq!(
                opinion_contribution(1, level),
                OpinionContribution {
                    support_multiplier: sm,
                    support: s,
                    opposition_multiplier: om,
                    opposition: o,
                },
                "pop 1 level {level}"
            );
        }

        for level in -2..=2 {
            let zero = opinion_contribution(0, level);
            assert_eq!(
                (zero.support, zero.opposition),
                (0, 0),
                "pop 0 level {level}"
            );
        }

        // Clamped out-of-range levels never panic or exceed ×2.
        assert_eq!(
            opinion_contribution(6, i8::MIN),
            opinion_contribution(6, -2)
        );
        assert_eq!(opinion_contribution(6, i8::MAX), opinion_contribution(6, 2));

        let opening = Game::opening_with_seed(1);
        let havana = opening.space_named("havana");
        assert_eq!(havana.opinion_contribution().support, 12);
        assert_eq!(
            havana.opinion_contribution_at(1).support - havana.opinion_contribution().support,
            -6
        );
        assert_eq!(
            havana.opinion_contribution_at(0).support - havana.opinion_contribution().support,
            -12
        );

        let cam = opening.space_named("camaguey-city");
        let cam_before = cam.opinion_contribution();
        let cam_after = cam.opinion_contribution_at(-1);
        assert_eq!(cam_after.support - cam_before.support, -1);
        assert_eq!(cam_after.opposition - cam_before.opposition, 1);

        let ec = opening
            .spaces
            .iter()
            .find(|s| s.terrain == Terrain::EconomicCenter)
            .unwrap();
        let zero = OpinionContribution {
            support_multiplier: 0,
            support: 0,
            opposition_multiplier: 0,
            opposition: 0,
        };
        assert_eq!(ec.opinion_contribution(), zero);
        assert_eq!(ec.opinion_contribution_at(2), zero);

        // Opening map totals (R 1.6.3) stay distinct from 26July's standing (which adds its Base).
        assert_eq!(total_support(&opening.spaces), 16);
        assert_eq!(total_opposition(&opening.spaces), 6);
        let standings = opening.standings();
        assert_eq!(standings[Faction::Government.index()].score, 16);
        assert_eq!(standings[Faction::Government.index()].margin, -2);
        assert_eq!(standings[Faction::M26.index()].score, 7);
        assert_eq!(standings[Faction::M26.index()].margin, -8);
    }
}

/// #510 review D5 (middle path): the action lists a preview reads agree in one
/// direction. Every action `commits_itself` names, wherever the walk finds it offered
/// and supported, is previewed by `Game::preview`'s allowlist, lists nothing as left
/// unavailable (`lists_unavailable`), and states its own result (its notes, Resources,
/// pieces, Assault or the projected Sequence of Play). A family added to
/// `commits_itself` and not to the allowlist fails here. The converse is not checked
/// and does not hold: the allowlist also previews steps that list what they leave
/// unavailable, such as Terror's spaces and removals.
///
/// The walk must reach each faction's Pass, a paid Rally step, an Assault space,
/// Finish Construct and the Event.
#[cfg(test)]
mod action_lists_tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn every_self_committing_action_is_previewed_and_states_its_result() {
        const CAP: usize = 4_000;
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([Game::opening_with_seed(5)]);
        let mut checked = HashSet::new();
        while let Some(game) = queue.pop_front() {
            if seen.len() >= CAP {
                break;
            }
            let key = serde_json::to_string(&game).unwrap();
            if !seen.insert(key) {
                continue;
            }
            for choice in game.choices() {
                if !choice.supported {
                    continue;
                }
                let Some((_, action)) = choice.id.split_once(':') else {
                    continue;
                };
                let mut after = game.clone();
                if after.apply(action).is_err() {
                    continue;
                }
                if Game::commits_itself(&choice) {
                    let preview = game
                        .preview(&choice)
                        .unwrap_or_else(|| panic!("`{action}` commits itself but has no preview"));
                    assert!(
                        preview.unavailable.is_empty(),
                        "`{action}` lists what it leaves unavailable"
                    );
                    assert_ne!(
                        preview,
                        Preview::default(),
                        "`{action}` on card {} states no result",
                        game.current_card
                    );
                    checked.insert(action.to_owned());
                }
                queue.push_back(after);
            }
        }
        for faction in Faction::ALL {
            assert!(
                checked
                    .iter()
                    .any(|a| Faction::from_pass_action(a) == Some(faction)),
                "the walk reaches {}'s Pass: {checked:?}",
                faction.name()
            );
        }
        for family in ["paid-rally", "assault", "end-construct", "event"] {
            assert!(
                checked.iter().any(|a| a.split(':').next() == Some(family)),
                "the walk reaches `{family}`: {checked:?}"
            );
        }
    }
}
