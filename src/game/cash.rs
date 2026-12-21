//! Cash markers (R 1.4, 4.5.2): four in the game, each Available or held by one
//! individual Troop, Police or Guerrilla on the map, whose faction owns it. The holders
//! are recorded in each space's `cash`, so a save records them with the position.
use super::*;

impl Game {
    /// The Cash markers no piece holds.
    pub fn cash_available(&self) -> u8 {
        CASH_MARKERS - self.spaces.iter().map(Space::held_cash).sum::<u8>()
    }

    /// Why the recorded holders are not a position the rules allow, if they are not:
    /// more than four Cash, a holder holding none, a Base or Casino holding, or more
    /// holders of a group than it has pieces. `Game::submit` asserts it in debug builds.
    pub(crate) fn cash_violation(&self) -> Option<String> {
        let held: u16 = self
            .spaces
            .iter()
            .flat_map(|space| &space.cash)
            .map(|held| u16::from(held.cash))
            .sum();
        if held > u16::from(CASH_MARKERS) {
            return Some(format!("{held} Cash held, of {CASH_MARKERS}"));
        }
        for space in &self.spaces {
            for held in &space.cash {
                if held.cash == 0 {
                    return Some(format!("a holder in {} holds no Cash", space.id));
                }
                if !matches!(held.kind, Kind::Troops | Kind::Police | Kind::Guerrilla) {
                    return Some(format!("a {:?} holds Cash in {}", held.kind, space.id));
                }
                let holders = space
                    .cash
                    .iter()
                    .filter(|other| other.piece() == held.piece())
                    .count();
                let pieces = space
                    .pieces
                    .iter()
                    .filter(|group| held.of(group))
                    .map(|group| usize::from(group.count))
                    .sum::<usize>();
                if holders > pieces {
                    return Some(format!(
                        "{holders} {:?} {:?} {:?} holders in {} of {pieces} pieces",
                        held.faction, held.kind, held.state, space.id
                    ));
                }
            }
        }
        None
    }
}

impl Space {
    /// Puts `cash` markers under the piece `to` names: one of its group's existing
    /// holders, or a piece of the group holding none (R 4.5.2).
    pub(in crate::game) fn give_cash(&mut self, to: &CashPlacement, cash: u8) {
        let existing = to.holder.and_then(|n| {
            self.cash
                .iter_mut()
                .filter(|held| held.piece() == to.piece())
                .nth(usize::from(n) - 1)
        });
        match existing {
            Some(held) => held.cash += cash,
            None => self.cash.push(CashHolder {
                faction: to.faction,
                kind: to.kind,
                state: to.state,
                cash,
            }),
        }
    }
}

/// Rule fixtures: Cash put on the map directly, where a test needs a position without
/// playing to it.
#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    /// Gives a new holder in `space`, a piece of the group of this faction, kind and
    /// face, `cash` Available Cash markers.
    pub(crate) fn hold(game: &mut Game, space: &str, holder: (Faction, Kind, State), cash: u8) {
        let (faction, kind, state) = holder;
        let space = game.spaces.iter_mut().find(|s| s.id == space).unwrap();
        space.cash.push(CashHolder {
            faction,
            kind,
            state,
            cash,
        });
        assert_eq!(game.cash_violation(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::hold;
    use super::*;
    use crate::faction_seats::{Brief, View};

    const SYNDICATE_U: (Faction, Kind, State) =
        (Faction::Syndicate, Kind::Guerrilla, State::Underground);
    const TROOPS: (Faction, Kind, State) = (Faction::Government, Kind::Troops, State::Ordinary);

    /// The opening's Havana: 6 Troops, 4 Police and 2 Underground Directorio Guerrillas.
    fn havana(game: &Game) -> &Space {
        game.spaces.iter().find(|s| s.id == "havana").unwrap()
    }

    #[test]
    fn all_four_cash_start_available() {
        let game = Game::opening();
        assert_eq!(game.cash_available(), CASH_MARKERS);
        assert_eq!(game.observe().cash_available, 4);
        assert!(game.spaces.iter().all(|s| s.cash.is_empty()));
        assert_eq!(game.cash_violation(), None);
    }

    /// Two holders of one group stay two pieces: one with 2 Cash is not two with 1.
    #[test]
    fn holders_of_one_group_stay_apart_and_their_faction_owns_the_cash() {
        let mut one = Game::opening();
        hold(&mut one, "havana", TROOPS, 2);
        let mut two = Game::opening();
        hold(&mut two, "havana", TROOPS, 1);
        hold(&mut two, "havana", TROOPS, 1);
        assert_ne!(one, two);
        assert_eq!(one.cash_available(), 2);
        assert_eq!(two.cash_available(), 2);
        let held = HeldCash::on(&two.observe().spaces);
        assert_eq!(
            held.iter()
                .map(|h| (h.space.as_str(), h.owner, h.holder, h.cash))
                .collect::<Vec<_>>(),
            [
                ("havana", Faction::Government, 1, 1),
                ("havana", Faction::Government, 2, 1)
            ]
        );
    }

    #[test]
    fn violations_name_what_the_rules_refuse() {
        let base = Game::opening();
        let with = |holder: CashHolder| {
            let mut game = base.clone();
            game.spaces
                .iter_mut()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .push(holder);
            game.cash_violation()
        };
        let holder = |(faction, kind, state): (Faction, Kind, State), cash| CashHolder {
            faction,
            kind,
            state,
            cash,
        };
        assert_eq!(with(holder(TROOPS, 4)), None);
        assert!(with(holder(TROOPS, 5)).unwrap().contains("5 Cash held"));
        assert!(with(holder(TROOPS, 0)).unwrap().contains("holds no Cash"));
        // Havana has no Syndicate Guerrilla at the opening.
        assert!(
            with(holder(SYNDICATE_U, 1))
                .unwrap()
                .contains("of 0 pieces")
        );
        let casino = (Faction::Syndicate, Kind::Casino, State::Open);
        assert!(
            with(holder(casino, 1))
                .unwrap()
                .contains("Casino holds Cash")
        );
        // Two Underground Directorio Guerrillas can hold; a third holder cannot.
        let directorio = (Faction::Directorio, Kind::Guerrilla, State::Underground);
        let mut game = base.clone();
        hold(&mut game, "havana", directorio, 1);
        hold(&mut game, "havana", directorio, 1);
        game.spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .cash
            .push(holder(directorio, 1));
        assert!(game.cash_violation().unwrap().contains("3 Directorio"));
        assert_eq!(havana(&base).cash.len(), 0);
    }

    /// Every faction's view and brief name each held Cash, its owner and holder, and
    /// the Available count: a Government piece holding Cash is the Government's.
    #[test]
    fn every_faction_is_told_where_cash_is_and_whose_it_is() {
        let mut game = Game::opening();
        hold(&mut game, "havana", TROOPS, 1);
        let seen = game.observe();
        assert_eq!(seen.cash_available, 3);
        let expected = HeldCash {
            space: "havana".into(),
            owner: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            holder: 1,
            cash: 1,
        };
        for faction in Faction::ALL {
            let players = [crate::faction_seats::Player::Human; 4];
            let view =
                serde_json::to_value(View::of(&seen, vec![], &[], faction, players)).unwrap();
            assert_eq!(view["state"]["cash_available"], 3, "{faction:?}");
            assert_eq!(
                view["state"]["cash"],
                serde_json::to_value([&expected]).unwrap(),
                "{faction:?}"
            );
            let brief = serde_json::to_value(Brief::of(&seen, faction)).unwrap();
            assert_eq!(brief["cash"]["available"], 3, "{faction:?}");
            assert_eq!(
                brief["cash"]["held"],
                serde_json::to_value([&expected]).unwrap()
            );
            let rule = brief["cash"]["rule"].as_str().unwrap();
            assert!(rule.contains("(R 1.4, 4.5.2)"));
            // The pinned R 4.5.2: the owner transfers removed Cash or removes it.
            assert!(rule.contains(
                "transfer the Cash to another Guerrilla or cube in the same space, of any faction, or remove it (R 4.5.2)."
            ));
        }
    }

    /// The position a save records carries the holders, so exact replay compares them.
    #[test]
    fn the_saved_position_carries_its_holders() {
        let mut game = Game::opening();
        hold(&mut game, "havana", TROOPS, 1);
        hold(&mut game, "havana", TROOPS, 2);
        let text = serde_json::to_string(&game).unwrap();
        let back: Game = serde_json::from_str(&text).unwrap();
        assert_eq!(back, game);
        assert_eq!(back.cash_available(), 1);
        // A position whose space omits its holders is not this format's.
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut stripped = value.clone();
        for space in stripped["spaces"].as_array_mut().unwrap() {
            space.as_object_mut().unwrap().remove("cash");
        }
        assert!(serde_json::from_value::<Game>(stripped).is_err());
    }
}
