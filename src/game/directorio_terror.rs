//! Directorio's Terror on Alberto Bayo (R 2.3.4–5, 3.3.4).
use super::*;

mod assassinate;
pub(crate) use assassinate::Assassination;
pub(super) use assassinate::{OPEN as ASSASSINATE, PREFIX as ASSASSINATE_PREFIX};

pub(super) const OPEN: &str = "directorio:terror";
pub(super) const PREFIX: &str = "directorio:terror:";
pub(super) const FINISH: &str = "directorio:terror:finish";
const FACTION: Faction = Faction::Directorio;
const RULE: &str = "R 3.3.4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TerrorPhase {
    Resolve,
    AssassinateSpace,
    AssassinateTarget,
    CashOwner,
    Commandeer,
}

/// The spaces in which this Operation has resolved, in the player's order. Markers
/// already on the map do not record whether this Operation visited a space.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DirectorioTerror {
    resolved: Vec<String>,
    pub(super) removal_committed: bool,
    assassinate: assassinate::Assassinate,
}

impl DirectorioTerror {
    pub(super) fn committed(&self) -> bool {
        self.removal_committed || !self.resolved.is_empty() || self.assassinate.used()
    }
}

fn underground(space: &Space) -> u8 {
    space
        .pieces
        .iter()
        .filter(|group| group.piece() == (FACTION, Kind::Guerrilla, State::Underground))
        .map(|group| group.count)
        .sum()
}

fn cost(space: &Space) -> u8 {
    u8::from(space.terrain != Terrain::EconomicCenter)
}

impl Game {
    pub(super) fn directorio_terror_progress(&self) -> Option<Vec<Resolved>> {
        Some(
            self.directorio_terror
                .as_ref()?
                .resolved
                .iter()
                .map(|id| Resolved {
                    space: id.clone(),
                    paid: cost(self.space_named(id)),
                })
                .collect(),
        )
    }

    pub(super) fn directorio_terror_owed(&self) -> Option<String> {
        self.directorio_terror_reserve(self.directorio_terror.as_ref()?)
            .map(|(id, _)| id.into())
    }

    pub(super) fn assassinate_used(&self) -> bool {
        self.directorio_terror
            .as_ref()
            .is_some_and(|terror| terror.assassinate.used())
    }

    pub(super) fn assassination(&self) -> Option<&Assassination> {
        self.directorio_terror.as_ref()?.assassinate.outcome()
    }

    pub(super) fn directorio_terror_phase(&self) -> Option<TerrorPhase> {
        use assassinate::Assassinate::*;
        Some(match &self.directorio_terror.as_ref()?.assassinate {
            Available | Used(_) => TerrorPhase::Resolve,
            ChoosingSpace => TerrorPhase::AssassinateSpace,
            ChoosingTarget(_) => TerrorPhase::AssassinateTarget,
            Cash(_) => TerrorPhase::CashOwner,
            Commandeer(_) => TerrorPhase::Commandeer,
        })
    }

    pub(super) fn directorio_terror_reason(
        &self,
        space: &Space,
        here: &[&Choice],
    ) -> Option<String> {
        let choice = here.first()?;
        if !choice.supported {
            return Some(
                choice
                    .remedies
                    .first()
                    .unwrap_or(&choice.explanation)
                    .clone(),
            );
        }
        let label = match self.directorio_terror_phase()? {
            TerrorPhase::AssassinateSpace => "Choose for Assassinate",
            _ if cost(space) == 0 => "Terror · Free",
            _ => "Terror · 1 Resource",
        };
        Some(label.into())
    }

    pub(super) fn directorio_terror_offer(&self, limited: bool) -> Choice {
        self.offer(
            OPEN,
            if limited { "Terror · Limited Operation" } else { "Terror · Operation" },
            self.spaces.iter().any(|space| underground(space) > 0),
            RULE,
            if limited {
                "Choose one space with an Underground Directorio Guerrilla. Limited Terror cannot take a Special Activity (R 2.3.5)."
            } else {
                "Choose spaces with an Underground Directorio Guerrilla. Pay 1 Resource per City or Province, or 0 per economic center."
            },
        )
        .refused_as(Refusal::Rules)
    }

    fn directorio_terror_limited(&self) -> bool {
        matches!(
            self.sequence.operation_without_activity(Operation::Terror),
            CardActionKind::LimitedOperation(_)
        )
    }

    pub(super) fn directorio_terror_back_choice(&self) -> Choice {
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            "local policy",
            "Return before a Terror effect commits. A pending request is withdrawn and completed transfers stand.",
        );
        back.owner = FACTION;
        back
    }

    pub(super) fn directorio_terror_choices(&self, terror: &DirectorioTerror) -> Vec<Choice> {
        let mut choices = Vec::new();
        if !terror.committed() {
            choices.push(self.directorio_terror_back_choice());
        }
        let limited = self.directorio_terror_limited();
        choices.push(self.assassinate_offer(Some(terror), limited));
        for space in &self.spaces {
            let price = cost(space);
            let reserve = self
                .directorio_terror_reserve(terror)
                .filter(|(id, _)| *id != space.id)
                .map_or(0, |(_, price)| price);
            let reason = if terror.resolved.contains(&space.id) {
                Some("Terror resolved")
            } else if limited && !terror.resolved.is_empty() {
                Some("Limited Terror already resolved")
            } else if underground(space) == 0 {
                Some("No Underground Guerrilla")
            } else if self.resources[FACTION.index()] < price {
                Some("Terror needs 1 Resource")
            } else if self.resources[FACTION.index()] < price + reserve {
                Some("Keep 1 Resource for owed Terror")
            } else {
                None
            };
            let mut choice = self.offer(
                &format!("{PREFIX}{}", space.id), format!("Terror · {}", space.name),
                reason.is_none(), RULE,
                reason.unwrap_or(if price == 0 {
                    "Pay 0 Resources. Activate 1 Underground Guerrilla and place Sabotage if there is none here and a marker is available."
                } else {
                    "Pay 1 Resource. Activate 1 Underground Guerrilla, place a Terror marker if available and shift one level toward Neutral."
                }),
            );
            let stopped_by_cost = reason == Some("Terror needs 1 Resource");
            if stopped_by_cost && self.balance_after_transfers(FACTION) >= price {
                choice.needs_transfer();
            }
            let unpayable = stopped_by_cost && choice.remedies.is_empty();
            choices.push(choice.at(&space.id, true).stopped_by_cost(unpayable));
        }
        let owed = self.directorio_terror_reserve(terror);
        let finished = !terror.resolved.is_empty() && owed.is_none();
        let mut finish = self
            .offer(
                FINISH,
                "Finish Terror",
                finished,
                "R 2.3.4–5, 3.3.4, 4.4.3",
                if owed.is_some() {
                    "Resolve Terror in the space selected for Assassinate before finishing."
                } else if finished {
                    "Record Directorio's Terror and proceed."
                } else {
                    "Resolve Terror in a space before finishing."
                },
            )
            .refused_as(Refusal::Rules);
        if !finished
            && choices.iter().any(|choice| {
                choice.action().starts_with(PREFIX)
                    && choice
                        .space()
                        .is_some_and(|id| owed.is_none_or(|(target, _)| id == target))
                    && (choice.supported || !choice.remedies.is_empty())
            })
        {
            finish = finish.after_step(TERROR_SPACE_REMEDY);
        }
        choices.push(finish);
        choices
    }

    fn directorio_terror_reserve<'a>(&self, terror: &'a DirectorioTerror) -> Option<(&'a str, u8)> {
        let id = terror.assassinate.used_space()?;
        (!terror.resolved.iter().any(|space| space == id)).then(|| (id, cost(self.space_named(id))))
    }

    pub(super) fn directorio_terror_resource_reserve(&self) -> Option<u8> {
        let terror = self.directorio_terror.as_ref()?;
        self.directorio_terror_reserve(terror)
            .map(|(_, cost)| cost)
            .or_else(|| {
                (terror.removal_committed && terror.resolved.is_empty())
                    .then(|| self.directorio_terror_minimum(None))
                    .flatten()
            })
    }

    pub(super) fn directorio_terror_minimum(
        &self,
        without: Option<(&Space, &Group)>,
    ) -> Option<u8> {
        self.spaces
            .iter()
            .filter(|space| {
                let removed = without.filter(|(target, group)| {
                    target.id == space.id
                        && group.piece() == (FACTION, Kind::Guerrilla, State::Underground)
                });
                underground(space) > removed.map_or(0, |(_, group)| group.count)
            })
            .map(cost)
            .min()
    }

    pub(super) fn directorio_terror_keeps_piece(&self, space: &Space, group: &Group) -> bool {
        let Some(terror) = &self.directorio_terror else {
            return false;
        };
        if group.piece() != (FACTION, Kind::Guerrilla, State::Underground)
            || underground(space) > group.count
        {
            return false;
        }
        self.directorio_terror_reserve(terror)
            .is_some_and(|(id, _)| id == space.id)
            || (terror.resolved.is_empty()
                && self
                    .directorio_terror_minimum(Some((space, group)))
                    .is_none_or(|cost| cost > self.resources[FACTION.index()]))
    }

    pub(super) fn apply_directorio_terror(&mut self, action: &str) -> Result<(), String> {
        if action == FINISH {
            let terror = self.directorio_terror.take().expect("offered in Terror");
            let kind = if terror.assassinate.used() {
                CardActionKind::OperationWithSpecialActivity {
                    operation: Operation::Terror,
                    special_activity: Some(SpecialActivity::Assassinate),
                }
            } else {
                self.sequence.operation_without_activity(Operation::Terror)
            };
            self.sequence.record(FACTION, kind);
            self.transfer = None;
            return Ok(());
        }
        let id = action
            .strip_prefix(PREFIX)
            .ok_or("Unknown Terror choice.")?;
        let marker_available = self.marker_supply().available > 0;
        let space = self
            .spaces
            .iter_mut()
            .find(|space| space.id == id)
            .ok_or("Unknown Terror space.")?;
        self.resources[FACTION.index()] -= cost(space);
        let active = (FACTION, Kind::Guerrilla, State::Active);
        let concealed = (FACTION, Kind::Guerrilla, State::Underground);
        let group = space
            .pieces
            .iter_mut()
            .find(|group| group.piece() == concealed)
            .ok_or("No Underground Directorio Guerrilla.")?;
        group.count -= 1;
        let holders = space
            .cash
            .iter()
            .filter(|holder| holder.piece() == concealed)
            .count();
        if usize::from(group.count) < holders
            && let Some(holder) = space
                .cash
                .iter_mut()
                .rev()
                .find(|holder| holder.piece() == concealed)
        {
            holder.state = State::Active;
        }
        space.pieces.retain(|group| group.count > 0);
        if let Some(group) = space
            .pieces
            .iter_mut()
            .find(|group| group.piece() == active)
        {
            group.count += 1;
        } else {
            space.pieces.push(Group {
                faction: FACTION,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 1,
            });
        }
        if space.terrain == Terrain::EconomicCenter {
            space.sabotage |= marker_available;
        } else {
            space.terror += u8::from(marker_available);
            space.support -= space.support.signum();
        }
        self.directorio_terror
            .as_mut()
            .expect("offered in Terror")
            .resolved
            .push(id.into());
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn add(game: &mut Game, id: &str, faction: Faction, kind: Kind, state: State) {
        game.available
            .iter_mut()
            .find(|group| group.faction == faction && group.kind == kind)
            .expect("available fixture piece")
            .count -= 1;
        game.spaces
            .iter_mut()
            .find(|space| space.id == id)
            .unwrap()
            .pieces
            .push(Group {
                faction,
                kind,
                state,
                count: 1,
            });
    }

    #[test]
    fn free_ec_terror_activates_and_places_at_most_one_sabotage() {
        const EC: &str = "ec-las-villas-camaguey";
        for (used, already_sabotaged, expected) in
            [(0, false, 1), (0, true, 1), (MARKER_SUPPLY, false, 0)]
        {
            let mut game = Game::opening();
            add(&mut game, EC, FACTION, Kind::Guerrilla, State::Underground);
            game.spaces
                .iter_mut()
                .find(|space| space.id == EC)
                .unwrap()
                .sabotage = already_sabotaged;
            game.spaces
                .iter_mut()
                .find(|space| space.id == "havana")
                .unwrap()
                .terror = used;
            game.apply("pass").unwrap();
            game.apply(OPEN).unwrap();
            game.apply(&format!("{PREFIX}{EC}")).unwrap();
            let view = game.observe();
            let ec = game.space_named(EC);
            assert_eq!(view.resources[FACTION.index()], 5);
            assert_eq!(ec.terror, 0);
            assert_eq!(ec.support, 0);
            assert_eq!(view.marker_supply.sabotage_on_map, expected);
            assert_eq!(ec.pieces[0].state, State::Active);
        }
    }

    #[test]
    fn assassination_can_precede_its_owed_terror_and_remove_a_protected_base() {
        let mut game = Game::opening();
        let id = "camaguey-province";
        add(
            &mut game,
            id,
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
        );
        add(
            &mut game,
            id,
            Faction::Government,
            Kind::Base,
            State::Ordinary,
        );
        for action in [
            "pass",
            OPEN,
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
            "directorio:assassinate:target:government:base",
        ] {
            game.apply(action).unwrap();
        }
        assert_eq!(
            total(
                &game.space_named(id).pieces,
                Faction::Government,
                Kind::Base
            ),
            0
        );
        assert_eq!(
            total(
                &game.space_named(id).pieces,
                Faction::Government,
                Kind::Troops
            ),
            1
        );
        assert_eq!(game.resources[FACTION.index()], 5);
        assert_eq!(game.space_named(id).terror, 0);
        assert!(game.apply(FINISH).is_err());
        game.apply("directorio:terror:camaguey-province").unwrap();
        assert!(game.apply("directorio:assassinate").is_err());
        game.apply(FINISH).unwrap();
        assert_eq!(game.resources[FACTION.index()], 4);
        assert!(
            game.observe()
                .choices
                .iter()
                .any(|c| c.supported && c.action() == "event:shaded")
        );
    }

    pub(crate) fn prepare_cash_and_casinos(game: &mut Game) {
        let id = "camaguey-province";
        add(game, id, Faction::Government, Kind::Troops, State::Ordinary);
        add(game, id, Faction::M26, Kind::Guerrilla, State::Active);
        add(game, id, Faction::Syndicate, Kind::Casino, State::Open);
        add(game, id, Faction::Syndicate, Kind::Casino, State::Closed);
        cash::fixture::hold(
            game,
            id,
            (Faction::Government, Kind::Troops, State::Ordinary),
            2,
        );
    }

    fn cash_and_casinos() -> Game {
        let mut game = Game::opening();
        prepare_cash_and_casinos(&mut game);
        for action in [
            "pass",
            OPEN,
            "directorio:terror:camaguey-province",
            "directorio:assassinate",
            "directorio:assassinate:space:camaguey-province",
        ] {
            game.apply(action).unwrap();
        }
        game
    }

    #[test]
    fn paid_terror_activates_and_shifts_when_the_marker_supply_is_full() {
        let mut game = Game::opening();
        let id = "havana";
        game.spaces
            .iter_mut()
            .find(|space| space.id == id)
            .unwrap()
            .terror = MARKER_SUPPLY;
        for action in ["pass", OPEN, "directorio:terror:havana"] {
            game.apply(action).unwrap();
        }
        let space = game.space_named(id);
        assert_eq!(space.terror, MARKER_SUPPLY);
        assert_eq!(space.support, 1);
        assert_eq!(underground(space), 1);
        assert_eq!(game.resources[FACTION.index()], 4);
    }

    #[test]
    fn assassination_counts_both_guerrilla_faces_and_requires_more_than_police() {
        let id = "camaguey-province";
        for active in [false, true] {
            let mut game = Game::opening();
            add(
                &mut game,
                id,
                Faction::Government,
                Kind::Police,
                State::Ordinary,
            );
            if active {
                add(&mut game, id, FACTION, Kind::Guerrilla, State::Active);
            }
            game.apply("pass").unwrap();
            game.apply(OPEN).unwrap();
            let before = game.clone();
            if !active {
                assert!(game.apply(ASSASSINATE).is_err());
                assert_eq!(game, before);
                continue;
            }
            game.apply(ASSASSINATE).unwrap();
            let observation = game.observe();
            let directorio = crate::faction_seats::View::of(
                &observation,
                vec![],
                &[],
                FACTION,
                std::array::from_fn(|_| crate::faction_seats::Player::Nobody),
            );
            assert!(directorio.choices.iter().any(|choice| {
                choice.supported
                    && choice
                        .id
                        .ends_with(":directorio:assassinate:space:camaguey-province")
            }));
            game.apply("directorio:assassinate:space:camaguey-province")
                .unwrap();
            let target = game
                .observe()
                .choices
                .into_iter()
                .find(|choice| choice.action() == "directorio:assassinate:target:government:police")
                .unwrap();
            assert_eq!(target.label, "Remove Government Police");
            assert!(target.preview.is_some());
        }
    }

    #[test]
    fn after_terror_assassinate_closes_only_the_selected_open_casino() {
        let mut game = cash_and_casinos();
        let untouched = game.clone();
        assert!(
            game.apply("directorio:assassinate:target:syndicate:closed-casino")
                .is_err()
        );
        assert_eq!(game, untouched);
        game.apply("directorio:assassinate:target:syndicate:open-casino")
            .unwrap();
        let space = game.space_named("camaguey-province");
        assert_eq!(total(&space.pieces, Faction::Syndicate, Kind::Casino), 2);
        assert!(
            !space
                .pieces
                .iter()
                .any(|g| g.kind == Kind::Casino && g.state == State::Open)
        );
        assert_eq!(space.held_cash(), 2);
        game.apply("directorio:terror:havana").unwrap();
        game.apply(FINISH).unwrap();
        assert_eq!(game.resources[FACTION.index()], 3);
    }

    /// #756: Assassinate is named from its commit until Directorio's Terror finishes, and the
    /// record names it afterwards. The other Special Activities are held by `open_operation`
    /// in the integration tests; no known route from the opening commits this one.
    #[test]
    fn assassinate_is_named_from_its_commit_until_terror_finishes() {
        let mut game = cash_and_casinos();
        let named = |game: &Game| game.observe().special_activity;
        assert_eq!(named(&game), None);
        // Assassinate is open: Directorio executes, so nobody is next (#753).
        let open = game.observe();
        assert_eq!((open.executing, open.next), (Some(FACTION), None));
        for action in [
            "directorio:assassinate:target:syndicate:open-casino",
            "directorio:terror:havana",
        ] {
            game.apply(action).unwrap();
            assert_eq!(named(&game).as_deref(), Some("Assassinate"), "{action}");
        }
        game.apply(FINISH).unwrap();
        assert_eq!(named(&game), None);
        let recorded = game.sequence.actions().last().unwrap();
        assert_eq!(
            (recorded.faction, recorded.kind.special_activity()),
            (FACTION, Some(crate::SpecialActivity::Assassinate))
        );
    }

    #[test]
    fn cash_owner_can_transfer_or_remove_cash_for_directorio_to_commandeer() {
        for commandeer in [false, true] {
            let mut game = cash_and_casinos();
            game.apply("directorio:assassinate:target:government:troops:1")
                .unwrap();
            let offer = game.observe();
            assert_eq!(offer.owner, Faction::Government);
            let decoded: Game =
                serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
            assert_eq!(decoded.observe(), offer);
            assert!(
                offer
                    .choices
                    .iter()
                    .all(|choice| choice.owner == Faction::Government)
            );
            let transfer = offer
                .choices
                .iter()
                .find(|c| c.action() == "directorio:assassinate:cash:26july:active")
                .unwrap();
            assert!(game.submit(FACTION, offer.revision, &transfer.id).is_err());
            assert_eq!(game.observe(), offer);
            if commandeer {
                game.apply("directorio:assassinate:cash:remove").unwrap();
                assert_eq!(game.observe().owner, FACTION);
                let decoded: Game =
                    serde_json::from_value(serde_json::to_value(&game).unwrap()).unwrap();
                assert_eq!(decoded.observe(), game.observe());
                assert_eq!(game.space_named("camaguey-province").held_cash(), 2);
                game.apply("directorio:assassinate:commandeer:directorio:active")
                    .unwrap();
            } else {
                game.apply(transfer.action()).unwrap();
            }
            let space = game.space_named("camaguey-province");
            let expected = if commandeer { FACTION } else { Faction::M26 };
            assert_eq!(total(&space.pieces, Faction::Government, Kind::Troops), 0);
            assert_eq!(space.cash.len(), 1);
            assert_eq!(space.cash[0].faction, expected);
            assert_eq!(space.cash[0].cash, 2);
            assert_eq!(game.observe().owner, FACTION);
        }
    }
}
