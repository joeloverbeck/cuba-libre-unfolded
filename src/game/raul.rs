use super::{
    ActionChoice, Choice, EventStatement, EventText, Faction, Game, M26FirstAction, M26FirstRow,
    RESOURCE_CAP,
};

impl Game {
    pub(super) fn raul_choices(&self) -> Vec<Choice> {
        if self.action == ActionChoice::Pass {
            return self.syndicate_options(true);
        }
        if let Some(rally) = &self.paid_rally {
            return if rally.finished {
                self.syndicate_options(false)
            } else {
                self.open_paid_rally_choices(rally)
            };
        }

        let resources = self.resources[Faction::M26.index()];
        let after = resources.saturating_add(1).min(RESOURCE_CAP);
        let label = if resources == after {
            format!("Pass · Resource cap ({resources} → {after})")
        } else {
            format!("Pass · +1 Resource ({resources} → {after})")
        };
        let mut choices = vec![self.offer(
            "pass",
            label,
            true,
            "26July gains 1 Resource up to 49 and stays Eligible for the next card. Syndicate becomes 1st Eligible (R 1.8, 2.3.3).",
        )];
        choices.extend(self.raul_event_choices());
        let cash_on_map = self.spaces.iter().any(|space| !space.cash.is_empty());
        choices.extend(self.m26_first_operations_and_activities(|action, label| {
            if matches!(action, M26FirstAction::Rally) {
                return M26FirstRow {
                    label: label.to_owned(),
                    supported: !cash_on_map,
                    explanation: if cash_on_map {
                        "Rally with Cash on the map is available for inspection in this build."
                    } else {
                        "Pay 1 Resource in each selected Neutral or Opposition City or Province to place or conceal forces (R 3.3.1)."
                    }
                    .into(),
                    remedies: vec![],
                };
            }
            M26FirstRow {
            label: label.to_owned(),
            supported: false,
            explanation: format!(
                "{} This build offers inspection only.",
                match action {
                    M26FirstAction::Rally => unreachable!("ordinary Rally has its own row"),
                    M26FirstAction::March => "March moves Guerrillas (R 3.3.2).",
                    M26FirstAction::Attack => "Attack targets enemy pieces (R 3.3.3).",
                    M26FirstAction::Terror => "Terror places Terror or Sabotage markers (R 3.3.4).",
                    M26FirstAction::RallyInfiltrate | M26FirstAction::MarchInfiltrate =>
                        "Infiltrate accompanies Rally or March (R 4.3.1).",
                    M26FirstAction::AttackAmbush => "Ambush accompanies Attack (R 4.3.2).",
                    M26FirstAction::TerrorKidnap => "Kidnap accompanies Terror (R 4.3.3).",
                }
            ),
            remedies: vec![],
            }
        }));
        choices
    }

    pub(super) fn raul_rally_finished(&self) -> bool {
        self.current_card == 22 && self.paid_rally.as_ref().is_some_and(|rally| rally.finished)
    }

    pub(super) fn raul_event_choices(&self) -> impl Iterator<Item = Choice> {
        EventStatement::of(22).into_iter().map(|statement| {
            let (id, label) = match statement.text {
                Some(EventText::Unshaded) => ("event:unshaded", "Event · unshaded"),
                Some(EventText::Shaded) => ("event:shaded", "Event · shaded"),
                None => unreachable!("Raúl is dual-use"),
            };
            self.offer(
                id,
                label,
                false,
                format!("{} This build offers inspection only.", statement.statement),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Kind, SequenceBox, State};

    fn at_raul() -> Game {
        let mut game = Game::opening_with_seed(19);
        game.current_card = 22;
        game.draw_deck.drain(..5);
        game.opening_eligibility = Some([false, true, true, true]);
        game
    }

    #[test]
    fn raul_paid_rally_offers_all_mixes_and_recovers_active_guerrillas() {
        // A constructed Raúl rule fixture, with both faces present at the same Base.
        let mut game = at_raul();
        game.resources[Faction::M26.index()] = 3;
        game.available
            .iter_mut()
            .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 4;
        let sierra = game
            .spaces
            .iter_mut()
            .find(|space| space.id == "sierra-maestra")
            .unwrap();
        for state in [State::Active, State::Underground] {
            sierra.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state,
                count: 2,
            });
        }

        let mut capped = game.clone();
        let supply = capped
            .available
            .iter_mut()
            .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
            .unwrap();
        let moved = supply.count - 1;
        supply.count = 1;
        capped
            .spaces
            .iter_mut()
            .find(|space| space.id == "oriente")
            .unwrap()
            .pieces
            .iter_mut()
            .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
            .unwrap()
            .count += moved;
        capped.apply("rally").unwrap();
        let cap = capped.observe();
        let offered = |action| cap.choices.iter().any(|choice| choice.action() == action);
        assert!(offered("paid-rally:sierra-maestra:place:1"));
        assert!(!offered("paid-rally:sierra-maestra:place:2"));

        game.apply("rally").unwrap();
        let offered = game.observe();
        for underground in 0..=2 {
            let id = format!("paid-rally:sierra-maestra:base:{underground}");
            let choice = offered
                .choices
                .iter()
                .find(|choice| choice.action() == id)
                .unwrap();
            let preview = choice.preview.as_ref().unwrap();
            assert_eq!(preview.resources[0].to, 2);
            let mut branch = game.clone();
            branch
                .submit(Faction::M26, offered.revision, &choice.id)
                .unwrap();
            let placed = branch.space_named("sierra-maestra");
            let remaining = |state| {
                placed
                    .pieces
                    .iter()
                    .filter(|group| {
                        group.faction == Faction::M26
                            && group.kind == Kind::Guerrilla
                            && group.state == state
                    })
                    .map(|group| group.count)
                    .sum::<u8>()
            };
            assert_eq!(remaining(State::Active), underground);
            assert_eq!(remaining(State::Underground), 2 - underground);
            assert_eq!(
                crate::game::total(&placed.pieces, Faction::M26, Kind::Base),
                2
            );
        }
        game.apply("paid-rally:sierra-maestra:flip:2").unwrap();
        let pieces = &game.space_named("sierra-maestra").pieces;
        assert!(pieces.iter().any(|group| group.faction == Faction::M26
            && group.kind == Kind::Guerrilla
            && group.state == State::Underground
            && group.count == 4));
        assert_eq!(game.observe().resources[Faction::M26.index()], 2);
    }

    #[test]
    fn pass_at_the_resource_cap_still_records_and_hands_off() {
        // A cap fixture for Raúl's opening. The checked session tests use played positions.
        let mut game = at_raul();
        game.resources[Faction::M26.index()] = 49;
        let opening = game.observe();
        let pass = opening
            .choices
            .iter()
            .find(|c| c.action() == "pass")
            .unwrap();
        assert!(pass.label.contains("49 → 49"));
        let preview = pass.preview.as_ref().unwrap();
        assert!(preview.resources.is_empty());
        assert_eq!(preview.records, Some(SequenceBox::Pass));
        game.submit(Faction::M26, opening.revision, &pass.id)
            .unwrap();

        let passed = game.observe();
        assert_eq!(passed.owner, Faction::Syndicate);
        assert_eq!(passed.resources[Faction::M26.index()], 49);
        assert_eq!(passed.eligibility.m26_box, Some(SequenceBox::Pass));
        assert!(
            game.submit(
                Faction::M26,
                passed.revision,
                &format!("{}:pass", passed.revision)
            )
            .is_err()
        );
    }
}
