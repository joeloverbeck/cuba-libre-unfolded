//! What can be read about the two cards showing (R 2.2, 2.3, 5.0–5.4): the facts
//! printed on each face, and where its Event stands in the current play. The card tag
//! and the development seat only read these.
//!
//! The faction orders, Event layouts and lasting-effect boxes of the 48 Events are
//! transcribed from the supplied faces and agree with the third-printing playbook's card
//! list (p. 36) and event texts (pp. 32–35). What an Event does is stated, in this
//! repository's own words, only for the cards whose play is built. The titles of all 52
//! cards are in `titles`.
use super::{EventStep, Faction, Game, Offered, SequenceBox};

pub(super) const MANIFESTO: &str = "Each faction in turn, in the card's faction order, may add 2 pieces other than Casinos to a space that already has a piece of its own. The executing faction stays Eligible.";

pub(super) const THE_TWELVE_UNSHADED: &str =
    "A faction Marches for free, then Rallies for free in one of its March destinations.";
pub(super) const THE_TWELVE_SHADED: &str =
    "From the space with the most Guerrillas, remove half its Guerrillas, rounded up.";

pub(super) const FANGIO_UNSHADED: &str = "Shift one City one level toward Active Opposition, or two levels if it contains a 26July piece.";
pub(super) const FANGIO_SHADED: &str = "In each of two spaces with Casinos, open a closed Casino or place one Cash marker with a Guerrilla or cube.";
/// What an Event states whose play this build has not built. Its picture still shows a person
/// the printed text.
const EVENT_NOT_PLAYED: &str =
    "This build does not play this Event yet, so its text is not stated here.";
use serde::{Deserialize, Serialize};

/// What the Event's text offers its executing faction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EventKind {
    /// An unshaded and a shaded text; the executing faction chooses one (R 5.2).
    DualUse,
    /// One text, carried out as written (R 5.1).
    Single,
}
impl EventKind {
    pub fn text(self) -> &'static str {
        match self {
            Self::DualUse => "Dual-use: the executing faction chooses unshaded or shaded",
            Self::Single => "Single text: the executing faction carries it out",
        }
    }
    fn rule(self) -> &'static str {
        match self {
            Self::DualUse => "R 5.2",
            Self::Single => "R 5.1",
        }
    }
}

/// A box on the face that makes the Event last beyond its execution (R 5.3, 5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LastingEffect {
    InsurgentCapability {
        in_effect: bool,
    },
    /// Dual-use lasting alternatives: unshaded is an Insurgent Capability (R 5.3) and
    /// shaded is Government Momentum (R 5.4). At most one takes effect if executed.
    CapabilityOrMomentum {
        capability_in_effect: bool,
        momentum_in_effect: bool,
    },
    /// Only one text of a dual-use Event is in a box.
    OneText {
        text: EventText,
        effect: LastingBox,
        in_effect: bool,
    },
}

/// The two boxes that a lasting text is printed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LastingBox {
    /// For the rest of the game (R 5.3).
    InsurgentCapability,
    /// Until the next Propaganda round's Reset (R 5.4).
    GovernmentMomentum,
}
impl LastingEffect {
    fn text(self) -> String {
        match self {
            Self::InsurgentCapability { in_effect } => {
                let name = "Insurgent Capability";
                if in_effect {
                    format!("{name} · in effect")
                } else {
                    format!("{name} · not in effect until executed")
                }
            }
            Self::CapabilityOrMomentum {
                capability_in_effect: true,
                ..
            } => "Insurgent Capability · in effect (unshaded)".into(),
            Self::CapabilityOrMomentum {
                momentum_in_effect: true,
                ..
            } => "Government Momentum · in effect until Propaganda (shaded)".into(),
            Self::CapabilityOrMomentum { .. } => {
                "Unshaded: Insurgent Capability\nShaded: Government Momentum\nNeither is in effect"
                    .into()
            }
            Self::OneText {
                text,
                effect,
                in_effect,
            } => {
                let (name, lasts) = match effect {
                    LastingBox::InsurgentCapability => ("Insurgent Capability", ""),
                    LastingBox::GovernmentMomentum => ("Government Momentum", " until Propaganda"),
                };
                if in_effect {
                    format!("{name} · in effect{lasts} ({})", text.name())
                } else {
                    let text = match text {
                        EventText::Unshaded => "Unshaded",
                        EventText::Shaded => "Shaded",
                    };
                    format!("{text}: {name}\nNot in effect until executed")
                }
            }
        }
    }
    fn rules(self) -> &'static [&'static str] {
        match self {
            Self::InsurgentCapability { .. } => &["R 5.3"],
            Self::CapabilityOrMomentum { .. } => &["R 5.3", "R 5.4"],
            Self::OneText { effect, .. } => match effect {
                LastingBox::InsurgentCapability => &["R 5.3"],
                LastingBox::GovernmentMomentum => &["R 5.4"],
            },
        }
    }
}

/// The role of an Eligible faction on the card (R 2.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Role {
    First,
    Second,
}

/// Which of a dual-use Event's texts is being, or was, carried out (R 5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventText {
    Unshaded,
    Shaded,
}
impl EventText {
    fn name(self) -> &'static str {
        match self {
            Self::Unshaded => "unshaded",
            Self::Shaded => "shaded",
        }
    }
}

/// Where a shown card's Event stands now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EventStatus {
    /// The preview: the draw deck's top card, played after the current card (R 2.3.8).
    Preview {
        after: u8,
    },
    /// The card ended without anyone executing its Event.
    Unexecuted,
    /// This build does not play the Event yet, so nobody may execute it.
    NotBuilt,
    /// An Eligible faction may execute the Event now (R 2.3.4).
    Open {
        faction: Faction,
        role: Role,
    },
    /// The 1st Eligible is executing its Operation. The 2nd may execute the Event only
    /// if a Special Activity accompanies that Operation (R 2.3.4).
    AwaitingOperation {
        executing: Faction,
        second: Faction,
        special_activity: bool,
    },
    /// Nobody executes the Event on this card: after the 1st Eligible's Operation Only the
    /// 2nd may take only a Limited Operation, or the faction acting is Eligible alone and has
    /// no 2nd after it (R 2.3.4).
    Closed {
        executed: Faction,
        second: Option<Faction>,
    },
    /// The last Eligible faction is executing an Operation Only (R 2.3.4).
    ChosenOperationOnly {
        faction: Faction,
    },
    SingleInProgress {
        faction: Faction,
        decider: Faction,
    },
    SingleResolved {
        faction: Faction,
    },
    InProgress {
        faction: Faction,
        text: EventText,
    },
    Resolved {
        faction: Faction,
        text: EventText,
    },
}
impl EventStatus {
    pub fn text(self) -> String {
        match self {
            Self::Preview { after } => {
                format!("Event not yet open: this card is played after card {after}")
            }
            Self::Unexecuted => "The card ended without executing its Event".into(),
            Self::NotBuilt => "This Event is not in this build yet".into(),
            Self::Open { faction, role } => format!(
                "Event open to {} as {} Eligible",
                faction.name(),
                match role {
                    Role::First => "1st",
                    Role::Second => "2nd",
                }
            ),
            Self::AwaitingOperation {
                executing,
                second,
                special_activity: false,
            } => format!(
                "Event not yet open: {} may execute it if {}'s Operation includes a Special Activity",
                second.name(),
                executing.name()
            ),
            Self::AwaitingOperation {
                executing, second, ..
            } => format!(
                "Event not yet open: {} may execute it once {} ends its Operation",
                second.name(),
                executing.name()
            ),
            Self::Closed {
                executed,
                second: Some(second),
            } => format!(
                "Event not open this card: after {}'s Operation Only, {} may take only a Limited Operation",
                executed.name(),
                second.name()
            ),
            Self::Closed {
                executed,
                second: None,
            } => format!(
                "Event not open this card: no Eligible faction follows {}",
                executed.name()
            ),
            Self::ChosenOperationOnly { faction } => {
                format!("Event closed: {} chose Operation Only", faction.name())
            }
            Self::SingleInProgress { faction, decider } => format!(
                "Event in progress: {} executes. {} decides whether to place.",
                faction.name(),
                decider.name(),
            ),
            Self::SingleResolved { faction } => {
                format!("Event resolved: {} executed it", faction.name())
            }
            Self::InProgress { faction, text } => format!(
                "Event in progress: {} is executing the {} text",
                faction.name(),
                text.name()
            ),
            Self::Resolved { faction, text } => format!(
                "Event resolved: {} executed the {} text",
                faction.name(),
                text.name()
            ),
        }
    }
    fn rule(self) -> &'static str {
        match self {
            Self::Preview { .. } => "R 2.3.8",
            _ => "R 2.3.4",
        }
    }
}

/// The card tag's words for each fact, worded once here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CardWords {
    pub event: &'static str,
    pub status: String,
    pub lasting: String,
    pub rules: String,
}

/// What one text of a card's Event does, in this repository's own words (R 5.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EventStatement {
    /// Which text of a dual-use Event (R 5.2); none for a single text.
    pub text: Option<EventText>,
    pub statement: &'static str,
    /// The card and the rules it rests on.
    pub rules: &'static str,
    /// Which factions may execute it in this build.
    pub played: String,
}

/// Whether `card` has a play of its own, written before any other card could be turned: each
/// of cards 18 to 22 opens only after the one before it (#792 and #793 replace them).
pub(super) const fn is_scripted(card: u8) -> bool {
    matches!(card, 18..=22)
}

/// Whether this build states what the Event of `card` does.
fn is_stated(card: u8) -> bool {
    card == 17 || is_scripted(card)
}

impl EventStatement {
    /// Each text of the Event of `card`.
    pub fn of(card: u8) -> Vec<Self> {
        use EventText::{Shaded, Unshaded};
        let texts: &[(Option<EventText>, &str, &str)] = match card {
            17 => &[
                (
                    Some(Unshaded),
                    "The executing faction selects 26July or Directorio. That faction Rallies, free, in each space where it has a Base, whatever the Support or Opposition there.",
                    "Card 17; R 3.3.1, 5.1, 5.2, 5.5",
                ),
                (
                    Some(Shaded),
                    "Every 26July Guerrilla on the map becomes Active, and 26July is Ineligible until the next card has been played.",
                    "Card 17; R 1.4.3, 2.3.7, 5.1, 5.2",
                ),
            ],
            18 => &[(
                None,
                "An Insurgent Capability, in effect once the Event is executed: Operations and Special Activities of 26July and Directorio may not remove each other's pieces or alter Opposition already placed. One player of both may transfer between them. If one of the two removes 2 of its own Bases at once, the Capability ends. The executing faction stays Eligible for the next card.",
                "Card 18; R 2.3.7, 5.1, 5.3",
            )],
            19 => &[(None, MANIFESTO, "Card 19; R 1.4.1, 5.1")],
            20 => &[
                (
                    Some(Unshaded),
                    THE_TWELVE_UNSHADED,
                    "Card 20; R 3.3.1, 3.3.2, 5.2, 5.5",
                ),
                (
                    Some(Shaded),
                    THE_TWELVE_SHADED,
                    "Card 20; R 1.4.1, 5.1, 5.2",
                ),
            ],
            21 => &[
                (Some(Unshaded), FANGIO_UNSHADED, "Card 21; R 1.6, 5.2"),
                (Some(Shaded), FANGIO_SHADED, "Card 21; R 4.5.2, 5.2"),
            ],
            22 => &[
                (
                    Some(Unshaded),
                    "An Insurgent Capability, in effect once the Event is executed: 26July may reroll each Attack or Kidnap.",
                    "Card 22; R 3.3.3, 4.3.3, 5.2, 5.3",
                ),
                (
                    Some(Shaded),
                    "Government Momentum, in effect until the next Propaganda round's Reset: add to Aid twice any Resources taken by Kidnap.",
                    "Card 22; R 1.8, 4.3.3, 5.2, 5.4, 6.5",
                ),
            ],
            _ => match printed(card).kind {
                EventKind::Single => &[(None, EVENT_NOT_PLAYED, "R 5.1")],
                EventKind::DualUse => &[
                    (Some(Unshaded), EVENT_NOT_PLAYED, "R 5.2"),
                    (Some(Shaded), EVENT_NOT_PLAYED, "R 5.2"),
                ],
            },
        };
        texts
            .iter()
            .map(|(text, statement, rules)| {
                let by: Vec<_> = super::played::event_by(card, *text)
                    .into_iter()
                    .map(Faction::name)
                    .collect();
                let played = match by[..] {
                    [] => "not in this build".to_owned(),
                    _ => format!("in this build, by {}", by.join(" or ")),
                };
                Self {
                    text: *text,
                    statement,
                    rules,
                    played,
                }
            })
            .collect()
    }
}

/// One shown card: its printed facts and where its Event stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CardFacts {
    pub number: u8,
    pub title: &'static str,
    /// The printed faction order, left to right (R 2.3.2).
    pub order: [Faction; 4],
    pub kind: EventKind,
    pub lasting: Option<LastingEffect>,
    pub status: EventStatus,
    /// The rules behind the status, the Event's kind and its lasting effect.
    pub rules: Vec<&'static str>,
    pub words: CardWords,
}

/// The current card, on top of the played pile, and the preview, on top of the draw
/// deck, or `None` where that is empty (R 2.2, 2.3.8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShownCards {
    pub current: CardFacts,
    pub preview: Option<CardFacts>,
}

/// The cards in a deck: 48 Events and 4 Propaganda cards (Deck Preparation).
pub const DECK_CARDS: u8 = 52;
/// The Events in a deck, numbered from 1 (Deck Preparation).
pub const EVENT_CARDS: u8 = DECK_CARDS - PROPAGANDA_CARDS;
/// The Propaganda cards in a deck; the game ends at the fourth (R 2.4.1).
pub const PROPAGANDA_CARDS: u8 = 4;

/// Whether a card is one of the four Propaganda cards, which the playbook's card list
/// numbers 49 to 52.
pub fn is_propaganda(card: u8) -> bool {
    (49..=DECK_CARDS).contains(&card)
}

/// What the two piles show without opening them (R 2.2): how many cards each holds
/// and how many Propaganda cards have been played. The order of the cards under the
/// preview is not among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Piles {
    /// Cards in the played pile, counting the current card on top of it.
    pub played: u8,
    /// Cards in the draw deck, counting the preview on top of it.
    pub deck: u8,
    /// Propaganda cards played so far, the current card among them if it is one.
    pub propaganda_played: u8,
    /// The Propaganda cards in the deck.
    pub propaganda_cards: u8,
}

impl Piles {
    /// The piles for the cards played before the current one, the current card and
    /// the number of cards in the draw deck.
    pub(crate) fn new(played_before: &[u8], current: u8, deck: usize) -> Self {
        let played = played_before.iter().chain([&current]);
        Self {
            played: played_before.len() as u8 + 1,
            deck: deck as u8,
            propaganda_played: played.filter(|card| is_propaganda(**card)).count() as u8,
            propaganda_cards: PROPAGANDA_CARDS,
        }
    }
}

/// What lasting-effect boxes a face prints (R 5.3, 5.4).
#[derive(Clone, Copy)]
enum PrintedLasting {
    None,
    InsurgentCapability,
    CapabilityOrMomentum,
    OneText(EventText, LastingBox),
}

/// What a face prints of its Event besides its text.
struct Printed {
    kind: EventKind,
    lasting: PrintedLasting,
}

/// The 24 printed faction orders (R 2.3.2). The Events go through them in turn, two cards to
/// each: cards 1 and 2 print the first.
const ORDERS: [[Faction; 4]; 24] = {
    const G: Faction = Faction::Government;
    const M: Faction = Faction::M26;
    const D: Faction = Faction::Directorio;
    const S: Faction = Faction::Syndicate;
    [
        [G, M, D, S],
        [G, M, S, D],
        [G, D, M, S],
        [G, D, S, M],
        [G, S, M, D],
        [G, S, D, M],
        [M, G, D, S],
        [M, G, S, D],
        [M, D, G, S],
        [M, D, S, G],
        [M, S, G, D],
        [M, S, D, G],
        [D, G, M, S],
        [D, G, S, M],
        [D, M, G, S],
        [D, M, S, G],
        [D, S, G, M],
        [D, S, M, G],
        [S, G, M, D],
        [S, G, D, M],
        [S, M, G, D],
        [S, M, D, G],
        [S, D, G, M],
        [S, D, M, G],
    ]
};

/// The faction order that Event `card` prints, left to right (R 2.3.2).
pub const fn printed_order(card: u8) -> [Faction; 4] {
    ORDERS[(card as usize - 1) / 2]
}

fn printed(card: u8) -> Printed {
    use EventText::{Shaded, Unshaded};
    use LastingBox::{GovernmentMomentum, InsurgentCapability};
    let kind = match card {
        11 | 13 | 18 | 19 | 35 => EventKind::Single,
        _ => EventKind::DualUse,
    };
    let lasting = match card {
        13 | 18 => PrintedLasting::InsurgentCapability,
        2 | 22 => PrintedLasting::CapabilityOrMomentum,
        28 | 30 => PrintedLasting::OneText(Unshaded, InsurgentCapability),
        43 | 48 => PrintedLasting::OneText(Shaded, InsurgentCapability),
        1 | 4 | 5 | 6 | 10 => PrintedLasting::OneText(Shaded, GovernmentMomentum),
        _ => PrintedLasting::None,
    };
    Printed { kind, lasting }
}

impl CardFacts {
    fn new(number: u8, status: EventStatus, capabilities: &[String], momentum: &[String]) -> Self {
        let title = super::titles::title(number);
        let order = printed_order(number);
        let Printed { kind, lasting } = printed(number);
        let lasting = match lasting {
            PrintedLasting::None => None,
            PrintedLasting::InsurgentCapability => Some(LastingEffect::InsurgentCapability {
                in_effect: capabilities.iter().any(|c| c == title),
            }),
            PrintedLasting::CapabilityOrMomentum => Some(LastingEffect::CapabilityOrMomentum {
                capability_in_effect: capabilities.iter().any(|c| c == title),
                momentum_in_effect: momentum.iter().any(|m| m == title),
            }),
            PrintedLasting::OneText(text, effect) => {
                let held = match effect {
                    LastingBox::InsurgentCapability => capabilities,
                    LastingBox::GovernmentMomentum => momentum,
                };
                Some(LastingEffect::OneText {
                    text,
                    effect,
                    in_effect: held.iter().any(|held| held == title),
                })
            }
        };
        let mut stands = status.text();
        if matches!(status, EventStatus::Preview { .. }) && !is_stated(number) {
            stands.push_str(". This build does not play it yet");
        }
        let mut rules = vec![status.rule(), kind.rule()];
        if let Some(effect) = lasting {
            rules.extend_from_slice(effect.rules());
        }
        Self {
            number,
            title,
            order,
            kind,
            lasting,
            status,
            words: CardWords {
                event: kind.text(),
                status: stands,
                lasting: lasting.map_or_else(|| "None".into(), LastingEffect::text),
                rules: rules.join(" · "),
            },
            rules,
        }
    }
}

impl Game {
    /// Where the current card's Event stands, from the Eligibility record and the
    /// Event's progress.
    fn current_event(&self) -> EventStatus {
        if !is_stated(self.current_card()) {
            return if self.turned_play_over() {
                EventStatus::Unexecuted
            } else {
                EventStatus::NotBuilt
            };
        }
        let eligibility = self.eligibility();
        let second = eligibility.second;
        if self.current_card() == 22 {
            return if self.card_22_complete() {
                EventStatus::Unexecuted
            } else if self.operations.rally().is_some()
                || eligibility.m26_box == Some(SequenceBox::OperationOnly)
            {
                // 26July's Rally on Raúl is an Operation Only in this build.
                EventStatus::Closed {
                    executed: Faction::M26,
                    second,
                }
            } else {
                EventStatus::Open {
                    faction: eligibility.first,
                    role: Role::First,
                }
            };
        }
        if self.current_card() == 21 {
            let faction = eligibility.first;
            if self.fangio_shaded_resolved() {
                return EventStatus::Resolved {
                    faction,
                    text: EventText::Shaded,
                };
            }
            if self.fangio_shaded_open() {
                return EventStatus::InProgress {
                    faction,
                    text: EventText::Shaded,
                };
            }
            if let Some(fangio) = &self.fangio {
                return if fangio.is_resolved() {
                    EventStatus::Resolved {
                        faction,
                        text: fangio.text(),
                    }
                } else {
                    EventStatus::InProgress {
                        faction,
                        text: fangio.text(),
                    }
                };
            }
            return EventStatus::Open {
                faction,
                role: Role::First,
            };
        }
        if self.current_card() == 20 {
            let faction = eligibility.first;
            if self.the_twelve_resolved() {
                return EventStatus::Resolved {
                    faction,
                    text: EventText::Shaded,
                };
            }
            if self.the_twelve_open() {
                return EventStatus::InProgress {
                    faction,
                    text: EventText::Shaded,
                };
            }
            return EventStatus::Open {
                faction: eligibility.first,
                role: Role::First,
            };
        }
        if self.current_card() == 19 {
            let faction = eligibility.first;
            return match &self.manifesto {
                None => EventStatus::Open {
                    faction,
                    role: Role::First,
                },
                Some(manifesto) => match manifesto.pending() {
                    Some(decider) => EventStatus::SingleInProgress { faction, decider },
                    None => EventStatus::SingleResolved { faction },
                },
            };
        }
        if self.current_card() == 18 {
            return if self.sequence.acted(Faction::Syndicate) {
                EventStatus::Unexecuted
            } else if self.assault_open()
                || eligibility.government_box == Some(SequenceBox::OperationOnly)
            {
                // Government's Assault is an Operation Only in this build.
                EventStatus::Closed {
                    executed: Faction::Government,
                    second: Some(Faction::Syndicate),
                }
            } else if self.construct_is_open() {
                EventStatus::ChosenOperationOnly {
                    faction: Faction::Syndicate,
                }
            } else {
                EventStatus::Open {
                    faction: eligibility.first,
                    role: Role::First,
                }
            };
        }
        if let Some(event) = &self.event {
            let faction = self.event_executor.expect("card 17 Event has an executor");
            let text = match event {
                EventStep::ExecuteShaded | EventStep::Shaded { .. } => EventText::Shaded,
                EventStep::ChooseRallyBeneficiary | EventStep::Rally => EventText::Unshaded,
            };
            return if self.event_pending() {
                EventStatus::InProgress { faction, text }
            } else {
                EventStatus::Resolved { faction, text }
            };
        }
        if self.turned_play_over() {
            return EventStatus::Unexecuted;
        }
        let offered = self.sequence.offered();
        if !offered.event() {
            return EventStatus::Closed {
                executed: eligibility.first,
                second,
            };
        }
        if offered != Offered::First {
            return EventStatus::Open {
                faction: second.expect("an Eligible faction follows as 2nd Eligible"),
                role: Role::Second,
            };
        }
        // The 1st Eligible's Operation in progress decides whether the Event stays open.
        match (self.operations.current(), second) {
            (None, _) => EventStatus::Open {
                faction: eligibility.first,
                role: Role::First,
            },
            (Some(operation), Some(second)) => EventStatus::AwaitingOperation {
                executing: operation.faction(),
                second,
                special_activity: operation.special_activity().is_some(),
            },
            (Some(operation), None) => EventStatus::Closed {
                executed: operation.faction(),
                second,
            },
        }
    }

    pub(crate) fn shown_cards(
        &self,
        current: u8,
        preview: Option<u8>,
        capabilities: &[String],
        momentum: &[String],
    ) -> ShownCards {
        ShownCards {
            current: CardFacts::new(current, self.current_event(), capabilities, momentum),
            preview: preview.map(|preview| {
                let status = EventStatus::Preview { after: current };
                CardFacts::new(preview, status, capabilities, momentum)
            }),
        }
    }
}
