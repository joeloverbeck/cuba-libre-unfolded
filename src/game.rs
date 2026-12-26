//! Cuba-owned rules from the accepted deacd635 tactical handoff (R 1.3–1.8, 2.3, 7).
use serde::{Deserialize, Serialize};
use unfolded_random::SeededRandom;

pub(crate) mod assault;
mod attack;
pub use attack::{Attack, AttackSite};
pub(crate) mod bribe;
pub use bribe::{BribeEffect, BribeView, BribedPieces};
mod cards;
pub(crate) mod cash;
pub(crate) mod cash_transfer;
pub use cash_transfer::CashTransfer;
pub(crate) use cash_transfer::transferred_cash;
mod construct;
mod counts;
mod directorio_terror;
#[cfg(all(test, feature = "tabletop"))]
pub(crate) use directorio_terror::tests::prepare_cash_and_casinos;
pub(crate) use directorio_terror::{Assassination, TerrorPhase};
pub(crate) mod fangio;
pub(crate) mod fangio_shaded;
mod infiltrate;
mod launder;
pub(crate) mod manifesto;
pub(crate) mod muscle;
pub use muscle::{CubesFrom, MuscleMove, MuscleView};
mod march;
mod subvert;
mod syndicate_activity;
pub use march::March;
use syndicate_activity::{NO_LIMITED_ACTIVITY, SyndicateActivity};
pub(crate) mod garrison;
pub(crate) mod paid_rally;
mod pass;
mod pile_facts;
mod played;
mod rally;
mod raul;
mod refusal;
mod results;
mod said;
mod sequence;
pub(crate) mod sweep;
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
pub use government_activity::{FinishedOperationView, OperationProgress};

/// Shared cross-operation action identifiers consumed by both `game` and `tabletop`
/// (#552 retrospective: keeps UI dispatch from drifting onto invented string literals).
pub(crate) mod actions {
    pub(crate) const BACK_TO_CHOICE: &str = "back-to-choice";
    pub(crate) const TRANSFER: &str = "transfer";
    pub(crate) const REMOVE: &str = "remove";
    /// Card 17's Event executor, while another faction makes the free Rally (#737).
    pub(crate) const EXECUTOR_TRANSFER: &str = "executor:transfer";
    pub(crate) const EXECUTOR_REMOVE: &str = "executor:remove";
    /// Closes the asker's own pending Transfer request, and nothing else, where Back is no
    /// longer offered (#757).
    pub(crate) const WITHDRAW: &str = "withdraw-request";

    /// Whether `action`, offered while a Transfer request waits, is the withdrawal that the
    /// authority gives the asker: the open Operation's Back, or [`WITHDRAW`]. End Terror also
    /// withdraws a request, as part of what ending does.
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
    pub(crate) const CASH_TRANSFER: &str = "cash-transfer";
}
pub use assault::AssaultResolution;
use cards::{
    CARD_20_ORDER, CARD_21_ORDER, FANGIO_SHADED, FANGIO_UNSHADED, THE_TWELVE_SHADED,
    THE_TWELVE_UNSHADED,
};
pub use cards::{
    CardFacts, CardWords, DECK_CARDS, EventKind, EventStatement, EventStatus, EventText,
    LastingEffect, PROPAGANDA_CARDS, Piles, Role, ShownCards, is_propaganda,
};
#[cfg(feature = "tabletop")]
pub(crate) use construct::DECLINE_LAUNDER as CONSTRUCT_DECLINE_LAUNDER;
pub(crate) use construct::construct_name;
pub use construct::{
    CONSTRUCT_COST, CashPlacement, CloseItem, CloseTag, CloseTarget, ConstructPlan,
    ConstructResolution, HolderRow, ProfitSide, ProfitView, Selection,
};
pub use construct::{CashDestination, ReturnedCash};
pub(crate) use construct::{VOLUNTARY_CASH_TRANSFER, returned_cash};
pub use fangio::{Fangio, FangioCity, FangioShift, FangioView};
pub use fangio_shaded::{FangioShaded, FangioShadedRow, FangioShadedView, ShadedEffect};
pub use garrison::{
    GarrisonActivation, GarrisonAssaultOutcome, GarrisonMove, GarrisonPhaseView, GarrisonPlanning,
    GarrisonView,
};
use manifesto::CARD_19_ORDER;
pub use manifesto::{AvailableForcesChange, Manifesto, ManifestoPlacement};
#[cfg(all(test, feature = "tabletop"))]
pub(crate) use paid_rally::CAMAGUEY_RALLY_ACTIONS;
#[cfg(feature = "tabletop")]
pub(crate) use paid_rally::{DECLINE_LAUNDER, LAUNDER_OTHER, LAUNDER_OWN};
pub use paid_rally::{PaidRally, PendingExchange, PendingHolderCash};
pub use pile_facts::{
    DeckFacts, DeckWords, NextPropaganda, PlayedCard, PlayedPile, PlayedWords, next_propaganda,
    next_propaganda_words,
};
pub use played::{Played, PlayedOn};
pub use rally::{Rally, RallyAction, RallyResolution};
pub use refusal::Refusal;
pub use results::{
    CARD_17_CONSTRUCT_BOX, CARD_17_RALLY_BOX, CARD_17_SYNDICATE_RALLY_BOX, CARD_20_CONSTRUCT_BOX,
    ResultItem, next_card_item,
};
pub use said::{Gist, Lead, Note, NoteKind, Said};
pub use sequence::{CardAction, CardActionKind, Operation, SpecialActivity, rally_recorded};
use sequence::{EventEligibility, Sequence};
pub use sweep::{SweepActivation, SweepMove, SweepPhaseView, SweepPlanning, SweepView};
pub use the_twelve::{TheTwelve, TwelveRemoval, TwelveTarget, TwelveView};
pub use titles::title;
pub use train::{
    CivicActionOutcome, CivicActionStep, PendingCubeCash, PendingTrainBase, TrainBaseOutcome,
    TrainPhaseView, TrainPlacing, TrainResolution, TrainView,
};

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
/// The US Alliance level in this build: the setup's Firm, which no Operation or Event
/// it implements shifts. Every COIN Operation's cost reads it (R 6.3.1).
const ALLIANCE: UsAlliance = UsAlliance::Firm;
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
/// A Cash marker's holder as players are told it: the space, the owner (the holder's
/// faction), the holding piece's kind and face, which of that group's holders it is
/// (from 1), and the Cash it holds (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldCash {
    pub space: String,
    pub owner: Faction,
    pub kind: Kind,
    pub state: State,
    pub holder: u8,
    pub cash: u8,
}
impl HeldCash {
    /// The holding piece's faction (the owner), kind and face.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.owner, self.kind, self.state)
    }
    /// Every held Cash on the map, in map order and each space's holder order.
    pub fn on(spaces: &[Space]) -> Vec<Self> {
        spaces
            .iter()
            .flat_map(|space| {
                space.cash.iter().enumerate().map(|(i, held)| Self {
                    space: space.id.clone(),
                    owner: held.faction,
                    kind: held.kind,
                    state: held.state,
                    holder: 1 + space.cash[..i]
                        .iter()
                        .filter(|other| other.piece() == held.piece())
                        .count() as u8,
                    cash: held.cash,
                })
            })
            .collect()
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
/// 26July's decision as 1st Eligible on Alberto Bayo or Raúl (R 2.3.2–2.3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionChoice {
    /// At the action choice, or while a separately tracked Operation is open.
    /// A paid Rally leaves the choice `Open`; it is
    /// read from `paid_rally` and the card's action record.
    Open,
    /// R 2.3.3: +1 Resource up to the cap, 26July stays Eligible, and the next
    /// Eligible faction in card order becomes 1st Eligible.
    Pass,
    /// Terror is chosen: 26July executes it until End Terror.
    Terror,
}
/// The Sequence of Play box a faction's cylinder occupies once its action is recorded
/// (R 2.3, record steps; R 2.3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SequenceBox {
    Pass,
    OperationOnly,
    OperationWithSpecialActivity,
    LimitedOperation,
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
        }
    }
    /// What a Finish records, as its text says: "Operation Only", "Limited Operation",
    /// or, for a 2nd Eligible Operation after the 1st Eligible's Event (card 20's
    /// Construct, card 17's Assault), "it in the Operation + Special Activity box
    /// (local policy)", since the rules name no box there and the Operation may have
    /// no Special Activity.
    pub fn record_words(self) -> String {
        match self {
            Self::OperationWithSpecialActivity => {
                "it in the Operation + Special Activity box (local policy)".into()
            }
            other => other.name().into(),
        }
    }
    /// The rule that records an action in this box.
    pub fn rule(self) -> &'static str {
        match self {
            Self::Pass => "R 2.3.3",
            Self::LimitedOperation => "R 2.3.4–5",
            Self::Event | Self::OperationOnly | Self::OperationWithSpecialActivity => "R 2.3.4",
        }
    }
    /// The 2nd Eligible faction's allowed responses after a 1st Eligible
    /// Operation Only (R 2.3.3–2.3.5), using `pass_option` for the Pass entry.
    /// Scoped to Operation Only rather than generalizing every Sequence of Play box.
    pub(crate) fn operation_only_second_eligible_options(
        self,
        pass_option: &str,
    ) -> Option<Vec<String>> {
        matches!(self, Self::OperationOnly)
            .then(|| vec![pass_option.into(), "Limited Operation".into()])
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
    /// The box 26July's cylinder occupies, once its action is recorded (none for a 2nd
    /// Eligible Event).
    pub m26_box: Option<SequenceBox>,
    /// The box Government's cylinder occupies, once its action is recorded (none for a
    /// 2nd Eligible Event).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub government_box: Option<SequenceBox>,
    /// The box Syndicate's cylinder occupies, once its action is recorded (none for a
    /// 2nd Eligible Event).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syndicate_box: Option<SequenceBox>,
    /// The box Directorio's cylinder occupies, once its action is recorded (none for a
    /// 2nd Eligible Event or for its paid Rally on card 19 or 21).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directorio_box: Option<SequenceBox>,
    /// Completed faction actions on the current card in chronological play order (R 2.3).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub card_actions: Vec<CardAction>,
    /// Whether 26July is Eligible for the next card, once its action is recorded:
    /// a Pass leaves it Eligible (R 2.3.3); an Operation makes it Ineligible when
    /// cylinders are adjusted after the card (R 2.3.7).
    pub m26_next_card: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_card: Option<[CardEndEligibility; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_restriction: Option<EligibilityRestriction>,
    /// Whether the 2nd Eligible's response began: on card 17 its Event or Directorio's
    /// Rally (#523), which ends the Kidnap handoff's presentation; on card 19 the
    /// Manifesto.
    #[serde(skip_serializing)]
    event_started: bool,
}
impl Eligibility {
    /// Syndicate's Construct on this card: a Limited Operation after a 1st Eligible
    /// Operation Only on card 18 or 22; otherwise an Operation, after Government's Pass
    /// or as 2nd Eligible on card 20 (R 2.3.4–5).
    pub(crate) fn construct_name(&self) -> &'static str {
        construct_name(self.construct_limited())
    }

    /// Whether Syndicate's Construct follows a 1st Eligible Operation as a Limited
    /// Operation of one space (R 2.3.4–5): after Government's or 26July's Operation Only
    /// (card 18's Assault, card 22's Rally), or on any card after another faction's
    /// first recorded Operation, with or without a Special Activity (card 17, #525),
    /// read from the card's action record.
    pub(crate) fn construct_limited(&self) -> bool {
        self.government_box == Some(SequenceBox::OperationOnly)
            || self.m26_box == Some(SequenceBox::OperationOnly)
            || self.follows_first_operation(Faction::Syndicate)
    }

    /// Whether `faction`'s Operation on this card follows another faction's 1st
    /// Eligible Operation, and so is a Limited Operation (R 2.3.4–5), read from the
    /// card's action record.
    pub(crate) fn follows_first_operation(&self, faction: Faction) -> bool {
        sequence::follows_first_operation(&self.card_actions, faction)
    }

    /// The activity 26July actually used to earn the second faction its Event offer.
    #[cfg(feature = "tabletop")]
    pub(crate) fn m26_special_activity(&self) -> Option<SpecialActivity> {
        self.card_actions
            .iter()
            .find(|a| a.faction == Faction::M26)
            .and_then(|a| a.kind.special_activity())
    }

    /// The card 17 Event offer after 26July's Operation with Special Activity.
    #[cfg(feature = "tabletop")]
    pub(crate) fn directorio_handoff(&self) -> bool {
        self.m26_box == Some(SequenceBox::OperationWithSpecialActivity)
            && !self.event_started
            && self.second == Some(Faction::Directorio)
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

    /// The 2nd Eligible handoff after the 1st Eligible faction records Operation
    /// Only (R 2.3.2–2.3.5). Callers must check whether that handoff is still due,
    /// because the recorded box stays on the track after the second faction starts
    /// or completes its response.
    pub(crate) fn operation_only_handoff(&self, pass_option: &str) -> Option<Next> {
        let options = self
            .recorded_box(self.first)?
            .operation_only_second_eligible_options(pass_option)?;
        Some(Next {
            faction: self.second?,
            role: "2nd Eligible".into(),
            options,
        })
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
    ExecutedOperation,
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
            Self::ExecutedOperation => "executed Terror",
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
/// What Terror does in each space it resolves after paying, worded once (R 3.3.4).
const TERROR_EFFECTS: &str = "flip 1 Underground Guerrilla there to Active, place a Terror marker and shift 1 level toward Active Opposition";
/// Why End Terror is refused while a rolled Kidnap still owes Santiago's Terror.
const SANTIAGO_OWED: &str = "Santiago Terror is owed: under the accepted commitment policy, its payment and Activation come before End Terror.";
/// The space where this task offers Kidnap (R 4.3.3): a City with Government
/// Resources at stake.
pub const KIDNAP_SPACE: &str = "santiago";
/// A faction's Resources never exceed 49 (R 1.8); excess is lost.
const RESOURCE_CAP: u8 = 49;
const GOVERNMENT_PASS_INCOME: u8 = 3;
/// What 26July pays for Terror in each City or Province it selects (R 3.3.4).
pub const TERROR_COST: u8 = 1;
/// The spaces 26July's opening Terror may target (R 3.3.4).
const TERROR_SPACES: [&str; 2] = ["santiago", "oriente"];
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
/// The rule a withdrawn Transfer request, and Back from a Rally that is not Limited, fall
/// under: a request binds no one, a transfer is not an effect, and those made stay (R 1.5.1;
/// local policy, #284, #757). A Limited Rally's Back, with or without a pending request,
/// cites `LIMITED_BACK_RULE`, as Limited Assault's and Limited Construct's do.
const WITHDRAW_RULE: &str = "R 1.5.1 · local policy";
/// The local policies that keep an ordinary Operation from being stranded: Back before
/// its first effect, and a removal that waits until the faction can pay for a space.
const ORDINARY_POLICY: &str = "local policy, #563";
/// The remedy of Santiago's Terror that a Kidnap roll would fund.
const KIDNAP_REMEDY: &str = "Kidnap here first";
/// The remedy of an End Terror refused before Terror has resolved a space (#563).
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
/// How a Syndicate row that this build has not built closes.
const INSPECTION_ONLY: (Refusal, &str) = (Refusal::NotBuilt, "This build offers inspection only.");
/// The choice that makes the next card current.
pub(crate) const ADVANCE_CARD: &str = "advance-card";
/// The prepared position's Resources, indexed like `Faction::ALL`.
const PREPARED_RESOURCES: [u8; 4] = [6, 0, 5, 15];
/// The random state of `Game::opening`.
const OPENING_SEED: u64 = 17;
/// Card 17's order: 26July, Directorio, Government, Syndicate (rules baseline).
pub const CARD_17_ORDER: [Faction; 4] = [
    Faction::M26,
    Faction::Directorio,
    Faction::Government,
    Faction::Syndicate,
];
/// Card 17's Event in progress. A completed Event carries the applied effect so its
/// result and printed eligibility restriction survive restart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EventOutcome {
    Shaded { flips: Vec<Flip> },
    Unshaded(Rally),
}

pub(crate) const MANIFESTO_EVENT: &str = "m26:event";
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
    pub(crate) m26_action_ended: bool,
    pub(crate) random: u64,
    pub(crate) draw_deck: Vec<u8>,
    current_card: u8,
    /// The current card's Sequence of Play: its opening Eligibility and completed
    /// faction actions in play order (R 2.3).
    sequence: Sequence,
    #[serde(deserialize_with = "Option::deserialize")]
    manifesto: Option<Manifesto>,
    #[serde(deserialize_with = "Option::deserialize")]
    paid_rally: Option<PaidRally>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) transfer: Option<Transfer>,
    /// The question Syndicate's Finish on card 17 puts to each other Cash owner (R 4.5.2).
    #[serde(deserialize_with = "Option::deserialize")]
    cash_ask: Option<cash_transfer::CashAsk>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) kidnap: Option<Kidnap>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) removal: Option<Removal>,
    pub(crate) action: ActionChoice,
    /// Set by the first real effect: 26July's Pass, a resolved Terror, a Kidnap roll or
    /// a removal. A Resource transfer is not one (R 1.5.1; #531). Going back to the
    /// action choice is local policy (#58) allowed only before it.
    pub(crate) effect: bool,
    /// Kidnap opened and not yet rolled or cancelled (#63). Opening consumes no
    /// randomness; only the roll does.
    pub(crate) kidnap_open: bool,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) event: Option<EventProgress>,
    /// The faction that opened card 17's Event (R 5.1, 5.2).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) event_executor: Option<Faction>,
    /// The opening Attack from its funding decision through the committed resolution.
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) attack: Option<Attack>,
    /// March's pending selections and planned groups, saved before the moves commit.
    #[serde(deserialize_with = "Option::deserialize")]
    march: Option<March>,
    #[serde(deserialize_with = "Option::deserialize")]
    infiltrate: Option<infiltrate::Infiltrate>,
    /// Directorio's Subvert in its open Rally or March: selecting, or used (R 4.4.1).
    #[serde(deserialize_with = "Option::deserialize")]
    subvert: Option<subvert::Subvert>,
    #[serde(deserialize_with = "Option::deserialize")]
    directorio_terror: Option<directorio_terror::DirectorioTerror>,
    #[serde(deserialize_with = "Option::deserialize")]
    train: Option<train::Train>,
    #[serde(deserialize_with = "Option::deserialize")]
    garrison: Option<garrison::Garrison>,
    #[serde(deserialize_with = "Option::deserialize")]
    sweep: Option<sweep::Sweep>,
    #[serde(deserialize_with = "Option::deserialize")]
    assault: Option<assault::Assault>,
    /// Government's Transport in its open Train, Garrison, Sweep or Assault (R 4.2.1).
    #[serde(deserialize_with = "Option::deserialize")]
    transport: Option<transport::Transport>,
    /// Government's Air Strike in its open Garrison, Sweep or Assault (R 4.2.2).
    #[serde(deserialize_with = "Option::deserialize")]
    air_strike: Option<air_strike::AirStrike>,
    /// Government's Reprisal in its open Garrison, Sweep or Assault (R 4.2.3).
    #[serde(deserialize_with = "Option::deserialize")]
    reprisal: Option<reprisal::Reprisal>,
    /// How far Government's open Operation had gone when its Transport, Air Strike or
    /// Reprisal committed (#656), until the Operation is finished or left.
    #[serde(deserialize_with = "Option::deserialize")]
    activity_after: Option<government_activity::OperationProgress>,
    /// Government's finished Operation on card 17 and its Special Activity, from its Finish
    /// until card 18 starts (#656).
    #[serde(deserialize_with = "Option::deserialize")]
    finished_operation: Option<government_activity::FinishedOperation>,
    /// Syndicate's Construct on card 18, 20 or 22 (cleared at the turn to card 20, 21 or 22).
    #[serde(deserialize_with = "Option::deserialize")]
    construct: Option<construct::Construct>,
    /// The shaded Event of The Twelve on card 20, once 26July selects it.
    #[serde(deserialize_with = "Option::deserialize")]
    the_twelve: Option<TheTwelve>,
    /// The shaded Event of Fangio on card 21, once Government selects it.
    #[serde(deserialize_with = "Option::deserialize")]
    fangio_shaded: Option<FangioShaded>,
    /// Fangio's Event on card 21, once Government selects unshaded text.
    #[serde(deserialize_with = "Option::deserialize")]
    fangio: Option<Fangio>,
    /// The spaces where 26July's Terror resolved, in the order resolved (#171): the
    /// execution panel lists them so, which the map's markers cannot tell.
    pub(crate) terror_resolved: Vec<String>,
    /// Current US Alliance level (R 6.3.1); defaults to Firm on card 17.
    pub(crate) alliance: UsAlliance,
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
    pub government_before: u8,
    pub m26_before: u8,
    pub random_before: u64,
    /// The match revision this roll created (#74). The die presentation chooses its
    /// tumble from it, independently of the die.
    pub revision: u64,
}
impl Kidnap {
    /// Government's Resources after it paid the proceeds.
    pub fn government_after(&self) -> u8 {
        self.government_before - self.proceeds
    }
    /// 26July's Resources after it received the proceeds, which stop at 49 (R 1.8).
    pub fn m26_after(&self) -> u8 {
        self.m26_before
            .saturating_add(self.proceeds)
            .min(RESOURCE_CAP)
    }
    /// The rolled Kidnap as a DONE item (spec #353), in the step form of a paid space
    /// (#353 corrections item 12): where, the die and what Government paid, such as
    /// "Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources",
    /// with the space's name as the caller shows it. The balances are the roll's ON
    /// COMMIT preview, not its record. The execution panel's DONE list draws it.
    pub fn done(&self, space: &str) -> ResultItem {
        ResultItem::new(format!(
            "Kidnap in {space} · rolled {} · Government paid {}",
            self.die,
            resources(self.proceeds)
        ))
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
    /// The Resource 26July keeps for an owed Santiago Terror (accepted commitment
    /// policy, local).
    Reserve,
    /// The Resources Syndicate keeps for the Construct payment that managing its
    /// pieces committed: a Limited Construct's one space or an ordinary one's first.
    ConstructPayment { limited: bool },
    /// The Resource kept for a legal Attack space once a voluntary removal commits it.
    AttackPayment { site: Option<AttackSite> },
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
    /// The Resource 26July keeps for Terror's first space after a removal committed
    /// the Terror (local policy, #563).
    TerrorPayment,
    /// Syndicate's committed Special Activity waits for its Rally's or Construct's first
    /// paid space (local policy, #346, #556, #558, #559).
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
            Bound::AttackPayment { .. } => "AttackPayment",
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
                (SpecialActivity::Bribe, _) => "BribeConstruct",
                (SpecialActivity::Muscle, Operation::Rally) => "MuscleRally",
                (SpecialActivity::Muscle, _) => "MuscleConstruct",
                (SpecialActivity::Profit, Operation::Rally) => "ProfitRally",
                (SpecialActivity::Profit, _) => "ProfitConstruct",
                (other, _) => unreachable!("{} leaves no space owed", other.name()),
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
            | Bound::AttackPayment { .. }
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
    pub fn refusal(&self, amount: u8, current_card: u8) -> Option<String> {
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
                "the owed Santiago Terror needs {} of 26July's {}",
                self.reserved,
                resources(self.balance)
            ),
            Bound::ConstructPayment { limited } => {
                let (operation, space, policy) = if limited {
                    (
                        "Limited Construct",
                        "a legal space",
                        construct::limited_policy_for_card(current_card),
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
            Bound::AttackPayment { site } => format!(
                "local policy reserves 1 Resource for the committed Attack in {}",
                site.map_or("an eligible space", AttackSite::name)
            ),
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
    /// The faction for the current decision context. At card 19 completion
    /// Directorio remains the context and the card offers no decision.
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
    pub paid_rally: Option<PaidRally>,
    /// The opening 26July Attack while the faction is executing it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<Attack>,
    /// The current March plan, while the faction is still choosing its groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub march: Option<March>,
    /// The shaded Event of The Twelve on card 20 once selected: the spaces tied for
    /// the most Guerrillas with each one's quota and groups, and the committed return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub the_twelve: Option<TwelveView>,
    /// The shaded Event of Fangio on card 21 once Government selects it: editable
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
    pub preview_card: u8,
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
    /// The Sequence of Play box Construct's Finish records, while Construct is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub construct_box: Option<SequenceBox>,
    /// Whether R 2.3.6 Launder is pending after a paid Limited Construct on Raúl.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub construct_launder_pending: bool,
    /// The Cash owner Syndicate's Finish on card 17 asks now: it transfers its Cash or
    /// keeps it before the card settles (R 4.5.2; local policy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_ask: Option<Faction>,
    /// [`Game::pact_plays_on`]: on settled card 17 and on card 18, whether this build
    /// plays on from Pact of Caracas's opening rather than stopping at it (#545).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pact_plays_on: bool,
    /// The Special Activity the executing faction has committed in its Operation (R 4.1), from
    /// the commit until `eligibility.card_actions` records that Operation and names it there.
    pub special_activity: Option<String>,
    pub owed_terror: Option<String>,
    pub transfer: Option<Transfer>,
    /// The terms of each transfer the executing faction may make now: all six directions while the
    /// transfer modal is open, the pending request's while it awaits its giver, and
    /// none otherwise.
    pub transfer_terms: Vec<TransferTerms>,
    pub kidnap: Option<Kidnap>,
    /// Kidnap is opened: its stakes are shown and it awaits the roll or a cancel.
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
    /// Government's finished Operation on card 17 and its Special Activity, from its
    /// Finish until card 18 starts: what its ended panel lists (#656).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_operation: Option<FinishedOperationView>,
    /// Terror spaces paid by Directorio, present only while that Operation is open.
    pub directorio_terror: Option<Vec<Resolved>>,
    #[serde(skip_serializing)]
    pub(crate) directorio_terror_phase: Option<TerrorPhase>,
    #[serde(skip_serializing)]
    pub(crate) assassination: Option<Assassination>,
    /// The Operation currently executing, decided once by [`Game::active_operation`]
    /// and published here (`CODING_STANDARDS.md`, "One authority"; #550 retrospective).
    #[serde(skip_serializing)]
    pub(crate) active_operation: Option<ActiveOperation>,
    pub removal: Option<Removal>,
    /// Whether the first effect has happened in the open Operation: in Terror, a
    /// resolved Terror, a Kidnap roll or a removal; in another Operation, a paid space,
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
    /// Each space where 26July's Terror resolved, in the order resolved (#171), at the
    /// fixed per-space cost [`TERROR_COST`] it paid (R 3.3.4).
    pub resolved: Vec<Resolved>,
    /// What a Kidnap roll could take now (R 4.3.3), from current Resources, until
    /// Kidnap is rolled or the action is recorded.
    pub kidnap_stakes: Option<KidnapStakes>,
    /// While a decision offers choices that act on map spaces, why each space that
    /// needs one is in its state, in the map's space order (#170): what a paid or
    /// resolved space paid, an owed Terror, what would open a blocked space, or why
    /// nothing acts there. During Rally this also explains the map after the last
    /// space is paid. The space tag draws these words as they are.
    pub space_reasons: Vec<SpaceReason>,
    /// Profit in Syndicate's Construct with Profit on card 20, or its Construct or Rally on
    /// card 17 unless that takes Muscle or Bribe (R 4.5.1): Profit mode and its selection, or
    /// what it committed, and where it can or cannot place Cash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit: Option<ProfitView>,
    /// Muscle in Syndicate's open or finished Operation on card 17 (R 4.5.3): `None` where
    /// it may take no Special Activity or takes another.
    pub muscle: Option<MuscleView>,
    /// Bribe in Syndicate's open or finished Operation on card 17 (R 4.5.4): `None` where
    /// it may take no Special Activity or takes another.
    pub bribe: Option<BribeView>,
}
/// Which Operation is currently executing, decided once by [`Game::active_operation`]
/// and published on [`Observation`] (`CODING_STANDARDS.md`, "One authority"; #550
/// retrospective). Exhaustive matching replaces negative boolean chains across game
/// and tabletop logic so adding a future Operation fails at compile time wherever a
/// surface does not handle it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActiveOperation {
    Terror26July,
    Attack,
    March,
    PaidRally,
    DirectorioTerror,
    GovernmentTrain,
    GovernmentGarrison,
    GovernmentSweep,
    GovernmentAssault,
    SyndicateConstruct,
}

impl ActiveOperation {
    /// The Operation of R 3 that it is, whichever faction executes it.
    pub(crate) fn operation(self) -> Operation {
        match self {
            Self::Terror26July | Self::DirectorioTerror => Operation::Terror,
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

    /// The Operation currently executing, as published by [`Game::active_operation`].
    #[cfg(feature = "tabletop")]
    pub(crate) fn active_operation(&self) -> Option<ActiveOperation> {
        self.active_operation
    }

    /// Whether Government executes Assault: its one executing decision on card 18, and
    /// on card 17 whenever neither Train nor an Event it executes is pending.
    #[cfg(feature = "tabletop")]
    pub(crate) fn government_assaults(&self) -> bool {
        self.active_operation == Some(ActiveOperation::GovernmentAssault)
    }

    pub(crate) fn card_17_complete(&self) -> bool {
        self.current_card == 17 && self.eligibility.next_card.is_some()
    }

    /// Whether Syndicate executes Construct: its one executing decision on cards 18,
    /// 20 and 22, and on card 17 while its Construct is open (#525).
    #[cfg(feature = "tabletop")]
    pub(crate) fn syndicate_constructs(&self) -> bool {
        self.active_operation == Some(ActiveOperation::SyndicateConstruct)
    }

    /// Whether a Special Activity of Syndicate's pauses its Operation: Profit, Muscle or
    /// Bribe mode is open.
    #[cfg(feature = "tabletop")]
    pub(crate) fn syndicate_activity_mode(&self) -> bool {
        self.profit.as_ref().is_some_and(|profit| profit.mode)
            || self.muscle.as_ref().is_some_and(|muscle| muscle.mode)
            || self.bribe.as_ref().is_some_and(|bribe| bribe.mode)
    }

    pub(crate) fn card_18_complete(&self) -> bool {
        self.current_card == 18 && self.eligibility.next_card.is_some()
    }

    pub(crate) fn card_19_complete(&self) -> bool {
        self.current_card == 19 && self.eligibility.next_card.is_some()
    }

    /// Card 20 ends at Syndicate's Construct, offering the advance to Fangio.
    pub(crate) fn card_20_complete(&self) -> bool {
        self.current_card == 20 && self.eligibility.next_card.is_some()
    }

    /// Card 21 ends when Directorio Passes or finishes Rally, with Raúl still in preview.
    pub(crate) fn card_21_complete(&self) -> bool {
        self.current_card == 21 && self.eligibility.next_card.is_some()
    }

    /// Card 22 ends after 26July's Rally when Syndicate finishes Limited Construct or
    /// Passes as the last Eligible faction, with Radio Rebelde still in preview.
    pub(crate) fn card_22_complete(&self) -> bool {
        self.current_card == 22 && self.eligibility.next_card.is_some()
    }

    /// Whether card 17, 18, 19, 20, 21 or 22 has ended: its Eligibility is adjusted and the next
    /// card is in preview.
    pub(crate) fn card_complete(&self) -> bool {
        self.card_17_complete()
            || self.card_18_complete()
            || self.card_19_complete()
            || self.card_20_complete()
            || self.card_21_complete()
            || self.card_22_complete()
    }

    /// Whether Syndicate's action ended the card: card 18, 20 or 22.
    #[cfg(feature = "tabletop")]
    pub(crate) fn syndicate_ended_card(&self) -> bool {
        self.card_18_complete() || self.card_20_complete() || self.card_22_complete()
    }
}
/// The rules authority's reason for one space's state in the open decision (#170).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpaceReason {
    pub space: String,
    pub reason: String,
}
/// A space where 26July's Terror resolved, and the Resources it paid there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Resolved {
    pub space: String,
    pub paid: u8,
}
impl Resolved {
    /// The resolved Terror as a DONE item in the step form of a paid space (spec #353,
    /// corrections item 12): what it paid and what the authority's Terror does in a
    /// City or Province (R 3.3.4, `resolve_terror`): it Activates 1 Underground
    /// Guerrilla, places a Terror marker and shifts 1 level toward Active Opposition,
    /// such as "Terror in Oriente · paid 1 Resource · 1 Guerrilla Activated · Terror
    /// marker placed · now Active Opposition". The level is the space's now, which
    /// nothing else in the Terror task moves; the match does not keep the level before
    /// (a save would have to), so a space already at Active Opposition reads the same.
    pub fn done(&self, space: &Space) -> ResultItem {
        ResultItem::new(format!(
            "Terror in {} · paid {} · 1 Guerrilla Activated · Terror marker placed · now {}",
            space.name,
            resources(self.paid),
            support_level(space.support)
        ))
    }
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
    /// The faction that may submit it. Usually the observation's owner; while a
    /// Transfer request awaits its giver, the faction that asked may withdraw it.
    pub owner: Faction,
    /// For a Special Activity listed at the action choice, the id of the Operation
    /// it accompanies (R 4.1).
    pub accompanies: Option<String>,
    /// For an unsupported choice, the actions possible in this task that would make
    /// it supported, such as "Kidnap here first"; empty when nothing here can.
    pub remedies: Vec<String>,
    /// Why an unsupported choice is refused, for the decision panel (#755). Each refused one
    /// that panel lists states its refusal; one that only the map or 26July's Terror panel
    /// lists may state none.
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
    /// for Profit's, Muscle's and Bribe's commits, the Passes, Finish Assault, Construct and Rally, and the
    /// card 17 shaded Event (`Game::commit_notes`). The explanation states the same
    /// facts.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rule_notes: Vec<String>,
}
impl Choice {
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
            .or_else(|| {
                paid_rally::exchange_open(self.action()).map(|(_, underground, _)| {
                    RallyAction::ReplaceWithBase {
                        underground,
                        active: 2 - underground,
                    }
                })
            })
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn paid_rally_exchange_holders(&self) -> Option<(u8, Vec<(State, u8)>)> {
        paid_rally::exchange_open(self.action())
            .map(|(_, underground, holders)| (underground, holders))
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn paid_rally_exchange_cash(&self) -> Option<(usize, CashDestination)> {
        let space = self.space()?;
        let (slot, slug) = paid_rally::exchange_cash(self.action())?;
        Some((slot, CashDestination::parse(space, slug)?))
    }

    /// The action without its match revision: `terror:santiago` for the id
    /// `3:terror:santiago`.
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
            "government:event" | "syndicate:event" | MANIFESTO_EVENT => Some(None),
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
        piece_selection(construct::plain_return(self.action()).strip_prefix("remove:")?)
    }
    /// Whether this is a return of a piece holding Cash (R 4.5.2), with or without its
    /// Cash's destination.
    pub fn returns_holder(&self) -> bool {
        construct::plain_return(self.action()) != self.action()
    }
    /// For a return of a piece holding Cash: where its Cash goes (R 4.5.2).
    pub fn cash_destination(&self) -> Option<CashDestination> {
        construct::cash_destination(self.action())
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
    /// What a Kidnap roll could take, for opening Kidnap and for its roll. A roll's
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
    /// the Eligibility the commit settles, 26July's Ineligibility after End Terror or
    /// the proceeds a Kidnap roll can take; for Profit's commit, its selection's
    /// outcome (`Game::on_commit`). The decision panel, the briefings, the step tags,
    /// the space and piece popovers and the seats all read it; the notes never repeat
    /// it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub on_commit: Vec<ResultItem>,
    /// Facts with rule references, such as a Resource reserve note, each with what it
    /// tells. They serialize as `notes`, their words, and `note_kinds` (#508).
    #[serde(flatten, serialize_with = "said::notes_with_kinds")]
    pub notes: Vec<Note>,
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
/// What a Kidnap roll could take (R 4.3.3), from current Resources only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KidnapStakes {
    /// The Kidnap space, Santiago in this task.
    pub space: String,
    /// The targeted faction: Government, in a City or EC.
    pub target: Faction,
    /// The target's current Resources.
    pub government: u8,
    /// Every possible proceeds amount, ascending: `min(die, government)` for die 1–6.
    pub proceeds: Vec<u8>,
    /// The guaranteed minimum, a roll of 1.
    pub minimum: u8,
    /// Whether rolling now owes Santiago Terror (the accepted commitment policy).
    pub commits_santiago: bool,
}
impl KidnapStakes {
    /// What the roll takes, as its first ON COMMIT item (spec #353): "26July takes
    /// 1–6 Resources from Government by the die, at least 1" (R 4.3.3).
    pub fn roll_item(&self) -> ResultItem {
        ResultItem::new(format!(
            "26July takes {} from {} by the die, at least {}",
            self.range(),
            self.target.name(),
            self.minimum
        ))
    }
    /// The proceeds the die can take, from `min(die, government)` for die 1–6: "1–N
    /// Resources" while Government has N ≥ 2 (at most 6), "1 Resource" at 1, and
    /// "0 Resources" at 0.
    pub fn range(&self) -> String {
        match self.proceeds[..] {
            [low, .., high] => format!("{low}–{high} Resources"),
            [only] => resources(only),
            [] => unreachable!("the stakes map all six faces"),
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

    /// The opening position: the accepted prepared position at 26July's 1st Eligible
    /// action choice, at revision 0, with the given random state. Every match and
    /// every save starts here, from a seed drawn once from the OS or a given one.
    pub fn opening_with_seed(seed: u64) -> Self {
        use Faction::*;
        use Kind::*;
        use Terrain::*;
        let rows = [
            (
                "havana",
                "Havana",
                City,
                6,
                0,
                2,
                vec![
                    group(Government, Troops, 6),
                    group(Government, Police, 4),
                    group(Directorio, Guerrilla, 2),
                    group(Syndicate, Casino, 1),
                ],
            ),
            (
                "camaguey-city",
                "Camagüey City",
                City,
                1,
                0,
                1,
                vec![group(Government, Troops, 1), group(Government, Police, 2)],
            ),
            (
                "santiago",
                "Santiago de Cuba",
                City,
                1,
                0,
                0,
                vec![
                    group(Government, Troops, 2),
                    group(Government, Police, 1),
                    group(M26, Guerrilla, 2),
                ],
            ),
            (
                "pinar-del-rio",
                "Pinar del Río",
                Forest,
                1,
                0,
                2,
                vec![group(Syndicate, Casino, 1)],
            ),
            (
                "la-habana",
                "La Habana",
                Grassland,
                1,
                0,
                1,
                vec![group(Syndicate, Casino, 1)],
            ),
            ("matanzas", "Matanzas", Grassland, 1, 0, -1, vec![]),
            (
                "las-villas",
                "Las Villas",
                Mountain,
                2,
                0,
                0,
                vec![group(Government, Troops, 3)],
            ),
            (
                "camaguey-province",
                "Camagüey Province",
                Forest,
                1,
                0,
                -1,
                vec![group(Directorio, Guerrilla, 1)],
            ),
            (
                "oriente",
                "Oriente",
                Forest,
                2,
                0,
                -1,
                vec![group(M26, Guerrilla, 1)],
            ),
            (
                "sierra-maestra",
                "Sierra Maestra",
                Mountain,
                1,
                0,
                -2,
                vec![group(M26, Base, 1)],
            ),
            (
                "ec-pinar-la-habana",
                "Pinar del Río–La Habana EC",
                EconomicCenter,
                0,
                3,
                0,
                vec![],
            ),
            (
                "ec-las-villas-camaguey",
                "Las Villas–Camagüey EC",
                EconomicCenter,
                0,
                3,
                0,
                vec![],
            ),
            (
                "ec-oriente-sierra",
                "Oriente–Sierra Maestra EC",
                EconomicCenter,
                0,
                2,
                0,
                vec![],
            ),
        ];
        let spaces: Vec<Space> = rows
            .into_iter()
            .map(
                |(id, name, terrain, population, economy, support, pieces)| Space {
                    id: id.into(),
                    name: name.into(),
                    terrain,
                    population,
                    economy,
                    support,
                    pieces,
                    terror: 0,
                    sabotage: false,
                    cash: vec![],
                },
            )
            .collect();
        let mut draw_deck: Vec<u8> = (18..=24).collect();
        draw_deck.push(50);
        draw_deck.extend(25..=36);
        draw_deck.push(51);
        draw_deck.extend(37..=48);
        draw_deck.push(52);
        // Every piece the opening does not set up on the map is Available (R 1.4.1).
        let available = INVENTORY
            .into_iter()
            .map(|(faction, kind, inventory)| {
                let on_map = total(spaces.iter().flat_map(|space| &space.pieces), faction, kind);
                let left = inventory
                    .checked_sub(on_map)
                    .expect("the opening sets up no more pieces than the chart holds");
                group(faction, kind, left)
            })
            .collect();
        Self {
            revision: 0,
            resources: PREPARED_RESOURCES,
            spaces,
            m26_action_ended: false,
            random: seed,
            draw_deck,
            current_card: 17,
            sequence: Sequence::new(),
            manifesto: None,
            paid_rally: None,
            transfer: None,
            cash_ask: None,
            kidnap: None,
            removal: None,
            action: ActionChoice::Open,
            effect: false,
            kidnap_open: false,
            event: None,
            event_executor: None,
            attack: None,
            march: None,
            infiltrate: None,
            subvert: None,
            directorio_terror: None,
            train: None,
            garrison: None,
            sweep: None,
            assault: None,
            transport: None,
            air_strike: None,
            reprisal: None,
            activity_after: None,
            finished_operation: None,
            construct: None,
            the_twelve: None,
            fangio_shaded: None,
            fangio: None,
            terror_resolved: Vec::new(),
            alliance: ALLIANCE,
            available,
        }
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
        let mut played_cards: Vec<u8> = (1..=12).collect();
        played_cards.push(49);
        played_cards.extend(13..=16);
        let current_card = self.current_card();
        played_cards.extend(17..current_card);
        let after_card_18 = current_card >= 19;
        let show_m26_action = !after_card_18 || current_card == 22;
        let eligibility = self.eligibility();
        let manifesto = self.manifesto.as_ref().filter(|_| current_card == 19);
        let paid_rally = self
            .paid_rally
            .as_ref()
            .filter(|_| matches!(current_card, 17 | 19 | 21 | 22));
        let manifesto_ended = manifesto.is_some_and(Manifesto::complete);
        let piles = Piles::new(&played_cards, current_card, self.draw_deck.len());
        let played_pile = pile_facts::played_pile(&played_cards, current_card);
        // Only the deck's number and its face-up top card are public (R 2.2, 2.3.8).
        let deck = pile_facts::deck_facts(&played_pile, piles.deck, self.draw_deck[0]);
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
        let event = if after_card_18 {
            None
        } else {
            self.event.clone()
        };
        let kidnap = if after_card_18 {
            None
        } else {
            self.kidnap.clone()
        };
        let assault_handoff_status = self.assault_handoff_status();
        let syndicate_handoff_status = if matches!(current_card, 20 | 22) && self.syndicate_passed()
        {
            eligibility.second.map(|faction| {
                let card = if current_card == 22 {
                    "Raúl"
                } else {
                    "card 20"
                };
                format!(
                    "Syndicate Passed: {} is 2nd Eligible on {card}",
                    faction.name()
                )
            })
        } else {
            None
        };
        let card_17_event_status = if current_card == 17 {
            match &self.event {
                Some(EventProgress::ExecuteShaded) => Some(format!(
                    "{} executes the shaded Event",
                    self.event_executor
                        .expect("shaded Event has an executor")
                        .name()
                )),
                Some(EventProgress::ChooseRallyBeneficiary) => Some(format!(
                    "{} chooses the Rally beneficiary",
                    self.event_executor
                        .expect("unshaded Event has an executor")
                        .name()
                )),
                Some(EventProgress::Complete(_))
                    if !self.card_17_settled() && !self.non_m26_passed_last() =>
                {
                    let executor = self
                        .event_executor
                        .expect("completed card 17 Event has an executor")
                        .name();
                    let second = eligibility
                        .second
                        .expect("unsettled card 17 has a 2nd Eligible faction")
                        .name();
                    Some(format!(
                        "{executor} executed Alberto Bayo: {second} is 2nd Eligible on card 17"
                    ))
                }
                _ => None,
            }
        } else {
            None
        };
        let cash_ask_status = self
            .cash_asked()
            .map(|asked| format!("{} before card 17 settles", cash_transfer::asks(asked)));
        let pact_stop_status = self.pact_stops().then(|| {
            format!(
                "{} is 1st Eligible on card 18. This build stops at that decision.",
                eligibility.first.name()
            )
        });
        Observation {
            revision: self.revision,
            owner: self.owner(),
            action: if show_m26_action {
                self.action
            } else {
                ActionChoice::Open
            },
            executing: self.executing(),
            also_executing: self.also_executing(),
            event_executor: if manifesto.is_some() {
                Some(manifesto::EXECUTOR)
            } else if current_card == 21 {
                self.fangio_shaded
                    .as_ref()
                    .map(|_| fangio_shaded::EXECUTOR)
                    .or_else(|| self.fangio.as_ref().map(|_| fangio::EXECUTOR))
            } else if current_card == 20 {
                self.the_twelve.as_ref().map(|_| the_twelve::EXECUTOR)
            } else {
                event.as_ref().and(self.event_executor)
            },
            manifesto: manifesto.cloned(),
            the_twelve: self.twelve_view(),
            fangio_shaded: self.fangio_shaded_view(),
            fangio: self.fangio_view(),
            paid_rally: paid_rally.cloned(),
            attack: self.attack,
            march: self.march.clone(),
            eligible: eligibility.eligible,
            eligibility,
            event,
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
            preview_card: self.draw_deck[0],
            played_cards,
            draw_count: self.draw_deck.len(),
            cards: self.shown_cards(current_card, self.draw_deck[0], &capabilities, &momentum),
            piles,
            played_pile,
            deck,
            passed: Faction::ALL.map(|f| self.sequence.passed(f)),
            aid: 15,
            alliance: self.alliance,
            cash_available: self.cash_available(),
            marker_supply: self.marker_supply(),
            capabilities,
            momentum,
            finished: show_m26_action
                && (self.m26_action_ended
                    || self.raul_rally_finished()
                    || self.card_17_rally_recorded(Faction::M26)),
            choices,
            next: self.next(),
            operation: match self.action {
                _ if let Some(status) = cash_ask_status.as_deref() => status,
                _ if self.directorio_terror.is_some() => "Directorio executes Terror",
                _ if let Some(status) = pact_stop_status.as_deref() => status,
                _ if current_card == 22 && self.sequence.passed(Faction::M26) => {
                    "26July Passed: Syndicate is 1st Eligible on Raúl"
                }
                _ if self.card_22_complete() => "Card 22 ended: Eligibility adjusted",
                _ if let Some(status) = syndicate_handoff_status.as_deref() => status,
                _ if current_card == 22 && self.construct_launder_pending() => {
                    "Syndicate decides whether to Launder Cash after Construct"
                }
                _ if current_card == 22 && self.construct_is_open() => {
                    "Syndicate executes Limited Construct"
                }
                _ if self.raul_rally_finished() => {
                    "26July finished Rally: Syndicate is 2nd Eligible on Raúl"
                }
                _ if current_card == 22
                    && let Some(rally) = paid_rally =>
                {
                    paid_rally::status(rally)
                }
                _ if current_card == 22 => "26July is 1st Eligible on Raúl",
                _ if self.card_21_complete() => "Card 21 ended: Eligibility adjusted",
                _ if current_card == 21
                    && let Some(rally) = &self.paid_rally =>
                {
                    paid_rally::status(rally)
                }
                _ if self.fangio_shaded_resolved() || self.fangio_resolved() => {
                    "Government executed Fangio: Directorio is 2nd Eligible on card 21"
                }
                _ if self.fangio_shaded_open() => "Government executes the shaded Event of Fangio",
                _ if self.fangio_unshaded_open() => {
                    "Government executes the unshaded Event of Fangio"
                }
                _ if current_card == 21 => "Government is 1st Eligible on card 21",
                _ if self.card_20_complete() => "Card 20 ended: Eligibility adjusted",
                _ if current_card == 20 && self.construct_is_open() => {
                    "Syndicate executes Construct"
                }
                _ if self.the_twelve_resolved() => {
                    "26July executed The Twelve: Syndicate is 2nd Eligible on card 20"
                }
                _ if self.the_twelve_open() => "26July executes the shaded Event of The Twelve",
                _ if current_card == 20 => "26July is 1st Eligible on card 20",
                _ if self.card_19_complete() => "Card 19 ended: Eligibility adjusted",
                // Card 17's Construct names its role from the Sequence of Play, not
                // from Government's Pass (#525).
                _ if current_card == 17 && self.construct_is_open() => {
                    if self.construct_box() == SequenceBox::LimitedOperation {
                        "Syndicate executes Limited Construct"
                    } else {
                        "Syndicate executes Construct"
                    }
                }
                _ if let Some(rally) = self
                    .paid_rally
                    .as_ref()
                    .filter(|rally| rally.payment_open() && self.rally_is_limited(rally)) =>
                {
                    paid_rally::limited_status(rally.faction)
                }
                _ if let Some(rally) = self
                    .paid_rally
                    .as_ref()
                    .filter(|rally| current_card != 17 || !rally.finished) =>
                {
                    paid_rally::status(rally)
                }
                _ if manifesto_ended => "Directorio is 2nd Eligible on card 19",
                _ if manifesto.is_some() => "26July executes Sierra Maestra Manifesto",
                _ if current_card == 19 => "26July is 1st Eligible on card 19",
                _ if current_card == 18 && self.sequence.acted(Faction::Syndicate) => {
                    "Card 18 ended: Eligibility adjusted"
                }
                _ if self.construct_is_open() && self.sequence.passed(Faction::Government) => {
                    "Syndicate executes Construct"
                }
                _ if self.construct_is_open() => "Syndicate executes Limited Construct",
                _ if current_card == 18 && self.sequence.passed(Faction::Government) => {
                    "Government Passed: Syndicate is 1st Eligible on card 18"
                }
                _ if let Some(status) = assault_handoff_status.as_deref() => status,
                _ if self.train_open() && self.train_limited() => {
                    "Government executes Limited Train"
                }
                _ if self.train_open() => "Government executes Train",
                _ if self.garrison_open() && self.garrison_limited() => {
                    "Government executes Limited Garrison"
                }
                _ if self.garrison_open() => "Government executes Garrison",
                _ if self.sweep_open() && self.sweep_limited() => {
                    "Government executes Limited Sweep"
                }
                _ if self.sweep_open() => "Government executes Sweep",
                _ if self.assault_open() => "Government executes Assault",
                _ if self.march.is_some() && self.march_limited() => {
                    "Limited March · one destination"
                }
                _ if self.march.is_some() => "March · choose groups on the map",
                _ if self.current_card == 18 => "Government is 1st Eligible on card 18",
                _ if let Some(attack) = self.attack => match attack.site() {
                    Some(AttackSite::Santiago) => "26July executes Attack in Santiago",
                    Some(AttackSite::Havana) => "Directorio executes Attack in Havana",
                    Some(AttackSite::CamagueyProvince) => {
                        "Directorio executes Attack in Camagüey Province"
                    }
                    None if attack.faction() == Faction::M26 => {
                        "26July executes Attack in Santiago"
                    }
                    None => "Directorio executes Attack",
                },
                _ if self.card_17_settled()
                    && self
                        .sequence
                        .last()
                        .is_some_and(|last| last.kind.operation() == Some(Operation::March)) =>
                {
                    "March ended: card 17 Eligibility adjusted"
                }
                _ if let Some(status) = card_17_event_status.as_deref() => status,
                _ if matches!(self.event, Some(EventProgress::Rally(_))) => "executing free Rally",
                _ if self.card_17_settled() => "Card 17 ended: Eligibility adjusted",
                _ if self.non_m26_passed_last() => "Passed: stays Eligible",
                _ if self
                    .sequence
                    .action_of(Faction::Government)
                    .is_some_and(|kind| {
                        kind.special_activity() == Some(SpecialActivity::Transport)
                    }) =>
                {
                    "Government finished its Operation with Transport"
                }
                _ if self
                    .sequence
                    .action_of(Faction::Government)
                    .is_some_and(|kind| {
                        kind.special_activity() == Some(SpecialActivity::AirStrike)
                    }) =>
                {
                    "Government finished its Operation with Air Strike"
                }
                _ if self
                    .sequence
                    .action_of(Faction::Government)
                    .is_some_and(|kind| {
                        kind.special_activity() == Some(SpecialActivity::Reprisal)
                    }) =>
                {
                    "Government finished its Operation with Reprisal"
                }
                _ if self
                    .sequence
                    .action_of(Faction::Directorio)
                    .is_some_and(|kind| {
                        kind.special_activity() == Some(SpecialActivity::Subvert)
                    }) =>
                {
                    "Directorio finished its Operation with Subvert"
                }
                _ if self
                    .sequence
                    .action_of(Faction::Directorio)
                    .and_then(|kind| kind.operation())
                    == Some(Operation::March) =>
                {
                    "Directorio finished March: Operation Only recorded"
                }
                _ if self.sequence.action_of(Faction::M26).is_some_and(|kind| {
                    kind.special_activity() == Some(SpecialActivity::Infiltrate)
                }) =>
                {
                    "26July finished its Operation with Infiltrate"
                }
                _ if self
                    .sequence
                    .action_of(Faction::M26)
                    .and_then(|kind| kind.operation())
                    == Some(Operation::March) =>
                {
                    "26July finished March: Operation Only recorded"
                }
                // A 1st Eligible Rally on card 17, 26July's or Directorio's, awaiting the
                // 2nd Eligible decision.
                _ if self.card_17_rally_recorded(Faction::M26)
                    || self.card_17_rally_recorded(Faction::Directorio) =>
                {
                    "Rally ended: Operation Only recorded"
                }
                _ if self
                    .sequence
                    .action_of(Faction::Directorio)
                    .and_then(|kind| kind.operation())
                    == Some(Operation::Attack) =>
                {
                    "Directorio finished Attack"
                }
                _ if self
                    .sequence
                    .action_of(Faction::M26)
                    .and_then(|kind| kind.operation())
                    == Some(Operation::Attack) =>
                {
                    "26July finished Attack"
                }
                ActionChoice::Open => "1st Eligible: choose an action",
                ActionChoice::Pass => "Passed: +1 Resource, stays Eligible",
                ActionChoice::Terror if self.m26_action_ended && self.kidnap.is_some() => {
                    "Terror ended: Operation + Special Activity recorded"
                }
                ActionChoice::Terror if self.m26_action_ended => {
                    "Terror ended: Operation Only recorded"
                }
                ActionChoice::Terror => "executing Terror",
            }
            .into(),
            assault_paid: if after_card_18 {
                vec![]
            } else {
                self.assault_paid()
            },
            train: self.train_view(),
            garrison: self.garrison_view(),
            sweep: self.sweep_view(),
            construct_paid: if !matches!(current_card, 17 | 18 | 20 | 22) {
                vec![]
            } else {
                self.construct_paid().to_vec()
            },
            construct_box: self.construct_is_open().then(|| self.construct_box()),
            construct_launder_pending: self.construct_launder_pending(),
            pact_plays_on: self.pact_plays_on(),
            special_activity: self
                .committed_special_activity()
                .map(|activity| activity.name().into()),
            profit: self.profit_view(),
            muscle: self.muscle_view(),
            bribe: self.bribe_view(),
            owed_terror: self
                .directorio_terror_owed()
                .or_else(|| (!after_card_18 && self.owes_santiago()).then(|| "santiago".into())),
            cash_ask: self.cash_asked(),
            transfer: self.transfer.clone(),
            transfer_terms: self.transfer_terms(),
            kidnap,
            kidnap_open: !after_card_18 && self.kidnap_open,
            infiltrate_open: self.selecting_infiltrate(),
            directorio_terror: self.directorio_terror_progress(),
            directorio_terror_phase: self.directorio_terror_phase(),
            assassination: self.assassination().cloned(),
            active_operation: self.active_operation(),
            subvert_open: self.selecting_subvert(),
            transport: self.transport_view(),
            air_strike: self.air_strike_view(),
            reprisal: self.reprisal_view(),
            finished_operation: self
                .finished_operation
                .as_ref()
                .map(government_activity::FinishedOperation::view),
            removal: self.removal.clone(),
            effected: if self.construct_is_open() {
                self.construct_committed()
            } else if self.train_open() {
                self.train_committed()
            } else if self.garrison_open() {
                self.garrison_committed()
            } else if self.sweep_open() {
                self.sweep_committed()
            } else if self.assault_open() {
                self.assault_committed()
            } else if let Some(attack) = self.attack {
                attack.committed()
            } else if let Some(march) = &self.march {
                march.committed()
            } else if let Some(terror) = &self.directorio_terror {
                terror.committed()
            } else if let Some(rally) = paid_rally {
                rally.committed()
            } else {
                show_m26_action && self.effect
            },
            recorded_resources: self.recorded_resources(),
            recorded_standings: self.recorded_standings(),
            resolved: self
                .terror_resolved
                .iter()
                .filter(|_| !after_card_18)
                .map(|space| Resolved {
                    space: space.clone(),
                    paid: TERROR_COST,
                })
                .collect(),
            kidnap_stakes: (!after_card_18
                && self.event.is_none()
                && self.kidnap.is_none()
                && !self.m26_action_ended)
                .then(|| self.stakes()),
            space_reasons,
        }
    }
    /// Why each space is in its map state while `choices`, the open decision's, act on
    /// map spaces (#170). In Rally, the map still explains which spaces are paid
    /// or excluded when no procedure remains.
    fn space_reasons(&self, choices: &[Choice]) -> Vec<SpaceReason> {
        let rally = self.paid_rally.as_ref().filter(|rally| {
            matches!(self.current_card, 17 | 19 | 21 | 22)
                && rally.payment_open()
                && self.cash_ask.is_none()
                && self.transfer.is_none()
                && self.removal.is_none()
        });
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
                } else if self.directorio_terror.is_some() {
                    self.directorio_terror_reason(space, &here)
                } else if self.profit_mode() {
                    Some(self.profit_reason(space))
                } else if self.muscle_mode() {
                    Some(self.muscle_reason(space))
                } else if self.bribe_mode() {
                    Some(self.bribe_reason(space))
                } else if let Some(rally) = rally {
                    Some(self.paid_rally_space_reason(rally, space, &here))
                } else if let Some(Attack::Selecting { faction, .. }) = self.attack
                    && self.removal.is_none()
                {
                    Some(self.attack_space_reason(faction, space))
                } else if let Some(march) = &self.march {
                    Some(self.march_space_reason(march, &here))
                } else if self.fangio_shaded_open() {
                    Some(self.fangio_shaded_reason(space))
                } else if self.fangio_unshaded_open() {
                    Some(self.fangio_space_reason(space, &here))
                } else if self.the_twelve_open() {
                    Some(self.the_twelve_space_reason(space, &here))
                } else if self.current_card == 19 {
                    Some(self.manifesto_space_reason(space, &here))
                } else if self.construct_is_open() {
                    Some(self.construct_reason(space, &here))
                } else if self.train_open() {
                    self.train_reason(space, &here)
                } else if self.garrison_open() {
                    self.garrison_reason(space, &here)
                } else if self.sweep_open() {
                    self.sweep_reason(space, &here)
                } else if self.assault.is_some() {
                    self.assault_reason(space, &here)
                } else if let Some(EventProgress::Rally(free_rally)) = &self.event {
                    Some(self.free_rally_space_reason(free_rally, space, &here))
                } else {
                    self.terror_reason(space, &here)
                };
                reason.map(|reason| SpaceReason {
                    space: space.id.clone(),
                    reason,
                })
            })
            .collect()
    }
    /// Why `space` is in its map state while 26July executes Terror (#170), from the
    /// Terror and Kidnap choices there (`here`): what a resolved Terror paid (R 3.3.4),
    /// that Kidnap owes Terror there (R 4.3.3), what would open it, or why Terror
    /// cannot act there. Where a supported choice acts and nothing is owed, it says
    /// which choices those are and what Terror costs (#180).
    fn terror_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let supported = |terror: bool| {
            here.iter()
                .any(|c| c.supported && c.action().starts_with("terror:") == terror)
        };
        // Kidnap may follow the Terror it accompanies, so the space is still selectable.
        if self.terror_resolved.contains(&space.id) && !supported(false) {
            return Some(format!("Terror here paid {}", resources(TERROR_COST)));
        }
        if self.owes_santiago() && space.id == KIDNAP_SPACE {
            return Some("Terror is owed here (R 4.3.3)".into());
        }
        match (supported(true), supported(false)) {
            (true, true) => {
                return Some(format!("Terror ({}) or Kidnap", resources(TERROR_COST)));
            }
            (true, false) => return Some(format!("Terror costs {}", resources(TERROR_COST))),
            (false, true) => return Some("Kidnap can start here".into()),
            (false, false) => {}
        }
        if let Some(blocked) = here.iter().find(|c| !c.remedies.is_empty()) {
            return Some(remedy_line(&blocked.remedies));
        }
        let underground = space.pieces.iter().any(|p| {
            p.faction == Faction::M26
                && p.kind == Kind::Guerrilla
                && p.state == State::Underground
                && p.count > 0
        });
        if !underground {
            return Some("No Underground 26July Guerrilla".into());
        }
        if here.is_empty() {
            return None;
        }
        // Refused with no remedy though an Underground Guerrilla is there: nothing in
        // this task can pay for it.
        let cost = resources(TERROR_COST);
        Some(
            if self.owes_santiago() && self.resources[Faction::M26.index()] > 0 {
                format!("{cost} is kept for Santiago")
            } else {
                format!("26July cannot pay {cost}")
            },
        )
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
    /// Whether Syndicate has completed a Pass on the current card.
    pub(super) fn syndicate_passed(&self) -> bool {
        self.sequence.passed(Faction::Syndicate)
    }
    /// Whether the last completed action on the current card is a Pass by a faction
    /// other than 26July, whose own Pass has its own status.
    fn non_m26_passed_last(&self) -> bool {
        self.sequence
            .last()
            .is_some_and(|a| a.kind.is_pass() && a.faction != Faction::M26)
    }
    /// Whether Syndicate has already started or finished its response on the current card.
    fn syndicate_responded(&self) -> bool {
        self.sequence.acted(Faction::Syndicate) || self.construct_is_open()
    }
    /// The active 2nd Eligible handoff when the 1st Eligible faction has recorded
    /// Operation Only and a second faction's decision is still due (R 2.3.2–2.3.5).
    ///
    /// Suppresses the handoff once the second faction has started or completed its
    /// response, because the 1st Eligible faction's recorded box remains on the
    /// Sequence of Play track.
    fn operation_only_handoff(&self) -> Option<Next> {
        if self.executing().is_some()
            || (self.current_card == 18 && self.syndicate_responded())
            || (self.current_card == 17 && (self.event.is_some() || self.card_17_settled()))
            || (self.current_card == 22 && (self.construct_is_open() || self.card_22_complete()))
        {
            return None;
        }
        self.eligibility().operation_only_handoff("Pass")
    }
    /// The next faction's role and options after the acting faction records a
    /// decision (R 2.3.3–2.3.4). While a faction executes, nobody is next.
    fn next(&self) -> Option<Next> {
        if self.executing().is_some() {
            return None;
        }
        if let Some(handoff) = self.operation_only_handoff() {
            return Some(handoff);
        }
        // The record holds completed actions; an action still open (a paid Rally or
        // Construct) is read from its own module.
        let first_executed = self.sequence.first_non_pass().is_some();
        if self.current_card == 22 {
            return self.sequence.passed(Faction::M26).then(|| Next {
                faction: Faction::Syndicate,
                role: "1st Eligible".into(),
                options: Self::first_eligible_options(),
            });
        }
        if self.current_card == 21 {
            if self.card_21_complete() || self.paid_rally.is_some() {
                return None;
            }
            return first_executed.then(|| Next {
                faction: self
                    .eligibility()
                    .second
                    .expect("Directorio is 2nd Eligible on card 21"),
                role: "2nd Eligible".into(),
                options: vec![
                    "Pass".into(),
                    "Operation (with or without a Special Activity)".into(),
                ],
            });
        }
        if self.current_card == 20 {
            // After the 1st Eligible's Event, the 2nd may execute an Operation, with
            // or without a Special Activity, or Pass (R 2.3.4).
            // Syndicate's Pass hands that role to Government (R 2.3.3); Construct
            // ends the card.
            if self.construct.is_some() {
                return None;
            }
            return first_executed.then(|| Next {
                faction: self
                    .eligibility()
                    .second
                    .expect("Syndicate or Government is 2nd Eligible"),
                role: "2nd Eligible".into(),
                options: vec![
                    "Pass".into(),
                    "Operation (with or without a Special Activity)".into(),
                ],
            });
        }
        if self.current_card == 19 {
            if self.paid_rally.is_some() {
                return None;
            }
            return first_executed.then(|| Next {
                faction: self
                    .eligibility()
                    .second
                    .expect("Directorio is 2nd Eligible"),
                role: "2nd Eligible".into(),
                options: vec![
                    "Pass (+1 if executed later)".into(),
                    "Operation (with or without a Special Activity)".into(),
                ],
            });
        }
        if self.current_card == 18 {
            if self.syndicate_responded() {
                return None;
            }
            return self.sequence.passed(Faction::Government).then(|| Next {
                faction: self.eligibility().first,
                role: "1st Eligible".into(),
                options: Self::first_eligible_options(),
            });
        }
        if self.card_17_settled() || self.sequence.actions().is_empty() {
            return None;
        }
        let e = self.eligibility();
        if let Some(first_act) = self.sequence.first_non_pass() {
            let options = match first_act.kind.sequence_box() {
                SequenceBox::OperationOnly | SequenceBox::LimitedOperation => {
                    vec!["Pass".into(), "Limited Operation".into()]
                }
                SequenceBox::OperationWithSpecialActivity => {
                    vec!["Pass".into(), "Limited Operation".into(), "Event".into()]
                }
                SequenceBox::Event => vec![
                    "Pass".into(),
                    "Operation (with or without a Special Activity)".into(),
                ],
                SequenceBox::Pass => unreachable!("a Pass is not the first executed action"),
            };
            Some(Next {
                faction: e.second?,
                role: "2nd Eligible".into(),
                options,
            })
        } else {
            Some(Next {
                faction: e.first,
                role: "1st Eligible".into(),
                options: vec![
                    "Pass".into(),
                    "Operation (with or without a Special Activity)".into(),
                    "Event".into(),
                ],
            })
        }
    }
    fn first_eligible_options() -> Vec<String> {
        vec![
            "Pass (+1 if executed later)".into(),
            "Operation (with or without a Special Activity)".into(),
            "Event".into(),
        ]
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
        let action = choice.id.split_once(':')?.1;
        let steps: &[&str] = match action {
            "attack:roll" => return None, // A preview cannot disclose an uncommitted face.
            "kidnap" | "kidnap:roll" => return Some(self.kidnap_stakes(action)),
            // Opening The Twelve's or Fangio's Event changes nothing: each resolution
            // previews its own consequences.
            "event:shaded" if matches!(self.current_card, 20 | 21) => return None,
            "event:unshaded" if self.current_card == 21 => return None,
            _ if action == fangio_shaded::COMMIT => &[action],
            _ if fangio::resolves(action) => &[action],
            _ if the_twelve::resolves(action) => &[action],
            // Choosing card 17's shaded Event only opens it: Resolve shaded Event
            // is the commit that flips and ends the card (OPS-4 resume, item 1).
            _ if Faction::from_pass_action(action).is_some() => &[action],
            "end-terror"
            | "resolve-shaded"
            | "event:shaded"
            | march::FINISH
            | march::RESOLVE_PLAN => &[action],
            _ if action.starts_with("terror:")
                || action.starts_with(directorio_terror::PREFIX)
                || action.starts_with(directorio_terror::ASSASSINATE_PREFIX)
                || (action.starts_with("rally:")
                    && matches!(self.event, Some(EventProgress::Rally(_))))
                // Choosing a beneficiary with no qualifying space, or the last
                // decline, completes the Event: its card-end results are listed.
                || (action.starts_with("rally:beneficiary:") && self.current_card == 17)
                || action == MANIFESTO_DECLINE
                || Self::assault_payment_space(action).is_some()
                || action == assault::FINISH
                || action == train::PLACE_CONFIRM
                || action == train::BASE_COMMIT
                || action == train::CIVIC_STEP
                || action == train::FINISH
                || action == garrison::COMMIT_MOVES
                || action == garrison::FINISH
                || action.starts_with(garrison::ACTIVATE_PREFIX)
                || action.starts_with(garrison::ASSAULT_PREFIX)
                || action == sweep::COMMIT
                || action == sweep::FINISH
                || action.starts_with(sweep::ACTIVATE_PREFIX)
                || self.train_select_commits_immediately(action)
                || Self::base_mix_commits_immediately(action)
                || action.starts_with(train::CIVIC_SPACE_PREFIX)
                || Self::is_construct_action(action)
                || paid_rally::payment(action).is_some()
                || action == paid_rally::EXCHANGE_COMMIT
                || action == paid_rally::FINISH
                || action == paid_rally::DECLINE_LAUNDER
                || cash_transfer::commits(action)
                || manifesto::is_placement(action)
                || action.starts_with("infiltrate:") && action != infiltrate::CANCEL
                || subvert::resolves(action)
                || transport::resolves(action)
                || air_strike::resolves(action)
                || reprisal::resolves(action)
                || choice.removal().is_some()
                || choice.casino_closure().is_some() =>
            {
                &[action]
            }
            _ => return None,
        };
        let mut after = self.clone();
        for step in steps {
            after.apply(step).ok()?;
        }
        Some(self.consequences(&after, action, before_scores))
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
                        .march
                        .as_ref()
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
    fn consequences(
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
            (preview.removed, preview.flips) = self.bribe_changes();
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
        self.project_sequence(after, &mut preview);
        if manifesto::is_placement(action) {
            preview.placement_available_forces = self.manifesto_available_forces_preview(after);
        } else if let Some((_, rally_action)) = paid_rally::payment(action) {
            preview.placement_available_forces = self.paid_rally_placement(after, rally_action);
        } else if action == paid_rally::EXCHANGE_COMMIT {
            if let Some(pending) = self
                .paid_rally
                .as_ref()
                .and_then(|r| r.pending_exchange.as_ref())
            {
                preview.placement_available_forces =
                    self.paid_rally_placement(after, pending.action());
            }
        } else if self.lists_unavailable(after, action) {
            preview.unavailable = self.unavailable_after(after, action);
        }
        preview.assault = self.assault_preview(after, action);
        if self.construct_is_open() {
            preview.management = self.management_preview(after, action);
        } else if self.current_card == 17 && self.executing() == Some(Faction::Syndicate) {
            preview.management = self.syndicate_event_management_preview(after, action);
        }
        preview.notes = self.notes(after, action);
        preview.on_commit = self.on_commit(after, &preview, action);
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
                        && kind.sequence_box() == SequenceBox::Event)
            })
    }

    /// Whether a step's preview lists the choices it would leave unavailable: the steps
    /// inside an Operation, a removal or an Event that are not themselves its payment,
    /// placement or completion. A payment states its shortfall in its notes instead
    /// (R 3.1), and a completed action's next decision is the projection's.
    fn lists_unavailable(&self, after: &Game, action: &str) -> bool {
        let returns = action.starts_with("remove:") || action.starts_with("close-casino:");
        !(Self::commits_itself(action)
            || self.train_select_commits_immediately(action)
            || (after.m26_action_ended && !returns))
    }

    /// The payments, placements and completions whose preview states their own result
    /// (their notes or the projected Sequence of Play) instead of listing what they
    /// leave unavailable. `action_lists_tests` checks each is previewed and stated.
    fn commits_itself(action: &str) -> bool {
        manifesto::is_placement(action)
            || action == MANIFESTO_DECLINE
            || action == fangio_shaded::COMMIT
            || fangio::resolves(action)
            || the_twelve::resolves(action)
            || action.starts_with("rally:")
            || action.starts_with("infiltrate:") && action != infiltrate::CANCEL
            || cash_transfer::commits(action)
            || subvert::resolves(action)
            || transport::resolves(action)
            || air_strike::resolves(action)
            || reprisal::resolves(action)
            || paid_rally::payment(action).is_some()
            || Faction::from_pass_action(action).is_some()
            || matches!(
                action,
                assault::FINISH
                    | train::PLACE_CONFIRM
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
                    | construct::DECLINE_LAUNDER
                    | paid_rally::EXCHANGE_COMMIT
                    | paid_rally::FINISH
                    | paid_rally::DECLINE_LAUNDER
            )
            || Self::base_mix_commits_immediately(action)
            || action.starts_with(train::CIVIC_SPACE_PREFIX)
            || action.starts_with(garrison::ACTIVATE_PREFIX)
            || action.starts_with(garrison::ASSAULT_PREFIX)
            || action.starts_with(sweep::ACTIVATE_PREFIX)
            || Self::assault_payment_space(action).is_some()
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
        let suffix = |c: &Choice| {
            c.id.split_once(':')
                .map_or(String::new(), |(_, a)| a.to_owned())
        };
        let mut unavailable = vec![];
        for choice in menu.decision_choices().iter().filter(|c| c.supported) {
            let name = suffix(choice);
            if name == action {
                continue;
            }
            let now = later.iter().find(|c| suffix(c) == name);
            if now.is_none_or(|c| !c.supported) {
                unavailable.push(Unavailable {
                    choice: name,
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
            Some(space) if Self::is_construct_action(action) => {
                format!("{} in {}", choice.label, space.name)
            }
            _ => choice.label.clone(),
        }
    }
    /// The facts a preview states besides its computed changes, with rule references.
    /// Each decision family states its own, and a step no family claims states none,
    /// except that a step making 26July's first effect during its Terror also states
    /// that going back to the action choice ends (local policy, #58).
    fn notes(&self, after: &Game, action: &str) -> Vec<Note> {
        if action == fangio_shaded::COMMIT {
            return self
                .fangio_shaded_notes(after)
                .into_iter()
                .map(Note::from)
                .collect();
        }
        let mut notes = said::Notes::default();
        if manifesto::is_placement(action) {
            notes.extend(self.manifesto_placement_notes(after));
        } else if let Some(faction) = Faction::from_pass_action(action) {
            notes.extend(self.pass_notes(faction, after));
        } else if action == "end-terror" {
            notes.extend(self.end_terror_notes());
        } else if matches!(action, "event:shaded" | "resolve-shaded") {
            notes.extend(self.shaded_event_notes(after, action));
        } else if action.starts_with("rally:") {
            notes.push("The free Rally adds no eligibility penalty (R 5.5).");
            if let Some(next) = after.next() {
                notes.push(format!(
                    "{} becomes {} (Pass or Operation with or without a Special Activity; R 2.3.4).",
                    next.faction.name(),
                    next.role
                ));
            }
        } else if action.starts_with("terror:") {
            notes.push(Note::of(
                NoteKind::Procedure,
                format!("R 3.3.4: pay 1 Resource, {TERROR_EFFECTS}."),
            ));
        } else if after.infiltrated() && !self.infiltrated() {
            if after.rally_payment_owed() {
                notes.push("26July still owes a paid Rally space (R 4.1).");
            } else if after.march.as_ref().is_some_and(|march| !march.has_moved()) {
                notes.push("26July still owes a March destination (R 4.1).");
            }
        } else if after.subverted() && !self.subverted() {
            if after.rally_payment_owed() {
                notes.push("Directorio still owes a paid Rally space (R 4.1).");
            } else if after.march.as_ref().is_some_and(|march| !march.has_moved()) {
                notes.push("Directorio still owes a March destination (R 4.1).");
            }
        } else if after.government_special_activity().is_some()
            && self.government_special_activity().is_none()
        {
            if let Some(owed) = after.government_activity_owed_note() {
                notes.push(owed);
            }
        } else if let Some(rally) = self.paid_rally_notes(after, action) {
            notes.extend(rally);
        } else if let Some(cash) = self.cash_transfer_notes(after, action) {
            notes.extend(cash);
        } else if let Some(construct) = self.construct_notes(after, action) {
            notes.extend(construct);
        } else if let Some(train) = self.train_notes(after, action) {
            notes.extend(train);
        } else if let Some(garrison) = self.garrison_notes(after, action) {
            notes.extend(garrison);
        } else if let Some(sweep) = self.sweep_notes(after, action) {
            notes.extend(sweep);
        } else if let Some(assault) = self.assault_notes(after, action) {
            notes.extend(assault);
        } else if self.current_card == 21 {
            // Fangio's Event: its shifts, and Government's removals before them.
            if action.starts_with("remove:") {
                notes.push("R 1.4.1: after Done, Fangio uses the remaining pieces.");
                notes.extend(self.holder_return_notes(action));
                notes.extend(self.fangio_removal_notes(after));
            } else {
                notes.extend(self.fangio_notes(after, action));
            }
        } else if self.current_card == 20 {
            notes.extend(self.twelve_notes(after, action));
        } else if let Some(note) = self.manifesto_removal_note(after, action) {
            notes.push(note);
        } else if let Some(note) = self.card_17_return_note(action) {
            notes.push(note);
        }
        if !self.effect
            && after.effect
            && self.action == ActionChoice::Terror
            && !after.m26_action_ended
        {
            notes.push("This is the first effect: going back to the action choice ends (local policy, #58).");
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

    /// End Terror's notes: whether Directorio may then execute card 17's Event, a Terror
    /// that resolved no space, the withdrawn request and the Back still offered.
    fn end_terror_notes(&self) -> Vec<Note> {
        let mut notes = said::Notes::default();
        if self.kidnap.is_some() {
            notes.push(Note::of(NoteKind::Event, format!("After a Special Activity, Directorio may execute card 17's Event, either text (R 2.3.4, 5.2). Shaded: \"{CARD_17_SHADED}\"")));
        } else {
            notes.push(Note::of(NoteKind::NoEvent, "No Event for Directorio: it follows only an Operation with Special Activity (R 2.3.4)."));
        }
        // 26July's Ineligibility and the withdrawn request are items (`on_commit`).
        if matches!(self.transfer, Some(Transfer::Authorizing { .. })) {
            notes.push(Note::of(
                NoteKind::PendingRequest,
                "Nothing moves: the withdrawn request transfers no Resources.",
            ));
        }
        if self.may_go_back() {
            notes.push("No Terror effect has happened yet: Back to the action choice is still offered instead (local policy, #58), and any Resource transfer already made stays (R 1.5.1).");
        }
        notes.into_vec()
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
            notes.push(
                "The Event costs 0 Resources. After eligibility is adjusted (R 2.3.7), card 18 stays in preview.".into(),
            );
        }
        notes
    }

    /// A return of own pieces on card 17 outside the Operations whose families state
    /// their own notes in [`Game::notes`] (paid Rally, Construct, Assault): an open Casino
    /// closing in place, a removal during card 17's Event, or 26July's removal during its
    /// Terror (R 1.4.1, 1.4.5).
    fn card_17_return_note(&self, action: &str) -> Option<&'static str> {
        if self.current_card != 17 {
            return None;
        }
        if action.starts_with("close-casino:") {
            return Some(
                "R 1.4.1, 1.4.5: the open Casino closes in place and no longer counts for Control or Syndicate's open Casinos.",
            );
        }
        if !action.starts_with("remove:") {
            return None;
        }
        if self.event.is_some() {
            Some("R 1.4.1: the returned pieces go to Available Forces.")
        } else if self.action == ActionChoice::Terror && !self.m26_action_ended {
            Some(if action.ends_with(":1") {
                "R 1.4.1: the piece returns to Available. Earlier Terror markers, support shifts and Kidnap results stay."
            } else {
                "R 1.4.1: the pieces return to Available. Earlier Terror markers, support shifts and Kidnap results stay."
            })
        } else {
            None
        }
    }
    /// What a Kidnap roll in Santiago could take from current Resources (R 4.3.3).
    fn stakes(&self) -> KidnapStakes {
        let government = self.resources[Faction::Government.index()];
        let mut proceeds: Vec<u8> = (1..=6).map(|die| die.min(government)).collect();
        proceeds.dedup();
        KidnapStakes {
            space: KIDNAP_SPACE.into(),
            target: Faction::Government,
            government,
            minimum: proceeds[0],
            proceeds,
            commits_santiago: self
                .spaces
                .iter()
                .any(|s| s.id == KIDNAP_SPACE && s.terror == 0),
        }
    }
    /// Opening Kidnap and its roll: the target, the possible proceeds and their
    /// guaranteed minimum from current Resources, the owed Santiago Terror and card 17's
    /// Event for Directorio. Only facts certain before the roll are stated.
    /// The roll's preview also lists what rolling commits as items (spec #353): the
    /// proceeds the die can take, and Santiago's reserved Resource and Guerrilla when
    /// the roll owes its Terror. Opening commits neither, so its notes state them.
    fn kidnap_stakes(&self, action: &str) -> Preview {
        let stakes = self.stakes();
        let (government, commits_santiago) = (stakes.government, stakes.commits_santiago);
        let roll = action == "kidnap:roll";
        let mut preview = Preview {
            on_commit: if roll {
                vec![stakes.roll_item()]
            } else {
                vec![]
            },
            kidnap: Some(stakes),
            ..Preview::default()
        };
        let mut notes = said::Notes::default();
        notes.push(Note::of(NoteKind::Procedure, format!(
            "R 4.3.3: roll a die and take that many Resources from Government, which has {government}; once it runs out, no more is taken."
        )));
        if action == "kidnap" {
            notes.push(
                "Opening rolls nothing: Cancel leaves the match and its randomness unchanged.",
            );
        }
        if commits_santiago {
            // The roll commits the reservation, so it is an item; opening only states it.
            if roll {
                preview.on_commit.push(ResultItem::new(
                    "1 Resource and Santiago's last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)",
                ));
                notes.push(Note::of(NoteKind::OwesTerror, "Rolling before Santiago's Terror owes it, under the accepted commitment policy (local, not a publisher ruling); End Terror is refused until it resolves."));
            } else {
                notes.push(Note::of(NoteKind::OwesTerror, "Rolling before Santiago's Terror owes it, under the accepted commitment policy (local, not a publisher ruling): 1 Resource and Santiago's last Underground Guerrilla stay reserved, and End Terror is refused until it resolves."));
            }
            preview.unavailable.push(Unavailable {
                choice: "end-terror".into(),
                label: "End Terror".into(),
                reason: SANTIAGO_OWED.into(),
            });
        }
        notes.push(Note::of(NoteKind::Event, format!("End Terror then records Operation + Special Activity: Directorio may execute card 17's Event, either text (R 2.3.4, 5.2). Shaded: \"{CARD_17_SHADED}\"")));
        if !self.effect {
            notes.push("The roll is the first effect: going back to the action choice ends (local policy, #58).");
            preview.unavailable.push(Unavailable {
                choice: "back-to-choice".into(),
                label: "Back to the action choice".into(),
                reason: "No longer offered.".into(),
            });
        }
        preview.notes = notes.into_vec();
        preview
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
        let Some(EventProgress::Rally(rally)) = &self.event else {
            return None;
        };
        self.event_executor
            .filter(|&executor| self.current_card == 17 && executor != rally.beneficiary)
    }

    /// The other faction executing while `executing` does, if there are two.
    pub(crate) fn also_executing(&self) -> Option<Faction> {
        let executor = self.free_rally_executor()?;
        let Some(EventProgress::Rally(rally)) = &self.event else {
            return None;
        };
        Some(if self.executing() == Some(executor) {
            rally.beneficiary
        } else {
            executor
        })
    }

    /// The Operation now open and the faction that executes it, or `None` while none is open.
    /// Who executes, who is next and which Special Activity is committed all read it
    /// (`CODING_STANDARDS.md`, "One authority").
    fn open_operation(&self) -> Option<(ActiveOperation, Faction)> {
        let operation = self.active_operation()?;
        let faction = match operation {
            ActiveOperation::Terror26July => Faction::M26,
            ActiveOperation::DirectorioTerror => Faction::Directorio,
            ActiveOperation::Attack => self.attack?.faction(),
            ActiveOperation::March => self.march.as_ref()?.faction,
            ActiveOperation::PaidRally => self.paid_rally.as_ref()?.faction,
            ActiveOperation::GovernmentTrain
            | ActiveOperation::GovernmentGarrison
            | ActiveOperation::GovernmentSweep
            | ActiveOperation::GovernmentAssault => Faction::Government,
            ActiveOperation::SyndicateConstruct => Faction::Syndicate,
        };
        Some((operation, faction))
    }

    /// The faction executing now: an open Operation's or an open Event's. Syndicate still
    /// executes while its Finish asks about Cash, though its Operation is no longer open.
    pub(crate) fn executing(&self) -> Option<Faction> {
        if let Some((_, faction)) = self.open_operation() {
            return Some(faction);
        }
        if self.cash_ask.is_some() {
            return Some(Faction::Syndicate);
        }
        self.executing_event()
    }

    /// The faction executing the open Event. During card 17's free Rally that is the one
    /// making it, or the Event's executor while its own removal or transfer is open (#737).
    fn executing_event(&self) -> Option<Faction> {
        match self.current_card {
            17 => match self.event.as_ref()? {
                EventProgress::ExecuteShaded | EventProgress::ChooseRallyBeneficiary => {
                    self.event_executor
                }
                EventProgress::Rally(rally) => {
                    Some(self.side_decision().unwrap_or(rally.beneficiary))
                }
                EventProgress::Complete(_) => None,
            },
            19 => {
                self.manifesto.as_ref()?.pending()?;
                Some(manifesto::EXECUTOR)
            }
            20 => self.the_twelve_open().then_some(the_twelve::EXECUTOR),
            21 => (self.fangio_shaded_open() || self.fangio_open()).then_some(fangio::EXECUTOR),
            _ => None,
        }
    }
    /// The order the current card prints (R 2.3.2).
    fn printed_order(&self) -> [Faction; 4] {
        cards::printed_order(self.current_card)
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
        matches!(
            self.event.as_ref().and_then(EventProgress::outcome),
            Some(EventOutcome::Shaded { .. })
        )
    }

    /// The current card's R 2.3.7 adjustment once its Sequence of Play has settled.
    fn card_adjustment(&self) -> Option<[CardEndEligibility; 4]> {
        self.sequence
            .adjustment(self.printed_order(), self.event_eligibility())
    }

    /// Whether `card` is current and settled.
    fn card_complete(&self, card: u8) -> bool {
        self.current_card == card && self.card_adjustment().is_some()
    }

    pub(crate) fn card_19_complete(&self) -> bool {
        self.card_complete(19)
    }

    pub(crate) fn card_20_complete(&self) -> bool {
        self.card_complete(20)
    }

    pub(crate) fn card_21_complete(&self) -> bool {
        self.card_complete(21)
    }

    pub(crate) fn card_22_complete(&self) -> bool {
        self.card_complete(22)
    }

    /// Records a finished paid Rally (R 3.3.1), with Infiltrate, Subvert, Profit, Muscle or
    /// Bribe when used on card 17. Otherwise on card 17 its box comes from the card's
    /// Sequence of Play (R 2.3.4–5): Operation Only as 1st Eligible, Limited Operation
    /// after an Operation, and the Operation + Special Activity box after an Event (the
    /// card-20 local policy #521 extends). Cards 19 and 21 keep Operation Only for
    /// Directorio's Rally after an Event, and card 22's Rally is 1st Eligible.
    fn record_paid_rally(&mut self, faction: Faction) {
        if self.record_with_infiltrate(faction, Operation::Rally)
            || self.record_with_subvert(faction, Operation::Rally)
        {
            return;
        }
        let kind = if let Some(activity) = self.syndicate_activity_committed() {
            // Syndicate's Rally with a Special Activity on card 17 (R 2.3.4, 4.1; #556).
            CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Rally,
                special_activity: Some(activity),
            }
        } else if self.current_card == 17 {
            self.sequence.operation_without_activity(Operation::Rally)
        } else {
            CardActionKind::OperationOnly(Operation::Rally)
        };
        self.sequence.record(faction, kind);
    }

    /// Records a completed Event on the current card (R 5.1–5.2).
    fn record_event(&mut self, faction: Faction, text: Option<EventText>) {
        self.sequence.record(faction, CardActionKind::Event(text));
    }

    /// Records 26July's Manifesto once every faction's placement decision is in. The
    /// card is single-text (R 5.1).
    fn record_manifesto_if_complete(&mut self) {
        if self.manifesto.as_ref().is_some_and(Manifesto::complete) {
            self.record_event(manifesto::EXECUTOR, None);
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

    /// The faction Syndicate's 2nd Eligible Pass on card 20 or 22 hands its role to. A
    /// prospective Pass reads the same record as a recorded one, so settlement can ask
    /// without going through the Eligibility observation (R 2.3.3).
    fn syndicate_pass_successor(&self) -> Option<Faction> {
        if !matches!(self.current_card, 20 | 22)
            || !self
                .sequence
                .first_non_pass()
                .is_some_and(|a| a.faction != Faction::Syndicate)
        {
            return None;
        }
        self.pass_successor(Faction::Syndicate)
    }

    /// Whether card 17 has settled. Later cards keep card 17 settled.
    pub(crate) fn card_17_settled(&self) -> bool {
        self.current_card > 17 || self.sequence.settled(CARD_17_ORDER)
    }

    pub(crate) fn card_17_complete(&self) -> bool {
        self.current_card == 17 && self.card_17_settled()
    }

    /// Whether `faction`'s Rally is in card 17's action record ([`rally_recorded`]).
    pub(crate) fn card_17_rally_recorded(&self, faction: Faction) -> bool {
        self.current_card == 17 && rally_recorded(self.sequence.actions(), faction)
    }

    /// Whether this build plays on from card 18's opening: card 17 settled after
    /// 26July's Terror with Kidnap and Directorio's 2nd Eligible Event, leaving
    /// Government 1st Eligible and Syndicate 2nd Eligible. Every other settled card 17
    /// advances to card 18's opening decision, where this build stops (#545). Card 17's
    /// action, Kidnap and Event stay recorded through card 18, so this reads the same
    /// before and after the advance.
    pub(crate) fn pact_plays_on(&self) -> bool {
        let pact_opening = match self.current_card {
            17 => self
                .card_adjustment()
                .map(|results| results.map(|r| r.eligible)),
            18 => Some(self.sequence.opening()),
            _ => None,
        };
        pact_opening == Some([true, false, false, true])
            && self.action == ActionChoice::Terror
            && self.kidnap.is_some()
            && self.event_executor == Some(Faction::Directorio)
            && self
                .event
                .as_ref()
                .and_then(EventProgress::outcome)
                .is_some()
    }

    /// Card 18's opening decision when this build stops there (#545).
    fn pact_stops(&self) -> bool {
        self.current_card == 18 && !self.pact_plays_on()
    }

    pub(crate) fn eligibility(&self) -> Eligibility {
        let card = self.current_card;
        let order = self.printed_order();
        let (first, second) = self.sequence.roles(order);
        let next_card = self.card_adjustment();
        let event = self.event_eligibility();
        let box_of = |faction| self.sequence.sequence_box(faction);
        // Card 17's shaded text keeps 26July Ineligible through card 18 (R 5.2).
        let event_restriction = (self.card_17_shaded()
            && (card == 17 || (card == 18 && next_card.is_none())))
        .then_some(EligibilityRestriction {
            faction: Faction::M26,
            through_card: 18,
        });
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
            // The track draws no box for Directorio's paid Rally on card 19 or 21;
            // Directorio's Pass on card 21 has one.
            directorio_box: box_of(Faction::Directorio)
                .filter(|&b| !matches!(card, 19 | 21) || b == SequenceBox::Pass),
            card_actions: self.sequence.actions().to_vec(),
            m26_next_card: if event == EventEligibility::MakesIneligible(Faction::M26) {
                Some(false)
            } else {
                self.sequence
                    .action_of(Faction::M26)
                    // Raúl's Rally states 26July's Eligibility only in the card-end
                    // adjustment, which the Action report's wording relies on.
                    .filter(|kind| card != 22 || kind.is_pass())
                    .map(|kind| {
                        kind.is_pass()
                            || (event == EventEligibility::RetainsExecutor
                                && kind.sequence_box() == SequenceBox::Event)
                    })
            },
            next_card,
            event_restriction,
            event_started: match card {
                17 => {
                    self.event.is_some()
                        || self
                            .paid_rally
                            .as_ref()
                            .is_some_and(|rally| rally.faction == Faction::Directorio)
                }
                19 => self.manifesto.is_some(),
                _ => false,
            },
        }
    }
    /// Local policy (#58): back to the action choice until the first effect, from the
    /// Operation menu or while a Transfer request awaits another faction.
    fn may_go_back(&self) -> bool {
        self.action == ActionChoice::Terror
            && !self.m26_action_ended
            && self.executing().is_some()
            && self.removal.is_none()
            && !self.kidnap_open
            && !self.effect
            && match self.transfer {
                None => true,
                Some(Transfer::Authorizing { giver, .. }) => giver != Faction::M26,
                Some(Transfer::Selecting { .. }) => false,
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
    /// Who decides now: the Cash owner Syndicate's Finish asks, a pending giver, the
    /// executor of a Manifesto side decision, the faction placing under the Manifesto, or
    /// the owner of another open action.
    pub(crate) fn owner(&self) -> Faction {
        if let Some(asked) = self.cash_asked() {
            asked
        } else if let Some(Transfer::Authorizing { giver, .. }) = self.transfer {
            giver
        } else if self.directorio_terror.is_some() {
            self.assassination_owner().unwrap_or(Faction::Directorio)
        } else if self.train_open() || self.garrison_open() || self.sweep_open() {
            Faction::Government
        } else if let Some(rally) = self.paid_rally.as_ref().filter(|rally| !rally.finished) {
            rally.faction
        } else if let Some(handoff) = self.operation_only_handoff() {
            handoff.faction
        } else if self.current_card == 22 {
            if self.construct_is_open() || self.card_22_complete() {
                Faction::Syndicate
            } else {
                self.eligibility().first
            }
        } else if self.fangio_resolved() {
            self.eligibility()
                .second
                .expect("Directorio is 2nd Eligible on card 21")
        } else if self.current_card == 21 {
            if self.fangio_shaded_resolved() {
                self.eligibility()
                    .second
                    .expect("Directorio is 2nd Eligible on card 21")
            } else {
                self.eligibility().first
            }
        } else if self.the_twelve_resolved() {
            self.eligibility()
                .second
                .expect("Syndicate or Government is 2nd Eligible")
        } else if self.current_card == 20 {
            self.eligibility().first
        } else if self.current_card != 17
            && let Some(rally) = &self.paid_rally
        {
            rally.faction
        } else if self.current_card == 19 {
            if self.removal.is_some() || self.transfer.is_some() {
                return Faction::M26;
            }
            self.manifesto
                .as_ref()
                .map_or(manifesto::EXECUTOR, |manifesto| {
                    manifesto.pending().unwrap_or(Faction::Directorio)
                })
        } else if self.current_card == 18 {
            if self.syndicate_responded() {
                Faction::Syndicate
            } else {
                self.eligibility().first
            }
        } else if let Some(EventProgress::Rally(rally)) = &self.event {
            self.side_decision().unwrap_or(rally.beneficiary)
        } else if self.event.as_ref().is_some_and(EventProgress::pending) {
            self.event_executor
                .expect("pending card 17 Event has an executor")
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
            accompanies: None,
            remedies: vec![],
            refusal: None,
            site: None,
            preview: None,
            rule_notes: vec![],
        }
    }
}

/// 26July's eight 1st Eligible Operation and Special Activity rows (R 3.3.1–3.3.4,
/// 4.3.1–4.3.3).
#[derive(Clone, Copy)]
enum M26FirstAction {
    Rally,
    RallyInfiltrate,
    March,
    MarchInfiltrate,
    Attack,
    AttackAmbush,
    Terror,
    TerrorKidnap,
}

/// Card-specific presentation and availability for one of 26July's eight shared rows.
struct M26FirstRow {
    label: String,
    /// Why the row is refused, or `None` where it is offered.
    refusal: Option<Refusal>,
    rule: &'static str,
    said: Said,
    remedies: Vec<String>,
}

/// Single production definition of 26July's eight 1st Eligible Operation and Special
/// Activity rows: order, action ID, base label and accompanying Operation (R 4.3.1–4.3.3).
const M26_FIRST_ACTIONS: [(M26FirstAction, &str, &str, Option<&str>); 8] = [
    (M26FirstAction::Rally, "rally", "Rally · Operation", None),
    (
        M26FirstAction::RallyInfiltrate,
        "rally:infiltrate",
        "Infiltrate · with Rally",
        Some("rally"),
    ),
    (M26FirstAction::March, "march", "March · Operation", None),
    (
        M26FirstAction::MarchInfiltrate,
        "march:infiltrate",
        "Infiltrate · with March",
        Some("march"),
    ),
    (M26FirstAction::Attack, "attack", "Attack · Operation", None),
    (
        M26FirstAction::AttackAmbush,
        "attack:ambush",
        "Ambush · with Attack",
        Some("attack"),
    ),
    (M26FirstAction::Terror, "terror", "Terror · Operation", None),
    (
        M26FirstAction::TerrorKidnap,
        "terror:kidnap",
        "Kidnap · with Terror",
        Some("terror"),
    ),
];

/// The rule of each of 26July's rows as 1st Eligible on card 17. The table cites it
/// beside the row offered, and while 26July executes the row it chose (#508).
const OPENING_RULES: [(&str, &str); 11] = [
    ("pass", Game::pass_rule(false)),
    ("event:unshaded", "R 2.3.4, 5.2"),
    ("event:shaded", "R 2.3.4, 5.2"),
    ("rally", "R 3.3.1"),
    ("rally:infiltrate", "R 4.1, 4.3.1"),
    ("march", "R 3.3.2"),
    ("march:infiltrate", "R 4.1, 4.3.1"),
    ("attack", "R 3.3.3"),
    ("attack:ambush", "R 4.1, 4.3.2"),
    ("terror", "R 3.3.4"),
    ("terror:kidnap", "R 4.1, 4.3.3"),
];

/// The rule of 26July's card-17 opening row `action`, such as "R 3.3.4" for Terror.
pub fn opening_rule(action: &str) -> Option<&'static str> {
    OPENING_RULES
        .iter()
        .find(|(row, _)| *row == action)
        .map(|(_, rule)| *rule)
}

/// The rule of a row in [`OPENING_RULES`].
fn opening_row_rule(action: &str) -> &'static str {
    opening_rule(action).expect("each opening row has its rule")
}

impl Game {
    /// 26July's eight 1st Eligible Operation and Special Activity rows in Living Rules
    /// order, with revision-bound `accompanies` links (R 3.3.1–3.3.4, 4.3.1–4.3.3).
    fn m26_first_operations_and_activities(
        &self,
        mut row: impl FnMut(M26FirstAction, &'static str) -> M26FirstRow,
    ) -> [Choice; 8] {
        M26_FIRST_ACTIONS.map(|(action, id, base_label, accompanies)| {
            let entry = row(action, base_label);
            let offered = entry.refusal.is_none();
            let mut choice = self.offer(id, entry.label, offered, entry.rule, entry.said);
            choice.accompanies = accompanies.map(|op| format!("{}:{op}", self.revision));
            choice.remedies = entry.remedies;
            choice.refusal = entry.refusal;
            choice
        })
    }
    /// 26July's complete option set as 1st Eligible on card 17 (R 2.3.4): Pass, the
    /// Event's two texts and its four Operations, each Special Activity under the
    /// Operations it may accompany (R 4.3.1–4.3.3).
    fn opening_choices(&self) -> Vec<Choice> {
        let balance = self.resources[Faction::M26.index()];
        let after_pass = Self::pass_balance(Faction::M26, balance);
        let mut choices = vec![
            self.offer(
                "pass",
                format!("Pass · +{} ({balance} → {after_pass})", resources(after_pass - balance)),
                true,
                opening_row_rule("pass"),
                "26July gains 1 Resource up to the cap of 49 and stays Eligible (R 1.8, 2.3.3). Directorio becomes 1st Eligible.",
            ),
            self.offer(
                "event:unshaded",
                "Event · unshaded",
                true,
                opening_row_rule("event:unshaded"),
                Said::words("26July's opening decision.").cites().then(format!(
                    "Card 17, Vet trains guerrillas: {CARD_17_UNSHADED} 26July chooses the beneficiary. That faction directs the free Rally at 0 Resources (R 5.1, 5.5)."
                )),
            ),
            self.offer(
                "event:shaded",
                "Event · shaded",
                true,
                opening_row_rule("event:shaded"),
                Said::words("26July's opening decision.").cites().then(format!(
                    "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} 0 Resources. Already Active Guerrillas stay Active."
                )),
            ),
        ];
        choices.extend(self.m26_first_operations_and_activities(|action, label| {
            match action {
                M26FirstAction::Rally => M26FirstRow {
                    label: label.to_owned(),
                    refusal: None,
                    rule: opening_row_rule("rally"),
                    said: Said::colon(
                        "pay 1 Resource in each selected Neutral or Opposition City or Province to place or conceal 26July forces. Choose Infiltrate during Rally if its conditions are met. While 26July executes Rally, Resource transfers are open (R 1.5.1; offering them from this choice is local policy). Going back to this choice is allowed until the first effect (local policy).",
                    ),
                    remedies: vec![],
                },
                M26FirstAction::RallyInfiltrate => M26FirstRow {
                    label: label.to_owned(),
                    refusal: Some(Refusal::EarlierStep),
                    rule: opening_row_rule("rally:infiltrate"),
                    said: Said::stop("Choose Rally, then Infiltrate before Finish Rally when a legal target and an affordable or played Rally space are available."),
                    remedies: vec!["Choose Rally and fund its first space".into()],
                },
                M26FirstAction::March => {
                    let offer = self.march_offer(Faction::M26, false);
                    M26FirstRow {
                        label: offer.label,
                        refusal: offer.refusal,
                        rule: offer.rule,
                        said: offer.said,
                        remedies: offer.remedies,
                    }
                }
                M26FirstAction::MarchInfiltrate => M26FirstRow {
                    label: label.to_owned(),
                    refusal: Some(Refusal::EarlierStep),
                    rule: opening_row_rule("march:infiltrate"),
                    said: Said::stop("Choose March, then Infiltrate before Finish March. A target needs Underground 26July Guerrillas in or adjacent to it. Move groups first to open a target."),
                    remedies: vec!["Choose March".into()],
                },
                M26FirstAction::Attack => M26FirstRow {
                    label: label.to_owned(),
                    refusal: None,
                    rule: opening_row_rule("attack"),
                    said: Said::stop("Pay 1 Resource per selected space. Roll for Attack or choose Ambush. On success, remove or close two targeted enemy pieces if possible. Funding is available during execution."),
                    remedies: vec![],
                },
                M26FirstAction::AttackAmbush => M26FirstRow {
                    label: format!("{label} · offered once chosen"),
                    refusal: Some(Refusal::EarlierStep),
                    rule: opening_row_rule("attack:ambush"),
                    said: Said::stop("Choose Attack and select a space with an Underground 26July Guerrilla to use Ambush there before resolution."),
                    remedies: vec!["Choose Attack and pay for Santiago".into()],
                },
                M26FirstAction::Terror => M26FirstRow {
                    label: label.to_owned(),
                    refusal: None,
                    rule: opening_row_rule("terror"),
                    said: Said::colon(format!(
                        "in each selected space pay 1 Resource, {TERROR_EFFECTS}. While 26July executes Terror, Resource transfers are open (R 1.5.1; offering them from this choice is local policy). Going back to this choice is allowed until the first effect (local policy)."
                    )),
                    remedies: vec![],
                },
                M26FirstAction::TerrorKidnap => M26FirstRow {
                    label: format!("{label} · offered once chosen"),
                    refusal: Some(Refusal::EarlierStep),
                    rule: opening_row_rule("terror:kidnap"),
                    said: Said::colon("Kidnap accompanies Terror in a space selected for that Terror, here Santiago. Choose Terror; Kidnap is then offered."),
                    remedies: vec!["Choose Terror".to_owned()],
                },
            }
        }));
        choices
    }
    /// The 1st Eligible menu on Sierra Maestra Manifesto (R 2.3.4).
    fn manifesto_choices(&self) -> Vec<Choice> {
        const ABSENT: &str =
            "Listed so the option set is complete; not in this task, so it cannot be chosen here.";
        let balance = self.resources[Faction::M26.index()];
        let after_pass = Self::pass_balance(Faction::M26, balance);
        let mut choices = vec![
            self.offer(
                "pass",
                format!(
                    "Pass · +{} ({balance} → {after_pass})",
                    resources(after_pass - balance)
                ),
                false,
                Self::pass_rule(false),
                Said::words(
                    "26July would gain 1 Resource up to the cap of 49 and remain Eligible.",
                )
                .cites()
                .then("Pass is outside this continuation."),
            )
            .refused_as(Refusal::NotBuilt),
            self.offer(
                MANIFESTO_EVENT,
                "Event",
                true,
                "R 2.3.4, 5.1",
                cards::MANIFESTO,
            ),
        ];
        choices.extend(self.m26_first_operations_and_activities(|action, label| {
            let (rule, said) = match action {
                M26FirstAction::Rally => (
                    "R 3.3.1",
                    Said::colon("Rally places or flips 26July Guerrillas or a Base.").then(ABSENT),
                ),
                M26FirstAction::RallyInfiltrate | M26FirstAction::MarchInfiltrate => (
                    "R 4.1, 4.3.1",
                    Said::colon("Infiltrate accompanies Rally or March.").then(ABSENT),
                ),
                M26FirstAction::March => (
                    "R 3.3.2",
                    Said::colon("March moves 26July Guerrillas.").then(ABSENT),
                ),
                M26FirstAction::Attack => (
                    "R 3.3.3",
                    Said::colon("Attack rolls to remove enemy pieces.").then(ABSENT),
                ),
                M26FirstAction::AttackAmbush => (
                    "R 4.1, 4.3.2",
                    Said::colon("Ambush accompanies Attack.").then(ABSENT),
                ),
                M26FirstAction::Terror => (
                    "R 3.3.4",
                    Said::colon("Terror and its accompanying Special Activity Kidnap are outside this continuation."),
                ),
                M26FirstAction::TerrorKidnap => (
                    "R 4.1, 4.3.3",
                    Said::colon("Terror and its accompanying Special Activity Kidnap are outside this continuation."),
                ),
            };
            M26FirstRow {
                label: label.to_owned(),
                refusal: Some(Refusal::NotBuilt),
                rule,
                said,
                remedies: vec![],
            }
        }));
        choices
    }

    fn card_17_pass_choice(&self, faction: Faction, role: &str, next: Option<Faction>) -> Choice {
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
            None if self.event.is_some() => {
                "Card 17 ends and Eligibility is adjusted for Pact of Caracas.".into()
            }
            None => {
                "Card 17 ends without an Event and Eligibility is adjusted for Pact of Caracas."
                    .into()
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

    fn card_17_event_choices(&self, faction: Faction, role: &str) -> [Choice; 2] {
        let name = faction.name();
        [
            self.offer(
                "event:unshaded",
                "Event · unshaded",
                true,
                "R 2.3.4, 5.2",
                Said::words(format!("{name} may execute the unshaded Event as {role}."))
                    .cites()
                    .then(format!(
                        "Card 17, Vet trains guerrillas: {CARD_17_UNSHADED} {name} chooses the beneficiary. That faction directs the free Rally at 0 Resources (R 5.1, 5.5)."
                    )),
            ),
            self.offer(
                "event:shaded",
                "Event · shaded",
                true,
                "R 2.3.4, 5.2",
                Said::words(format!("{name} may execute the shaded Event as {role}."))
                    .cites()
                    .then(format!(
                        "Card 17, Mexico blocks training by Cuban expat: {CARD_17_SHADED} 0 Resources. Already Active Guerrillas stay Active."
                    )),
            ),
        ]
    }

    fn card_17_operations_and_activities(&self, faction: Faction) -> Vec<Choice> {
        match faction {
            Faction::Directorio => {
                // 1st Eligible, or 2nd Eligible after 26July's Event (R 2.3.4): a full
                // Rally, with or without Subvert (R 4.4.1).
                let record = if self.sequence.first_non_pass().is_some() {
                    "It is recorded in the Operation + Special Activity box (local policy, #523)"
                } else {
                    "Without Subvert it is recorded as Operation Only"
                };
                let rally = self.offer(
                    paid_rally::START,
                    "Rally · Operation",
                    true,
                    "R 3.3.1",
                    Said::colon("pay 1 Resource in each selected Neutral or Passive City or Province (not Active Support or Active Opposition) to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base. Subvert may accompany it (R 4.4.1).")
                        .then(format!("{record}. While Directorio executes Rally, Resource transfers are open (R 1.5.1). Going back to this choice is allowed until the first effect (local policy, #284).")),
                );
                self.directorio_operations_and_activities(rally).into()
            }
            Faction::Government => self
                .government_first_operations_and_activities(
                    self.train_opening(false),
                    self.garrison_opening(false),
                    self.sweep_opening(false),
                    self.assault_opening(),
                )
                .into(),
            // Construct (#525) or Rally (#556), with or without Profit, Muscle (#558) or Bribe (#559), as
            // 1st Eligible or after the 1st Eligible's Event (R 2.3.4, 4.1).
            Faction::Syndicate => {
                let mut choices: Vec<Choice> = self
                    .syndicate_operations(
                        false,
                        self.syndicate_rally_choice(),
                        self.plain_construct_choice(),
                    )
                    .into();
                choices.extend([
                    self.syndicate_activity_preview(
                        "profit",
                        "Profit · Special Activity",
                        "R 4.1, 4.5.1",
                        "choose Rally or Construct, then use Profit before, between or after its paid spaces to place Cash at open Casinos, or to gain Resources by closing Casinos or removing Syndicate Cash.",
                    ),
                    self.syndicate_activity_preview(
                        "muscle",
                        "Muscle · Special Activity",
                        "R 4.1, 4.5.3",
                        "choose Rally or Construct, then use Muscle before, between or after its paid spaces to move 1 or 2 Police to a City with an open Casino, or 1 or 2 Troops to a Province with an open Casino or to an economic center.",
                    ),
                    self.syndicate_activity_preview(
                        "bribe",
                        "Bribe · Special Activity",
                        "R 4.1, 4.5.4",
                        "choose Rally or Construct, then use Bribe before, between or after its paid spaces. In 1 space, for 3 Resources, it removes up to 2 cubes, removes or flips up to 2 Guerrillas, or removes another faction's Base.",
                    ),
                ]);
                choices
            }
            Faction::M26 => unreachable!("26July uses opening_choices on card 17"),
        }
    }

    fn card_17_first_choices(&self, faction: Faction) -> Vec<Choice> {
        if faction == Faction::M26 {
            return self.opening_choices();
        }
        let next = match faction {
            Faction::Directorio => Some(Faction::Government),
            Faction::Government => Some(Faction::Syndicate),
            Faction::Syndicate => None,
            Faction::M26 => unreachable!(),
        };
        let mut choices = vec![self.card_17_pass_choice(faction, "1st Eligible", next)];
        choices.extend(self.card_17_event_choices(faction, "1st Eligible"));
        choices.extend(self.card_17_operations_and_activities(faction));
        choices
    }

    pub(super) fn directorio_operations_and_activities(&self, rally: Choice) -> [Choice; 7] {
        const INSPECT: &str = "This build offers inspection only.";
        let inspect = |id: &str, label: &str, rule: &'static str, what: &str| {
            self.offer(id, label, false, rule, Said::colon(what).then(INSPECT))
                .refused_as(Refusal::NotBuilt)
        };
        let [march, attack, terror] = self.directorio_other_operations(false);
        [
            rally,
            march,
            attack,
            terror,
            if self.current_card == 17 {
                self.directorio_subvert_preview()
            } else {
                inspect(
                    "directorio:subvert",
                    "Subvert · Special Activity",
                    "R 4.1, 4.4.1",
                    "with Rally or March, in 1 Directorio-Controlled Province, add its Population to Directorio Resources and set it to Neutral.",
                )
            },
            if self.current_card == 17 {
                self.directorio_ambush_preview()
            } else {
                inspect(
                    "directorio:ambush",
                    "Ambush · Special Activity",
                    "R 4.1, 4.3.2, 4.4.2",
                    "with Attack, in 1 Attack space with an Underground Directorio Guerrilla, Activate 1 Underground Guerrilla only, succeed automatically without rolling (remove the 2 enemy pieces normally), and place 1 Available Directorio Guerrilla Underground as if a \"1\" had been rolled.",
                )
            },
            if self.current_card == 17 {
                self.directorio_assassinate_offer(false)
            } else {
                inspect(
                    directorio_terror::ASSASSINATE,
                    "Assassinate · Special Activity",
                    "R 4.1, 4.4.3",
                    "with Terror, in 1 Terror space where Directorio Guerrillas outnumber Police, remove or close any 1 enemy piece and commandeer any removed Cash.",
                )
            },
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

    fn directorio_ambush_preview(&self) -> Choice {
        let mut choice = self
            .offer(
            "directorio:ambush",
            "Ambush · Special Activity",
            false,
            "R 4.1, 4.3.2, 4.4.2",
            "Choose Ambush in a paid, unresolved Attack space with an Underground Directorio Guerrilla. Activate just one, succeed without a roll and place an Available Underground Guerrilla after removals.",
        )
        .refused_as(Refusal::Rules);
        choice.accompanies = Some(format!("{}:{}", self.revision, attack::DIRECTORIO_ATTACK));
        if self.balance_after_transfers(Faction::Directorio) > 0 {
            choice = choice.after_step("Choose Attack and pay for Havana");
        }
        choice
    }

    /// Directorio’s March, Attack and Terror offers in the earned role.
    fn directorio_other_operations(&self, limited: bool) -> [Choice; 3] {
        let inspect = |id: &str, label: &str, rule: &'static str, what: &str| {
            let (label, restriction) = if limited {
                (
                    format!("{label} · Limited Operation"),
                    "Limited to one space (R 2.3.5).",
                )
            } else {
                (format!("{label} · Operation"), "")
            };
            self.offer(
                id,
                label,
                false,
                rule,
                Said::colon(what)
                    .then(restriction)
                    .then("This build offers inspection only."),
            )
            .refused_as(Refusal::NotBuilt)
        };
        [
            if self.current_card == 17 {
                self.march_offer(Faction::Directorio, limited)
            } else {
                inspect(
                    "directorio:march",
                    "March",
                    "R 3.3.2",
                    "move Directorio Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province destination, or 0 for an economic center.",
                )
            },
            if self.current_card == 17 {
                self.offer(
                attack::DIRECTORIO_ATTACK,
                if limited { "Attack · Limited Operation" } else { "Attack · Operation" },
                true,
                "R 2.3.4–5, 3.3.3",
                if limited {
                    "Pay 1 Resource in one space with a Directorio Guerrilla and an enemy piece. Roll to resolve Attack. Limited to one space, with no Special Activity (R 2.3.5)."
                } else {
                    "Pay 1 Resource per space with a Directorio Guerrilla and an enemy piece. Roll to resolve Attack or choose Ambush in a qualifying unresolved space (R 4.4.2)."
                },
            )
            } else {
                inspect(
                    attack::DIRECTORIO_ATTACK,
                    "Attack",
                    "R 3.3.3",
                    "select spaces with a Directorio Guerrilla and an enemy piece; pay 1 Resource per space to Activate all Directorio Guerrillas there and roll to remove or close up to 2 enemy pieces.",
                )
            },
            if self.current_card == 17 {
                self.directorio_terror_offer(limited)
            } else {
                inspect(
                    directorio_terror::OPEN,
                    "Terror",
                    "R 3.3.4",
                    "select spaces with an Underground Directorio Guerrilla; pay 1 Resource per City or Province (0 for an economic center) to Activate 1 Guerrilla, place a Terror marker and shift toward Neutral (or Sabotage an economic center).",
                )
            },
        ]
    }

    /// Directorio's playable Limited Rally after 26July's Operation (R 2.3.4–5, 3.3.1).
    fn limited_rally_choice(&self) -> Choice {
        self.offer(
            paid_rally::LIMITED,
            "Rally · Limited Operation",
            true,
            "R 2.3.4–5, 3.3.1",
            Said::words("Choose one Neutral or Passive City or Province on the map and pay 1 Resource to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base. No Special Activity.")
                .cites()
                .then(format!("Finishing records Limited Operation and settles card 17 (R 2.3.7). Going back before the first effect, the one required payment and partial funding follow Limited Construct ({}).", paid_rally::LIMITED_POLICY)),
        )
    }

    fn card_17_second_choices(&self, faction: Faction, first_kind: CardActionKind) -> Vec<Choice> {
        let next = self.pass_successor(faction);
        if matches!(first_kind, CardActionKind::Event(_)) {
            let mut choices = vec![self.card_17_pass_choice(faction, "2nd Eligible", next)];
            choices.extend(self.card_17_operations_and_activities(faction));
            return choices;
        }
        let allow_event = first_kind.sequence_box() == SequenceBox::OperationWithSpecialActivity;
        if faction == Faction::Directorio {
            return self.directorio_choices(allow_event);
        }
        let mut choices = vec![self.card_17_pass_choice(faction, "2nd Eligible", next)];
        if allow_event {
            choices.extend(self.card_17_event_choices(faction, "2nd Eligible"));
        }
        if faction == Faction::Government {
            choices.extend(self.government_limited_operations());
            return choices;
        }
        // 26July is leftmost on card 17, and Directorio's menu is `directorio_choices`.
        debug_assert_eq!(faction, Faction::Syndicate);
        // The Limited Operation menu: Limited Rally (#556) and Limited Construct, as on
        // Raúl (#525), are playable (R 2.3.4–5).
        choices.extend(self.syndicate_operations(
            true,
            self.syndicate_limited_rally_choice(),
            self.limited_construct_choice(),
        ));
        choices.extend(self.voluntary_cash_transfer_choice());
        choices
    }

    /// Syndicate's playable Rally on card 17, as 1st Eligible or after the 1st Eligible's
    /// Event (R 2.3.4, 3.3.1). Profit, Muscle and Bribe are offered inside it (R 4.1,
    /// 4.5.1, 4.5.3, 4.5.4; #556, #558, #559).
    fn syndicate_rally_choice(&self) -> Choice {
        let record = if self.sequence.first_non_pass().is_some() {
            "It is recorded in the Operation + Special Activity box (local policy, #556)"
        } else {
            "Without a Special Activity it is recorded as Operation Only"
        };
        self.offer(
            paid_rally::SYNDICATE_START,
            "Rally · Operation",
            true,
            "R 3.3.1",
            Said::colon("pay 1 Resource in each selected City or Province, at any Support level, to place 1 Syndicate Guerrilla, or to flip all its Guerrillas there Underground where it has an open Casino. Profit, Muscle or Bribe may accompany it (R 4.5.1, 4.5.3, 4.5.4).")
                .then(format!("{record}. While Syndicate executes Rally, Resource transfers are open (R 1.5.1). Going back to this choice is allowed until the first effect (local policy, #284).")),
        )
    }

    /// Syndicate's playable Limited Rally after the 1st Eligible faction's Operation on
    /// card 17 (R 2.3.4–5, 3.3.1; #556).
    fn syndicate_limited_rally_choice(&self) -> Choice {
        self.offer(
            paid_rally::SYNDICATE_LIMITED,
            "Rally · Limited Operation",
            true,
            "R 2.3.4–5, 3.3.1",
            Said::words("Choose one City or Province on the map and pay 1 Resource to place 1 Syndicate Guerrilla, or to flip all its Guerrillas there Underground where it has an open Casino. No Special Activity.")
                .cites()
                .then(format!("Finishing records Limited Operation and settles card 17 (R 2.3.7). Going back before the first effect, the one required payment and partial funding follow Limited Construct ({}).", paid_rally::LIMITED_POLICY)),
        )
    }

    /// Directorio's menu as 2nd Eligible after 26July's Operation (R 2.3.4–5): Pass,
    /// the Event when that Operation had a Special Activity, and its Limited Rally, March,
    /// Attack and Terror.
    pub(super) fn directorio_choices(&self, allow_event: bool) -> Vec<Choice> {
        let mut choices = vec![self.card_17_pass_choice(
            Faction::Directorio,
            "2nd Eligible",
            self.pass_successor(Faction::Directorio),
        )];
        if allow_event {
            choices.extend(self.directorio_event_choices());
        }
        choices.push(self.limited_rally_choice());
        choices.extend(self.directorio_other_operations(true));
        choices
    }

    /// Directorio's two Event rows after 26July's Operation with a Special Activity
    /// (R 2.3.4, 5.2).
    fn directorio_event_choices(&self) -> Vec<Choice> {
        [
                (
                    "event:unshaded",
                    "Event · unshaded",
                    true,
                    "R 2.3.4, 5.2",
                    "Directorio chooses the beneficiary. That faction directs the Rally, at no Resource cost (R 5.1, 5.5).",
                ),
                (
                    "event:shaded",
                    "Event · shaded",
                    true,
                    "R 2.3.4, 5.2",
                    "0 Resources. Already Active Guerrillas stay Active.",
                ),
            ]
            .into_iter()
            .map(|(id, label, supported, rule, explanation)| {
                self.offer(id, label, supported, rule, explanation)
            })
            .collect()
    }
    fn the_twelve_choices(&self) -> Vec<Choice> {
        const INSPECT: &str = "This build offers inspection only.";
        let underground = |space: &Space| {
            space.pieces.iter().any(|piece| {
                piece.faction == Faction::M26
                    && piece.kind == Kind::Guerrilla
                    && piece.state == State::Underground
                    && piece.count > 0
            })
        };
        let has_underground = self.spaces.iter().any(underground);
        let ambush_space = self.spaces.iter().any(|space| {
            underground(space)
                && space
                    .pieces
                    .iter()
                    .any(|piece| piece.faction != Faction::M26 && piece.count > 0)
        });
        let kidnap_space = self
            .spaces
            .iter()
            .filter(|space| underground(space))
            .any(|space| {
                let city_or_center =
                    matches!(space.terrain, Terrain::City | Terrain::EconomicCenter);
                let has_open_casino = space.pieces.iter().any(|piece| {
                    piece.kind == Kind::Casino && piece.state == State::Open && piece.count > 0
                });
                let count = |faction, kind| {
                    space
                        .pieces
                        .iter()
                        .filter(|piece| piece.faction == faction && piece.kind == kind)
                        .map(|piece| u16::from(piece.count))
                        .sum::<u16>()
                };
                (city_or_center || has_open_casino)
                    && count(Faction::M26, Kind::Guerrilla)
                        > count(Faction::Government, Kind::Police)
            });
        let mut choices = vec![
            self.offer(
                "pass",
                "Pass",
                false,
                Self::pass_rule(false),
                Said::colon("26July gains 1 Resource, up to the limit, and stays Eligible.")
                    .then(INSPECT),
            )
            .refused_as(Refusal::NotBuilt),
            self.offer(
                "event:unshaded",
                "Event · unshaded",
                false,
                "R 2.3.4, 5.2",
                format!("{THE_TWELVE_UNSHADED} {INSPECT}"),
            )
            .refused_as(Refusal::NotBuilt),
            self.the_twelve_selection(THE_TWELVE_SHADED),
        ];
        choices.extend(self.m26_first_operations_and_activities(|action, label| {
            let (rule, what, status) = match action {
                M26FirstAction::Rally => (
                    "R 3.3.1",
                    "pay 1 Resource per Neutral or Opposition City or Province to place 26July forces or turn its Guerrillas Underground where it has a Base.",
                    "",
                ),
                M26FirstAction::RallyInfiltrate => (
                    "R 4.1, 4.3.1",
                    "Infiltrate in a space without Support that has or is adjacent to an Underground 26July Guerrilla. Rally can place or turn a Guerrilla Underground before Infiltrate.",
                    "",
                ),
                M26FirstAction::March => (
                    "R 3.3.2",
                    "move 26July Guerrillas to adjacent spaces. Pay 1 Resource per destination City or Province, or 0 for an Economic Center.",
                    "",
                ),
                M26FirstAction::MarchInfiltrate => (
                    "R 4.1, 4.3.1",
                    "Infiltrate in a space without Support that has or is adjacent to an Underground 26July Guerrilla.",
                    if has_underground {
                        ""
                    } else {
                        "Unavailable here. March cannot turn Active Guerrillas Underground, and none are Underground. "
                    },
                ),
                M26FirstAction::Attack => (
                    "R 3.3.3",
                    "pay 1 Resource per space with a 26July Guerrilla and an enemy piece to roll for removals.",
                    "",
                ),
                M26FirstAction::AttackAmbush => (
                    "R 4.1, 4.3.2",
                    "Ambush needs an Underground 26July Guerrilla in an Attack space before the Attack there resolves.",
                    if ambush_space {
                        ""
                    } else {
                        "Unavailable here. No Attack space has an Underground 26July Guerrilla. "
                    },
                ),
                M26FirstAction::Terror => (
                    "R 3.3.4",
                    "select spaces with an Underground 26July Guerrilla. Terror shifts a City or Province toward Active Opposition or Sabotages an Economic Center.",
                    if has_underground {
                        ""
                    } else {
                        "Unavailable here. No Terror space has an Underground 26July Guerrilla. "
                    },
                ),
                M26FirstAction::TerrorKidnap => (
                    "R 4.1, 4.3.3",
                    "select a Terror space where 26July Guerrillas outnumber Police. It must be a City, an Economic Center or contain an open Casino.",
                    if kidnap_space {
                        ""
                    } else {
                        "Unavailable here. No Terror space meets all Kidnap conditions. "
                    },
                ),
            };
            M26FirstRow {
                label: label.to_owned(),
                refusal: Some(Refusal::NotBuilt),
                rule,
                said: Said::colon(what).then(format!("{status}{INSPECT}")),
                remedies: vec![],
            }
        }));
        choices
    }

    fn advance_choice(&self) -> Choice {
        let title = titles::title(self.draw_deck[0]);
        self.offer(
            ADVANCE_CARD,
            format!("Advance to {title}"),
            true,
            "R 2.3.8",
            Said::words(format!(
                "Make {title} current and reveal the draw deck's top card as the new preview."
            ))
            .cites(),
        )
    }

    /// An Event's side menu takes precedence over its ordinary decisions.
    fn event_choices(
        &self,
        resolutions: impl FnOnce() -> Vec<Choice>,
        inspection: impl FnOnce(&Self) -> Option<Choice>,
    ) -> Vec<Choice> {
        if self.removal.is_some() {
            return self.removal_menu();
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }

        let mut choices = resolutions();
        // The Event may delegate its ordinary decision to another faction.
        if let Some(executor) = self.executing() {
            let name = executor.name();
            choices.extend(
                [
                    (
                        "transfer",
                        "Resource transfer",
                        TRANSFER_RULE,
                        Said::words(format!("{name} can give its own Resources or ask another faction, whose giver decides the amount (R 1.5.1).")),
                    ),
                    (
                        "remove",
                        "Remove own pieces",
                        Self::removal_rule(executor),
                        Said::words(format!("{name} executes the Event and may return its own pieces to Available Forces.")).cites(),
                    ),
                ]
                .map(|(action, label, rule, explanation)| {
                    let label = if executor == Faction::M26 {
                        format!("{name} · {label}")
                    } else {
                        label.to_owned()
                    };
                    let mut choice = self.offer(action, label, true, rule, explanation);
                    choice.owner = executor;
                    choice
                }),
            );
        }
        choices.extend(inspection(self));
        choices
    }

    /// What `faction` may choose at the action choice that a Limited Operation's Back
    /// returns it to, from the choices offered there: "Pass, either Event text or Limited
    /// Assault" after Terror with Kidnap (R 2.3.4), "Pass or Limited Construct" after an
    /// Operation Only. `left` is the match as Back leaves it.
    pub(super) fn back_options(left: &Game, faction: Faction) -> String {
        let offered: Vec<Choice> = left
            .choices()
            .into_iter()
            .filter(|c| c.owner == faction && c.supported)
            .collect();
        let find = |action: &str| offered.iter().find(|offer| offer.action() == action);
        let has = |action: &str| find(action).is_some();
        let mut options = vec![];
        if offered
            .iter()
            .any(|offer| Faction::from_pass_action(offer.action()).is_some())
        {
            options.push("Pass".to_owned());
        }
        match (has("event:unshaded"), has("event:shaded")) {
            (true, true) => options.push("either Event text".into()),
            (true, false) => options.push("the unshaded Event".into()),
            (false, true) => options.push("the shaded Event".into()),
            (false, false) => {}
        }
        for (action, full, limited) in [
            (train::OPEN, "Train", "Limited Train"),
            (garrison::OPEN, "Garrison", "Limited Garrison"),
            (sweep::OPEN, "Sweep", "Limited Sweep"),
            (assault::OPEN, "Assault", "Limited Assault"),
            (
                paid_rally::SYNDICATE_LIMITED,
                "Limited Rally",
                "Limited Rally",
            ),
            (construct::LIMITED, "Limited Construct", "Limited Construct"),
            (paid_rally::LIMITED, "Limited Rally", "Limited Rally"),
        ] {
            if let Some(choice) = find(action) {
                let name = if choice.label.contains("Limited") {
                    limited
                } else {
                    full
                };
                options.push(name.into());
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
        if let Some(asked) = self.cash_asked() {
            return self.cash_ask_choices(asked);
        }
        let mut choices = self.decision_choices();
        choices.extend(self.cash_transfer_choices());
        choices
    }

    /// The open decision's own choices, and any another faction may take beside it.
    fn decision_choices(&self) -> Vec<Choice> {
        if self.current_card == 22 {
            return self.raul_choices();
        }
        if self.current_card == 21 {
            if self.card_21_complete() {
                return vec![self.advance_choice()];
            }
            if let Some(rally) = &self.paid_rally {
                return self.open_paid_rally_choices(rally);
            }
            if self.fangio_shaded_resolved() || self.fangio_resolved() {
                let mut choices = self.fangio_directorio_choices();
                choices.extend(self.voluntary_cash_transfer_choice());
                return choices;
            }
            if self.fangio_shaded_open() || self.fangio_unshaded_open() {
                return self.event_choices(
                    || {
                        if self.fangio_shaded_open() {
                            self.fangio_shaded_choices()
                        } else {
                            self.fangio_unshaded_resolutions()
                        }
                    },
                    Self::voluntary_cash_transfer_choice,
                );
            }
            return self.fangio_choices();
        }
        if self.current_card == 20 {
            if self.the_twelve_resolved() {
                return match self.sequence.action_of(Faction::Syndicate) {
                    Some(CardActionKind::Pass { .. }) => self.twelve_government_choices(),
                    Some(_) => vec![self.advance_choice()],
                    None if self.construct_is_open() => self.construct_choices(),
                    None => self.twelve_syndicate_choices(),
                };
            }
            if self.the_twelve_open() {
                return self.event_choices(|| self.the_twelve_resolutions(), |_| None);
            }
            return self.the_twelve_choices();
        }
        if self.current_card == 19 {
            if let Some(rally) = &self.paid_rally {
                if rally.finished {
                    return vec![self.advance_choice()];
                }
                return self.open_paid_rally_choices(rally);
            }
            if let Some(manifesto) = &self.manifesto {
                return self.event_choices(|| self.manifesto_decisions(manifesto), |_| None);
            }
            return self.manifesto_choices();
        }
        if self.current_card == 18 {
            if self.pact_stops() {
                return vec![];
            }
            if self.sequence.acted(Faction::Syndicate) {
                return vec![self.advance_choice()];
            }
            if self.construct_is_open() {
                return self.construct_choices();
            }
            if self.sequence.passed(Faction::Government) {
                return self.syndicate_choices();
            }
            if self.assault_open() {
                return self.assault_choices();
            }
            if let Some(handoff) = self.operation_only_handoff() {
                return self.card_18_second_choices(&handoff);
            }
            if self.eligibility().first != Faction::Government {
                return vec![];
            }
            return self.government_choices();
        }
        if self.card_17_settled() {
            return vec![self.advance_choice()];
        }
        if self.construct_is_open() {
            return self.construct_choices();
        }
        if self.selecting_transport() {
            return self.transport_choices();
        }
        if self.selecting_air_strike() {
            return self.air_strike_choices();
        }
        if self.selecting_reprisal() {
            return self.reprisal_choices();
        }
        if self.train_open() {
            return self.train_choices();
        }
        if self.garrison_open() {
            return self.garrison_choices();
        }
        if self.sweep_open() {
            return self.sweep_choices();
        }
        if self.assault_open() {
            return self.assault_choices();
        }
        if self.selecting_infiltrate() {
            return self.infiltrate_choices();
        }
        if self.selecting_subvert() {
            return self.subvert_choices();
        }
        if let Some(choices) = self.assassination_choices() {
            return choices;
        }
        if let Some(rally) = self.paid_rally.as_ref().filter(|rally| !rally.finished) {
            return self.open_paid_rally_choices(rally);
        }
        if self.executing().is_none() {
            let e = self.eligibility();
            return match self.sequence.first_non_pass() {
                Some(first_act) => self.card_17_second_choices(
                    e.second
                        .expect("an unsettled 2nd Eligible decision has a faction"),
                    first_act.kind,
                ),
                None => self.card_17_first_choices(e.first),
            };
        }
        if self.kidnap_open {
            let mut roll = self.kidnap_offer();
            roll.id = format!("{}:kidnap:roll", self.revision);
            roll.label = "Roll the Kidnap die · commits the result".into();
            // The roll is taken in the panel, where its stakes are: while Kidnap is
            // open no choice acts on a map space, so the map targets nothing.
            roll.site = None;
            return vec![
                roll,
                self.offer(
                    "kidnap:cancel",
                    "Cancel Kidnap · nothing rolled",
                    true,
                    "R 4.3.3 · local policy",
                    "Closes Kidnap without rolling: the match and its randomness stay unchanged, and it is no effect (local policy, #58).",
                ),
            ];
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        let mut choices = match &self.event {
            Some(EventProgress::ExecuteShaded) => vec![self.offer(
                "resolve-shaded",
                "Resolve shaded Event",
                true,
                "R 5.1, 5.2",
                "Activate the remaining Underground 26July Guerrillas and record 26July's restriction through card 18 (R 5.1).",
            )],
            Some(EventProgress::ChooseRallyBeneficiary) => self.rally_beneficiary_choices(),
            Some(EventProgress::Rally(rally)) => self.rally_choices(rally),
            _ if let Some(attack) = self.attack => self.attack_choices(attack),
            _ if let Some(march) = &self.march => self.march_choices(march),
            _ if let Some(terror) = &self.directorio_terror => self.directorio_terror_choices(terror),
            _ => self.terror_choices(),
        };
        let executor = self.executing().unwrap();
        let remove_choice = if self.march.is_some() {
            let minimum = self.march_minimum_cost(executor, None);
            let can_pay = self.march.as_ref().is_some_and(March::has_moved)
                || minimum.is_some_and(|cost| cost <= self.resources[executor.index()]);
            let mut choice = self.offer(
                "remove", "Remove own pieces", can_pay, "R 1.4.1; local policy",
                if can_pay {
                    "Returning a piece commits March and clears the planned groups. Moves can be planned again after Done."
                } else {
                    "A removal commits March. Keep at least one affordable move before returning a piece."
                },
            )
            .refused_as(Refusal::Rules);
            if minimum
                .is_some_and(|cost| !can_pay && cost <= self.balance_after_transfers(executor))
            {
                choice.needs_transfer();
            }
            choice
        } else if let Some(Attack::Selecting { faction, .. }) = self.attack
            && self.resources[executor.index()] == 0
        {
            let mut choice = self.offer("remove", "Remove own pieces", false, "R 1.4.1, 3.3.3; local policy, #543",
                format!("Under local policy, a voluntary removal commits Attack. Obtain 1 Resource first so {} can be paid.", self.attack_sites(faction).next().filter(|_| self.attack_sites(faction).count() == 1).map_or("an eligible space", AttackSite::name)))
            .refused_as(Refusal::Rules);
            if self.balance_after_transfers(executor) > 0 {
                choice.needs_transfer();
            }
            choice
        } else if self
            .directorio_terror
            .as_ref()
            .is_some_and(|terror| !terror.committed())
            && self
                .directorio_terror_minimum(None)
                .is_none_or(|cost| cost > self.resources[executor.index()])
        {
            let mut choice = self.offer(
                "remove",
                "Remove own pieces",
                false,
                NEEDS_A_SPACE_RULE,
                "A removal commits Terror. Keep an affordable Terror space before removing pieces.",
            )
            .refused_as(Refusal::Rules);
            if self
                .directorio_terror_minimum(None)
                .is_some_and(|cost| cost <= self.balance_after_transfers(executor))
            {
                choice.needs_transfer();
            }
            choice
        } else if self.terror_owes_space() && self.resources[Faction::M26.index()] < TERROR_COST {
            let mut choice = self.offer(
                "remove",
                "Remove own pieces",
                false,
                "R 1.4.1",
                format!(
                    "Terror needs {} for a space before 26July removes pieces ({ORDINARY_POLICY}).",
                    resources(TERROR_COST)
                ),
            )
            .refused_as(Refusal::Rules);
            if self.balance_after_transfers(Faction::M26) >= TERROR_COST {
                choice.needs_transfer();
            }
            choice
        } else if executor == Faction::Syndicate {
            self.syndicate_manage_choice()
        } else {
            self.offer(
                "remove",
                "Remove own pieces",
                true,
                "R 1.4.1",
                if executor == Faction::M26
                    && self.action == ActionChoice::Terror
                    && !self.m26_action_ended
                {
                    Said::words("Voluntary removal:").cites().then(format!("removal mode marks each 26July Guerrilla and Base on the map; remove any quantity of a stack, one decision at a time, until Done. An owed Terror restricts removal, and so does Terror's first space: one Underground Guerrilla in Santiago or Oriente stays until Terror resolves a space ({ORDINARY_POLICY})."))
                } else {
                    Self::removal_words(executor)
                },
            )
        };
        let mut side_choices = vec![self.transfer_choice(executor), remove_choice];
        if let Some(event_executor) = self.free_rally_executor() {
            side_choices.iter_mut().for_each(Self::label_with_owner);
            side_choices.extend(self.executor_side_choices(event_executor));
        }
        let at = if self.event.is_some() || self.m26_action_ended {
            choices.len()
        } else {
            1
        };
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

    /// Names the faction whose choice it is, for a list in which two factions have the same one.
    fn label_with_owner(choice: &mut Choice) {
        choice.label = format!("{} · {}", choice.owner.name(), choice.label);
    }

    fn government_inspection(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        said: impl Into<Said>,
    ) -> Choice {
        self.offer(
            id,
            label,
            false,
            rule,
            said.into().then("This build offers inspection only."),
        )
        .refused_as(Refusal::NotBuilt)
    }

    fn government_operation_inspection(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        cost_basis: &str,
    ) -> Choice {
        let alliance = self.alliance;
        let cost = alliance.coin_cost();
        let balance = self.resources[Faction::Government.index()];
        let refusal = if balance < cost {
            format!(" Government has {} and cannot pay.", resources(balance))
        } else {
            String::new()
        };
        self.government_inspection(
            id,
            label,
            rule,
            Said::stop(format!(
                "{} US Alliance: {} {cost_basis} (R 6.3.1).{refusal}",
                alliance.name(),
                resources(cost),
            )),
        )
    }

    /// Government's Limited Operations as 2nd Eligible after the 1st Eligible's
    /// Operation (R 2.3.4–5), in the Operations' order: Train, Garrison and Sweep for
    /// inspection, then the playable Limited Assault. A Limited Operation takes no
    /// Special Activity.
    fn government_limited_operations(&self) -> [Choice; 4] {
        let limited = |id, label, rule, cost_basis, what: &str| {
            let alliance = self.alliance;
            self.government_inspection(
                id,
                label,
                rule,
                Said::stop(format!(
                    "{} US Alliance: {} {cost_basis} (R 6.3.1).",
                    alliance.name(),
                    resources(alliance.coin_cost()),
                ))
                .then(what),
            )
        };
        [
            if self.current_card == 17 {
                self.train_opening(true)
            } else {
                limited(
                    "government:train",
                    "Train · Limited Operation",
                    "R 2.3.5, 3.2.1",
                    "per space",
                    "Limited to one space (R 2.3.5).",
                )
            },
            if self.current_card == 17 {
                self.garrison_opening(true)
            } else {
                limited(
                    "government:garrison",
                    "Garrison · Limited Operation",
                    "R 2.3.5, 3.2.2",
                    "total",
                    "Limited to one destination space; its cubes may come from several spaces (R 2.3.5).",
                )
            },
            if self.current_card == 17 {
                self.sweep_opening(true)
            } else {
                limited(
                    "government:sweep",
                    "Sweep · Limited Operation",
                    "R 2.3.5, 3.2.3",
                    "per space",
                    "Limited to one destination space; its cubes may come from several spaces (R 2.3.5).",
                )
            },
            self.assault_opening(),
        ]
    }

    fn government_first_operations_and_activities(
        &self,
        train: Choice,
        garrison: Choice,
        sweep: Choice,
        assault: Choice,
    ) -> [Choice; 7] {
        let balance = self.resources[Faction::Government.index()];
        let cost = self.coin_cost();
        let shortfall = if balance < cost {
            format!(
                " Government has {} and cannot pay {} for an Operation.",
                resources(balance),
                resources(cost)
            )
        } else {
            String::new()
        };
        let activity = |id, label, rule, what| {
            self.government_inspection(
                id,
                label,
                rule,
                format!("Requires an Operation in at least one space (R 4.1). {what}{shortfall}"),
            )
        };
        [
            train,
            garrison,
            sweep,
            assault,
            if self.current_card == 17 {
                self.government_transport_preview()
            } else {
                activity(
                    "government:transport",
                    "Transport · Special Activity",
                    "R 4.1, 4.2.1",
                    "Transport may accompany any Government Operation (R 4.2.1).",
                )
            },
            if self.current_card == 17 {
                self.government_air_strike_preview()
            } else {
                activity(
                    "government:air-strike",
                    "Air Strike · Special Activity",
                    "R 4.1, 4.2.2",
                    "Accompanies Garrison, Sweep or Assault. Air Strike occurs in a Province or economic center and requires an Alliance above Embargoed (R 4.2.2).",
                )
            },
            if self.current_card == 17 {
                self.government_reprisal_preview()
            } else {
                activity(
                    "government:reprisal",
                    "Reprisal · Special Activity",
                    "R 4.1, 4.2.3",
                    "Accompanies Garrison, Sweep or Assault. Reprisal occurs in one Government-controlled space (R 4.2.3).",
                )
            },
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

    /// The options of the 1st Eligible Government on card 21, Fangio (R 2.3.3–4, 5.2).
    pub(super) fn fangio_choices(&self) -> Vec<Choice> {
        let balance = self.resources[Faction::Government.index()];
        let after_pass = Self::pass_balance(Faction::Government, balance);
        let mut choices = vec![
            self.government_inspection(
                "government:pass",
                "Pass",
                Self::pass_rule(false),
                Said::words(format!(
                    "Government has {}. Pass gains {GOVERNMENT_PASS_INCOME} Resources up to the cap of {RESOURCE_CAP}: {balance} → {after_pass}. Government stays Eligible for the next card, and Directorio becomes 1st Eligible.",
                    resources(balance)
                ))
                .cites(),
            ),
            self.fangio_unshaded_selection(),
            self.offer(
                "event:shaded",
                "Event · shaded",
                true,
                "R 2.3.4, 5.2",
                format!(
                    "{FANGIO_SHADED} Government executes the shaded Event as 1st Eligible, choosing up to two distinct Casino spaces to the extent possible (R 2.3.4, 4.5.2, 5.1.3, 5.2)."
                ),
            ),
        ];
        let train = self.government_operation_inspection(
            "government:train",
            "Train · Operation",
            "R 3.2.1",
            "per space",
        );
        let garrison = self.government_operation_inspection(
            "government:garrison",
            "Garrison · Operation",
            "R 3.2.2",
            "total",
        );
        let sweep = self.government_operation_inspection(
            "government:sweep",
            "Sweep · Operation",
            "R 3.2.3",
            "per space",
        );
        let assault = self.government_operation_inspection(
            "government:assault",
            "Assault · Operation",
            "R 3.2.4",
            "per space",
        );
        choices.extend(
            self.government_first_operations_and_activities(train, garrison, sweep, assault),
        );
        choices.extend(self.voluntary_cash_transfer_choice());
        choices
    }

    /// The options of the 1st Eligible Government on card 18 (R 2.3.3–4).
    fn government_choices(&self) -> Vec<Choice> {
        let balance = self.resources[Faction::Government.index()];
        let after_pass = Self::pass_balance(Faction::Government, balance);
        let mut choices = vec![
            self.offer(
                "government:pass",
                format!("Pass · +{} ({balance} → {after_pass})", resources(after_pass - balance)),
                true,
                Self::pass_rule(false),
                Said::words(format!(
                    "Government has {}. Pass gains {GOVERNMENT_PASS_INCOME} Resources up to the cap of {RESOURCE_CAP}: {balance} → {after_pass}. Government stays Eligible for the next card, and Syndicate becomes 1st Eligible.",
                    resources(balance)
                ))
                .cites(),
            ),
            self.government_inspection(
                "government:event",
                "Event · Pact of Caracas",
                "R 2.3.4, 5.3",
                "Government may execute the Event as 1st Eligible (R 2.3.4). Its Capability is inactive until the Event executes (R 5.3).",
            ),
        ];
        let train = self.government_operation_inspection(
            "government:train",
            "Train · Operation",
            "R 3.2.1",
            "per space",
        );
        let garrison = self.government_operation_inspection(
            "government:garrison",
            "Garrison · Operation",
            "R 3.2.2",
            "total",
        );
        let sweep = self.government_operation_inspection(
            "government:sweep",
            "Sweep · Operation",
            "R 3.2.3",
            "per space",
        );
        choices.extend(self.government_first_operations_and_activities(
            train,
            garrison,
            sweep,
            self.assault_opening(),
        ));
        choices
    }

    fn syndicate_pass_choice(&self) -> Choice {
        let balance = self.resources[Faction::Syndicate.index()];
        let after_pass = Self::pass_balance(Faction::Syndicate, balance);
        let then = if let Some(faction) = self.syndicate_pass_successor() {
            format!("{} becomes 2nd Eligible.", faction.name())
        } else {
            format!(
                "Finish card {} and adjust Eligibility for card {}.",
                self.current_card, self.draw_deck[0]
            )
        };
        self.offer(
            "syndicate:pass",
            "Pass",
            true,
            Self::pass_rule(self.syndicate_pass_successor().is_none()),
            Said::words(format!(
                "Syndicate gains 1 Resource up to {RESOURCE_CAP} ({balance} → {after_pass}) and stays Eligible. {then}"
            ))
            .cites(),
        )
    }

    /// Card 18's 2nd Eligible menu after the 1st Eligible's Operation Only: each of the
    /// handoff's options this build plays, in the handoff's order (R 2.3.4–5). The
    /// rules' Limited Operation is Syndicate's Limited Construct; no other faction has a
    /// playable 2nd Eligible response on card 18.
    fn card_18_second_choices(&self, handoff: &Next) -> Vec<Choice> {
        if handoff.faction != Faction::Syndicate {
            return vec![];
        }
        handoff
            .options
            .iter()
            .filter_map(|option| match option.as_str() {
                "Pass" => Some(self.syndicate_pass_choice()),
                "Limited Operation" => Some(self.limited_construct_choice()),
                _ => None,
            })
            .collect()
    }

    /// Syndicate's 1st Eligible options after Government's Pass (R 2.3.3–4).
    fn syndicate_choices(&self) -> Vec<Choice> {
        self.syndicate_options(true)
    }

    fn syndicate_inspection(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        what: impl Into<Said>,
        limited: bool,
    ) -> Choice {
        self.syndicate_refusal(id, label, rule, what, limited, INSPECTION_ONLY)
    }

    /// A Syndicate row this build refuses, closing with `why`: what stops it, and its gist.
    fn syndicate_refusal(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        what: impl Into<Said>,
        limited: bool,
        (refusal, why): (Refusal, &str),
    ) -> Choice {
        let (label, restriction) = if limited && id != "pass" {
            (
                label.replace(" · Operation", " · Limited Operation"),
                "Limited to one space (R 2.3.5).",
            )
        } else {
            (label.to_owned(), "")
        };
        self.offer(
            &format!("syndicate:{id}"),
            label,
            false,
            rule,
            what.into().then(restriction).then(why),
        )
        .refused_as(refusal)
    }

    /// A Special Activity at Syndicate's card-17 action choice: chosen from within Rally or
    /// Construct (R 4.1; #558).
    fn syndicate_activity_preview(
        &self,
        id: &str,
        label: &str,
        rule: &'static str,
        what: &'static str,
    ) -> Choice {
        self.offer(
            &format!("syndicate:{id}"),
            label,
            false,
            rule,
            Said::colon(what),
        )
        .after_step("Choose Rally or Construct")
    }

    fn syndicate_construct_inspection(&self) -> Choice {
        self.syndicate_inspection(
            "construct",
            "Construct · Operation",
            "R 3.3.5",
            Said::words("Pay 5 Resources per selected Government- or Syndicate-controlled City or Province to open or place a Casino.").cites(),
            false,
        )
    }

    fn syndicate_profit_inspection(&self) -> Choice {
        self.syndicate_inspection(
            "profit",
            "Profit · Special Activity",
            "R 4.1, 4.5.1",
            "With Rally, March or Construct, stash Cash at open Casinos or gain Resources by closing Casinos or removing Syndicate Cash (R 4.5.1).",
            false,
        )
    }

    /// Syndicate's Rally where this build does not play it: cards 18, 20 and 22.
    fn syndicate_rally_inspection(&self, limited: bool) -> Choice {
        self.syndicate_inspection(
            "rally",
            "Rally · Operation",
            "R 3.3.1",
            Said::words("Pay 1 Resource per City or Province. Place a Syndicate Guerrilla, or flip all its Guerrillas Underground where it has an open Casino.").cites(),
            limited,
        )
    }

    /// Syndicate's four Operation rows. This build plays neither its March nor its Terror.
    /// On card 17 the rules refuse both: Syndicate has no Guerrilla on the map before its
    /// only action there (R 3.3.2, 3.3.4, 4.1; #557). The rows say so while the pieces do.
    fn syndicate_operations(&self, limited: bool, rally: Choice, construct: Choice) -> [Choice; 4] {
        const NO_TERROR_SPACE: &str = "No space has an Underground Syndicate Guerrilla, so Syndicate cannot select a Terror space.";
        let has_guerrilla = |state: Option<State>| {
            self.spaces.iter().flat_map(|space| &space.pieces).any(|p| {
                p.faction == Faction::Syndicate
                    && p.kind == Kind::Guerrilla
                    && state.is_none_or(|state| p.state == state)
            })
        };
        let march = Said::words("Move Syndicate Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province destination, or 0 for an economic center.").cites();
        let terror = Said::words("Activate a Syndicate Underground Guerrilla at each target. Pay 1 Resource per City or Province to place a Terror marker and shift toward Neutral, or 0 per economic center to place Sabotage.").cites();
        let [(march, march_why), (terror, terror_why)] =
            if self.current_card == 17 && !has_guerrilla(None) {
                [
                    (march, "Syndicate has no Guerrilla on the map to move."),
                    (terror, NO_TERROR_SPACE),
                ]
                .map(|(what, why)| (what, (Refusal::NoGuerrilla, why)))
            } else {
                let no_space = if has_guerrilla(Some(State::Underground)) {
                    ""
                } else {
                    NO_TERROR_SPACE
                };
                [march, terror.then(no_space)].map(|what| (what, INSPECTION_ONLY))
            };
        [
            rally,
            self.syndicate_refusal(
                "march",
                "March · Operation",
                "R 3.3.2",
                march,
                limited,
                march_why,
            ),
            self.syndicate_refusal(
                "terror",
                "Terror · Operation",
                "R 3.3.4",
                terror,
                limited,
                terror_why,
            ),
            construct,
        ]
    }

    fn syndicate_muscle_inspection(&self) -> Choice {
        self.syndicate_inspection(
            "muscle",
            "Muscle · Special Activity",
            "R 4.1, 4.5.3",
            "With Rally, March or Construct, move Police to a City with an open Casino, or Troops to a Province with an open Casino or to an economic center (R 4.5.3).",
            false,
        )
    }

    fn syndicate_bribe_inspection(&self) -> Choice {
        self.syndicate_inspection(
            "bribe",
            "Bribe · Special Activity",
            "R 4.1, 4.5.4",
            "Pay 3 Resources in one space to remove cubes, remove or flip Guerrillas, or remove an enemy Base (R 4.5.4).",
            false,
        )
    }

    /// Syndicate's Pass, Operations and Special Activities. The 1st Eligible may
    /// also execute the Event (R 2.3.4). On Raúl, 1st Eligible choices are for
    /// inspection; as 2nd Eligible, Pass and Limited Construct are playable while
    /// the other Limited Operations and Cash transfer are for inspection.
    pub(super) fn syndicate_options(&self, first_eligible: bool) -> Vec<Choice> {
        let raul = self.current_card == 22;
        let limited = raul && !first_eligible;
        let mut choices = if raul && first_eligible {
            vec![self.syndicate_inspection(
                "pass",
                "Pass",
                Self::pass_rule(false),
                Said::words("Syndicate would gain 1 Resource up to 49 and stay Eligible.").cites(),
                false,
            )]
        } else {
            vec![self.syndicate_pass_choice()]
        };
        if raul && first_eligible {
            choices.extend(self.raul_event_choices());
        } else if first_eligible {
            choices.push(self.syndicate_inspection(
                "event",
                "Event · Pact of Caracas",
                "R 2.3.4, 5.3",
                "Syndicate may execute the Event as 1st Eligible (R 2.3.4). Its Capability is inactive until the Event executes (R 5.3).",
                false,
            ));
        }
        let construct = if raul && first_eligible {
            self.syndicate_construct_inspection()
        } else if raul {
            self.limited_construct_choice()
        } else {
            self.plain_construct_choice()
        };
        choices.extend(self.syndicate_operations(
            limited,
            self.syndicate_rally_inspection(limited),
            construct,
        ));
        if limited {
            choices.extend(self.voluntary_cash_transfer_choice());
            return choices;
        }
        let profit = if first_eligible {
            self.syndicate_profit_inspection()
        } else {
            // Card 20, 2nd Eligible after 26July's Event: Profit accompanies
            // Construct (R 2.3.4, 4.1).
            self.construct_profit_choice()
        };
        choices.extend([
            profit,
            self.syndicate_muscle_inspection(),
            self.syndicate_bribe_inspection(),
        ]);
        choices
    }

    fn end_terror_choice(&self) -> Choice {
        let owes_space = self.terror_owes_space();
        let mut end = self.offer(
            "end-terror",
            "End Terror",
            !self.owes_santiago() && !owes_space,
            if owes_space {
                NEEDS_A_SPACE_RULE
            } else {
                "R 2.3.4"
            },
            if self.owes_santiago() {
                SANTIAGO_OWED.to_owned()
            } else if owes_space {
                // Executing nothing in any space is no Operation (#563).
                format!("Resolve Terror in a space before ending Terror ({NEEDS_A_SPACE_SOURCE}).")
            } else if self.kidnap.is_some() {
                "Ends 26July's Terror and records Operation + Special Activity (R 2.3.4)."
                    .to_owned()
            } else {
                "Ends 26July's Terror and records Operation Only (R 2.3.4).".to_owned()
            },
        );
        // The commitment policy guarantees the owed Terror's payment and its
        // Underground Guerrilla, so resolving it is always possible here.
        if self.owes_santiago() {
            end.remedies.push("Resolve Santiago's Terror".to_owned());
        }
        // Before a resolved space, paying for one is the remedy while a Terror space can
        // be paid now or after a remedy of its own (#563).
        if owes_space {
            let kidnap = self.kidnap.is_none().then(|| self.kidnap_offer());
            if TERROR_SPACES
                .map(|id| self.terror_target(id, kidnap.as_ref()))
                .iter()
                .any(|t| t.supported || !t.remedies.is_empty())
            {
                end.remedies.push(TERROR_SPACE_REMEDY.to_owned());
            }
        }
        end
    }

    fn terror_back_choice(&self) -> Choice {
        let mut back = self.offer(
                "back-to-choice",
                "Back to the action choice",
                true,
                "local policy",
                format!("Local policy (#58), not a publisher ruling: until the first effect (a resolved Terror, a Kidnap roll or a removal), 26July may return to its action choice. A Resource transfer is not an effect (owner's decision of 2026-12-10, #531). A pending Transfer request is withdrawn. {TRANSFERS_STAND}"),
            );
        back.owner = Faction::M26;
        back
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
                if self.active_operation() == Some(ActiveOperation::Terror26July) {
                    let mut end = self.end_terror_choice();
                    end.label = format!("26July withdraws · {}", end.label);
                    end.owner = Faction::M26;
                    // Until the giver decides, 26July is offered the withdrawal and nothing
                    // that a remedy needs, so the remedy says it waits (#58 story 53).
                    for remedy in &mut end.remedies {
                        *remedy = format!("{remedy} once {} has decided", giver.name());
                    }
                    choices.push(end);
                }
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
        if let Some(operation) = self.active_operation() {
            return operation.operation().name();
        }
        match &self.event {
            Some(EventProgress::Rally(rally)) if rally.beneficiary == faction => {
                Operation::Rally.name()
            }
            _ => "Event",
        }
    }

    /// The open Operation's Back, or `None` once it may not go back.
    fn operation_back_choice(&self) -> Option<Choice> {
        if !self.operation_may_go_back() {
            return None;
        }
        Some(match self.active_operation()? {
            ActiveOperation::Terror26July => self.terror_back_choice(),
            ActiveOperation::Attack => self.attack_back_choice(self.attack?),
            ActiveOperation::March => self.march_back_choice(self.march.as_ref()?),
            ActiveOperation::PaidRally => self.paid_rally_back_choice(self.paid_rally.as_ref()?),
            ActiveOperation::DirectorioTerror => self.directorio_terror_back_choice(),
            ActiveOperation::GovernmentTrain => self.train_back_choice(),
            ActiveOperation::GovernmentGarrison => self.garrison_back_choice(),
            ActiveOperation::GovernmentSweep => self.sweep_back_choice(),
            ActiveOperation::GovernmentAssault => self.assault_back_choice(),
            ActiveOperation::SyndicateConstruct => self.construct_back_choice(),
        })
    }

    fn terror_choices(&self) -> Vec<Choice> {
        let mut choices = vec![self.end_terror_choice()];
        let kidnap = self.kidnap.is_none().then(|| self.kidnap_offer());
        choices.extend(TERROR_SPACES.map(|id| self.terror_target(id, kidnap.as_ref())));
        choices.extend(kidnap);
        if self.may_go_back() {
            choices.push(self.terror_back_choice());
        }
        choices
    }
    /// Opening Kidnap in Santiago (R 4.1, 4.3.3): offered while it outnumbers the
    /// Police and Santiago's Terror is resolved or guaranteed on every roll. The roll
    /// is offered on the same terms.
    fn kidnap_offer(&self) -> Choice {
        let santiago = self.spaces.iter().find(|s| s.id == KIDNAP_SPACE).unwrap();
        let count = |kind, faction, state: Option<State>| -> u8 {
            santiago
                .pieces
                .iter()
                .filter(|p| {
                    p.kind == kind && p.faction == faction && state.is_none_or(|s| p.state == s)
                })
                .map(|p| p.count)
                .sum()
        };
        let guerrillas = count(Kind::Guerrilla, Faction::M26, None);
        let active = count(Kind::Guerrilla, Faction::M26, Some(State::Active));
        let underground = count(Kind::Guerrilla, Faction::M26, Some(State::Underground));
        let police = count(Kind::Police, Faction::Government, None);
        let funded = self.resources[Faction::M26.index()] > 0
            || self.resources[Faction::Government.index()] > 0;
        let feasible = santiago.terror > 0 || (underground > 0 && funded);
        // Both states count toward outnumbering (R 4.3.3); the words give each count.
        let noun = |n: u8| if n == 1 { "Guerrilla" } else { "Guerrillas" };
        let counted = match (active, underground) {
            (0, 0) => "0 Guerrillas".to_owned(),
            (a, 0) => format!("{a} Active {}", noun(a)),
            (0, u) => format!("{u} Underground {}", noun(u)),
            (a, u) => format!("{guerrillas} Guerrillas ({a} Active, {u} Underground)"),
        };
        let mut kidnap = self.offer(
            "kidnap",
            "Kidnap · Santiago · Government",
            guerrillas > police && feasible,
            "R 4.1, 4.3.3",
            Said::words(format!("{counted} vs {police} Police; must outnumber."))
                .gist(Gist::Requirement)
                .then(format!(
                    "Die 1–6: proceeds {}–{} from Government.",
                    self.resources[Faction::Government.index()].min(1),
                    self.resources[Faction::Government.index()].min(6)
                ))
                .then(if feasible {
                    "Santiago Terror was resolved or is guaranteed feasible on every roll; an early roll commits its payment and Underground Guerrilla."
                } else {
                    "Santiago needs an Underground Guerrilla and guaranteed payment without a promised Resource transfer or favorable roll."
                })
                .gist(Gist::Guaranteed(feasible)),
        )
        .at(KIDNAP_SPACE, true);
        // Only payment can still change: nothing in this task places a Guerrilla,
        // removes Police or makes an Active Guerrilla Underground again. With
        // Government at 0, Kidnap takes nothing, so only a transfer to 26July funds it.
        if guerrillas > police
            && !feasible
            && underground > 0
            && self.executing().is_some()
            && [Faction::Directorio, Faction::Syndicate]
                .iter()
                .any(|f| self.resources[f.index()] > 0)
        {
            kidnap.needs_transfer();
        }
        kidnap
    }
    /// A Terror target, listed even when 26July cannot act on it now: its reason and
    /// the remedies possible in this task (R 3.1, 3.3.4).
    fn terror_target(&self, id: &str, kidnap: Option<&Choice>) -> Choice {
        let space = self.spaces.iter().find(|s| s.id == id).unwrap();
        let m26 = self.resources[Faction::M26.index()];
        let reserve = u8::from(self.owes_santiago() && id != "santiago");
        let underground = space.pieces.iter().any(|p| {
            p.faction == Faction::M26
                && p.kind == Kind::Guerrilla
                && p.state == State::Underground
                && p.count > 0
        });
        let cost = format!(
            "Cost: {} per space (26July has {m26}).",
            resources(TERROR_COST)
        );
        let reason = if space.terror > 0 {
            Some(
                "Terror already resolved here: each space at most once per Operation (R 3.1)."
                    .to_owned(),
            )
        } else if !underground {
            // Nothing in this task places a Guerrilla, so a removed one has no remedy.
            Some("There is no Underground 26July Guerrilla there to flip to Active.".to_owned())
        } else if reserve > 0 && m26 <= reserve {
            Some(format!(
                "{cost} Santiago Terror is owed: the accepted commitment policy reserves 1 Resource for it, so Oriente needs another."
            ))
        } else if m26 == 0 {
            Some(cost.clone())
        } else {
            None
        };
        let mut choice = self.offer(
            &format!("terror:{id}"),
            format!("Terror · {}", space.name),
            reason.is_none(),
            "R 3.3.4",
            match reason {
                // Without a Guerrilla to flip, the reason cites Terror's rule itself.
                Some(reason) if space.terror == 0 && !underground => Said::stop(reason).cites(),
                Some(reason) => Said::stop(reason),
                None => Said::stop(format!(
                    "{cost} Then {TERROR_EFFECTS} ({} → {}).",
                    support_level(space.support),
                    support_level(space.support_shifted_toward_active_opposition(1))
                )),
            },
        );
        // Not resolved and with a Guerrilla to flip, a refused Terror lacks only its cost.
        let for_cost = !choice.supported && space.terror == 0 && underground;
        if for_cost {
            // Kidnap funds Santiago only when it would take at least 1 Resource.
            if id == "santiago"
                && kidnap.is_some_and(|k| k.supported)
                && self.resources[Faction::Government.index()] > 0
            {
                choice.remedies.push(KIDNAP_REMEDY.to_owned());
            }
            if self.executing().is_some()
                && [Faction::Government, Faction::Directorio, Faction::Syndicate]
                    .iter()
                    .any(|f| self.resources[f.index()] > 0)
            {
                choice.needs_transfer();
            }
        }
        let unpayable = for_cost && choice.remedies.is_empty();
        choice.at(id, true).stopped_by_cost(unpayable)
    }
    /// Whether the owed-Terror protection holds this group's last piece: the last
    /// Santiago Underground Guerrilla while Santiago Terror is owed (accepted
    /// commitment policy, local).
    fn protects(&self, id: &str, state: State) -> bool {
        self.owes_santiago() && id == "santiago" && state == State::Underground
    }
    /// Whether 26July's open Terror has resolved no space yet. Its End waits for one,
    /// and a removal before it must leave a space Terror can still pay for and flip
    /// (R 2.3.4, 3.1, 4.1; local policy, #563). An owed Santiago Terror already
    /// guarantees its space under the commitment policy.
    pub(super) fn terror_owes_space(&self) -> bool {
        self.action == ActionChoice::Terror
            && !self.m26_action_ended
            && self.event.is_none()
            && self.attack.is_none()
            && self.terror_resolved.is_empty()
            && !self.owes_santiago()
    }
    /// Whether removing this group's last piece would leave no Underground 26July
    /// Guerrilla in any Terror space while Terror owes its first space (#563).
    fn holds_last_terror_guerrilla(&self, id: &str, group: &Group) -> bool {
        let underground_in = |space: &Space| {
            space
                .pieces
                .iter()
                .filter(|p| {
                    p.faction == Faction::M26
                        && p.kind == Kind::Guerrilla
                        && p.state == State::Underground
                })
                .map(|p| p.count)
                .sum::<u8>()
        };
        self.terror_owes_space()
            && group.faction == Faction::M26
            && group.kind == Kind::Guerrilla
            && group.state == State::Underground
            && TERROR_SPACES.contains(&id)
            && self
                .spaces
                .iter()
                .filter(|s| TERROR_SPACES.contains(&s.id.as_str()) && s.id != id)
                .all(|s| underground_in(s) == 0)
    }
    /// How many of the executing faction's group may be removed now.
    fn removable(&self, space: &Space, group: &Group) -> u8 {
        let last_attack_group = if self
            .attack
            .is_some_and(|attack| attack.selecting() && group.faction == attack.faction())
            && group.kind == Kind::Guerrilla
            && group.count == total(&space.pieces, group.faction, group.kind)
        {
            let mut sites = self.attack_sites(group.faction);
            sites.next().is_some_and(|site| site.id() == space.id) && sites.next().is_none()
        } else {
            false
        };
        let last_march_group = self.march.as_ref().is_some_and(|march| {
            !march.has_moved()
                && group.kind == Kind::Guerrilla
                && group.faction == march.faction()
                && self
                    .march_minimum_cost(group.faction, Some((space, group)))
                    .is_none_or(|cost| cost > self.resources[group.faction.index()])
        });
        let keep_one = last_attack_group
            || last_march_group
            || self.directorio_terror_keeps_piece(space, group)
            || (group.faction == Faction::M26
                && (self.protects(&space.id, group.state)
                    || self.holds_last_terror_guerrilla(&space.id, group)));
        group.count.saturating_sub(u8::from(keep_one))
    }
    /// Removal mode: every quantity of the executor's groups on the map (R 1.4.1). A
    /// quantity beyond what the owed-Terror protection allows is listed, refused with
    /// its reason.
    fn removal_choices(&self) -> Vec<Choice> {
        let executor = self.executing().unwrap();
        if executor == Faction::Syndicate {
            return self
                .syndicate_management_choices(|action| self.rally_management_refusal(action));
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
                    let space_name = s.name.as_str();
                    let count = p.count;
                    let removal_refusal = || {
                        if n <= limit {
                            None
                        } else if let Some(Attack::Selecting { faction, .. }) = self.attack {
                            Some(Said::words(format!(
                                "Under local policy, keep one {} Guerrilla in {} until the committed Attack is paid.",
                                faction.name(),
                                space_name
                            )))
                        } else if self.march.is_some() {
                            Some(Said::words(
                                "Keep a Guerrilla that can make an affordable March move after a voluntary removal.",
                            ))
                        } else if self.directorio_terror.is_some() {
                            Some(Said::words(format!(
                                "Keep an Underground Directorio Guerrilla for the Terror that is still required in {space_name}."
                            )))
                        } else if self.holds_last_terror_guerrilla(&s.id, p) {
                            Some(Said::words(format!(
                                "Terror needs a space before it can end, so {space_name}'s last Underground Guerrilla stays until Terror resolves one ({ORDINARY_POLICY})."
                            )))
                        } else if limit == 0 {
                            Some(
                                Said::words(format!(
                                    "Santiago Terror is owed. Under the accepted commitment policy (local, not a publisher ruling), {space_name}'s last Underground Guerrilla stays until that Terror resolves."
                                ))
                                .then(format!(
                                    "It becomes removable once Terror in {space_name} has resolved."
                                ))
                                .gist(Gist::Until),
                            )
                        } else {
                            Some(Said::words(format!(
                                "At most {limit}: {} protected while Santiago Terror is owed (accepted commitment policy, local).",
                                if count == 2 {
                                    "the other is"
                                } else {
                                    "the last one is"
                                }
                            )))
                        }
                    };
                    // Any group holding Cash uses R 4.5.2 holder-return choices so the
                    // owner chooses where the Cash goes in the same decision.
                    if s.cash.iter().any(|held| held.of(p)) {
                        let label = format!("Return {n} {pieces} to Available");
                        choices.extend(
                            self.return_choices(s, p, n, &label, "R 1.4.1", |_| removal_refusal()),
                        );
                        continue;
                    }
                    let explanation = if let Some(refusal) = removal_refusal() {
                        refusal
                    } else if self.current_card >= 18
                        || self.event.is_some()
                        || self.attack.is_some()
                        || self.march.is_some()
                    {
                        Said::colon(format!(
                            "return {n} {pieces} in {} to Available Forces.",
                            s.name
                        ))
                    } else {
                        Said::colon(format!(
                            "return {n} {} {pieces} in {} to Available. Earlier Terror markers, support shifts and Kidnap results stay.",
                            executor.name(),
                            s.name
                        ))
                    };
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
        let rally_exhausted = self.current_card == 17
            && matches!(&self.event, Some(EventProgress::Rally(rally))
            if self.rally_choices(rally).is_empty());
        let event_settles = self.current_card != 17
            || self.sequence.first_non_pass().is_some()
            || !self
                .sequence
                .remaining(CARD_17_ORDER)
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
                "No legal Rally choices remain. The removed pieces stay in Available and card 18's eligibility is recorded (R 2.3.7, 5.1.3).".to_owned()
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
        choices.extend(self.voluntary_cash_transfer_choice());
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
    /// The opening position with a fixed random state, for tests and for reading
    /// fixed data such as terrain.
    pub fn opening() -> Self {
        Self::opening_with_seed(OPENING_SEED)
    }
    fn owes_santiago(&self) -> bool {
        self.kidnap.is_some()
            && self
                .spaces
                .iter()
                .any(|s| s.id == "santiago" && s.terror == 0)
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
                                .or_else(|| self.paid_rally_exchange_refusal(action))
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
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or("Match revision exhausted.")?;
        self.apply_decision(offered.action(), next_revision)?;
        self.revision = next_revision;
        // Every test that plays a route, the seat-reference explorer's included, checks
        // the recorded Cash holders against `cash_violation`'s conditions: at most four
        // Cash, no holder holding none, no Base or Casino holding, and no more holders of a
        // group than it has pieces. In #343 review found a returned holder's Cash left
        // behind by reading the code; this catches such a Cash once its group has no piece
        // left to hold it.
        debug_assert_eq!(self.cash_violation(), None, "after {choice}");
        Ok(())
    }

    fn apply_pass(&mut self, faction: Faction) {
        let balance = &mut self.resources[faction.index()];
        let from = *balance;
        *balance = Self::pass_balance(faction, from);
        if faction == Faction::M26 {
            self.action = ActionChoice::Pass;
            self.m26_action_ended = true;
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
        if action == cash_transfer::KEEP {
            self.record_or_ask_cash_owner();
            return Ok(());
        }
        // Withdrawing a request leaves the open Operation or Event as it is, so it comes
        // before the Operations' own handlers (local policy, #757); nothing has moved.
        if action == actions::WITHDRAW {
            self.transfer = None;
            return Ok(());
        }
        match action {
            ADVANCE_CARD => {
                let next = self.current_card + 1;
                if !self.draw_deck.starts_with(&[next, next + 1]) {
                    return Err(format!(
                        "The prepared deck must begin with cards {next} and {}.",
                        next + 1
                    ));
                }
                let adjustment = self.card_adjustment().ok_or(match next {
                    18 => "Complete card 17 before advancing to Pact of Caracas.",
                    19 => "Complete card 18 before advancing to card 19.",
                    20 => "Complete card 19 before advancing to card 20.",
                    21 => "Complete card 20 before advancing to Fangio.",
                    _ => "Complete Fangio before advancing to Raúl.",
                })?;
                // The adjustment becomes the opening Eligibility of the card now turned
                // up, and its action record starts empty (R 2.3.7).
                self.sequence.advance(adjustment);
                if next == 18 {
                    // Card 17's Operations end with the card: none may open, own or
                    // describe a decision on Pact of Caracas (#545). Its action, Kidnap
                    // and Event stay recorded: card 18 reads the Event's restriction and
                    // whether this build plays on (`pact_plays_on`).
                    self.paid_rally = None;
                    self.attack = None;
                    self.march = None;
                    self.assault = None;
                    self.transport = None;
                    self.air_strike = None;
                    self.reprisal = None;
                    self.activity_after = None;
                    self.finished_operation = None;
                    self.construct = None;
                    self.transfer = None;
                    self.removal = None;
                }
                if next == 22 {
                    self.paid_rally = None;
                    self.fangio = None;
                    self.fangio_shaded = None;
                    self.the_twelve = None;
                    self.action = ActionChoice::Open;
                    self.m26_action_ended = false;
                    self.effect = false;
                }
                self.draw_deck.remove(0);
                self.current_card = next;
                if matches!(next, 20..=22) {
                    // Turning to card 20, 21 or 22 clears transient Construct and Profit
                    // state so none leaks onto later cards.
                    self.construct = None;
                }
                if next == 21 {
                    self.paid_rally = None;
                }
            }
            // Card 17's shaded Event shares this action; card 20's opens The Twelve;
            // card 21's opens shaded Fangio.
            "event:shaded" if self.current_card == 21 => {
                self.fangio_shaded = Some(FangioShaded::default());
            }
            _ if fangio_shaded::is_action(action) => {
                self.apply_fangio_shaded(action)?;
                if self.fangio_shaded_resolved() && !self.sequence.acted(fangio_shaded::EXECUTOR) {
                    self.record_event(fangio_shaded::EXECUTOR, Some(EventText::Shaded));
                }
            }
            "event:shaded" if self.current_card == 20 => {
                self.the_twelve = Some(TheTwelve::default());
            }
            // Card 17's unshaded Event shares this action; card 21's opens Fangio unshaded.
            "event:unshaded" if self.current_card == 21 => {
                self.fangio = Some(Fangio::unshaded());
            }
            _ if fangio::resolves(action) => {
                self.apply_fangio_shift(action)?;
                self.record_event(fangio::EXECUTOR, Some(EventText::Unshaded));
            }
            _ if the_twelve::resolves(action) => {
                self.apply_twelve_removal(action)?;
                self.record_event(the_twelve::EXECUTOR, Some(EventText::Shaded));
            }
            MANIFESTO_EVENT => self.manifesto = Some(Manifesto::default()),
            paid_rally::START | paid_rally::LIMITED => {
                self.paid_rally = Some(PaidRally::new(Faction::Directorio));
            }
            paid_rally::SYNDICATE_START => {
                self.paid_rally = Some(PaidRally::new(Faction::Syndicate).with_activity());
            }
            paid_rally::SYNDICATE_LIMITED => {
                self.paid_rally = Some(PaidRally::new(Faction::Syndicate));
            }
            _ if self.paid_rally.is_some() && Self::is_profit_action(action) => {
                self.apply_profit(action)?
            }
            _ if self.paid_rally.is_some() && Self::is_muscle_action(action) => {
                self.apply_muscle(action)?
            }
            _ if self.paid_rally.is_some() && Self::is_bribe_action(action) => {
                self.apply_bribe(action)?
            }
            // 26July's paid Rally as 1st Eligible on Alberto Bayo or Raúl (R 2.3.4, 3.3.1).
            "rally" if matches!(self.current_card, 17 | 22) => {
                self.paid_rally = Some(PaidRally::new(Faction::M26));
            }
            infiltrate::OPEN => self.infiltrate = Some(infiltrate::Infiltrate::Selecting),
            infiltrate::CANCEL => self.infiltrate = None,
            _ if self.selecting_infiltrate() && action.starts_with("infiltrate:") => {
                self.apply_infiltrate(action)?;
            }
            subvert::OPEN => self.subvert = Some(subvert::Subvert::Selecting),
            subvert::CANCEL => self.subvert = None,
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
                let open_launder = self
                    .paid_rally
                    .as_ref()
                    .is_some_and(|rally| self.paid_rally_launder_opportunity(rally));
                let rally = self.paid_rally.as_mut().expect("Paid Rally is open");
                if open_launder {
                    rally.launder_pending = true;
                } else {
                    self.record_or_ask_cash_owner();
                }
                self.transfer = None;
            }
            paid_rally::DECLINE_LAUNDER => {
                let rally = self
                    .paid_rally
                    .as_mut()
                    .expect("Paid Rally Launder is pending");
                rally.launder_pending = false;
                self.record_or_ask_cash_owner();
            }
            MANIFESTO_DECLINE => {
                self.manifesto
                    .as_mut()
                    .expect("Manifesto decision")
                    .decline();
                self.record_manifesto_if_complete();
            }
            _ if manifesto::is_placement(action) => {
                self.apply_manifesto_placement(action)?;
                self.record_manifesto_if_complete();
            }
            _ if let Some((space, rally_action)) = paid_rally::payment(action) => {
                self.apply_paid_rally(space, rally_action)?
            }
            _ if paid_rally::exchange_open(action).is_some() => {
                self.apply_paid_rally_exchange_open(action)?
            }
            _ if paid_rally::exchange_cash(action).is_some() => {
                self.apply_paid_rally_exchange_cash(action)?
            }
            paid_rally::EXCHANGE_RECHOOSE => self.apply_paid_rally_exchange_rechoose()?,
            paid_rally::EXCHANGE_CANCEL => self.apply_paid_rally_exchange_cancel()?,
            paid_rally::EXCHANGE_COMMIT => self.apply_paid_rally_exchange_commit()?,
            construct::CONSTRUCT_PLAIN | construct::LIMITED | construct::CONSTRUCT_PROFIT => {
                return self.apply_construct(action, next_revision);
            }
            _ if self.construct_is_open() => return self.apply_construct(action, next_revision),
            assault::OPEN => return self.apply_assault(action, next_revision),
            _ if self.assault_open() => return self.apply_assault(action, next_revision),
            train::OPEN => return self.apply_train(action, next_revision),
            _ if self.train_open() => return self.apply_train(action, next_revision),
            garrison::OPEN => return self.apply_garrison(action, next_revision),
            _ if self.garrison_open() => return self.apply_garrison(action, next_revision),
            sweep::OPEN => return self.apply_sweep(action, next_revision),
            _ if self.sweep_open() => return self.apply_sweep(action, next_revision),
            "march" => self.march = Some(March::open(Faction::M26)),
            "directorio:march" => self.march = Some(March::open(Faction::Directorio)),
            directorio_terror::OPEN => self.directorio_terror = Some(Default::default()),
            _ if action == directorio_terror::ASSASSINATE
                || action.starts_with(directorio_terror::ASSASSINATE_PREFIX) =>
            {
                self.apply_assassinate(action)?
            }
            _ if action.starts_with(directorio_terror::PREFIX) => {
                self.apply_directorio_terror(action)?
            }
            "back-to-choice" if self.directorio_terror.is_some() => {
                self.directorio_terror = None;
                self.transfer = None;
            }
            _ if action.starts_with("march:") => self.apply_march(action)?,
            "back-to-choice" if self.march.is_some() => {
                self.march = None;
                self.transfer = None;
            }
            "attack" => self.attack = Some(Attack::open(Faction::M26)),
            attack::DIRECTORIO_ATTACK => self.attack = Some(Attack::open(Faction::Directorio)),
            _ if action.starts_with("attack:") => self.apply_attack(action, next_revision)?,
            "terror" if self.action == ActionChoice::Open => self.action = ActionChoice::Terror,
            "back-to-choice"
                if self
                    .paid_rally
                    .as_ref()
                    .is_some_and(PaidRally::payment_open) =>
            {
                self.paid_rally = None;
                self.transfer = None;
            }
            // Local policy (#58): withdraws a pending request; nothing has moved.
            "back-to-choice" => {
                if !self
                    .attack
                    .is_some_and(|attack| attack.faction() == Faction::Directorio)
                {
                    self.action = ActionChoice::Open;
                }
                self.attack = None;
                self.transfer = None;
            }
            // Ending closes transfers and withdraws a pending request.
            "end-terror" => {
                self.m26_action_ended = true;
                self.transfer = None;
                self.sequence.record(
                    Faction::M26,
                    if self.kidnap.is_some() {
                        CardActionKind::OperationWithSpecialActivity {
                            operation: Operation::Terror,
                            special_activity: Some(SpecialActivity::Kidnap),
                        }
                    } else {
                        CardActionKind::OperationOnly(Operation::Terror)
                    },
                );
            }
            "event:shaded" => {
                self.event_executor = Some(self.owner());
                self.event = Some(EventProgress::ExecuteShaded);
            }
            "resolve-shaded" => self.execute_shaded_event(),
            "event:unshaded" => {
                self.event_executor = Some(self.owner());
                self.event = Some(EventProgress::ChooseRallyBeneficiary);
            }
            _ if self.transfer.is_some()
                || self.removal.is_some()
                || actions::opens_transfer(action)
                || actions::opens_removal(action) =>
            {
                return self.execute(action, next_revision);
            }
            _ if matches!(self.event, Some(EventProgress::ChooseRallyBeneficiary)) => {
                self.select_rally_beneficiary(action)?;
            }
            _ if let Some(EventProgress::Rally(rally)) = &self.event => {
                self.resolve_rally(rally.clone(), action)?;
            }
            _ => return self.execute(action, next_revision),
        }
        Ok(())
    }
    /// Side decisions during execution, plus the original Terror and Kidnap steps.
    fn execute(&mut self, action: &str, next_revision: u64) -> Result<(), String> {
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
                if self.current_card == 17
                    && let Some(EventProgress::Rally(rally)) = &self.event
                {
                    self.continue_rally(rally.clone());
                }
            } else if executor == Faction::Syndicate {
                self.move_managed_piece(action)?;
                self.effect |= self.current_card == 17;
                if let Some(rally) = self.open_paid_rally() {
                    rally.committed_side_effect = true;
                }
            } else {
                let selection = action.strip_prefix("remove:").ok_or("Unknown choice.")?;
                self.return_pieces_with_cash(executor, selection)?;
                self.clear_march_plan_after_removal(selection);
                if let Some(terror) = &mut self.directorio_terror {
                    terror.removal_committed = true;
                }
                if let Some(Attack::Selecting {
                    removal_committed, ..
                }) = &mut self.attack
                {
                    *removal_committed = true;
                }
                self.effect |= self.current_card == 17
                    && !self
                        .attack
                        .is_some_and(|attack| attack.faction() == Faction::Directorio);
                if let Some(rally) = self.open_paid_rally() {
                    rally.committed_side_effect = true;
                }
                self.mark_assault_side_effect();
                self.mark_train_side_effect();
                self.update_garrison_after_removal();
                self.update_sweep_after_removal();
            }
            return Ok(());
        }
        match self.transfer.clone() {
            None if actions::opens_removal(action) => {
                self.removal = Some(Removal::Selecting { faction: executor });
            }
            None if action == "kidnap" => self.kidnap_open = true,
            None if action == "kidnap:cancel" => self.kidnap_open = false,
            None if action == "kidnap:roll" => {
                self.kidnap_open = false;
                self.effect = true;
                let mut random = SeededRandom::new(self.random);
                let die = (random.index(6) + 1) as u8;
                let (government, m26) = (Faction::Government.index(), Faction::M26.index());
                let roll = Kidnap {
                    die,
                    proceeds: die.min(self.resources[government]),
                    government_before: self.resources[government],
                    m26_before: self.resources[m26],
                    random_before: self.random,
                    revision: next_revision,
                };
                self.random = random.state();
                self.resources[government] = roll.government_after();
                self.resources[m26] = roll.m26_after();
                self.kidnap = Some(roll);
            }
            None if action.starts_with("terror:") => {
                let id = action.strip_prefix("terror:").unwrap();
                let space = self.spaces.iter_mut().find(|s| s.id == id).unwrap();
                Self::resolve_terror(space);
                self.terror_resolved.push(id.to_owned());
                self.resources[Faction::M26.index()] -= TERROR_COST;
                self.effect = true;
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
        let (space, group, n) = piece_selection(selection).ok_or("Unknown choice.")?;
        let (kind, state) = removal_piece(group).ok_or("Unknown choice.")?;
        let target = self
            .spaces
            .iter_mut()
            .find(|s| s.id == space)
            .ok_or("Unknown choice.")?;
        let at = target
            .pieces
            .iter()
            .position(|p| p.piece() == (executor, kind, state))
            .ok_or("Unknown choice.")?;
        let left = target.pieces[at]
            .count
            .checked_sub(n)
            .ok_or("Unknown choice.")?;
        // A piece holding Cash leaves only with its Cash's destination (R 4.5.2).
        let holders = target
            .cash
            .iter()
            .filter(|held| held.of(&target.pieces[at]))
            .count();
        if usize::from(left) < holders {
            return Err(construct::CHOOSE_DESTINATION);
        }
        target.pieces[at].count = left;
        target.pieces.retain(|p| p.count > 0);
        self.available
            .iter_mut()
            .find(|p| p.faction == executor && p.kind == kind)
            .unwrap()
            .count += n;
        Ok(())
    }
    /// The paid Rally while its payment step is open. Card 19's finished record
    /// stays on card 20, where 26July's side decisions must not mark it.
    fn open_paid_rally(&mut self) -> Option<&mut PaidRally> {
        self.paid_rally
            .as_mut()
            .filter(|rally| rally.payment_open())
    }
    /// An authorized Resource transfer, within the limits that offered it.
    fn move_resources(&mut self, giver: Faction, recipient: Faction, amount: u8) {
        self.resources[giver.index()] -= amount;
        self.resources[recipient.index()] += amount;
        // A transfer stands but is no Operation effect, in any Operation: Back stays
        // offered until the first real effect, and a Limited Operation that still
        // cannot pay is not executed (R 1.5.1, 2.3.3, 2.3.5, 3.1; owner's decisions of
        // 2026-12-10, #530 for Limited Operations and #531 for the others).
    }
    /// The Operation currently executing on `Game`, if any. Published to
    /// [`Observation::active_operation`] so game logic (`operation_may_go_back`,
    /// pending-transfer withdrawal) and tabletop surfaces share one authority (#550 retro).
    pub(crate) fn active_operation(&self) -> Option<ActiveOperation> {
        // Syndicate has finished, whether or not its Operation is recorded yet.
        if self.cash_ask.is_some() {
            return None;
        }
        if self.construct_is_open() {
            return (!self.construct_launder_pending())
                .then_some(ActiveOperation::SyndicateConstruct);
        }
        if self.train_open() {
            return Some(ActiveOperation::GovernmentTrain);
        }
        if self.garrison_open() {
            return Some(ActiveOperation::GovernmentGarrison);
        }
        if self.sweep_open() {
            return Some(ActiveOperation::GovernmentSweep);
        }
        if self.assault_open() {
            return Some(ActiveOperation::GovernmentAssault);
        }
        if self.attack.is_some() {
            return Some(ActiveOperation::Attack);
        }
        if self.march.is_some() {
            return Some(ActiveOperation::March);
        }
        if self.directorio_terror.is_some() {
            return Some(ActiveOperation::DirectorioTerror);
        }
        if self
            .paid_rally
            .as_ref()
            .is_some_and(|rally| rally.payment_open())
        {
            return Some(ActiveOperation::PaidRally);
        }
        if self.current_card == 17
            && self.action == ActionChoice::Terror
            && !self.m26_action_ended
            && self.event.is_none()
        {
            return Some(ActiveOperation::Terror26July);
        }
        None
    }

    /// The Special Activity the executing faction has committed in its Operation (R 4.1): from
    /// its commit until the Operation is recorded, so also while Syndicate's Finish asks about
    /// Cash. The match has an arm for each Operation, so a new one must say which Special
    /// Activities it can take (#756).
    fn committed_special_activity(&self) -> Option<SpecialActivity> {
        let Some((operation, faction)) = self.open_operation() else {
            // Syndicate's Finish asks about Cash before it records the Operation.
            self.cash_ask.as_ref()?;
            return self.syndicate_activity_committed();
        };
        let used = |used: bool, activity| used.then_some(activity);
        match operation {
            ActiveOperation::Terror26July => used(self.kidnap.is_some(), SpecialActivity::Kidnap),
            ActiveOperation::DirectorioTerror => {
                used(self.assassinate_used(), SpecialActivity::Assassinate)
            }
            // Only Ambush resolves an Attack without a die.
            ActiveOperation::Attack => used(
                matches!(self.attack, Some(Attack::Resolved { face: None, .. })),
                SpecialActivity::Ambush,
            ),
            ActiveOperation::March | ActiveOperation::PaidRally => match faction {
                Faction::M26 => used(self.infiltrated(), SpecialActivity::Infiltrate),
                Faction::Directorio => used(self.subverted(), SpecialActivity::Subvert),
                Faction::Syndicate => self.syndicate_activity_committed(),
                Faction::Government => None,
            },
            ActiveOperation::GovernmentTrain
            | ActiveOperation::GovernmentGarrison
            | ActiveOperation::GovernmentSweep
            | ActiveOperation::GovernmentAssault => self.government_special_activity(),
            ActiveOperation::SyndicateConstruct => self.syndicate_activity_committed(),
        }
    }

    /// Whether the executing faction may still go back to its action choice from the
    /// open Operation before its first real effect. A transfer is not one (R 1.5.1;
    /// #530, #531, #550).
    pub(super) fn operation_may_go_back(&self) -> bool {
        match self.active_operation() {
            Some(ActiveOperation::Attack) => self.attack.is_some_and(|attack| !attack.committed()),
            Some(ActiveOperation::March) => self.march.as_ref().is_some_and(|m| !m.committed()),
            Some(ActiveOperation::DirectorioTerror) => self
                .directorio_terror
                .as_ref()
                .is_some_and(|t| !t.committed()),
            Some(ActiveOperation::Terror26July) => !self.effect,
            Some(ActiveOperation::SyndicateConstruct) => self.construct_may_go_back(),
            Some(ActiveOperation::GovernmentAssault) => self.assault_may_go_back(),
            Some(ActiveOperation::GovernmentTrain) => self.train_may_go_back(),
            Some(ActiveOperation::GovernmentGarrison) => self.garrison_may_go_back(),
            Some(ActiveOperation::GovernmentSweep) => self.sweep_may_go_back(),
            Some(ActiveOperation::PaidRally) => self
                .paid_rally
                .as_ref()
                .is_some_and(|rally| rally.payment_open() && !rally.committed()),
            None => false,
        }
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
    /// What `giver` may transfer to `recipient` while one of them executes (R 1.5.1).
    fn terms(&self, giver: Faction, recipient: Faction) -> TransferTerms {
        let balance = self.resources[giver.index()];
        let held = self.resources[recipient.index()];
        let room = RESOURCE_CAP.saturating_sub(held);
        // A space Construct still owes after a committed effect: a Limited Construct
        // that managed its pieces before paying, or a committed Special Activity before the
        // first paid space (local policies). An uncommitted Limited Construct keeps
        // no reserve: a transfer does not commit it, and it may still go back (#530).
        let activity_owed = self
            .activity_owing_space()
            .map(|activity| Bound::SpecialActivity {
                activity,
                operation: self.activity_operation(),
            });
        let owed = if self.construct_is_open() && activity_owed.is_some() {
            activity_owed
        } else {
            self.construct_owes_committed_payment()
                .then_some(Bound::ConstructPayment {
                    limited: self.construct_box() == SequenceBox::LimitedOperation,
                })
        };
        let (reserve, reserve_bound) = if giver == Faction::Syndicate
            && let Some(bound) = owed
        {
            let minimum = if self.can_afford_construct_payment(CONSTRUCT_COST) {
                CONSTRUCT_COST
            } else {
                balance
            };
            (minimum, bound)
        } else if let Some(Attack::Selecting {
            faction,
            removal_committed: true,
        }) = self.attack
            && giver == faction
        {
            let mut sites = self.attack_sites(faction);
            let one = sites.next().filter(|_| sites.next().is_none());
            (1, Bound::AttackPayment { site: one })
        } else if self.march.as_ref().is_some_and(|march| {
            march.faction() == giver
                && march.committed()
                && !march.has_moved()
                && self.march_minimum_cost(giver, None) == Some(1)
        }) {
            (1, Bound::MarchPayment)
        } else if giver == Faction::Government
            && self.train_payment_owed()
            && self.train_committed()
        {
            (
                self.coin_cost(),
                Bound::TrainPayment {
                    limited: self.train_limited(),
                },
            )
        } else if giver == Faction::Government
            && self.garrison_payment_owed()
            && self.garrison_committed()
        {
            (
                self.coin_cost(),
                Bound::GarrisonPayment {
                    limited: self.garrison_limited(),
                },
            )
        } else if giver == Faction::Government
            && self.sweep_payment_owed()
            && self.sweep_committed()
        {
            (
                self.coin_cost(),
                Bound::SweepPayment {
                    limited: self.sweep_limited(),
                },
            )
        } else if giver == Faction::Government
            && self.assault_payment_owed()
            && self.assault_committed()
        {
            // A removal has committed the Assault, so the space it owes keeps its cost
            // (a Limited Assault's one space; an ordinary one's first, #563).
            (
                self.coin_cost(),
                Bound::AssaultPayment {
                    limited: self.assault_limited(),
                },
            )
        } else if giver == Faction::Syndicate
            && let Some(bound) = activity_owed
        {
            // A Special Activity committed before Rally's first payment, so Rally keeps the
            // Resource that payment needs (local policy, #556).
            (paid_rally::COST, bound)
        } else if self.rally_payment_owed()
            && self
                .paid_rally
                .as_ref()
                .is_some_and(|r| r.faction == giver && r.committed())
        {
            // A removal has committed the Rally, so it keeps the Resource its owed space
            // needs (a Limited Rally's one space, #523, #530; an ordinary one's first, #563).
            (
                paid_rally::COST,
                Bound::RallyPayment {
                    limited: self
                        .paid_rally
                        .as_ref()
                        .is_some_and(|rally| self.rally_is_limited(rally)),
                },
            )
        } else if giver == Faction::Directorio
            && let Some(cost) = self.directorio_terror_resource_reserve()
        {
            (cost, Bound::TerrorPayment)
        } else if giver == Faction::M26 && self.terror_owes_space() && self.effect {
            // A removal has committed the Terror, so it keeps the Resource its first
            // space needs (#563).
            (TERROR_COST, Bound::TerrorPayment)
        } else {
            (
                u8::from(giver == Faction::M26 && self.owes_santiago()),
                Bound::Reserve,
            )
        };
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
        direction.refusal(amount.parse().ok()?, self.current_card)
    }
    fn resolve_terror(space: &mut Space) {
        let underground = space
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == Faction::M26
                    && p.kind == Kind::Guerrilla
                    && p.state == State::Underground
            })
            .unwrap();
        underground.count -= 1;
        space.pieces.retain(|p| p.count > 0);
        space.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 1,
        });
        space.terror += 1;
        space.support = space.support_shifted_toward_active_opposition(1);
    }
    fn execute_shaded_event(&mut self) {
        let executor = self
            .event_executor
            .expect("shaded card 17 Event has an executor");
        let mut flips = Vec::new();
        for space in &mut self.spaces {
            let m26_guerrilla = |p: &Group| p.faction == Faction::M26 && p.kind == Kind::Guerrilla;
            let Some(underground) = space
                .pieces
                .iter()
                .position(|p| m26_guerrilla(p) && p.state == State::Underground)
            else {
                continue;
            };
            let count = space.pieces[underground].count;
            if let Some(active) = space
                .pieces
                .iter_mut()
                .find(|p| m26_guerrilla(p) && p.state == State::Active)
            {
                active.count += count;
                space.pieces.remove(underground);
            } else {
                space.pieces[underground].state = State::Active;
            }
            for held in &mut space.cash {
                if held.faction == Faction::M26
                    && held.kind == Kind::Guerrilla
                    && held.state == State::Underground
                {
                    held.state = State::Active;
                }
            }
            flips.push(Flip {
                space: space.id.clone(),
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                from: State::Underground,
                to: State::Active,
                count,
            });
        }
        if executor == Faction::M26 {
            self.m26_action_ended = true;
        }
        self.sequence
            .record(executor, CardActionKind::Event(Some(EventText::Shaded)));
        self.event = Some(EventProgress::Complete(EventOutcome::Shaded { flips }));
    }
}

#[cfg(test)]
mod bound_tests {
    use super::Bound;

    /// The seat observation keeps naming a transfer's bound by variant alone, whatever
    /// the scope a payment reserve carries (#563 review).
    #[test]
    fn a_bound_serializes_as_its_bare_name() {
        let names: Vec<_> = [
            Bound::AssaultPayment { limited: true },
            Bound::ConstructPayment { limited: false },
            Bound::RallyPayment { limited: true },
            Bound::TerrorPayment,
            Bound::Balance,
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
                "Balance"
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
            "terror:santiago",
            "end-terror",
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
            "terror:santiago",
            "end-terror",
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
        for (mut game, supported) in [(opening, true), (manifesto, false)] {
            game.resources[Faction::M26.index()] = 49;
            let view = game.observe();
            let pass = view.choices.iter().find(|c| c.action() == "pass").unwrap();
            assert_eq!(pass.supported, supported, "card {}", view.current_card);
            assert_eq!(pass.label, "Pass · +0 Resources (49 → 49)");
        }
    }

    #[test]
    fn government_pass_applies_income_only_up_to_the_resource_cap() {
        let mut opening = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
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
            "terror:santiago",
            "end-terror",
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
            assert!(after.card_18_complete());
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
            assert!(game.card_17_complete());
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
    /// next card starts a new Sequence of Play). Attack ends its own state at Finish.
    #[test]
    fn the_advance_to_pact_clears_card_17_working_state() {
        let advance = |game: &mut Game| {
            assert!(game.card_17_complete());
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
                "attack:guerrilla",
                "attack:finish",
            ],
        );
        // 26July's finished Rally is still held; Attack's Finish already ended its own.
        assert!(game.paid_rally.is_some() && game.attack.is_none());
        advance(&mut game);
        assert!(game.paid_rally.is_none() && game.attack.is_none());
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
        assert!(game.assault.is_some() && game.construct.is_some());
        advance(&mut game);
        assert!(game.assault.is_none() && game.construct.is_none());
        assert!(game.transfer.is_none() && game.removal.is_none());
    }

    #[test]
    fn card_18_with_unsupported_first_eligible_stops_at_build_boundary_without_panicking() {
        for (opening, expected_first) in [
            ([true, true, true, true], Faction::M26),
            ([true, false, true, true], Faction::Directorio),
        ] {
            let mut game = Game::opening_with_seed(5);
            game.current_card = 18;
            game.draw_deck.remove(0);
            game.sequence.set_opening(opening);
            let view = game.observe();
            assert_eq!(view.eligibility.first, expected_first);
            assert!(view.choices.is_empty());
            assert_eq!(
                crate::faction_seats::Stands::of(&game),
                crate::faction_seats::Stands::BuildEnds
            );
        }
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
mod inventory_tests {
    use super::{Faction, Game, Group, Kind, State, inventory_breaches};

    /// 2 more 26July Guerrillas on the map, with or without leaving Available.
    fn with_two_more_guerrillas(leave_available: bool) -> Game {
        let mut game = Game::opening();
        let space = game
            .spaces
            .iter_mut()
            .find(|space| space.id == "sierra-maestra")
            .unwrap();
        space.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 2,
        });
        if leave_available {
            game.available
                .iter_mut()
                .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
                .unwrap()
                .count -= 2;
        }
        game
    }

    /// The opening has 12 of 26July's 15 Guerrillas Available and 3 on the map
    /// (p. 20 and the accepted handoff), and every other kind adds up too.
    #[test]
    fn a_position_that_keeps_the_chart_has_no_breach() {
        let opening = Game::opening();
        assert_eq!(
            inventory_breaches(&opening.available, &opening.spaces),
            Vec::<String>::new()
        );
        let moved = with_two_more_guerrillas(true);
        assert_eq!(
            inventory_breaches(&moved.available, &moved.spaces),
            Vec::<String>::new()
        );
    }

    /// 2 Guerrillas placed without leaving Available make 12 + 5 = 17 of 15.
    #[test]
    fn a_piece_placed_without_leaving_available_is_named() {
        let added = with_two_more_guerrillas(false);
        assert_eq!(
            inventory_breaches(&added.available, &added.spaces),
            ["26July Guerrilla: 12 Available + 5 on the map, of 15"]
        );
    }

    /// A kind the chart does not give a faction is a breach wherever it lies.
    #[test]
    fn a_piece_outside_the_chart_is_named() {
        let mut game = Game::opening();
        game.available.push(Group {
            faction: Faction::Government,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 1,
        });
        assert_eq!(
            inventory_breaches(&game.available, &game.spaces),
            ["Government Guerrilla: 1 Available + 0 on the map, of 0"]
        );
    }

    /// A unit test cannot observe a position that breaks the chart.
    #[test]
    #[should_panic(expected = "breaks the Available Forces chart")]
    fn observing_a_position_that_breaks_the_chart_panics_in_unit_tests() {
        with_two_more_guerrillas(false).observe();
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
            Some("Terror is owed here (R 4.3.3)")
        );
        assert_eq!(
            reason(&owed, "oriente").as_deref(),
            Some("1 Resource is kept for Santiago")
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
            "terror:santiago",
            "end-terror",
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
            "terror:santiago",
            "end-terror",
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
            "end-terror",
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
        let one = &["terror:santiago"][..];
        let two = &["terror:santiago", "terror:oriente"][..];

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
        let one = &["terror:santiago"][..];
        let two = &["terror:santiago", "terror:oriente"][..];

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

#[cfg(test)]
mod operation_only_handoff_tests {
    use super::{CARD_17_ORDER, Eligibility, Faction, SequenceBox};

    #[test]
    fn operation_only_handoff_derives_recipient_from_eligibility_and_options_from_box() {
        let base = |first, second, recorded: Option<SequenceBox>| {
            let mut eligibility = Eligibility {
                order: CARD_17_ORDER,
                eligible: [true; 4],
                first,
                second,
                m26_box: None,
                government_box: None,
                syndicate_box: None,
                directorio_box: None,
                card_actions: vec![],
                m26_next_card: None,
                next_card: None,
                event_restriction: None,
                event_started: false,
            };
            match first {
                Faction::Government => eligibility.government_box = recorded,
                Faction::M26 => eligibility.m26_box = recorded,
                Faction::Directorio => eligibility.directorio_box = recorded,
                Faction::Syndicate => eligibility.syndicate_box = recorded,
            }
            eligibility
        };

        // Works for every distinct 1st/2nd Eligible faction pair without hardcoding Syndicate.
        for first in Faction::ALL {
            for second in Faction::ALL {
                if second == first {
                    continue;
                }
                let handoff = base(first, Some(second), Some(SequenceBox::OperationOnly))
                    .operation_only_handoff("Pass")
                    .expect("Operation Only with a 2nd Eligible produces a handoff");
                assert_eq!(handoff.faction, second);
                assert_eq!(handoff.role, "2nd Eligible");
                assert_eq!(handoff.options, ["Pass", "Limited Operation"]);
            }
        }

        // Card-specific Pass wording flows through without positional mutation.
        let card_17 = base(
            Faction::M26,
            Some(Faction::Directorio),
            Some(SequenceBox::OperationOnly),
        )
        .operation_only_handoff("Pass (+1 if executed later)")
        .expect("card 17 Operation Only produces a handoff");
        assert_eq!(
            card_17.options,
            ["Pass (+1 if executed later)", "Limited Operation"]
        );

        // Absent 2nd Eligible yields no handoff even when Operation Only is recorded.
        assert_eq!(
            base(Faction::Government, None, Some(SequenceBox::OperationOnly))
                .operation_only_handoff("Pass"),
            None
        );

        // Non-Operation Only boxes never produce an Operation Only handoff.
        for other in [
            None,
            Some(SequenceBox::Pass),
            Some(SequenceBox::OperationWithSpecialActivity),
            Some(SequenceBox::LimitedOperation),
            Some(SequenceBox::Event),
        ] {
            assert_eq!(
                base(Faction::M26, Some(Faction::Directorio), other).operation_only_handoff("Pass"),
                None,
                "box {other:?}"
            );
        }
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
/// The walk must reach each faction's Pass, a paid Rally step, an Assault space, a
/// Train step, Finish Construct and the Event. It also checks (#550 retrospective) that
/// no reversible staging choice emits a commit preview with spurious `unavailable` rows.
#[cfg(test)]
mod action_lists_tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    fn same_committed_board_and_history(before: &Game, after: &Game) -> bool {
        before.current_card == after.current_card
            && before.resources == after.resources
            && before.spaces == after.spaces
            && before.available == after.available
            && before.eligibility() == after.eligibility()
            && before.terror_resolved == after.terror_resolved
            && before.kidnap == after.kidnap
            && before.m26_action_ended == after.m26_action_ended
            && before.assault_finished() == after.assault_finished()
    }

    #[test]
    fn every_self_committing_action_is_previewed_and_states_its_result() {
        const CAP: usize = 5_000;
        let mut seen = HashSet::new();
        let mut after_passes = Game::opening_with_seed(5);
        after_passes.apply("pass").unwrap();
        after_passes.apply("directorio:pass").unwrap();
        let mut queue = VecDeque::from([Game::opening_with_seed(5), after_passes]);
        let mut checked = HashSet::new();
        let mut staging_checked = 0usize;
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
                if Game::commits_itself(action) {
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
                } else if same_committed_board_and_history(&game, &after)
                    && !matches!(action, "kidnap" | "kidnap:roll" | "event:shaded")
                    && !action.starts_with("rally:beneficiary:")
                {
                    staging_checked += 1;
                    if let Some(preview) = game.preview(&choice) {
                        assert!(
                            preview.unavailable.is_empty(),
                            "reversible staging action `{action}` on card {} should not list unavailable choices: {:?}",
                            game.current_card,
                            preview.unavailable
                        );
                    }
                }
                queue.push_back(after);
            }
        }
        assert!(staging_checked > 0, "expected reversible staging choices");
        for faction in Faction::ALL {
            assert!(
                checked
                    .iter()
                    .any(|a| Faction::from_pass_action(a) == Some(faction)),
                "the walk reaches {}'s Pass: {checked:?}",
                faction.name()
            );
        }
        for family in ["paid-rally", "assault", "train", "end-construct", "event"] {
            assert!(
                checked.iter().any(|a| a.split(':').next() == Some(family)),
                "the walk reaches `{family}`: {checked:?}"
            );
        }
    }
}
