use super::{
    ActionChoice, Choice, EventStatement, EventText, Faction, Game, M26FirstAction, M26FirstRow,
    RESOURCE_CAP,
};

impl Game {
    pub(super) fn raul_choices(&self) -> Vec<Choice> {
        if self.action == ActionChoice::Pass {
            return self.syndicate_options(true);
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
        choices.extend(self.m26_first_operations_and_activities(|action, label| M26FirstRow {
            label: label.to_owned(),
            supported: false,
            explanation: format!(
                "{} This build offers inspection only.",
                match action {
                    M26FirstAction::Rally => "Rally places or conceals forces in Neutral or Opposition Cities and Provinces (R 3.3.1).",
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
        }));
        choices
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
    use crate::SequenceBox;

    #[test]
    fn pass_at_the_resource_cap_still_records_and_hands_off() {
        // A cap fixture for Raúl's opening. The checked session tests use played positions.
        let mut game = Game::opening_with_seed(19);
        game.current_card = 22;
        game.draw_deck.drain(..5);
        game.opening_eligibility = Some([false, true, true, true]);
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
