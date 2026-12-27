use super::{
    ActionChoice, Choice, EventStatement, EventText, Faction, Game, M26FirstAction, M26FirstRow,
    NOT_BUILT, Operation, RESOURCE_CAP, Refusal, Said, resources,
};

impl Game {
    pub(super) fn raul_choices(&self) -> Vec<Choice> {
        if self.action == ActionChoice::Pass {
            return self.syndicate_options(true);
        }
        if self.card_22_complete() {
            return vec![];
        }
        if self.syndicate_passed() {
            return self.raul_directorio_choices();
        }
        if self.raul_rally_finished() {
            return self.syndicate_options(false);
        }

        let balance = self.resources[Faction::M26.index()];
        let after_pass = Self::pass_balance(Faction::M26, balance);
        let label = if balance == after_pass {
            format!("Pass · Resource cap ({balance} → {after_pass})")
        } else {
            format!(
                "Pass · +{} ({balance} → {after_pass})",
                resources(after_pass - balance)
            )
        };
        let mut choices = vec![self.offer(
            "pass",
            label,
            true,
            Self::pass_rule(false),
            Said::words("26July gains 1 Resource up to 49 and stays Eligible for the next card. Syndicate becomes 1st Eligible.").cites(),
        )];
        choices.extend(self.raul_event_choices());
        choices.extend(self.m26_first_operations_and_activities(|action, label| {
            if matches!(action, M26FirstAction::Rally) {
                return M26FirstRow {
                    label: label.to_owned(),
                    refusal: None,
                    rule: "R 3.1, 3.3.1",
                    said: "Pay 1 Resource in each selected Neutral or Opposition City or Province to place or conceal forces (R 3.3.1).".into(),
                    remedies: vec![],
                };
            }
            let (rule, what) = match action {
                M26FirstAction::Rally => unreachable!("ordinary Rally has its own row"),
                M26FirstAction::March => ("R 3.3.2", "March moves Guerrillas."),
                M26FirstAction::Attack => ("R 3.3.3", "Attack targets enemy pieces."),
                M26FirstAction::Terror => ("R 3.3.4", "Terror places Terror or Sabotage markers."),
                M26FirstAction::RallyInfiltrate | M26FirstAction::MarchInfiltrate => {
                    ("R 4.1, 4.3.1", "Infiltrate accompanies Rally or March.")
                }
                M26FirstAction::AttackAmbush => ("R 4.1, 4.3.2", "Ambush accompanies Attack."),
                M26FirstAction::TerrorKidnap => ("R 4.1, 4.3.3", "Kidnap accompanies Terror."),
            };
            M26FirstRow {
            label: label.to_owned(),
            refusal: Some(Refusal::NotBuilt),
            rule,
            said: Said::words(what).cites().then(NOT_BUILT),
            remedies: vec![],
            }
        }));
        choices
    }

    pub(super) fn raul_rally_finished(&self) -> bool {
        self.current_card == 22
            && self
                .sequence
                .action_of(Faction::M26)
                .is_some_and(|kind| kind.operation() == Some(Operation::Rally))
    }

    /// Directorio's inspection-only 2nd Eligible options on Raúl after 26July's
    /// Operation Only Rally and Syndicate's Pass (R 2.3.3–2.3.5).
    fn raul_directorio_choices(&self) -> Vec<Choice> {
        let balance = self.resources[Faction::Directorio.index()];
        let after_pass = Self::pass_balance(Faction::Directorio, balance);
        let mut choices = vec![
            self.offer(
                "directorio:pass",
                "Pass",
                false,
                Self::pass_rule(false),
                Said::colon(format!(
                    "Directorio would gain 1 Resource up to {RESOURCE_CAP} ({balance} → {after_pass}) and stay Eligible. Raúl would then end and adjust Eligibility for card 23 (R 2.3.7). {NOT_BUILT}"
                )),
            )
            .refused_as(Refusal::NotBuilt),
            self.offer(
                "directorio:limited-operation",
                "Limited Operation",
                false,
                "R 2.3.4–5",
                Said::colon(format!(
                    "after 26July's Operation Only and Syndicate's Pass, Directorio is 2nd Eligible and may execute a Limited Operation (Rally, March, Attack or Terror) in 1 space with no Special Activity. {NOT_BUILT}"
                )),
            )
            .refused_as(Refusal::NotBuilt),
        ];
        choices.extend(self.voluntary_cash_transfer_choice());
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
                "R 2.3.4, 5.2",
                format!("{} Not built yet.", statement.statement),
            )
            .refused_as(Refusal::NotBuilt)
        })
    }
}

#[cfg(test)]
impl Game {
    /// Raúl's opening as a rule fixture: 26July 1st Eligible, Government Ineligible.
    pub(crate) fn raul_fixture() -> Self {
        let mut game = Self::opening_with_seed(19);
        game.current_card = 22;
        game.draw_deck.drain(..5);
        game.sequence.set_opening([false, true, true, true]);
        game
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::paid_rally;
    use crate::{Group, Kind, SequenceBox, State};

    fn at_raul() -> Game {
        Game::raul_fixture()
    }

    /// Opens 26July's Raúl Rally and finishes it after one paid Sierra Maestra space that
    /// places nothing: Finish needs a paid space (R 2.3.4, 3.1, 4.1; #563). Government
    /// gives 1 when 26July has no Resource; a Launder that Cash on the map opens is
    /// declined.
    fn rally_placing_nothing(game: &mut Game) {
        game.apply("rally").unwrap();
        game.finish_rally_placing_nothing();
    }

    /// The preview notes of `action`, offered now.
    fn preview_notes(game: &Game, action: &str) -> Vec<String> {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} offered"));
        let preview = choice.preview.as_ref().expect("previewed");
        preview.notes.iter().map(|n| n.text.clone()).collect()
    }

    /// Raúl still opens a Rally where every City and Province has Support (R 3.3.1). A removal
    /// there would commit it with no space to pay for, so it is refused and Back stays (#818).
    #[test]
    fn a_rally_without_a_space_keeps_its_way_back() {
        let mut game = at_raul();
        for space in &mut game.spaces {
            if space.terrain != crate::Terrain::EconomicCenter {
                space.support = 1;
            }
        }
        game.apply("rally").unwrap();
        let view = game.observe();
        let offered = |action| view.choices.iter().find(|c| c.action() == action).unwrap();
        assert_eq!(offered("remove").refusal, Some(Refusal::NoSpace));
        assert_eq!(offered("remove").remedies, [""; 0]);
        assert!(offered("back-to-choice").supported);
    }

    /// #510, defect 1: a Finish on Raúl that opens no Launder states paid Rally's own
    /// notes, never card 17's Terror removal note. Before a paid space Finish is
    /// refused (R 2.3.4, 3.1, 4.1; #563); after one it has no note.
    #[test]
    fn raul_rally_finish_states_rallys_notes_not_card_17_removal() {
        let mut game = at_raul();
        game.resources[Faction::M26.index()] = 3;
        game.apply("rally").unwrap();
        let view = game.observe();
        let finish = view
            .choices
            .iter()
            .find(|c| c.action() == paid_rally::FINISH)
            .unwrap();
        assert!(!finish.supported, "{}", finish.explanation);
        assert!(
            finish
                .explanation
                .starts_with("Pay for a space on the map before finishing Rally"),
            "{}",
            finish.explanation
        );
        assert!(game.apply(paid_rally::FINISH).is_err());
        let pay = view
            .choices
            .iter()
            .find(|c| c.supported && paid_rally::payment(c.action()).is_some())
            .expect("a payable Rally space")
            .action()
            .to_owned();
        game.apply(&pay).unwrap();
        let paid = preview_notes(&game, paid_rally::FINISH);
        assert!(paid.is_empty(), "{pay}: {paid:?}");
    }

    /// #510, defect 2: 26July's Pass on Raúl has rule notes from the one Pass source,
    /// and its preview states the cap in the same words (R 1.8, 2.3.3).
    #[test]
    fn m26_pass_on_raul_states_its_income_handoff_and_cap() {
        let mut game = at_raul();
        let rule_notes = |game: &Game| {
            let view = game.observe();
            let pass = view.choices.iter().find(|c| c.action() == "pass").unwrap();
            pass.rule_notes.clone()
        };
        let income =
            "Pass gains 1 Resource, up to 49. Syndicate becomes 1st Eligible (R 1.8, 2.3.3).";
        assert_eq!(rule_notes(&game), [income]);
        game.resources[Faction::M26.index()] = RESOURCE_CAP;
        let cap = "26July is already at the 49-Resource cap, so its balance stays at 49 (R 1.8).";
        assert_eq!(rule_notes(&game), [cap, income]);
        assert_eq!(
            preview_notes(&game, "pass"),
            [
                "26July stays Eligible for the next card. Syndicate becomes 1st Eligible on Raúl (R 2.3.3).",
                cap
            ]
        );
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
        // #507: the capped Pass records its committed balances once (R 1.8).
        assert_eq!(
            passed.eligibility.card_actions,
            [crate::CardAction {
                faction: Faction::M26,
                kind: crate::CardActionKind::Pass { from: 49, to: 49 },
            }]
        );
        assert_eq!(
            passed.recorded_resources,
            [crate::ResourceChange {
                faction: Faction::M26,
                from: 49,
                to: 49,
            }]
        );
        assert!(
            game.submit(
                Faction::M26,
                passed.revision,
                &format!("{}:pass", passed.revision)
            )
            .is_err()
        );
    }

    #[test]
    fn syndicate_pass_at_49_resource_cap_records_once_in_both_histories() {
        for directorio_passed_fangio in [true, false] {
            let mut game = at_raul();
            game.sequence
                .set_opening([false, true, directorio_passed_fangio, true]);
            rally_placing_nothing(&mut game);
            game.resources[Faction::Syndicate.index()] = RESOURCE_CAP;

            let handoff = game.observe();
            assert_eq!(handoff.owner, Faction::Syndicate);
            let pass = handoff
                .choices
                .iter()
                .find(|c| c.action() == "syndicate:pass")
                .expect("syndicate:pass offered at 49 cap");
            assert!(pass.supported);
            assert!(pass.explanation.contains("49 → 49"), "{}", pass.explanation);
            let preview = pass.preview.as_ref().expect("syndicate:pass preview");
            assert!(
                preview.resources.is_empty(),
                "49 → 49 leaves preview.resources empty: {:?}",
                preview.resources
            );
            assert_eq!(preview.records, Some(SequenceBox::Pass));
            assert!(
                pass.rule_notes
                    .iter()
                    .any(|n| n.contains("49-Resource cap")),
                "{:?}",
                pass.rule_notes
            );
            assert!(
                preview
                    .on_commit
                    .iter()
                    .all(|item| !item.text.contains("Resources")),
                "{:?}",
                preview.on_commit
            );
            if directorio_passed_fangio {
                assert!(preview.next_card.is_none());
                let next = preview.next.as_ref().expect("Directorio handoff preview");
                assert_eq!(next.faction, Faction::Directorio);
                assert_eq!(next.role, "2nd Eligible");
                assert_eq!(next.options, ["Pass", "Limited Operation"]);
                assert!(
                    preview
                        .on_commit
                        .iter()
                        .any(|i| i.text == "Syndicate stays Eligible for card 23"),
                    "{:?}",
                    preview.on_commit
                );
            } else {
                assert!(preview.next.is_none());
                let next_card = preview
                    .next_card
                    .expect("card 22 settles when Directorio rallied on Fangio");
                assert_eq!(next_card.map(|r| r.eligible), [true, false, true, true]);
            }

            game.submit(Faction::Syndicate, handoff.revision, &pass.id)
                .unwrap();
            let after = game.observe();
            assert_eq!(after.current_card, 22);
            assert_eq!(after.preview_card, Some(23));
            assert_eq!(after.resources[Faction::Syndicate.index()], RESOURCE_CAP);
            assert!(after.passed[Faction::Syndicate.index()]);
            assert_eq!(after.eligibility.m26_box, Some(SequenceBox::OperationOnly));
            assert_eq!(after.eligibility.syndicate_box, Some(SequenceBox::Pass));
            assert_eq!(after.recorded_resources.len(), 1);
            assert_eq!(after.recorded_resources[0].faction, Faction::Syndicate);
            assert_eq!(
                (
                    after.recorded_resources[0].from,
                    after.recorded_resources[0].to
                ),
                (RESOURCE_CAP, RESOURCE_CAP)
            );

            if directorio_passed_fangio {
                assert_eq!(after.owner, Faction::Directorio);
                assert_eq!(after.eligibility.second, Some(Faction::Directorio));
                assert!(after.eligibility.next_card.is_none());
                assert_eq!(after.eligibility.eligible, [false, true, true, true]);
                assert!(
                    after
                        .choices
                        .iter()
                        .any(|c| c.action() == "directorio:pass" && !c.supported)
                );
                assert!(
                    after
                        .choices
                        .iter()
                        .any(|c| c.action() == "directorio:limited-operation" && !c.supported)
                );
                assert!(
                    game.submit(
                        Faction::Directorio,
                        after.revision,
                        &format!("{}:directorio:pass", after.revision),
                    )
                    .is_err()
                );
            } else {
                assert!(after.choices.is_empty());
                assert!(after.next.is_none());
                assert_eq!(after.eligibility.eligible, [true, false, true, true]);
                let next_card = after.eligibility.next_card.expect("settled");
                assert_eq!(next_card.map(|r| r.eligible), [true, false, true, true]);
            }
            assert!(
                game.submit(
                    Faction::Syndicate,
                    after.revision,
                    &format!("{}:syndicate:pass", after.revision),
                )
                .is_err()
            );
            assert_eq!(game.observe(), after);
        }
    }

    /// Prepared rule fixtures for Raúl Limited Construct: Control requirement,
    /// opening a closed Casino that flips Control and updates standing, stacking
    /// and Available Forces limits, insufficient funds, Back before/after payment, zero/second
    /// payment refusals, and Cash-bearing finish refusal.
    #[test]
    fn syndicate_limited_construct_rule_fixtures_enforce_all_limits() {
        let setup = |directorio_passed_fangio: bool| {
            let mut game = at_raul();
            game.sequence
                .set_opening([false, true, directorio_passed_fangio, true]);
            rally_placing_nothing(&mut game);
            game
        };

        // 1. Back before committed effect returns cleanly; Finish before payment is refused.
        let mut game = setup(true);
        let at_handoff = game.observe();
        game.apply("syndicate:limited-operation").unwrap();
        let opened = game.observe();
        assert_eq!(opened.owner, Faction::Syndicate);
        assert_eq!(opened.executing, Some(Faction::Syndicate));
        assert_eq!(opened.operation, "Syndicate executes Limited Construct");
        assert!(opened.next.is_none());
        assert!(opened.eligibility.construct_limited());
        let finish_unpaid = opened
            .choices
            .iter()
            .find(|c| c.action() == "end-construct")
            .unwrap();
        assert!(!finish_unpaid.supported);
        assert!(finish_unpaid.explanation.contains("Pay for one space"));
        assert!(
            game.submit(Faction::Syndicate, opened.revision, &finish_unpaid.id)
                .is_err()
        );
        assert_eq!(game.observe(), opened);

        // Economic Center and non-qualifying Control spaces are refused without mutation.
        for (action, expected) in [
            ("construct:ec-pinar-la-habana:place", "Cities or Provinces"),
            (
                "construct:sierra-maestra:place",
                "Government or Syndicate Control",
            ),
            (
                "construct:matanzas:place",
                "Government or Syndicate Control",
            ),
        ] {
            let err = game
                .submit(
                    Faction::Syndicate,
                    opened.revision,
                    &format!("{}:{action}", opened.revision),
                )
                .unwrap_err();
            assert!(err.contains(expected), "{action}: {err}");
            assert_eq!(game.observe(), opened);
        }

        // Back before any committed effect returns cleanly to the 2nd Eligible handoff.
        game.apply("back-to-choice").unwrap();
        let returned = game.observe();
        assert_eq!(returned.owner, Faction::Syndicate);
        assert_eq!(returned.executing, None);
        assert_eq!(returned.next, at_handoff.next);
        assert!(
            returned
                .choices
                .iter()
                .any(|c| c.action() == "syndicate:limited-operation" && c.supported)
        );

        // 2. Insufficient funds (< 5 Resources) refuses payment without mutation.
        let mut poor = setup(true);
        poor.resources[Faction::Syndicate.index()] = 4;
        poor.apply("syndicate:limited-operation").unwrap();
        let poor_view = poor.observe();
        let havana_place = poor_view
            .choices
            .iter()
            .find(|c| c.action() == "construct:havana:place")
            .unwrap();
        assert!(!havana_place.supported);
        assert!(havana_place.explanation.contains("5 Resources"));
        assert!(
            poor.submit(Faction::Syndicate, poor_view.revision, &havana_place.id)
                .is_err()
        );
        assert_eq!(poor.observe(), poor_view);

        // 3. Opening a closed Casino that changes Control (Government 3 Troops vs
        // Syndicate 2 Guerrillas + 1 closed Casino -> 3 vs 3 Uncontrolled) and standing.
        let mut control_flip = setup(true);
        let lv = control_flip
            .spaces
            .iter()
            .position(|s| s.id == "las-villas")
            .unwrap();
        control_flip
            .available
            .iter_mut()
            .find(|p| p.faction == Faction::Syndicate && p.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 2;
        control_flip
            .available
            .iter_mut()
            .find(|p| p.kind == Kind::Casino)
            .unwrap()
            .count -= 1;
        control_flip.spaces[lv].pieces.push(Group {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 2,
        });
        control_flip.spaces[lv].pieces.push(Group {
            faction: Faction::Syndicate,
            kind: Kind::Casino,
            state: State::Closed,
            count: 1,
        });
        assert_eq!(control_flip.spaces[lv].control(), Some(Faction::Government));
        control_flip.apply("syndicate:limited-operation").unwrap();
        let flip_open = control_flip.observe();
        let open_choice = flip_open
            .choices
            .iter()
            .find(|c| c.action() == "construct:las-villas:open")
            .expect("Las Villas open offered");
        assert!(open_choice.supported);
        let preview = open_choice.preview.as_ref().unwrap();
        assert_eq!(preview.resources.len(), 1);
        assert_eq!(preview.resources[0].from - preview.resources[0].to, 5);
        assert_eq!(preview.control.len(), 1);
        assert_eq!(preview.control[0].space, "las-villas");
        assert_eq!(preview.control[0].from, Some(Faction::Government));
        assert_eq!(preview.control[0].to, None);
        assert!(
            preview
                .standings
                .iter()
                .any(|s| s.faction == Faction::Syndicate && s.score_to == s.score_from + 1),
            "{:?}",
            preview.standings
        );
        control_flip.apply("construct:las-villas:open").unwrap();
        let after_flip = control_flip.observe();
        assert_eq!(after_flip.spaces[lv].control(), None);
        assert_eq!(after_flip.construct_paid.len(), 1);
        assert_eq!(after_flip.construct_paid[0].space, "las-villas");
        // Back and a second payment are both refused after payment.
        for (action, expected) in [
            ("back-to-choice", "A Construct effect has committed"),
            ("construct:havana:place", "just one space"),
        ] {
            let err = control_flip
                .submit(
                    Faction::Syndicate,
                    after_flip.revision,
                    &format!("{}:{action}", after_flip.revision),
                )
                .unwrap_err();
            assert!(err.contains(expected), "{action}: {err}");
            assert_eq!(control_flip.observe(), after_flip);
        }

        // 4. Stacking (2 non-Casino Bases + 2 Casinos under R 1.4.2) and exhausted Available Forces:
        // placement is refused while opening a closed Casino stays legal.
        let mut stacked = setup(false);
        let havana = stacked
            .spaces
            .iter()
            .position(|s| s.id == "havana")
            .unwrap();
        let govt_bases = stacked
            .available
            .iter_mut()
            .find(|p| p.faction == Faction::Government && p.kind == Kind::Base)
            .unwrap();
        govt_bases.count -= 2;
        stacked.spaces[havana].pieces.push(Group {
            count: 2,
            ..govt_bases.clone()
        });
        let available_casinos = stacked
            .available
            .iter_mut()
            .find(|p| p.kind == Kind::Casino)
            .unwrap();
        let spare = available_casinos.count;
        available_casinos.count = 0;
        for space in stacked
            .spaces
            .iter_mut()
            .filter(|s| s.terrain != crate::Terrain::EconomicCenter)
            .take(usize::from(spare))
        {
            if let Some(group) = space
                .pieces
                .iter_mut()
                .find(|p| p.kind == Kind::Casino && p.state == State::Closed)
            {
                group.count += 1;
            } else {
                space.pieces.push(Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Casino,
                    state: State::Closed,
                    count: 1,
                });
            }
        }
        stacked.apply("syndicate:limited-operation").unwrap();
        let stacked_view = stacked.observe();
        // Havana has 1 open + 1 closed = 2 Casinos (plus 2 Government Bases): open legal, place refused.
        assert!(
            stacked_view
                .choices
                .iter()
                .any(|c| c.action() == "construct:havana:open" && c.supported)
        );
        let err = stacked
            .submit(
                Faction::Syndicate,
                stacked_view.revision,
                &format!("{}:construct:havana:place", stacked_view.revision),
            )
            .unwrap_err();
        assert!(err.contains("already has two Casinos"), "{err}");
        let err = stacked
            .submit(
                Faction::Syndicate,
                stacked_view.revision,
                &format!("{}:construct:las-villas:place", stacked_view.revision),
            )
            .unwrap_err();
        assert!(err.contains("No Casino in Available Forces"), "{err}");
        assert_eq!(stacked.observe(), stacked_view);
        stacked.apply("construct:havana:open").unwrap();
        stacked.apply("end-construct").unwrap();
        let settled = stacked.observe();
        assert_eq!(settled.current_card, 22);
        assert_eq!(settled.preview_card, Some(23));
        assert_eq!(
            settled.eligibility.syndicate_box,
            Some(SequenceBox::LimitedOperation)
        );
        assert_eq!(settled.eligibility.eligible, [true, false, true, false]);
    }

    /// Prepared unit rule fixtures (distinct from played routes) for card 22 Limited
    /// Construct boundary cases:
    /// 1. 49-Resource cap after a short authorization has moved (R 1.5.1, 1.8; #530).
    /// 2. Before-payment Casino management that would remove the last legal space is
    ///    refused until paid, while management after payment succeeds without reopening
    ///    the one-space allowance (R 1.4.1, 1.4.5, 2.3.5, local policy #215/#477).
    #[test]
    fn syndicate_limited_construct_funding_cap_and_last_legal_space_fixtures() {
        // 1. Cap boundary after a short authorization on card 22.
        let mut cap = at_raul();
        rally_placing_nothing(&mut cap);
        cap.apply("syndicate:limited-operation").unwrap();
        cap.resources = [49, 4, 5, 3];
        for action in ["transfer", "ask:1:2", "authorize:1", "transfer", "ask:0:45"] {
            cap.apply(action).unwrap();
        }
        // Government's short authorization moved at once (R 1.5.1; #530), so the cap
        // counts it as held.
        let pending = cap.observe();
        assert_eq!(pending.current_card, 22);
        assert_eq!(pending.owner, Faction::Government);
        assert_eq!(pending.resources, [49, 3, 5, 4]);
        assert_eq!(pending.transfer_terms[0].limit, 45);
        let refused = cap
            .submit(
                Faction::Government,
                pending.revision,
                &format!("{}:authorize:46", pending.revision),
            )
            .unwrap_err();
        assert!(
            refused.contains("Syndicate holds 4 of at most 49 Resources"),
            "{refused}"
        );
        assert_eq!(cap.observe(), pending);
        cap.apply("authorize:45").unwrap();
        let funded = cap.observe();
        assert_eq!(funded.resources, [4, 3, 5, 49]);
        // Transfers commit no Limited Construct: Back stays offered.
        assert!(!funded.effected);
        assert!(
            funded
                .choices
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported)
        );

        // 2. Last legal space blocks pre-payment management; post-payment management
        //    succeeds and cannot reopen the paid-space allowance.
        let mut last_space = at_raul();
        rally_placing_nothing(&mut last_space);
        last_space.apply("syndicate:limited-operation").unwrap();
        last_space.resources[Faction::Syndicate.index()] = 6;
        // Concentrate all Government pieces into Havana and fill Havana & La Habana with
        // 2 open Casinos each, leaving Pinar del Río's sole open Casino as the only
        // remaining legal Construct space.
        let mut government = vec![];
        for space in &mut last_space.spaces {
            space.pieces.retain(|group| {
                if group.faction == Faction::Government {
                    government.push(group.clone());
                    false
                } else {
                    true
                }
            });
        }
        let havana = last_space
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap();
        for kind in [Kind::Troops, Kind::Police] {
            let count = crate::total(&government, Faction::Government, kind);
            havana.pieces.push(Group {
                faction: Faction::Government,
                kind,
                state: State::Ordinary,
                count,
            });
        }
        for id in ["havana", "la-habana"] {
            let space = last_space.spaces.iter_mut().find(|s| s.id == id).unwrap();
            if let Some(casino) = space.pieces.iter_mut().find(|p| p.kind == Kind::Casino) {
                let added = 2u8.saturating_sub(casino.count);
                casino.state = State::Open;
                casino.count = 2;
                last_space
                    .available
                    .iter_mut()
                    .find(|p| p.kind == Kind::Casino)
                    .unwrap()
                    .count -= added;
            }
        }
        let legal: Vec<_> = last_space
            .choices()
            .into_iter()
            .filter(|c| c.supported && c.space().is_some())
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(legal, ["construct:pinar-del-rio:place"]);

        last_space.apply("remove").unwrap();
        let before_mgmt = last_space.clone();
        for action in [
            "close-casino:pinar-del-rio:open-casino:1",
            "remove:pinar-del-rio:open-casino:1",
        ] {
            let id = format!("{}:{action}", last_space.revision);
            let err = last_space
                .submit(Faction::Syndicate, last_space.revision, &id)
                .unwrap_err();
            assert!(
                err.contains("Choose Done and pay for a legal space first")
                    && err.contains("local policy, #215, #477"),
                "{err}"
            );
            assert_eq!(last_space, before_mgmt);
        }
        last_space.apply("done-removal").unwrap();
        last_space.apply("construct:pinar-del-rio:place").unwrap();
        assert_eq!(
            last_space.observe().resources[Faction::Syndicate.index()],
            1
        );

        // After payment, closing and returning Casinos in Pinar del Río are both allowed,
        // yet Limited Construct never reopens a second paid space.
        last_space.apply("remove").unwrap();
        last_space
            .apply("close-casino:pinar-del-rio:open-casino:1")
            .unwrap();
        last_space
            .apply("remove:pinar-del-rio:closed-casino:1")
            .unwrap();
        last_space.apply("done-removal").unwrap();
        let after_mgmt = last_space.observe();
        assert_eq!(after_mgmt.construct_paid.len(), 1);
        assert_eq!(after_mgmt.construct_paid[0].space, "pinar-del-rio");
        assert!(
            after_mgmt
                .choices
                .iter()
                .all(|c| !c.action().starts_with("construct:")),
            "post-payment management must not reopen Construct space choices"
        );
        let err = last_space
            .submit(
                Faction::Syndicate,
                after_mgmt.revision,
                &format!("{}:construct:pinar-del-rio:open", after_mgmt.revision),
            )
            .unwrap_err();
        assert!(
            err.contains("Limited Construct pays in just one space"),
            "{err}"
        );
        last_space.apply("end-construct").unwrap();
        let finished = last_space.observe();
        assert_eq!(finished.current_card, 22);
        assert_eq!(finished.preview_card, Some(23));
        assert_eq!(
            finished.eligibility.syndicate_box,
            Some(SequenceBox::LimitedOperation)
        );
        assert_eq!(finished.eligibility.eligible, [true, false, true, false]);
    }
}
