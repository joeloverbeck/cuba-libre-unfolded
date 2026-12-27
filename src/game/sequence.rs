//! The current card's Sequence of Play (R 2.3): the Eligibility the card opened with and
//! every faction action completed on it, in play order.
//!
//! Roles, recorded boxes, settlement and Pass balances are read from this record and
//! the card's printed faction order; the R 2.3.7 adjustment also takes the card's
//! Eligibility effect from its Event. An Operation or Event module records its faction's
//! action when it completes; a Pass records its committed balances. Advancing the card
//! stores the adjustment as the following card's opening Eligibility and empties the
//! record.
use super::{
    CardEndEligibility, EligibilityReason, EventText, Faction, ResourceChange, SequenceBox,
};
use serde::{Deserialize, Serialize};

/// An Operation a faction completed (R 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Operation {
    Attack,
    March,
    Terror,
    Train,
    Garrison,
    Sweep,
    Assault,
    Rally,
    Construct,
}
impl Operation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Attack => "Attack",
            Self::March => "March",
            Self::Terror => "Terror",
            Self::Train => "Train",
            Self::Garrison => "Garrison",
            Self::Sweep => "Sweep",
            Self::Assault => "Assault",
            Self::Rally => "Rally",
            Self::Construct => "Construct",
        }
    }

    /// Why executing this Operation makes its faction Ineligible (R 2.3.7).
    fn reason(self) -> EligibilityReason {
        match self {
            Self::Attack => EligibilityReason::ExecutedAttack,
            Self::Terror => EligibilityReason::ExecutedTerror,
            Self::March => EligibilityReason::ExecutedMarch,
            Self::Train => EligibilityReason::ExecutedTrain,
            Self::Garrison => EligibilityReason::ExecutedGarrison,
            Self::Sweep => EligibilityReason::ExecutedSweep,
            Self::Assault => EligibilityReason::ExecutedAssault,
            Self::Rally => EligibilityReason::ExecutedRally,
            Self::Construct => EligibilityReason::ExecutedConstruct,
        }
    }
}

/// A Special Activity accompanying an Operation (R 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SpecialActivity {
    Ambush,
    Assassinate,
    Kidnap,
    Infiltrate,
    Profit,
    Subvert,
    Transport,
    AirStrike,
    Reprisal,
    Muscle,
    Bribe,
}
impl SpecialActivity {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ambush => "Ambush",
            Self::Assassinate => "Assassinate",
            Self::Kidnap => "Kidnap",
            Self::Infiltrate => "Infiltrate",
            Self::Profit => "Profit",
            Self::Subvert => "Subvert",
            Self::Transport => "Transport",
            Self::AirStrike => "Air Strike",
            Self::Reprisal => "Reprisal",
            Self::Muscle => "Muscle",
            Self::Bribe => "Bribe",
        }
    }
}

/// One completed faction action on the current card, in chronological play order (R 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardAction {
    pub faction: Faction,
    pub kind: CardActionKind,
}

/// Whether `faction`'s Operation follows another faction's 1st Eligible Operation in
/// `actions`, a card's action record, and so is a Limited Operation (R 2.3.4–5): the
/// first action that is not a Pass is another faction's, and is not the Event.
pub(crate) fn follows_first_operation(actions: &[CardAction], faction: Faction) -> bool {
    left_to(actions, faction).is_some_and(Offered::limited)
}

/// What the 1st Eligible that executed first in `actions`, a card's action record, left
/// `faction` (R 2.3.4), or `None` where nobody has executed or `faction` itself did first.
fn left_to(actions: &[CardAction], faction: Faction) -> Option<Offered> {
    (actions.iter().find(|a| !a.kind.is_pass()))
        .filter(|first| first.faction != faction)
        .map(|first| Offered::after(Some(first.kind)))
}

/// What the Sequence of Play offers the faction that decides next, besides its Pass (R 2.3.4).
/// It comes from what the 1st Eligible executed and from nothing else, so a faction that takes
/// over a role after a Pass is offered the same (R 2.3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Offered {
    /// The 1st Eligible: an Operation, with a Special Activity if desired, or the Event.
    First,
    /// The 2nd Eligible after an Operation without a Special Activity: a Limited Operation.
    AfterOperation,
    /// The 2nd Eligible after an Operation with one: a Limited Operation or the Event.
    AfterOperationWithActivity,
    /// The 2nd Eligible after the Event: an Operation, with a Special Activity if desired.
    AfterEvent,
}

impl Offered {
    /// What the 1st Eligible left with its executed action, or `None` while nobody has executed.
    pub(crate) fn after(first: Option<CardActionKind>) -> Self {
        match first {
            None | Some(CardActionKind::Pass { .. }) => Self::First,
            Some(CardActionKind::Event(_)) => Self::AfterEvent,
            Some(kind) if kind.special_activity().is_some() => Self::AfterOperationWithActivity,
            Some(_) => Self::AfterOperation,
        }
    }

    pub(crate) fn role(self) -> &'static str {
        match self {
            Self::First => "1st Eligible",
            Self::AfterOperation | Self::AfterOperationWithActivity | Self::AfterEvent => {
                "2nd Eligible"
            }
        }
    }

    /// Whether the Operation offered is a Limited Operation (R 2.3.5).
    pub(crate) fn limited(self) -> bool {
        matches!(
            self,
            Self::AfterOperation | Self::AfterOperationWithActivity
        )
    }

    /// Whether the Event is offered.
    pub(crate) fn event(self) -> bool {
        matches!(self, Self::First | Self::AfterOperationWithActivity)
    }

    /// Everything offered, the Pass first.
    pub(crate) fn options(self) -> Vec<String> {
        let mut options = vec!["Pass".to_owned()];
        options.push(if self.limited() {
            "Limited Operation".into()
        } else {
            "Operation (with or without a Special Activity)".into()
        });
        if self.event() {
            options.push("Event".into());
        }
        options
    }

    /// The same options as a sentence lists them.
    pub(crate) fn allows(self) -> &'static str {
        match self {
            Self::First => "Pass, an Operation (with or without a Special Activity), or the Event",
            Self::AfterOperation => "Pass or a Limited Operation",
            Self::AfterOperationWithActivity => "Pass, a Limited Operation, or the Event",
            Self::AfterEvent => "Pass or an Operation (with or without a Special Activity)",
        }
    }
}

/// The box of the printed Sequence of Play track that `faction`'s action in `actions`, a card's
/// action record, takes, once it is recorded (R 2.3.4). The board prints one box for the 2nd
/// Eligible's Limited Operation or Event after an Operation with a Special Activity, and one
/// for its Operation after the Event.
pub fn recorded_box(actions: &[CardAction], faction: Faction) -> Option<SequenceBox> {
    let action = actions.iter().find(|a| a.faction == faction)?;
    Some(match (action.kind, left_to(actions, faction)) {
        (CardActionKind::Pass { .. }, _) => SequenceBox::Pass,
        (
            CardActionKind::Event(_) | CardActionKind::LimitedOperation(_),
            Some(Offered::AfterOperationWithActivity),
        ) => SequenceBox::LimitedOperationOrEvent,
        (CardActionKind::Event(_), _) => SequenceBox::Event,
        (CardActionKind::OperationOnly(_), _) => SequenceBox::OperationOnly,
        (CardActionKind::LimitedOperation(_), _) => SequenceBox::LimitedOperation,
        (CardActionKind::OperationWithSpecialActivity { .. }, _) => {
            SequenceBox::OperationWithSpecialActivity
        }
        (CardActionKind::OperationAfterEvent { .. }, _) => SequenceBox::OperationAfterEvent,
    })
}

/// What a faction completed (R 2.3.3–2.3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CardActionKind {
    /// The committed balances before and after Pass income and the cap (R 1.8, 2.3.3).
    Pass { from: u8, to: u8 },
    /// The 1st Eligible's Operation without a Special Activity.
    OperationOnly(Operation),
    /// The 2nd Eligible's Operation after an Operation (R 2.3.5).
    LimitedOperation(Operation),
    /// The 1st Eligible's Operation with a Special Activity.
    OperationWithSpecialActivity {
        operation: Operation,
        special_activity: SpecialActivity,
    },
    /// The 2nd Eligible's Operation after the Event, with a Special Activity if desired.
    OperationAfterEvent {
        operation: Operation,
        special_activity: Option<SpecialActivity>,
    },
    /// The Event, with the side executed when the card is Dual-use (R 5.2).
    Event(Option<EventText>),
}
impl CardActionKind {
    pub fn is_pass(self) -> bool {
        matches!(self, Self::Pass { .. })
    }

    /// The completed Operation, if any.
    pub fn operation(self) -> Option<Operation> {
        match self {
            Self::OperationOnly(operation)
            | Self::LimitedOperation(operation)
            | Self::OperationWithSpecialActivity { operation, .. }
            | Self::OperationAfterEvent { operation, .. } => Some(operation),
            Self::Pass { .. } | Self::Event(_) => None,
        }
    }

    /// The Special Activity that accompanied the Operation, if any.
    pub fn special_activity(self) -> Option<SpecialActivity> {
        match self {
            Self::OperationWithSpecialActivity {
                special_activity, ..
            } => Some(special_activity),
            Self::OperationAfterEvent {
                special_activity, ..
            } => special_activity,
            _ => None,
        }
    }

    /// The concrete Operation as a record names it: "Terror with Kidnap",
    /// "Limited Construct", "Rally". `None` for a Pass or an Event.
    pub fn operation_label(self) -> Option<String> {
        let operation = self.operation()?.name();
        Some(match self {
            Self::LimitedOperation(_) => format!("Limited {operation}"),
            _ => match self.special_activity() {
                Some(activity) => format!("{operation} with {}", activity.name()),
                None => operation.to_owned(),
            },
        })
    }
}

/// How the card's Event changes the R 2.3.7 adjustment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EventEligibility {
    /// An executed Event makes its executor Ineligible.
    Ordinary,
    /// The Event keeps its executor Eligible (card 19's Manifesto).
    RetainsExecutor,
    /// The executed Event keeps `Faction` Ineligible whatever it did (card 17 shaded),
    /// unless its own Operation or Event already does.
    MakesIneligible(Faction),
}

/// The current card's opening Eligibility and completed actions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sequence {
    /// Eligibility the card opened with, indexed like `Faction::ALL`: a match's first card
    /// as its start says, each later card with the preceding card's adjustment (R 2.3.7).
    opening: [bool; 4],
    /// Completed faction actions on the current card, in play order.
    actions: Vec<CardAction>,
}

impl Sequence {
    /// A card opened with this Eligibility, nothing recorded.
    pub(super) fn opened(opening: [bool; 4]) -> Self {
        Self {
            opening,
            actions: Vec::new(),
        }
    }

    pub(super) fn opening(&self) -> [bool; 4] {
        self.opening
    }

    /// Opens a card that play has not reached, such as the Raúl position `Played`
    /// reads its menus from and rule fixtures.
    pub(super) fn set_opening(&mut self, opening: [bool; 4]) {
        self.opening = opening;
    }

    pub(super) fn actions(&self) -> &[CardAction] {
        &self.actions
    }

    pub(super) fn record(&mut self, faction: Faction, kind: CardActionKind) {
        debug_assert!(
            !self.acted(faction),
            "{faction:?} already completed an action on this card"
        );
        self.actions.push(CardAction { faction, kind });
    }

    /// Turns to the following card: its opening is this card's adjustment (R 2.3.7).
    pub(super) fn advance(&mut self, adjustment: [CardEndEligibility; 4]) {
        self.opening = adjustment.map(|result| result.eligible);
        self.actions.clear();
    }

    pub(super) fn action_of(&self, faction: Faction) -> Option<CardActionKind> {
        self.actions
            .iter()
            .find(|a| a.faction == faction)
            .map(|a| a.kind)
    }

    pub(super) fn acted(&self, faction: Faction) -> bool {
        self.action_of(faction).is_some()
    }

    pub(super) fn passed(&self, faction: Faction) -> bool {
        self.action_of(faction).is_some_and(CardActionKind::is_pass)
    }

    pub(super) fn last(&self) -> Option<&CardAction> {
        self.actions.last()
    }

    fn non_passes(&self) -> impl Iterator<Item = &CardAction> {
        self.actions.iter().filter(|a| !a.kind.is_pass())
    }

    /// The 1st Eligible faction's executed action, once one exists.
    pub(super) fn first_non_pass(&self) -> Option<&CardAction> {
        self.non_passes().next()
    }

    /// The 2nd Eligible faction's executed action, once one exists.
    pub(super) fn second_non_pass(&self) -> Option<&CardAction> {
        self.non_passes().nth(1)
    }

    /// Factions Eligible at the card's opening that have yet to act, in `order`.
    pub(super) fn remaining(&self, order: [Faction; 4]) -> impl Iterator<Item = Faction> + '_ {
        order
            .into_iter()
            .filter(|&f| self.opening[f.index()] && !self.acted(f))
    }

    /// The 1st and 2nd Eligible factions: the first two to execute, with each Pass
    /// handing its role to the next Eligible faction in order (R 2.3.2–2.3.3). Once
    /// nobody is left, the faction that last Passed as 2nd Eligible keeps 2nd; if nobody
    /// executed, the last faction to act keeps 1st.
    pub(super) fn roles(&self, order: [Faction; 4]) -> (Faction, Option<Faction>) {
        let mut remaining = self.remaining(order);
        if let Some(first) = self.first_non_pass() {
            // With nobody left to take 2nd Eligible, the faction that last Passed in that
            // role keeps it on the settled card.
            let second = self
                .second_non_pass()
                .map(|a| a.faction)
                .or_else(|| remaining.next())
                .or_else(|| {
                    self.actions
                        .last()
                        .map(|a| a.faction)
                        .filter(|&f| f != first.faction)
                });
            return (first.faction, second);
        }
        match remaining.next() {
            Some(first) => (first, remaining.next()),
            None => (
                self.actions
                    .last()
                    .map_or(*order.last().expect("four factions"), |a| a.faction),
                None,
            ),
        }
    }

    /// What the Sequence of Play offers the faction that decides next (R 2.3.4).
    pub(super) fn offered(&self) -> Offered {
        Offered::after(self.first_non_pass().map(|first| first.kind))
    }

    /// The faction that decides next, or `None` once nobody is left to take 2nd Eligible.
    pub(super) fn deciding(&self, order: [Faction; 4]) -> Option<Faction> {
        let (first, second) = self.roles(order);
        match self.offered() {
            Offered::First => Some(first),
            _ => second,
        }
    }

    /// What `operation`, executed now with `special_activity` or none, records (R 2.3.4–5).
    pub(super) fn completed(
        &self,
        operation: Operation,
        special_activity: Option<SpecialActivity>,
    ) -> CardActionKind {
        match (self.offered(), special_activity) {
            (Offered::First, None) => CardActionKind::OperationOnly(operation),
            (Offered::First, Some(special_activity)) => {
                CardActionKind::OperationWithSpecialActivity {
                    operation,
                    special_activity,
                }
            }
            (Offered::AfterEvent, special_activity) => CardActionKind::OperationAfterEvent {
                operation,
                special_activity,
            },
            (Offered::AfterOperation | Offered::AfterOperationWithActivity, activity) => {
                debug_assert!(activity.is_none(), "a Limited Operation takes none");
                CardActionKind::LimitedOperation(operation)
            }
        }
    }

    /// Whether an Operation executed now is a Limited Operation: it follows the 1st Eligible
    /// faction's Operation (R 2.3.4–5).
    pub(super) fn next_is_limited(&self) -> bool {
        self.offered().limited()
    }

    /// The card is settled once two factions executed an Operation or Event, or every
    /// Eligible faction has acted (R 2.3.2, 2.3.7).
    pub(super) fn settled(&self, order: [Faction; 4]) -> bool {
        self.second_non_pass().is_some() || self.remaining(order).next().is_none()
    }

    /// The box `faction`'s recorded action occupies ([`recorded_box`]).
    pub(super) fn sequence_box(&self, faction: Faction) -> Option<SequenceBox> {
        recorded_box(&self.actions, faction)
    }

    /// The R 2.3.7 adjustment once the card is settled.
    pub(super) fn adjustment(
        &self,
        order: [Faction; 4],
        event: EventEligibility,
    ) -> Option<[CardEndEligibility; 4]> {
        if !self.settled(order) {
            return None;
        }
        Some(Faction::ALL.map(|faction| {
            let restricted = event == EventEligibility::MakesIneligible(faction);
            let (eligible, reason) = match self.action_of(faction) {
                Some(CardActionKind::Event(_)) if event == EventEligibility::RetainsExecutor => {
                    (true, EligibilityReason::EventRetainsEligibility)
                }
                Some(CardActionKind::Event(_)) => (false, EligibilityReason::ExecutedEvent),
                Some(kind) if let Some(operation) = kind.operation() => (false, operation.reason()),
                _ if restricted => (false, EligibilityReason::EventMakesIneligible),
                Some(_) => (true, EligibilityReason::Passed),
                None => (true, EligibilityReason::NoOperationOrEvent),
            };
            CardEndEligibility {
                faction,
                eligible,
                reason,
            }
        }))
    }

    /// Each committed Pass's balances, in play order (R 2.3.3).
    pub(super) fn pass_changes(&self) -> Vec<ResourceChange> {
        self.actions
            .iter()
            .filter_map(|a| match a.kind {
                CardActionKind::Pass { from, to } => Some(ResourceChange {
                    faction: a.faction,
                    from,
                    to,
                }),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CARD_17_ORDER;
    use Faction::{Directorio, Government, M26, Syndicate};

    fn pass(from: u8, to: u8) -> CardActionKind {
        CardActionKind::Pass { from, to }
    }

    #[test]
    fn the_last_2nd_eligible_pass_keeps_the_role_on_the_settled_card() {
        // Card 21's shape: Government and Directorio Eligible; Government's Event, then
        // Directorio Passes as 2nd Eligible with nobody left (R 2.3.3).
        let order = [Government, M26, Directorio, Syndicate];
        let mut sequence = Sequence::opened([true; 4]);
        sequence.set_opening([true, false, true, false]);
        sequence.record(Government, CardActionKind::Event(Some(EventText::Unshaded)));
        assert_eq!(sequence.roles(order), (Government, Some(Directorio)));
        sequence.record(Directorio, pass(4, 5));
        assert!(sequence.settled(order));
        assert_eq!(sequence.roles(order), (Government, Some(Directorio)));

        // Card 17: 26July's Operation, then every other faction Passes in turn.
        let mut sequence = Sequence::opened([true; 4]);
        sequence.record(M26, CardActionKind::OperationOnly(Operation::Terror));
        sequence.record(Directorio, pass(5, 6));
        sequence.record(Government, pass(6, 9));
        assert_eq!(sequence.roles(CARD_17_ORDER), (M26, Some(Syndicate)));
        sequence.record(Syndicate, pass(15, 16));
        assert!(sequence.settled(CARD_17_ORDER));
        assert_eq!(sequence.roles(CARD_17_ORDER), (M26, Some(Syndicate)));
    }

    #[test]
    fn a_pass_hands_its_role_to_the_next_eligible_faction() {
        let mut sequence = Sequence::opened([true; 4]);
        assert_eq!(sequence.roles(CARD_17_ORDER), (M26, Some(Directorio)));
        sequence.record(M26, pass(0, 1));
        assert_eq!(
            sequence.roles(CARD_17_ORDER),
            (Directorio, Some(Government))
        );
        sequence.record(Directorio, CardActionKind::OperationOnly(Operation::Rally));
        assert_eq!(
            sequence.roles(CARD_17_ORDER),
            (Directorio, Some(Government))
        );
        assert!(!sequence.settled(CARD_17_ORDER));
        sequence.record(Government, pass(6, 9));
        assert_eq!(sequence.roles(CARD_17_ORDER), (Directorio, Some(Syndicate)));
        sequence.record(
            Syndicate,
            CardActionKind::LimitedOperation(Operation::Construct),
        );
        assert!(sequence.settled(CARD_17_ORDER));
        assert_eq!(
            sequence.pass_changes(),
            vec![
                ResourceChange {
                    faction: M26,
                    from: 0,
                    to: 1
                },
                ResourceChange {
                    faction: Government,
                    from: 6,
                    to: 9
                },
            ]
        );
    }

    #[test]
    fn the_opening_skips_ineligible_factions_and_settles_when_none_remain() {
        let mut sequence = Sequence::opened([true; 4]);
        sequence.set_opening([true, false, false, true]);
        assert_eq!(sequence.roles(CARD_17_ORDER), (Government, Some(Syndicate)));
        sequence.record(Government, pass(3, 6));
        assert_eq!(sequence.roles(CARD_17_ORDER), (Syndicate, None));
        sequence.record(Syndicate, pass(49, 49));
        assert!(sequence.settled(CARD_17_ORDER));
        assert_eq!(sequence.roles(CARD_17_ORDER), (Syndicate, None));
        let adjusted = sequence
            .adjustment(CARD_17_ORDER, EventEligibility::Ordinary)
            .unwrap();
        assert_eq!(
            adjusted.map(|r| (r.eligible, r.reason)),
            [
                (true, EligibilityReason::Passed),
                (true, EligibilityReason::NoOperationOrEvent),
                (true, EligibilityReason::NoOperationOrEvent),
                (true, EligibilityReason::Passed),
            ]
        );
        sequence.advance(adjusted);
        assert!(sequence.actions().is_empty());
        assert_eq!(sequence.opening(), [true; 4]);
    }

    #[test]
    fn event_exceptions_change_only_the_named_faction() {
        let mut sequence = Sequence::opened([true; 4]);
        sequence.record(M26, CardActionKind::Event(None));
        sequence.record(Directorio, CardActionKind::OperationOnly(Operation::Rally));
        let retained = sequence
            .adjustment(CARD_17_ORDER, EventEligibility::RetainsExecutor)
            .unwrap();
        assert_eq!(
            retained[M26.index()].reason,
            EligibilityReason::EventRetainsEligibility
        );
        assert!(retained[M26.index()].eligible);
        let restricted = sequence
            .adjustment(CARD_17_ORDER, EventEligibility::MakesIneligible(Government))
            .unwrap();
        assert_eq!(
            restricted[Government.index()].reason,
            EligibilityReason::EventMakesIneligible
        );
        assert_eq!(
            restricted[M26.index()].reason,
            EligibilityReason::ExecutedEvent
        );
    }

    /// The boxes of the printed board (R 2.3.4): for the "1st Faction" Op only, Op With
    /// Special Activity and Event, and beside each for the "2nd Faction" LimOp, LimOp or
    /// Event, and Op, May add Special Activity. A Pass before them gives no role.
    #[test]
    fn each_action_takes_the_box_that_the_printed_board_gives_it() {
        let assault = Operation::Assault;
        let terror = Operation::Terror;
        let event = CardActionKind::Event(Some(EventText::Shaded));
        let kidnap = CardActionKind::OperationWithSpecialActivity {
            operation: terror,
            special_activity: SpecialActivity::Kidnap,
        };
        // Government as 2nd Eligible after 26July's action and Directorio's Pass.
        let after = |first: Option<CardActionKind>| {
            let mut sequence = Sequence::opened([true; 4]);
            sequence.record(M26, first.unwrap_or(pass(0, 1)));
            sequence.record(Directorio, pass(5, 6));
            sequence
        };
        let boxed = |mut sequence: Sequence, kind| {
            sequence.record(Government, kind);
            assert_eq!(sequence.sequence_box(Directorio), Some(SequenceBox::Pass));
            assert_eq!(sequence.sequence_box(Syndicate), None);
            sequence.sequence_box(Government).unwrap().name()
        };
        for (first, activity, expected) in [
            (None, None, "Operation Only"),
            (
                None,
                Some(SpecialActivity::Transport),
                "Operation + Special Activity",
            ),
            (
                Some(CardActionKind::OperationOnly(terror)),
                None,
                "Limited Operation",
            ),
            (Some(kidnap), None, "Limited Operation or Event"),
            (Some(event), None, "Operation after the Event"),
            (
                Some(event),
                Some(SpecialActivity::Transport),
                "Operation after the Event",
            ),
        ] {
            let sequence = after(first);
            let done = sequence.completed(assault, activity);
            assert_eq!(done.special_activity(), activity);
            assert_eq!(boxed(sequence, done), expected);
        }
        assert_eq!(boxed(after(None), event), "Event");
        assert_eq!(
            boxed(after(Some(kidnap)), event),
            "Limited Operation or Event"
        );
    }

    #[test]
    fn operation_labels_name_the_concrete_operation() {
        let label = |kind: CardActionKind| kind.operation_label();
        assert_eq!(
            label(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Terror,
                special_activity: SpecialActivity::Kidnap,
            }),
            Some("Terror with Kidnap".into())
        );
        assert_eq!(
            label(CardActionKind::OperationAfterEvent {
                operation: Operation::Construct,
                special_activity: None,
            }),
            Some("Construct".into())
        );
        assert_eq!(
            label(CardActionKind::LimitedOperation(Operation::Construct)),
            Some("Limited Construct".into())
        );
        assert_eq!(label(pass(1, 2)), None);
        assert_eq!(label(CardActionKind::Event(Some(EventText::Shaded))), None);
    }
}
