//! The cards of a shuffled deck (#789): each opens with the play that this build has for any
//! card, gives way to the next once it settles (R 2.3.7–8), and after the last one the game
//! has ended.
//!
//! On a card other than *Alberto Bayo* that play is a Pass for each faction in turn (R 2.3.3).
//! The menu still lists what the rules offer the 1st Eligible besides (R 2.3.4), refused as
//! not built.
use super::*;

/// The single text of an Event that this build does not play yet.
pub(super) const EVENT: &str = "event";

/// What a card's end says where the draw deck is empty.
pub(super) const LAST_CARD: &str = "No card is left to play, so the game ends.";

impl Game {
    /// The draw deck's top card, which is played after the current one (R 2.3.8), or `None`
    /// once the last card is current.
    pub(crate) fn preview_card(&self) -> Option<u8> {
        self.draw_deck.first().copied()
    }

    /// Whether the game has ended: its last card has settled. Nothing is offered from then on.
    pub(crate) fn ended(&self) -> bool {
        self.draw_deck.is_empty() && self.card_adjustment().is_some()
    }

    /// How the current card ends, without the last sentence's stop: a rule reference follows.
    pub(super) fn card_end(&self) -> String {
        let card = self.current_card;
        match self.preview_card() {
            Some(next) => format!(
                "Card {card} ends after Eligibility is adjusted. {} stays in preview",
                titles::title(next)
            ),
            None => {
                format!("Card {card} ends. No card is left to play, so the game ends")
            }
        }
    }

    /// What follows the current card's end, as a clause after it: the card that stays in
    /// preview, or that the game ends.
    pub(super) fn after_card(&self) -> String {
        match self.preview_card() {
            Some(next) => format!("{} remains in preview", titles::title(next)),
            None => "no card is left to play, so the game ends".to_owned(),
        }
    }

    /// " for card 9", or nothing where no card follows the current one.
    pub(super) fn for_preview_card(&self) -> String {
        self.preview_card()
            .map_or(String::new(), |next| format!(" for card {next}"))
    }

    /// Makes the draw deck's top card current, on top of the played pile (R 2.3.8). The
    /// settled card's adjustment is the opening Eligibility of the new one, whose action
    /// record starts empty (R 2.3.7).
    pub(super) fn turn_card(&mut self) -> Result<(), String> {
        let adjustment = self.card_adjustment().ok_or_else(|| {
            format!(
                "Card {} has not ended, so no card turns yet.",
                self.current_card
            )
        })?;
        let next = self.preview_card().ok_or(LAST_CARD)?;
        self.held_ineligible =
            (self.current_card == 17 && self.card_17_shaded()).then_some(Faction::M26);
        self.sequence.advance(adjustment);
        // The card's Operations end with it: none may open, own or describe a decision on the
        // next (#545).
        self.operations.turn_card(next);
        match next {
            // Card 17's action and Event stay recorded: card 18 reads whether this build
            // plays on (`pact_plays_on`).
            18 => {
                self.transfer = None;
                self.removal = None;
            }
            // Cards 19 to 21 are reached only from the card before, and keep what it left.
            19..=21 => {}
            _ => self.clear_card_state(),
        }
        self.draw_deck.remove(0);
        self.played.push(self.current_card);
        self.current_card = next;
        Ok(())
    }

    /// Clears what the last card's actions left, so that nothing of it opens, owns or describes
    /// a decision on the next.
    fn clear_card_state(&mut self) {
        // Every field is named, so that a new one has to be placed here.
        let Self {
            revision: _,
            resources: _,
            spaces: _,
            available: _,
            random: _,
            held_ineligible: _,
            played: _,
            draw_deck: _,
            current_card: _,
            sequence: _,
            operations: _,
            alliance: _,
            aid: _,
            m26_action_ended,
            manifesto,
            transfer,
            cash_ask,
            removal,
            action,
            effect,
            event,
            event_executor,
            the_twelve,
            fangio_shaded,
            fangio,
        } = self;
        *m26_action_ended = false;
        *manifesto = None;
        *transfer = None;
        *cash_ask = None;
        *removal = None;
        *action = ActionChoice::Open;
        *effect = false;
        *event = None;
        *event_executor = None;
        *the_twelve = None;
        *fangio_shaded = None;
        *fangio = None;
    }

    /// Where the play stands, on a card that a shuffled deck turned up, and at the game's end
    /// on any card.
    pub(super) fn turned_card_status(&self) -> Option<String> {
        let card = self.current_card;
        if self.ended() {
            return Some(format!(
                "Card {card} ended, and the game with it: no card is left to play"
            ));
        }
        if card == 17 || is_scripted(card) {
            return None;
        }
        if self.turned_play_over() {
            return Some(format!("Card {card} ended: Eligibility adjusted"));
        }
        let first = self.eligibility().first.name();
        Some(match self.sequence.last() {
            Some(last) => format!(
                "{} Passed: {first} is 1st Eligible on card {card}",
                last.faction.name()
            ),
            None => format!("{first} is 1st Eligible on card {card}"),
        })
    }

    /// The 1st Eligible's menu on such a card (R 2.3.4): its Pass, and refused as not built
    /// the Event's texts and the faction's Operations and Special Activities.
    pub(super) fn turned_card_choices(&self) -> Vec<Choice> {
        let faction = self.eligibility().first;
        let mut choices = vec![self.pass_choice(faction, "1st Eligible")];
        choices.extend(self.unbuilt_event_choices());
        choices.extend(match faction {
            Faction::M26 => self.m26_inspections(|_| "").to_vec(),
            Faction::Directorio => self
                .directorio_operations_and_activities(self.directorio_rally_inspection())
                .to_vec(),
            Faction::Government => self
                .government_first_operations_and_activities(
                    self.government_operation_inspection(
                        "government:train",
                        "Train · Operation",
                        "R 3.2.1",
                        "per space",
                    ),
                    self.government_operation_inspection(
                        "government:garrison",
                        "Garrison · Operation",
                        "R 3.2.2",
                        "total",
                    ),
                    self.government_operation_inspection(
                        "government:sweep",
                        "Sweep · Operation",
                        "R 3.2.3",
                        "per space",
                    ),
                    self.government_operation_inspection(
                        "government:assault",
                        "Assault · Operation",
                        "R 3.2.4",
                        "per space",
                    ),
                )
                .to_vec(),
            Faction::Syndicate => {
                let [rally, march, terror, construct] = self.syndicate_operations(
                    false,
                    self.syndicate_rally_inspection(false),
                    self.syndicate_construct_inspection(),
                );
                vec![
                    rally,
                    march,
                    terror,
                    construct,
                    self.syndicate_profit_inspection(),
                    self.syndicate_muscle_inspection(),
                    self.syndicate_bribe_inspection(),
                ]
            }
        });
        choices
    }

    fn directorio_rally_inspection(&self) -> Choice {
        self.offer(
            paid_rally::START,
            "Rally · Operation",
            false,
            "R 3.3.1",
            Said::colon("pay 1 Resource in each selected Neutral or Passive City or Province to place Directorio forces, replace 2 Guerrillas with a Base, or flip its Guerrillas Underground where it has a Base.")
                .then(INSPECTION_ONLY.1),
        )
        .refused_as(INSPECTION_ONLY.0)
    }

    /// The current card's Event, one row for each of its texts, refused as not built.
    fn unbuilt_event_choices(&self) -> Vec<Choice> {
        let title = titles::title(self.current_card);
        EventStatement::of(self.current_card)
            .into_iter()
            .map(|statement| {
                let (id, label, rule) = match statement.text {
                    Some(EventText::Unshaded) => {
                        ("event:unshaded", "Event · unshaded", "R 2.3.4, 5.2")
                    }
                    Some(EventText::Shaded) => ("event:shaded", "Event · shaded", "R 2.3.4, 5.2"),
                    None => (EVENT, "Event", "R 2.3.4, 5.1"),
                };
                let said = format!(
                    "This build does not play {title} yet, so nobody can execute it. The card's picture shows its text."
                );
                self.offer(id, label, false, rule, said)
                    .refused_as(Refusal::NotBuilt)
            })
            .collect()
    }
}
