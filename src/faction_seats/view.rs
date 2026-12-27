//! What a faction may know, as its session is told it. Every field is named here, so
//! nothing reaches a session because the rules authority came to observe it: the
//! generator's state, the one a rolled Kidnap records among it, and the order of the
//! face-down cards are not among them. The view is whole every time.

use super::Player;
use crate::{
    ActionChoice, CardFacts, Choice, ConstructResolution, DeckFacts, Eligibility, EventProgress,
    EventStatement, Faction, Game, Group, HeldCash, KidnapStakes, Manifesto, MarkerSupply, Next,
    Observation, Piles, PlayedCard, Preview, Removal, Site, SpaceReason, Standing, Terrain,
    Transfer, TransferTerms, UsAlliance, reports::Report, save::Proclamation, support_level,
};
use serde::Serialize;

/// The rules that govern the match, and where they can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rules {
    pub edition: &'static str,
    pub read_at: &'static str,
}

/// The accepted source (`docs/research/rules-baseline-and-candidates.md`).
pub(super) const RULES: Rules = Rules {
    edition: "GMT Cuba Libre, Living Rules of March 2019 (third printing). \"R 3.3.4\" names its rule 3.3.4",
    read_at: "https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/CL-RULES-2019-LivingRules.pdf",
};

/// Everything one faction's session is told of the match.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct View {
    /// The faction this view is for, as choices and states name it.
    pub faction: Faction,
    pub name: &'static str,
    /// A choice is made at this revision.
    pub revision: u64,
    pub rules: Rules,
    /// Each faction, its number in choice ids and who plays it.
    pub factions: Vec<Seat>,
    pub decision: Decision,
    pub state: State,
    /// What the factions' actions did, apart from the state: a report of each action of
    /// the match so far, in order. The last may be in progress.
    pub results: Vec<Report>,
    pub proclamations: PublicProclamations,
    /// Every choice the rules offer this faction now, refused ones with the reason.
    pub choices: Vec<Offer>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Seat {
    pub faction: Faction,
    pub name: &'static str,
    /// Its number in choice ids, such as `ask:<number>:2`.
    pub number: usize,
    pub played_by: Player,
}

/// The public words of each faction and whether this faction may publish now.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PublicProclamations {
    pub note: &'static str,
    pub limit: usize,
    pub can_publish: bool,
    pub published: Vec<Proclamation>,
}

/// Where the match stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stands {
    /// A faction decides.
    Open,
    /// Only the card is to be turned, which the human does.
    Card,
    /// The deciding faction has no choice this build plays: the match stops here.
    BuildEnds,
    /// The last card has settled and no card is left to play: the game has ended.
    Ended,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Decision {
    /// The faction in the decision context, if one remains.
    pub faction: Option<Faction>,
    pub stands: Stands,
    /// Whether this view's faction decides now.
    pub yours: bool,
    pub note: String,
}

/// The position, as the rules make it public.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct State {
    pub operation: String,
    /// The displayed 26July action on card 17 or Raúl.
    pub action: ActionChoice,
    /// Whether the displayed 26July action is recorded.
    pub m26_action_recorded: bool,
    pub executing: Option<Faction>,
    pub also_executing: Option<Faction>,
    pub event_executor: Option<Faction>,
    pub event: Option<EventProgress>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::game::manifesto::serialize_observation"
    )]
    pub manifesto: Option<Manifesto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_rally: Option<crate::PaidRallyView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<crate::TrainView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub garrison: Option<crate::GarrisonView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sweep: Option<crate::SweepView>,
    /// The shaded Event of The Twelve on card 20: the tied spaces, each one's quota
    /// and groups while it is open, then what it returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub the_twelve: Option<crate::TwelveView>,
    /// The shaded Event of Fangio on card 21: editable Casino/Cash selections while
    /// open, then the committed effects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fangio_shaded: Option<crate::FangioShadedView>,
    /// Fangio's Event on card 21: qualifying Cities while unshaded is open, then the
    /// committed shift.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fangio: Option<crate::FangioView>,
    pub eligibility: Eligibility,
    pub passed: [bool; 4],
    pub next: Option<Next>,
    /// Whether the open action has had a real effect (local policy, #58).
    pub effected: bool,
    /// [`Observation::special_activity`]: the executing faction's, until its Operation is
    /// recorded.
    pub special_activity: Option<String>,
    /// The space where a rolled Kidnap still owes Terror.
    pub owed_terror: Option<String>,
    pub kidnap_open: bool,
    pub kidnap_stakes: Option<KidnapStakes>,
    pub removal: Option<Removal>,
    pub transfer: Option<Transfer>,
    pub transfer_terms: Vec<TransferTerms>,
    /// The Cash owner a Finish asks now (R 4.5.2; local policy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash_ask: Option<Faction>,
    /// Whether R 2.3.6 Launder is pending after a paid Limited Construct on Raúl.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub construct_launder_pending: bool,
    /// Indexed by a faction's number.
    pub resources: [u8; 4],
    pub standings: Vec<Standing>,
    pub spaces: Vec<Space>,
    /// Why each space is in its state, while a decision acts on spaces.
    pub space_reasons: Vec<SpaceReason>,
    pub construct_paid: Vec<ConstructResolution>,
    pub available: Vec<Group>,
    pub current_card: Card,
    /// The draw deck's top card; none once the last card is current.
    pub preview_card: Option<Card>,
    pub piles: Piles,
    /// Every card played, most recent first.
    pub played: Vec<PlayedCard>,
    /// What is public of the draw deck; the order of its cards is not.
    pub deck: DeckFacts,
    pub aid: u8,
    pub alliance: UsAlliance,
    /// Every Cash marker a piece holds, with its owner, the holder's faction (R 4.5.2).
    pub cash: Vec<HeldCash>,
    pub cash_available: u8,
    pub marker_supply: MarkerSupply,
    pub capabilities: Vec<String>,
    pub momentum: Vec<String>,
}

/// A face-up card: what its tag shows, and what each text of its Event does.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Card {
    #[serde(flatten)]
    pub facts: CardFacts,
    pub texts: Vec<EventStatement>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub terrain: Terrain,
    pub population: u8,
    pub economy: u8,
    pub support: i8,
    /// Its name; an Economic Center has none.
    pub support_level: Option<&'static str>,
    pub control: Option<Faction>,
    pub pieces: Vec<Group>,
    pub terror: u8,
    pub sabotage: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub id: String,
    pub label: String,
    /// Whether it can be chosen now.
    pub supported: bool,
    pub explanation: String,
    /// The Operation a Special Activity accompanies.
    pub accompanies: Option<String>,
    /// What would make a refused choice supported.
    pub remedies: Vec<String>,
    pub site: Option<Site>,
    /// What it would do, as the authority computes it; for an Event's text it does not
    /// compute, what the text does.
    pub preview: Option<Preview>,
}

impl Stands {
    /// Where `game` stands, whoever plays the deciding faction.
    pub fn of(game: &Game) -> Self {
        Self::among(&game.choices(), game.ended())
    }

    /// Proclamations are open while a faction can play on the card. They also
    /// remain open at the inspection-only decisions on open cards 20 and 22.
    pub(crate) fn permits_proclamation(self, card: u8, card_complete: bool) -> bool {
        !card_complete
            && (self == Self::Open || (matches!(card, 20 | 22) && self == Self::BuildEnds))
    }

    /// Where a game that offers `choices` stands, and that has `ended` or not.
    pub(crate) fn among(choices: &[Choice], ended: bool) -> Self {
        let mut supported = choices.iter().filter(|choice| choice.supported).peekable();
        if ended {
            Self::Ended
        } else if supported.peek().is_none() {
            Self::BuildEnds
        } else if supported.all(Choice::turns_the_card) {
            Self::Card
        } else {
            Self::Open
        }
    }
}

impl View {
    /// What `faction` may know of `seen`, which the actions of `reports` led to, with
    /// `players` playing the factions.
    pub fn of(
        seen: &Observation,
        reports: Vec<Report>,
        published: &[Proclamation],
        faction: Faction,
        players: [Player; 4],
    ) -> Self {
        let choices: Vec<Offer> = seen
            .choices
            .iter()
            .filter(|choice| {
                !choice.turns_the_card()
                    && (choice.owner == faction
                        || (choice.action() == crate::game::VOLUNTARY_CASH_TRANSFER
                            && seen
                                .spaces
                                .iter()
                                .flat_map(|space| &space.cash)
                                .any(|held| held.faction == faction)))
            })
            .map(|choice| Offer::of(choice, seen.cards.current.number))
            .collect();
        let decision = Decision::of(seen, faction, &choices);
        let proclamations = PublicProclamations {
            note: "Public faction speech (R 1.5.1). Agreements are nonbinding.",
            limit: Proclamation::LIMIT,
            can_publish: decision
                .stands
                .permits_proclamation(seen.current_card, seen.card_complete())
                && !Proclamation::spent(published, seen.current_card, faction),
            published: published.to_vec(),
        };
        Self {
            faction,
            name: faction.name(),
            revision: seen.revision,
            rules: RULES,
            factions: Faction::ALL
                .into_iter()
                .map(|each| Seat {
                    faction: each,
                    name: each.name(),
                    number: each.index(),
                    played_by: players[each.index()],
                })
                .collect(),
            decision,
            state: State::of(seen),
            results: reports,
            proclamations,
            choices,
        }
    }
}

impl Decision {
    fn of(seen: &Observation, faction: Faction, choices: &[Offer]) -> Self {
        let stands = Stands::among(&seen.choices, seen.ended);
        let decider = seen.owner.name();
        let yours = stands == Stands::Open && seen.owner == faction;
        let waited = matches!(
            &seen.transfer,
            Some(Transfer::Authorizing { waited: true, .. })
        );
        let rally_launder_pending = seen
            .paid_rally
            .as_ref()
            .is_some_and(|rally| rally.launder_pending);
        let construct_launder_pending = seen.construct_launder_pending;
        let in_side_decision = seen.removal.is_some() || seen.transfer.is_some();
        let fangio_handoff = seen.current_card == 21
            && seen.paid_rally.is_none()
            && (seen
                .fangio
                .as_ref()
                .is_some_and(crate::FangioView::is_resolved)
                || seen
                    .fangio_shaded
                    .as_ref()
                    .is_some_and(|event| event.committed));
        let raul_second_handoff = seen.current_card == 22
            && seen.executing.is_none()
            && !construct_launder_pending
            && seen.eligibility.m26_box == Some(crate::SequenceBox::OperationOnly);
        let mut note = match stands {
            Stands::Ended => format!(
                "The game has ended: card {} was the last, and no card is left to play. This build names no winner. Nothing more will come.",
                seen.current_card
            ),
            Stands::BuildEnds if seen.the_twelve.is_some() && seen.owner == faction => {
                "You are 2nd Eligible after Syndicate's Pass. Inspect the action options. This build stops at your decision."
                    .to_owned()
            }
            Stands::BuildEnds if seen.the_twelve.is_some() => format!(
                "{decider} is 2nd Eligible after Syndicate's Pass. This build stops at that faction's decision."
            ),
            Stands::BuildEnds if seen.current_card == 18 && seen.owner == faction => {
                "You are 1st Eligible on Pact of Caracas. This build stops here, at your decision, and plays none of its options."
                    .to_owned()
            }
            Stands::BuildEnds if seen.current_card == 18 => format!(
                "{decider} is 1st Eligible on Pact of Caracas. This build stops here, at that faction's decision. No faction can act."
            ),
            Stands::BuildEnds if seen.card_22_complete() => {
                "Raúl is settled. Eligibility is adjusted for Radio Rebelde, which remains in preview (R 2.3.7). This build stops here."
                    .to_owned()
            }
            Stands::BuildEnds
                if seen.current_card == 22
                    && seen.eligibility.syndicate_box == Some(crate::SequenceBox::Pass)
                    && seen.owner == faction =>
            {
                "You are 2nd Eligible on Raúl after 26July's Rally and Syndicate's Pass. Inspect Pass or Limited Operation (R 2.3.3–5). This build stops at your decision."
                    .to_owned()
            }
            Stands::BuildEnds
                if seen.current_card == 22
                    && seen.eligibility.syndicate_box == Some(crate::SequenceBox::Pass) =>
            {
                format!(
                    "{decider} is 2nd Eligible on Raúl after 26July's Rally and Syndicate's Pass. Raúl remains open. This build stops at that faction's decision."
                )
            }
            Stands::BuildEnds if seen.current_card == 22 => {
                "Syndicate is 1st Eligible after 26July's Pass. Raúl remains open. Syndicate can inspect Pass, either Event text, or an Operation with or without a Special Activity (R 2.3.3–4)."
                    .to_owned()
            }
            Stands::BuildEnds if seen.current_card == 20 && seen.owner == faction => {
                "You are 1st Eligible. Inspect the action options. This build stops at your decision."
                    .to_owned()
            }
            Stands::BuildEnds if seen.current_card == 20 => {
                format!("{decider} is 1st Eligible. This build stops at that faction's decision.")
            }
            Stands::BuildEnds => format!(
                "The build stops here: {decider} would decide next, and this build plays none of its options. No faction can act, and nothing more will come."
            ),
            Stands::Card if seen.card_21_complete() => {
                "Fangio is settled. The human can advance to Raúl.".to_owned()
            }
            Stands::Card => {
                "The human turns the card. Until then no faction has a choice to make.".to_owned()
            }
            Stands::Open if yours && waited => {
                "You set this Transfer request aside. It stays yours to answer until it is answered or withdrawn."
                    .to_owned()
            }
            Stands::Open
                if yours
                    && seen.current_card == 21
                    && seen.fangio.is_none()
                    && seen.fangio_shaded.is_none() =>
            {
                "You are 1st Eligible on card 21 (26July and Syndicate are Ineligible after card 20, R 2.3.7): make one of your supported choices."
                    .to_owned()
            }
            Stands::Open if yours && seen.cash_ask.is_some() => {
                format!(
                    "{}. Transfer your Cash to another Guerrilla or cube in its space, or keep it. You are asked once, {} (local policy; R 4.5.2).",
                    crate::game::cash_transfer::has_finished(seen.executing),
                    crate::game::cash_transfer::before_the_action_ends(seen.executing)
                )
            }
            Stands::Open if let Some(asked) = seen.cash_ask => format!(
                "{}. {} {} (local policy; R 4.5.2).",
                crate::game::cash_transfer::has_finished(seen.executing),
                crate::game::cash_transfer::asks(asked),
                crate::game::cash_transfer::before_the_action_ends(seen.executing)
            ),
            Stands::Open if yours && construct_launder_pending => {
                "Construct's payment step is closed. Inspect the R 2.3.6 Launder options or confirm Finish without laundering to end the card and adjust Eligibility."
                    .to_owned()
            }
            Stands::Open if yours && rally_launder_pending && seen.current_card == 22 => {
                "Rally's payment step is closed. Inspect the R 2.3.6 Launder options or confirm Finish without laundering to give Syndicate the 2nd Eligible decision on Raúl."
                    .to_owned()
            }
            Stands::Open if yours && rally_launder_pending => {
                "Rally's payment step is closed. Inspect the R 2.3.6 Launder options or confirm Finish without laundering to end the card and adjust Eligibility."
                    .to_owned()
            }
            Stands::Open if yours && fangio_handoff => {
                "You are 2nd Eligible on card 21 after Government's Event (R 2.3.4): make one of your supported choices."
                    .to_owned()
            }
            Stands::Open if yours && raul_second_handoff => {
                "You are 2nd Eligible on Raúl after 26July's Rally (R 2.3.4–5): make one of your supported choices."
                    .to_owned()
            }
            Stands::Open
                if yours
                    && seen.is_turned_card()
                    && seen.executing.is_none()
                    && let Some(next) = &seen.next =>
            {
                format!(
                    "You are {} on card {}, {}: make one of your supported choices.",
                    next.role, seen.current_card, seen.cards.current.title
                )
            }
            Stands::Open if yours => "You decide: make one of your supported choices.".to_owned(),
            Stands::Open if seen.also_may_act() == Some(faction) => format!(
                "{decider} decides its free Rally. You are executing the Event meanwhile, so you may make one of your choices below first, or none: nothing waits for them, and they end with the Rally."
            ),
            Stands::Open if choices.iter().any(|choice| choice.supported) => format!(
                "{decider} decides. Your choices below stay offered meanwhile, and nothing waits for them."
            ),
            Stands::Open if construct_launder_pending => format!(
                "{decider} closed Construct's payment step and decides whether to Launder Cash (R 2.3.6) or finish without laundering."
            ),
            Stands::Open if rally_launder_pending => format!(
                "{decider} closed Rally's payment step and decides whether to Launder Cash (R 2.3.6) or finish without laundering."
            ),
            Stands::Open if fangio_handoff => format!(
                "{decider} is 2nd Eligible on card 21 after Government's Event (R 2.3.4) and decides."
            ),
            Stands::Open if raul_second_handoff => {
                format!(
                    "{decider} is 2nd Eligible on Raúl after 26July's Rally (R 2.3.4–5) and decides."
                )
            }
            Stands::Open
                if seen.current_card == 21
                    && seen.fangio.is_none()
                    && seen.fangio_shaded.is_none() =>
            {
                format!(
                    "{decider} is 1st Eligible on card 21 (26July and Syndicate are Ineligible after card 20, R 2.3.7) and decides."
                )
            }
            Stands::Open => format!("{decider} decides."),
        };
        // Two factions execute during card 17's free Rally (R 3.1.2, 5.5; #737).
        if let Some(EventProgress::Rally(rally)) = &seen.event
            && let (Some(executor), Some(_)) = (seen.event_executor, seen.also_executing)
        {
            let rallying = rally.beneficiary.name();
            note.push_str(&if seen.also_may_act().is_none() {
                format!(" {rallying}’s free Rally remains open during this decision.")
            } else {
                format!(
                    " While {rallying} Rallies, {rallying} and {} may each transfer Resources or {} (R 1.4.1, 1.5.1).",
                    executor.name(),
                    if executor == Faction::Syndicate {
                        "remove their own pieces, and Syndicate may close its Casinos"
                    } else {
                        "remove their own pieces"
                    },
                )
            });
        }
        if in_side_decision
            && let Some(placement) = seen.manifesto.as_ref().and_then(Manifesto::pending)
        {
            note.push_str(&format!(
                " The Manifesto returns to {}'s placement decision when this closes.",
                placement.name()
            ));
        }
        if let Some(rally) = seen
            .paid_rally
            .as_ref()
            .filter(|rally| rally.payment_open())
            && in_side_decision
        {
            note.push_str(&format!(
                " {}’s Rally remains open during this decision.",
                rally.faction.name()
            ));
        }
        if (seen.fangio.as_ref().is_some_and(crate::FangioView::is_open)
            || seen.fangio_shaded.as_ref().is_some_and(|e| e.open))
            && in_side_decision
        {
            note.push_str(" Government’s Fangio Event remains open during this decision.");
        }
        Self {
            faction: (!seen.ended && !seen.card_21_complete() && !seen.card_22_complete())
                .then_some(seen.owner),
            stands,
            yours,
            note,
        }
    }
}

impl State {
    fn of(seen: &Observation) -> Self {
        Self {
            operation: seen.operation.clone(),
            action: seen.action,
            m26_action_recorded: seen.finished,
            executing: seen.executing,
            also_executing: seen.also_executing,
            event_executor: seen.event_executor,
            event: seen.event.clone(),
            manifesto: seen.manifesto.clone(),
            paid_rally: seen.paid_rally.clone(),
            train: seen.train.clone(),
            garrison: seen.garrison.clone(),
            sweep: seen.sweep.clone(),
            the_twelve: seen.the_twelve.clone(),
            fangio_shaded: seen.fangio_shaded.clone(),
            fangio: seen.fangio.clone(),
            eligibility: seen.eligibility.clone(),
            passed: seen.passed,
            next: seen.next.clone(),
            effected: seen.effected,
            special_activity: seen.special_activity.clone(),
            owed_terror: seen.owed_terror.clone(),
            kidnap_open: seen.kidnap_open,
            kidnap_stakes: seen.kidnap_stakes.clone(),
            removal: seen.removal.clone(),
            transfer: seen.transfer.clone(),
            transfer_terms: seen.transfer_terms.clone(),
            cash_ask: seen.cash_ask,
            construct_launder_pending: seen.construct_launder_pending,
            resources: seen.resources,
            standings: seen.standings.clone(),
            spaces: seen.spaces.iter().map(Space::of).collect(),
            space_reasons: seen.space_reasons.clone(),
            construct_paid: seen.construct_paid.clone(),
            available: seen.available.clone(),
            current_card: Card::of(&seen.cards.current),
            preview_card: seen.cards.preview.as_ref().map(Card::of),
            piles: seen.piles,
            played: seen.played_pile.cards.clone(),
            deck: seen.deck.clone(),
            aid: seen.aid,
            alliance: seen.alliance,
            cash: HeldCash::on(&seen.spaces),
            cash_available: seen.cash_available,
            marker_supply: seen.marker_supply,
            capabilities: seen.capabilities.clone(),
            momentum: seen.momentum.clone(),
        }
    }
}

impl Card {
    fn of(facts: &CardFacts) -> Self {
        Self {
            facts: facts.clone(),
            texts: EventStatement::of(facts.number),
        }
    }
}

impl Space {
    fn of(space: &crate::Space) -> Self {
        Self {
            id: space.id.clone(),
            name: space.name.clone(),
            terrain: space.terrain,
            population: space.population,
            economy: space.economy,
            support: space.support,
            support_level: (space.terrain != Terrain::EconomicCenter)
                .then(|| support_level(space.support)),
            control: space.control(),
            pieces: space.pieces.clone(),
            terror: space.terror,
            sabotage: space.sabotage,
        }
    }
}

impl Offer {
    fn of(choice: &Choice, card: u8) -> Self {
        let event = |text| {
            let told = EventStatement::of(card).into_iter();
            let notes = told
                .filter(|told| told.text == text)
                .map(|told| crate::Note::from(told.statement));
            Preview {
                notes: notes.collect(),
                ..Preview::default()
            }
        };
        Self {
            id: choice.id.clone(),
            label: choice.label.clone(),
            supported: choice.supported,
            explanation: choice.explanation.clone(),
            accompanies: choice.accompanies.clone(),
            remedies: choice.remedies.clone(),
            site: choice.site.clone(),
            preview: choice
                .preview
                .clone()
                .or_else(|| choice.event_text().map(event)),
        }
    }
}
