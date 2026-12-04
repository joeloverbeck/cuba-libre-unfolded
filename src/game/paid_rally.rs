//! Directorio's ordinary paid Rally after the Manifesto (R 3.1, 3.3.1).
use super::*;

pub(super) const START: &str = "directorio:rally";
pub(super) const FINISH: &str = "paid-rally:finish";
pub(crate) const WITHDRAW: &str = "paid-rally:withdraw";
const PAYMENT: &str = "paid-rally:";
const COST: u8 = 1;
const FACTION: Faction = Faction::Directorio;

impl RallyResolution {
    /// A paid Rally space as Directorio's DONE item (spec #353): the space, what it
    /// paid and what Rally did there, such as "Camagüey Province · paid 1 Resource ·
    /// placed 1 Underground Guerrilla". A procedure that moved nothing (placing none,
    /// or flipping none) is no change, so the item states only the payment and a rule
    /// note says what Rally did ([`RallyResolution::paid_note`]; OPS-4 resume, item 7).
    pub fn paid_done(&self, space_name: &str) -> ResultItem {
        let paid = format!("{space_name} · paid {}", resources(COST));
        ResultItem::new(if self.action.changes() {
            format!("{paid} · {}", self.action.done())
        } else {
            paid
        })
    }

    /// A paid space whose Rally moved nothing, as a rule note: "Camagüey Province:
    /// Rally placed no Guerrillas.", "… Rally flipped no Guerrillas Underground."
    pub fn paid_note(&self, space_name: &str) -> Option<String> {
        match self.action {
            RallyAction::Place(0) => Some(format!("{space_name}: Rally placed no Guerrillas.")),
            RallyAction::FlipUnderground(0) => Some(format!(
                "{space_name}: Rally flipped no Guerrillas Underground."
            )),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidRally {
    pub resolutions: Vec<RallyResolution>,
    pub(super) committed_side_effect: bool,
    pub(super) finished: bool,
}

impl PaidRally {
    fn used(&self, space: &Space) -> bool {
        self.resolutions.iter().any(|step| step.space == space.id)
    }

    pub(super) fn committed(&self) -> bool {
        self.committed_side_effect || !self.resolutions.is_empty()
    }
}

pub(super) fn payment(action: &str) -> Option<(&str, RallyAction)> {
    let (space, method) = action.strip_prefix(PAYMENT)?.split_once(':')?;
    let (procedure, amount) = method.split_once(':')?;
    let amount: u8 = amount.parse().ok()?;
    let action = match procedure {
        "place" => RallyAction::Place(amount),
        "base" if amount <= 2 => RallyAction::ReplaceWithBase {
            underground: amount,
            active: 2 - amount,
        },
        "flip" => RallyAction::FlipUnderground(amount),
        _ => return None,
    };
    Some((space, action))
}

fn exclusion(space: &Space) -> Option<&'static str> {
    if space.terrain == Terrain::EconomicCenter {
        return Some("No Rally in economic centers.");
    }
    match space.support {
        -2 => Some("Active Opposition blocks Rally."),
        2 => Some("Active Support blocks Rally."),
        _ => None,
    }
}

impl Game {
    pub(super) fn paid_rally_choices(&self, rally: &PaidRally) -> Vec<Choice> {
        let available = total(&self.available, FACTION, Kind::Guerrilla);
        let available_bases = total(&self.available, FACTION, Kind::Base);
        let balance = self.resources[FACTION.index()];
        let can_pay = balance >= COST;
        let payment = if can_pay {
            "R 3.3.1. Pay 1 Resource and use this space."
        } else {
            "R 3.3.1. Needs 1 Directorio Resource."
        };
        let mut choices = Vec::new();
        for space in &self.spaces {
            if rally.used(space) || exclusion(space).is_some() {
                continue;
            }
            let bases = total(&space.pieces, FACTION, Kind::Base);
            let population = space.population;
            let (quantities, arithmetic) = if bases > 0 {
                let ceiling = bases + population;
                let limit = ceiling.min(available);
                let base_name = if bases == 1 { "Base" } else { "Bases" };
                let total = format!("{bases} {base_name} + {population} population");
                let arithmetic = if limit < ceiling {
                    format!("{total} = {ceiling}. Available: {limit}.")
                } else {
                    format!("{total} allows up to {limit}.")
                };
                (0..=limit, arithmetic)
            } else {
                (
                    1..=available.min(1),
                    "Place one Available Guerrilla Underground.".into(),
                )
            };
            for quantity in quantities {
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:place:{quantity}", space.id),
                        RallyAction::Place(quantity).description(),
                        can_pay,
                        format!("{arithmetic}\n{payment}"),
                    )
                    .at(&space.id, quantity > 0)
                    .stopped_by_cost(!can_pay),
                );
            }
            let has_cash_holder = |state: State| {
                space
                    .cash
                    .iter()
                    .any(|h| h.faction == FACTION && h.kind == Kind::Guerrilla && h.state == state)
            };
            for exchange in rally::base_exchanges(space, FACTION, available_bases) {
                let RallyAction::ReplaceWithBase {
                    underground,
                    active,
                } = exchange
                else {
                    unreachable!("A Base exchange replaces Guerrillas")
                };
                let cash_blocked = (underground > 0 && has_cash_holder(State::Underground))
                    || (active > 0 && has_cash_holder(State::Active));
                let (supported, explanation, cost_stopped) = if cash_blocked {
                    (
                        false,
                        format!(
                            "R 4.5.2: Base exchange involving a Guerrilla that holds Cash requires choosing Cash destinations and is not yet supported in this intermediate build.\n{payment}"
                        ),
                        false,
                    )
                } else {
                    (
                        can_pay,
                        format!(
                            "Return the selected Guerrillas to Available and place 1 Base.\n{payment}"
                        ),
                        !can_pay,
                    )
                };
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:base:{underground}", space.id),
                        exchange.description(),
                        supported,
                        explanation,
                    )
                    .at(&space.id, true)
                    .stopped_by_cost(cost_stopped),
                );
            }
            if bases > 0 {
                let active = space
                    .pieces
                    .iter()
                    .find(|p| {
                        p.faction == FACTION
                            && p.kind == Kind::Guerrilla
                            && p.state == State::Active
                    })
                    .map_or(0, |p| p.count);
                let effect = match active {
                    0 => "No Guerrillas change face.",
                    1 => "Turn 1 Active Guerrilla Underground.",
                    _ => "Turn every Active Guerrilla Underground.",
                };
                let flip = RallyAction::FlipUnderground(active);
                let label = if active == 0 {
                    "Turn all Guerrillas Underground".into()
                } else {
                    flip.description()
                };
                let flip_cash_blocked = active > 0 && has_cash_holder(State::Active);
                let (supported, explanation, cost_stopped) = if flip_cash_blocked {
                    (
                        false,
                        format!(
                            "R 4.5.2: flipping an Active Guerrilla that holds Cash is not yet supported in this intermediate build.\n{payment}"
                        ),
                        false,
                    )
                } else {
                    (can_pay, format!("{effect}\n{payment}"), !can_pay)
                };
                choices.push(
                    self.offer(
                        &format!("{PAYMENT}{}:flip:{active}", space.id),
                        label,
                        supported,
                        explanation,
                    )
                    .at(&space.id, active > 0)
                    .stopped_by_cost(cost_stopped),
                );
            }
        }
        choices.push(self.offer(
            "transfer",
            "Resource transfer",
            true,
            "Directorio may give or ask for Resources. Only their giver can authorize them (R 1.5.1).",
        ));
        choices.push(self.offer(
            "remove",
            "Remove own pieces",
            true,
            "Directorio may return its own pieces to Available Forces during Rally (R 1.4.1).",
        ));
        if !rally.committed() {
            choices.push(self.offer(
                "back-to-choice",
                "Back to the action choice",
                true,
                "Reconsider the action before Rally commits an effect (local policy, #284).",
            ));
        }
        let launder_opportunity =
            !rally.resolutions.is_empty() && self.cash_available() < CASH_MARKERS;
        let (finish_supported, explanation) = if launder_opportunity {
            (
                false,
                "R 2.3.6: Cash is held on the map after a paid Rally space, so a Launder opportunity exists before Eligibility adjusts. Inspecting Launder and finishing without it is not yet supported in this intermediate build.",
            )
        } else if rally.resolutions.is_empty() {
            (
                true,
                "Finish without paying for a space. Earns no Pass income; committed side effects stand. Directorio becomes Ineligible (local policy, #285; R 2.3.7).",
            )
        } else {
            (
                true,
                "Finish Rally and adjust Eligibility. Directorio becomes Ineligible (R 2.3.7).",
            )
        };
        choices.push(self.offer(FINISH, "Finish Rally", finish_supported, explanation));
        choices
    }

    pub(super) fn paid_rally_withdrawal(&self, rally: &PaidRally) -> Choice {
        let mut choice = if rally.committed() {
            self.offer(
                WITHDRAW,
                "Withdraw request · continue Rally",
                true,
                "The request closes without moving Resources. Earlier Rally effects stand (local policy, #284).",
            )
        } else {
            self.offer(
                "back-to-choice",
                "Directorio withdraws · back to action choice",
                true,
                "Withdraw the request and reconsider the action while Rally has no committed effects (local policy, #284).",
            )
        };
        choice.owner = FACTION;
        choice
    }

    pub(super) fn paid_rally_space_reason(
        &self,
        rally: &PaidRally,
        space: &Space,
        here: &[&Choice],
    ) -> String {
        if rally.used(space) {
            "Rally paid here (R 3.1).".into()
        } else if let Some(reason) = exclusion(space) {
            reason.into()
        } else if here.is_empty() {
            "No Guerrillas in Available Forces.".into()
        } else if self.resources[FACTION.index()] < COST {
            "Needs 1 Directorio Resource.".into()
        } else if here.iter().all(|c| !c.supported) {
            "Cash-bearing Rally change unsupported here (R 4.5.2).".into()
        } else {
            "Rally costs 1 Resource (R 3.3.1).".into()
        }
    }

    pub(super) fn apply_paid_rally(
        &mut self,
        space: &str,
        action: RallyAction,
    ) -> Result<(), String> {
        let target = self.space_named(space);
        let has_cash_holder = |state: State| {
            target
                .cash
                .iter()
                .any(|h| h.faction == FACTION && h.kind == Kind::Guerrilla && h.state == state)
        };
        match action {
            RallyAction::FlipUnderground(n) if n > 0 && has_cash_holder(State::Active) => {
                return Err(
                    "R 4.5.2: flipping an Active Guerrilla that holds Cash is not yet supported in this intermediate build."
                        .into(),
                );
            }
            RallyAction::ReplaceWithBase {
                underground,
                active,
            } if (underground > 0 && has_cash_holder(State::Underground))
                || (active > 0 && has_cash_holder(State::Active)) =>
            {
                return Err(
                    "R 4.5.2: Base exchange involving a Guerrilla that holds Cash is not yet supported in this intermediate build."
                        .into(),
                );
            }
            _ => {}
        }
        let step = RallyResolution {
            space: space.into(),
            action,
        };
        // The checked submission already verified cost, Available Forces,
        // qualification and that this space is unused. Charge after changing pieces.
        self.change_rally_pieces(FACTION, &step)?;
        self.resources[FACTION.index()] -= COST;
        self.paid_rally
            .as_mut()
            .expect("Paid Rally is open")
            .resolutions
            .push(step);
        Ok(())
    }

    pub(super) fn paid_rally_placement(
        &self,
        after: &Self,
        action: RallyAction,
    ) -> Vec<AvailableForcesChange> {
        let (kind, state, count) = match action {
            RallyAction::Place(n) if n > 0 => (Kind::Guerrilla, State::Underground, n),
            RallyAction::ReplaceWithBase { .. } => (Kind::Base, State::Ordinary, 1),
            _ => return vec![],
        };
        vec![AvailableForcesChange {
            piece: Group {
                faction: FACTION,
                kind,
                state,
                count,
            },
            from: total(&self.available, FACTION, kind),
            to: total(&after.available, FACTION, kind),
        }]
    }
}

#[cfg(test)]
pub(crate) const CAMAGUEY_RALLY_ACTIONS: &[&str] = &[
    "terror",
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
    "m26:event",
    "manifesto:decline",
    "manifesto:place:camaguey-province:guerrilla-base",
    "manifesto:decline",
    "manifesto:decline",
    START,
];

#[cfg(test)]
mod tests {
    use super::*;
    const CAMAGUEY: &str = "camaguey-province";

    fn camaguey_rally() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in CAMAGUEY_RALLY_ACTIONS {
            game.apply(action).unwrap();
        }
        game
    }

    fn deploy(game: &mut Game, space: usize, group: Group) {
        game.available
            .iter_mut()
            .find(|p| p.faction == group.faction && p.kind == group.kind)
            .unwrap()
            .count -= group.count;
        game.spaces[space].pieces.push(group);
    }

    #[test]
    fn returning_a_base_can_be_the_first_committed_rally_effect() {
        let mut game = camaguey_rally();
        for action in ["remove", "done-removal"] {
            game.apply(action).unwrap();
        }
        assert!(
            game.observe()
                .choices
                .iter()
                .any(|c| c.action() == "back-to-choice")
        );
        for action in ["remove", "remove:camaguey-province:base:1", "done-removal"] {
            game.apply(action).unwrap();
        }
        let view = game.observe();
        assert!(view.effected);
        assert!(view.choices.iter().all(|c| c.action() != "back-to-choice"));
    }

    #[test]
    fn paid_recovery_flips_all_active_guerrillas_and_uses_the_space() {
        let mut game = camaguey_rally();
        // No Directorio activation is reachable in this build's preceding cards.
        // Prepare one Active and one Underground Guerrilla without changing inventory.
        let space = game.spaces.iter_mut().find(|s| s.id == CAMAGUEY).unwrap();
        let underground = space
            .pieces
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == Kind::Guerrilla)
            .unwrap();
        assert_eq!(
            (underground.state, underground.count),
            (State::Underground, 2)
        );
        underground.count = 1;
        space.pieces.push(Group {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 1,
        });

        let action = "paid-rally:camaguey-province:flip:1";
        let before = game.observe();
        let choice = before
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap();
        let preview = choice.preview.as_ref().unwrap();
        assert_eq!(
            preview.flips,
            vec![Flip {
                space: CAMAGUEY.into(),
                faction: FACTION,
                kind: Kind::Guerrilla,
                from: State::Active,
                to: State::Underground,
                count: 1,
            }]
        );
        assert!(preview.removed.is_empty());
        assert!(preview.placement_available_forces.is_empty());
        game.submit(FACTION, before.revision, &choice.id).unwrap();

        let after = game.observe();
        let space = after.spaces.iter().find(|s| s.id == CAMAGUEY).unwrap();
        let faces: Vec<_> = space
            .pieces
            .iter()
            .filter(|g| g.faction == FACTION && g.kind == Kind::Guerrilla)
            .map(|g| (g.state, g.count))
            .collect();
        assert_eq!(faces, [(State::Underground, 2)]);
        assert_eq!(after.available, before.available);
        assert_eq!(after.resources[FACTION.index()], 4);
        assert!(!after.choices.iter().any(|c| c.space() == Some(CAMAGUEY)));
        assert!(game.submit(FACTION, before.revision, &choice.id).is_err());
        assert_eq!(game.observe(), after);
    }

    #[test]
    fn paid_exchange_offers_only_legal_guerrilla_mixes() {
        let mut game = camaguey_rally();
        let index = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        let exchange_choices = |game: &Game| {
            game.observe()
                .choices
                .into_iter()
                .filter(|c| c.action().starts_with("paid-rally:camaguey-province:base:"))
                .collect::<Vec<_>>()
        };
        // Prepare two more Guerrillas from Available and expose them to cover all
        // three mixes in the same position.
        deploy(
            &mut game,
            index,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        );
        let choices = exchange_choices(&game);
        assert_eq!(choices.len(), 3);
        for (underground, expected) in [
            (0, [(State::Active, 0), (State::Underground, 2)]),
            (1, [(State::Active, 1), (State::Underground, 1)]),
            (2, [(State::Active, 2), (State::Underground, 0)]),
        ] {
            let choice = choices
                .iter()
                .find(|c| c.action() == format!("paid-rally:camaguey-province:base:{underground}"))
                .unwrap();
            assert!(choice.supported);
            let mut branch = game.clone();
            branch.submit(FACTION, game.revision, &choice.id).unwrap();
            let committed = branch.observe();
            let space = &committed.spaces[index];
            for (state, count) in expected {
                assert_eq!(
                    space
                        .pieces
                        .iter()
                        .find(|p| p.faction == FACTION
                            && p.kind == Kind::Guerrilla
                            && p.state == state)
                        .map_or(0, |p| p.count),
                    count
                );
            }
            assert_eq!(committed.resources[FACTION.index()], 4);
        }

        let mut full = game.clone();
        // Another faction's non-Casino Base takes the last slot.
        deploy(
            &mut full,
            index,
            Group {
                faction: Faction::Government,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            },
        );
        assert!(exchange_choices(&full).is_empty());

        let mut no_base_available = game.clone();
        let other_spaces: Vec<_> = no_base_available
            .spaces
            .iter()
            .enumerate()
            .filter(|(i, space)| {
                *i != index
                    && space.terrain != Terrain::EconomicCenter
                    && !space.pieces.iter().any(|p| p.kind == Kind::Base)
            })
            .map(|(i, _)| i)
            .take(3)
            .collect();
        assert_eq!(other_spaces.len(), 3);
        for other in other_spaces {
            deploy(
                &mut no_base_available,
                other,
                Group {
                    faction: FACTION,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                },
            );
        }
        assert!(exchange_choices(&no_base_available).is_empty());

        let mut short = camaguey_rally();
        short.spaces[index]
            .pieces
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count = 1;
        short
            .available
            .iter_mut()
            .find(|p| p.faction == FACTION && p.kind == Kind::Guerrilla)
            .unwrap()
            .count += 1;
        assert!(exchange_choices(&short).is_empty());

        game.resources[FACTION.index()] = 0;
        let unaffordable = exchange_choices(&game);
        assert_eq!(unaffordable.len(), 3);
        assert!(
            unaffordable
                .iter()
                .all(|c| !c.supported && c.preview.is_none())
        );
    }

    /// R 3.3.1 legal quantity ranges and boundary refusals on card 21 paid Rally:
    /// - Single recruitment (no Base): `place:1` when Available >= 1, none when Available == 0;
    ///   `place:0` and `place:2` are refused.
    /// - Base-limited recruitment: `0..=(bases + population).min(available)`, testing both
    ///   ceiling-bound and available-bound limits, including `0`, and refusing `limit + 1`.
    /// - Flip: `flip:0` and `flip:n` when Base present; wrong count and no-Base refused.
    #[test]
    fn r331_quantity_ranges_and_boundary_refusals() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        let mat_idx = game.spaces.iter().position(|s| s.id == "matanzas").unwrap();

        // Non-Base space (Matanzas): only `place:1` offered; `place:0`, `place:2`, `flip:0` refused.
        let mat_actions: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| c.space() == Some("matanzas"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(mat_actions, ["paid-rally:matanzas:place:1"]);
        for bad in [
            "paid-rally:matanzas:place:0",
            "paid-rally:matanzas:place:2",
            "paid-rally:matanzas:flip:0",
            "paid-rally:matanzas:base:0",
        ] {
            assert!(
                game.submit(FACTION, game.revision, &format!("{}:{bad}", game.revision))
                    .is_err(),
                "{bad} must be refused"
            );
        }

        // Base-limited recruitment ceiling-bound: Camagüey (1 Base + 1 Pop = 2, Available = 12).
        let cam_places: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            cam_places,
            [
                "paid-rally:camaguey-province:place:0",
                "paid-rally:camaguey-province:place:1",
                "paid-rally:camaguey-province:place:2",
            ]
        );
        // Just outside ceiling (3) and wrong flip count (1 when 0 Active) are refused.
        for bad in [
            "paid-rally:camaguey-province:place:3",
            "paid-rally:camaguey-province:flip:1",
        ] {
            assert!(
                game.submit(FACTION, game.revision, &format!("{}:{bad}", game.revision))
                    .is_err(),
                "{bad} must be refused"
            );
        }

        // Add a second Directorio Base in Camagüey (2 Bases + 1 Pop = 3): ceiling becomes 3,
        // and Available == 1 binds it down to `0..=1` while Matanzas still offers `place:1`.
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            },
        );
        let ceiling_three: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(ceiling_three.len(), 4); // 0..=3
        assert!(
            game.submit(
                FACTION,
                game.revision,
                &format!("{}:paid-rally:camaguey-province:place:4", game.revision)
            )
            .is_err()
        );

        // Drain Available Guerrillas to 1 (camaguey_rally starts with 11 Available;
        // move 10 onto Matanzas to preserve inventory).
        deploy(
            &mut game,
            mat_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 10,
            },
        );
        let avail_bound: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            avail_bound,
            [
                "paid-rally:camaguey-province:place:0",
                "paid-rally:camaguey-province:place:1",
            ]
        );
        assert!(
            game.submit(
                FACTION,
                game.revision,
                &format!("{}:paid-rally:camaguey-province:place:2", game.revision)
            )
            .is_err()
        );

        // Drain last Available Guerrilla to 0: Matanzas offers no recruitment, Camagüey still
        // offers `place:0` and `flip:0`!
        deploy(
            &mut game,
            mat_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            },
        );
        assert!(
            !game
                .observe()
                .choices
                .iter()
                .any(|c| c.action().starts_with("paid-rally:matanzas:place:"))
        );
        let zero_avail: Vec<String> = game
            .observe()
            .choices
            .into_iter()
            .filter(|c| {
                c.action()
                    .starts_with("paid-rally:camaguey-province:place:")
            })
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(zero_avail, ["paid-rally:camaguey-province:place:0"]);
    }

    /// Intermediate #434 boundaries (until #435 and #436):
    /// - Flipping an Active Guerrilla that holds Cash is visibly unsupported (`supported: false`)
    ///   while recruiting in the same space stays supported.
    /// - Base exchange involving a Guerrilla face that holds Cash is visibly unsupported, while
    ///   exchanging two Guerrillas of a face without Cash stays supported.
    /// - Finishing paid Rally after ≥ 1 paid space while any faction holds Cash (R 2.3.6) is
    ///   visibly unsupported; zero-payment Finish remains supported.
    #[test]
    fn intermediate_434_gates_cash_bearing_rally_changes_and_launder_finish() {
        let mut game = camaguey_rally();
        let cam_idx = game.spaces.iter().position(|s| s.id == CAMAGUEY).unwrap();
        // Prepare 2 Underground + 2 Active Directorio Guerrillas in Camagüey Province.
        deploy(
            &mut game,
            cam_idx,
            Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            },
        );
        // Put 1 Cash on an Active Directorio Guerrilla in Camagüey (not Underground).
        game.spaces[cam_idx].cash.push(CashHolder {
            faction: FACTION,
            kind: Kind::Guerrilla,
            state: State::Active,
            cash: 1,
        });

        let view = game.observe();
        let find = |act: &str| {
            view.choices
                .iter()
                .find(|c| c.action() == act)
                .unwrap_or_else(|| panic!("{act} not offered"))
        };
        // Recruitment affects no Cash holder -> supported.
        assert!(find("paid-rally:camaguey-province:place:1").supported);
        // Flipping Active Guerrillas affects the Active Cash holder -> visibly unsupported.
        let flip = find("paid-rally:camaguey-province:flip:2");
        assert!(!flip.supported);
        assert!(flip.explanation.contains("4.5.2"), "{}", flip.explanation);
        assert!(
            flip.site.as_ref().is_some_and(|s| !s.unpayable),
            "{:?}",
            flip.site
        );
        // Base exchange: base:0 (2 Active) and base:1 (1 Active + 1 Underground) involve the
        // Active Cash holder -> unsupported; base:2 (2 Underground) affects no Cash holder -> supported!
        assert!(!find("paid-rally:camaguey-province:base:0").supported);
        assert!(!find("paid-rally:camaguey-province:base:1").supported);
        assert!(find("paid-rally:camaguey-province:base:2").supported);
        // Zero-payment Finish is supported even though Cash is on the map (no paid space).
        assert!(find("paid-rally:finish").supported);

        // Submitting Cash-bearing flip or base:0 is refused without mutation.
        let snap = game.clone();
        assert!(game.submit(FACTION, view.revision, &flip.id).is_err());
        assert!(
            game.submit(
                FACTION,
                view.revision,
                &find("paid-rally:camaguey-province:base:0").id
            )
            .is_err()
        );
        assert_eq!(game, snap);

        // Pay for a non-Cash space (Matanzas): now ≥ 1 paid space + Cash held -> Finish gated (R 2.3.6).
        game.submit(
            FACTION,
            view.revision,
            &find("paid-rally:matanzas:place:1").id,
        )
        .unwrap();
        let after_pay = game.observe();
        let finish = after_pay
            .choices
            .iter()
            .find(|c| c.action() == FINISH)
            .unwrap();
        assert!(!finish.supported);
        assert!(
            finish.explanation.contains("2.3.6") && finish.explanation.contains("Launder"),
            "{}",
            finish.explanation
        );
        assert!(
            game.submit(FACTION, after_pay.revision, &finish.id)
                .is_err()
        );
    }
}
