//! The cards of a shuffled deck (#789): each opens with the play that this build has for any
//! card (#790, `role`), gives way to the next once it settles (R 2.3.7–8), and after the last
//! one the game has ended.
use super::*;

/// The single text of an Event: played on card 19, and refused as not built on the others.
pub(crate) const EVENT: &str = "event";
/// The two texts of a dual-use Event, and the rules of choosing one.
pub(super) const UNSHADED: &str = "event:unshaded";
pub(super) const SHADED: &str = "event:shaded";
const TEXT_RULE: &str = "R 2.3.4, 5.2";

/// Why the prepared test position does not turn its last card.
pub(super) const PREPARED_END: &str = "The prepared test position ends with this card.";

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
        if self.at_prepared_end() {
            return Err(PREPARED_END.into());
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

    /// Whether the prepared test position ends here. Its deck goes on to a Propaganda card, which
    /// this build cannot show yet, not even as the card to come.
    pub(super) fn at_prepared_end(&self) -> bool {
        self.prepared && self.current_card == 23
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
        *removal = None;
        *action = ActionChoice::Open;
        *effect = false;
        *event = None;
        *event_executor = None;
        *the_twelve = None;
        *fangio_shaded = None;
        *fangio = None;
    }

    /// Where the play stands, from the card's Sequence of Play: the Event or Operation in
    /// progress, else the last action and the decision it left.
    pub(super) fn card_status(&self) -> String {
        let card = self.current_card;
        if self.ended() {
            return format!("Card {card} ended, and the game with it: no card is left to play");
        }
        if self.card_settled() {
            return format!("Card {card} ended: Eligibility adjusted");
        }
        if let Some(operation) = self.operations.current() {
            return self.operation_status(operation);
        }
        if let Some(executor) = self.executing_event() {
            return format!(
                "{} {}",
                executor.name(),
                match (&self.event, self.event_text()) {
                    (Some(EventStep::ChooseRallyBeneficiary), _) =>
                        "chooses the Rally beneficiary".to_owned(),
                    (_, Some(text)) => format!("executes the {} Event", text.name()),
                    (_, None) => format!("executes {}", titles::title(card)),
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
        if let Some((kind, removal)) = self.open_cash_removal() {
            let space_name = &self.space_named(&removal.space).name;
            return match removal.view(kind).phase {
                CashQuestionPhase::Owner => format!(
                    "{} chooses where Cash in {space_name} goes before {}",
                    removal.owner().name(),
                    kind.name()
                ),
                CashQuestionPhase::Seize => format!(
                    "Government chooses a cube for Seizure in {space_name} during {}",
                    kind.name()
                ),
            };
        }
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
            Steps::Attack(attack) => attack.open_space(),
            _ => None,
        };
        let site = site.map_or(String::new(), |site| {
            format!(" in {}", self.space_named(&site.space).name)
        });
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
            .map(|statement| self.unbuilt_event_choice(statement.text, title))
            .collect()
    }

    /// A text of the current card's Event that is not built. `what` names what is not played.
    pub(super) fn unbuilt_event_choice(&self, text: Option<EventText>, what: &str) -> Choice {
        let (id, label, rule) = match text {
            Some(EventText::Unshaded) => (UNSHADED, "Event · unshaded", TEXT_RULE),
            Some(EventText::Shaded) => (SHADED, "Event · shaded", TEXT_RULE),
            None => (EVENT, "Event", "R 2.3.4, 5.1"),
        };
        let said = format!(
            "This build does not play {what} yet, so nobody can execute it. The card's picture shows its text."
        );
        self.offer(id, label, false, rule, said)
            .refused_as(Refusal::NotBuilt)
    }

    /// The row in which `faction`, as `role`, may choose `text` of the current card's Event.
    /// `does` says what the text then does.
    pub(super) fn event_text_choice(
        &self,
        text: EventText,
        faction: Faction,
        role: &str,
        does: String,
    ) -> Choice {
        let name = text.name();
        self.offer(
            match text {
                EventText::Unshaded => UNSHADED,
                EventText::Shaded => SHADED,
            },
            format!("Event · {name}"),
            true,
            TEXT_RULE,
            Said::words(format!(
                "{} may execute the {name} Event as {role}.",
                faction.name()
            ))
            .cites()
            .then(does),
        )
    }

    /// The decision that follows once the Event in progress is recorded, as its faction and role,
    /// or `None` where the Event settles the card (R 2.3.4, 2.3.7).
    pub(super) fn after_event(&self) -> Option<(Faction, &'static str)> {
        let executor = self.event_executor.expect("the Event has an executor");
        let order = self.printed_order();
        let mut after = self.sequence.clone();
        after.record(executor, CardActionKind::Event(self.event_text()));
        (!after.settled(order))
            .then(|| after.deciding(order))
            .flatten()
            .map(|next| (next, after.offered().role()))
    }

    /// The same as a sentence: "Directorio is then 2nd Eligible (R 2.3.4)."
    pub(super) fn after_event_note(&self) -> String {
        match self.after_event() {
            Some((next, role)) => format!("{} is then {role} (R 2.3.4).", next.name()),
            None => self.card_ends_note(),
        }
    }
}
