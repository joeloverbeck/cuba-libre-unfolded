//! The cards of a shuffled deck (#789): each opens with the play that this build has for any
//! card (#790, `role`), gives way to the next once it settles (R 2.3.7–8), and after the last
//! one the game has ended.
use super::*;

/// The single text of an Event: played on card 19, and refused as not built on the others.
pub(crate) const EVENT: &str = "event";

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
        if let Some(refusal) = self.next_card_refusal() {
            return Err(refusal);
        }
        self.held_ineligible =
            (self.current_card == 17 && self.card_17_shaded()).then_some(Faction::M26);
        self.sequence.advance(adjustment);
        // The card's Operations end with it: none may open, own or describe a decision on the
        // next (#545).
        self.operations.turn_card();
        self.clear_card_state();
        self.draw_deck.remove(0);
        self.played.push(self.current_card);
        self.current_card = next;
        Ok(())
    }

    /// Why the next card cannot turn up: the prepared test position ends here, or the next is card
    /// 20 or 21, which still runs its own play, and that play knows one opening Eligibility only.
    /// No deck that this build shuffles meets either (`Start::standard`), and #793 replaces the
    /// plays of cards 20 and 21.
    pub(super) fn next_card_refusal(&self) -> Option<String> {
        let next = self.preview_card()?;
        // The prepared deck goes on to a Propaganda card, which this build cannot show yet, not
        // even as the card to come.
        if self.prepared && self.current_card == 23 {
            return Some("The prepared test position ends with this card.".into());
        }
        let opens = self.card_adjustment()?.map(|result| result.eligible);
        // Government, 26July, Directorio, Syndicate.
        let expected = match next {
            20 => [true, true, false, true],
            21 => [true, false, true, false],
            _ => return None,
        };
        (opens != expected).then(|| {
            format!(
                "This build plays {} only after the play its tests prepare, and another Eligibility stands now.",
                titles::title(next)
            )
        })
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
            prepared: _,
            sequence: _,
            operations: _,
            alliance: _,
            aid: _,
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

    /// Where the play stands on a turned card, from its Sequence of Play: the Event or Operation
    /// in progress, else the last action and the decision it left.
    pub(super) fn turned_card_status(&self) -> String {
        let card = self.current_card;
        if self.ended() {
            return format!("Card {card} ended, and the game with it: no card is left to play");
        }
        if self.turned_play_over() {
            return format!("Card {card} ended: Eligibility adjusted");
        }
        if let Some(operation) = self.operations.current() {
            return self.operation_status(operation);
        }
        if let Some(executor) = self.executing_event() {
            return format!(
                "{} {}",
                executor.name(),
                match self.event {
                    _ if self.manifesto.is_some() =>
                        format!("executes {}", titles::title(self.current_card)),
                    Some(EventStep::ExecuteShaded) => "executes the shaded Event".to_owned(),
                    _ => "chooses the Rally beneficiary".to_owned(),
                }
            );
        }
        let offered = self.sequence.offered();
        let decides = format!("{} is {}", self.owner().name(), offered.role());
        let Some(last) = self.sequence.last() else {
            return format!("{decides} on card {card}");
        };
        let did = match last.kind {
            CardActionKind::Pass { .. } => "Passed".to_owned(),
            CardActionKind::Event(_) => format!("executed {}", titles::title(card)),
            kind => format!("finished {}", kind.operation_label().unwrap_or_default()),
        };
        format!("{} {did}: {decides} on card {card}", last.faction.name())
    }

    fn operation_status(&self, operation: &OperationInProgress) -> String {
        let name = operation.faction().name();
        if operation.launder_pending() {
            return format!(
                "{name} decides whether to Launder Cash after {}",
                operation.operation().name()
            );
        }
        let limited = if operation.limited() { "Limited " } else { "" };
        let site = match operation.steps() {
            Steps::EventRally(_) => return format!("{name} executes the Event's free Rally"),
            Steps::Attack(attack) => attack.site(),
            _ => None,
        };
        let site = site.map_or(String::new(), |site| format!(" in {}", site.name()));
        format!(
            "{name} executes {limited}{}{site}",
            operation.operation().name()
        )
    }

    /// The current card's Event, one row for each of its texts, refused as not built.
    pub(super) fn unbuilt_event_choices(&self) -> Vec<Choice> {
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
