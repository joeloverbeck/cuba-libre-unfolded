//! Cash markers (R 1.4, 4.5.2): four in the game, each Available or held by one
//! individual Troop, Police or Guerrilla on the map, whose faction owns it. The holders
//! are recorded in each space's `cash`, so a save records them with the position.
use super::{results::pieces, *};

pub(super) const LEFT_BEHIND: &str = "A piece that this would move, turn or remove holds Cash, and this build does not play that with this action yet (R 4.5.2).";
/// The space tag's one-line reason row where Cash blocks what would act there.
pub(super) const CASH_BLOCKS: &str = "Cash blocks it; not built yet";
const MARCH_STRANDED: &str = "This would leave March without a move: the last Guerrilla holds Cash that no other piece there could take, and this build does not March with Cash yet (R 3.3.2, 4.5.2).";

impl Game {
    /// Refuses each choice that Cash blocks, with the reason, before anyone can take it
    /// (#785, story 54). Not every action carries, hands over or seizes Cash yet; one that
    /// would leave a marker behind, or that is refused once taken, is found by taking it on a
    /// copy. A choice that rolls is left alone, since a roll is never tried on a copy: Attack
    /// keeps Cash with its Guerrillas, and Kidnap refuses for itself.
    /// Turning the card is left alone too: it moves no piece, and it reads a face-down card.
    ///
    /// A row that its own offer refuses for Cash says so with `Gist::CashBlocks`. Where a Cash
    /// transfer offered now would open a choice that Cash blocks, that is its remedy.
    pub(in crate::game) fn refuse_what_cash_blocks(&self, choices: &mut [Choice]) {
        if self.spaces.iter().all(|space| space.cash.is_empty()) {
            return;
        }
        let transfers: Vec<(Faction, String)> = choices
            .iter()
            .filter(|choice| choice.supported && cash_transfer::is_transfer(choice.action()))
            .map(|choice| (choice.owner, choice.action().to_owned()))
            .collect();
        let untried = [ADVANCE_CARD, "attack:roll", "kidnap:roll"];
        let tried = |choice: &Choice| choice.supported && !untried.contains(&choice.action());
        for choice in choices {
            let offered = tried(choice);
            if offered {
                let Some(reason) = self.blocked_by_cash(choice.action()) else {
                    continue;
                };
                choice.supported = false;
                choice.explain(choice.rule, Said::words(reason).gist(Gist::CashBlocks));
            } else if choice.supported || choice.part(Gist::CashBlocks).is_none() {
                continue;
            }
            // Where the row already names a way out, such as a Resource transfer, that stands.
            if choice.remedies.is_empty() {
                choice.refusal = Some(Refusal::NotBuilt);
            }
            let opens = |(_, transfer): &&(Faction, String)| {
                let mut after = self.clone();
                after.apply_decision(transfer, self.revision + 1).is_ok()
                    && (offered || after.decides(choice.action()))
                    // The roll's own offer checks the chosen target. Never roll to test a remedy.
                    && (untried.contains(&choice.action())
                        || after.blocked_by_cash(choice.action()).is_none())
            };
            if let Some((owner, _)) = transfers.iter().find(opens) {
                let mut remedy = format!("{} transfers its Cash there", owner.name());
                if choice.opens_kidnap() || choice.action() == terror::KIDNAP_ROLL {
                    remedy.push_str(" to another faction");
                }
                *choice = choice.clone().after_step(remedy);
            }
        }
    }

    /// Whether the open decision offers `action`.
    fn decides(&self, action: &str) -> bool {
        let choices = self.decision_choices();
        (choices.iter()).any(|choice| choice.supported && choice.action() == action)
    }

    /// This position without the Cash whose holders `picked` picks, or `None` where it has none.
    /// What it allows and this position does not, only that Cash keeps shut.
    pub(super) fn without_cash(&self, picked: impl Fn(&CashHolder) -> bool) -> Option<Self> {
        let held = self
            .spaces
            .iter()
            .flat_map(|space| &space.cash)
            .any(&picked);
        held.then(|| {
            let mut without = self.clone();
            for space in &mut without.spaces {
                space.cash.retain(|held| !picked(held));
            }
            without
        })
    }

    /// Whether Cash alone keeps the choices at one space, `here`, from acting there.
    pub(super) fn cash_blocks(here: &[&Choice]) -> bool {
        let acts = |choice: &&&Choice| choice.site.as_ref().is_some_and(|site| site.effect);
        let held = |choice: &&Choice| choice.part(Gist::CashBlocks).is_some();
        here.iter().any(held) && !here.iter().filter(acts).any(|choice| choice.supported)
    }

    /// Why `action`, which must not roll, cannot be carried out with the Cash as it lies.
    fn blocked_by_cash(&self, action: &str) -> Option<String> {
        let mut after = self.clone();
        let taken = after.apply_decision(action, self.revision + 1);
        debug_assert_eq!(after.random, self.random, "{action} rolls");
        match taken {
            // An Attack asks nobody where the Cash of a piece it removes goes (R 3.3.3).
            Err(reason) if reason == construct::CHOOSE_DESTINATION => Some(LEFT_BEHIND.into()),
            Err(reason) => Some(reason),
            Ok(()) if after.cash_violation().is_some() => Some(LEFT_BEHIND.into()),
            Ok(()) if after.march_stranded() && !self.march_stranded() => {
                Some(MARCH_STRANDED.into())
            }
            Ok(()) => after.the_twelve_stranded().map(str::to_owned),
        }
    }

    /// The Cash markers no piece holds.
    pub fn cash_available(&self) -> u8 {
        CASH_MARKERS - self.spaces.iter().map(Space::held_cash).sum::<u8>()
    }

    /// The first of [`cash_breaches`] in this position. `Game::submit` asserts in debug
    /// builds that there is none.
    pub(crate) fn cash_violation(&self) -> Option<String> {
        cash_breaches(&self.spaces).into_iter().next()
    }
}

/// Why the recorded holders are not a position the rules allow, each as a sentence: more
/// than four Cash, a holder holding none, a Base or Casino holding, or more holders of a
/// group than it has pieces (R 4.5.2).
pub(in crate::game) fn cash_breaches(spaces: &[Space]) -> Vec<String> {
    let mut breaches = vec![];
    let markers = spaces.iter().flat_map(|space| &space.cash);
    let markers: u32 = markers.map(|held| u32::from(held.cash)).sum();
    if markers > u32::from(CASH_MARKERS) {
        breaches.push(format!(
            "{markers} Cash markers are on the map, and the game has {CASH_MARKERS} (R 4.5.2)."
        ));
    }
    for space in spaces {
        let name = &space.name;
        if space.cash.iter().any(|held| held.cash == 0) {
            breaches.push(format!("{name} lists a holder with no Cash (R 4.5.2)."));
        }
        for (i, held) in space.cash.iter().enumerate() {
            let alike = |other: &&CashHolder| other.piece() == held.piece();
            if space.cash[..i].iter().any(|other| alike(&other)) {
                continue;
            }
            let holders = space.cash.iter().filter(alike).count();
            let words = pieces(
                held.faction,
                held.kind,
                held.state,
                u8::try_from(holders).unwrap_or(u8::MAX),
            );
            if matches!(held.kind, Kind::Base | Kind::Casino) {
                breaches.push(format!(
                    "{name} has Cash with {words}, and only a Guerrilla or cube holds Cash (R 4.5.2)."
                ));
                continue;
            }
            let group = space.pieces.iter().filter(|group| held.of(group));
            let there = group.map(|group| usize::from(group.count)).sum::<usize>();
            if holders > there {
                let there = match there {
                    0 => "none is".to_owned(),
                    1 => "1 is".to_owned(),
                    n => format!("{n} are"),
                };
                breaches.push(format!(
                    "{name} has Cash with {words}, and {there} there (R 4.5.2)."
                ));
            }
        }
    }
    breaches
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
        assert!(with(holder(TROOPS, 5)).unwrap().contains("5 Cash markers"));
        assert!(with(holder(TROOPS, 0)).unwrap().contains("no Cash"));
        // Havana has no Syndicate Guerrilla at the opening.
        assert!(
            with(holder(SYNDICATE_U, 1))
                .unwrap()
                .contains("none is there")
        );
        let casino = (Faction::Syndicate, Kind::Casino, State::Open);
        assert!(
            with(holder(casino, 1))
                .unwrap()
                .contains("1 open Syndicate Casino, and only a Guerrilla or cube holds Cash")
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
        assert!(
            game.cash_violation()
                .unwrap()
                .contains("3 Underground Directorio Guerrillas")
        );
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
