//! Voluntary management of Syndicate pieces during Construct, its Rally, March, Terror and
//! card 17's Event (R 1.4.1, 1.4.5).

use super::*;

const CLOSE: &str = "close-casino:";
const RETURN: &str = "remove:";

impl Game {
    pub(in crate::game) fn syndicate_manage_choice(&self) -> Choice {
        self.offer(
            "remove",
            "Manage own pieces",
            true,
            "R 1.4.1, 1.4.5",
            Said::words("Choose a Syndicate group on the map. Close open Casinos in place or return pieces to Available Forces.").cites(),
        )
    }

    /// Syndicate piece management options: closing open Casinos in place (R 1.4.5)
    /// and returning any Syndicate piece (including Casinos and Cash holders, R 1.4.1, 4.5.2).
    pub(in crate::game) fn syndicate_management_choices(
        &self,
        refusal_for: impl Fn(&str) -> Option<Said>,
    ) -> Vec<Choice> {
        let mut choices = vec![];
        for space in &self.spaces {
            for piece in space.pieces.iter().filter(|p| p.faction == SYNDICATE) {
                let group = removal_group(piece.kind, piece.state);
                for n in 1..=piece.count {
                    let name = match (piece.kind, n) {
                        (Kind::Casino, 1) => "Casino",
                        (Kind::Casino, _) => "Casinos",
                        (Kind::Guerrilla, 1) => "Guerrilla",
                        (Kind::Guerrilla, _) => "Guerrillas",
                        _ => unreachable!("Syndicate pieces are Casinos or Guerrillas"),
                    };
                    let selection = format!("{}:{group}:{n}", space.id);
                    let can_close_in_place =
                        piece.kind == Kind::Casino && piece.state == State::Open;
                    let actions = [
                        (
                            CLOSE,
                            format!("Close {n} {name} in place"),
                            "R 1.4.1, 1.4.5",
                        ),
                        (RETURN, format!("Return {n} {name} to Available"), "R 1.4.1"),
                    ];
                    for (prefix, label, rule) in
                        actions.into_iter().skip(usize::from(!can_close_in_place))
                    {
                        // A return names which pieces go, and where a returned
                        // holder's Cash goes (R 4.5.2).
                        if prefix == RETURN {
                            choices.extend(self.return_choices(
                                space,
                                piece,
                                n,
                                &label,
                                rule,
                                |action| refusal_for(action),
                            ));
                            continue;
                        }
                        let action = format!("{prefix}{selection}");
                        let refusal = refusal_for(&action);
                        choices.push(self.offer(
                            &action,
                            &label,
                            refusal.is_none(),
                            rule,
                            refusal.unwrap_or_else(|| {
                                Said::words(format!("{} · {label}.", space.name)).cites()
                            }),
                        ));
                    }
                }
            }
        }
        choices
    }

    pub(in crate::game) fn construct_management_choices(&self) -> Vec<Choice> {
        let mut choices =
            self.syndicate_management_choices(|action| self.management_refusal(action));
        choices.push(self.offer(
            "done-removal",
            "Done",
            true,
            "R 1.4.1, 1.4.5",
            "Return to Construct. Any Casino changes already made stay in effect.",
        ));
        choices
    }

    pub(super) fn management_refusal(&self, action: &str) -> Option<Said> {
        let activity = self.activity_owing_space();
        if !self.construct_payment_owed() && activity.is_none() {
            return None;
        }
        let mut after = self.clone();
        after.move_managed_piece(action).ok()?;
        if after.can_afford_construct_payment(after.construct_balance()) {
            return None;
        }

        // What is needed, then when the refusal lifts.
        let (need, until) = if self.can_afford_construct_payment(self.construct_balance()) {
            (
                "Choose Done and pay for a legal space first.",
                "Then this action is available.",
            )
        } else {
            (
                "Syndicate needs an affordable legal space.",
                "Fund and pay for Construct first to allow this action.",
            )
        };
        let reason = if let Some(activity) = activity {
            Said::words(syndicate_activity::owed_policy(
                activity,
                Operation::Construct,
            ))
        } else {
            Said::words(format!(
                "Unpaid {} must retain an affordable legal space ({}).",
                if self.operations.limited() {
                    "Limited Construct"
                } else {
                    "Construct"
                },
                self.construct_policy()
            ))
        };
        Some(reason.then(need).then(until).gist(Gist::Until))
    }

    /// Why Syndicate cannot move `action`'s pieces during its paid Rally: before the
    /// first payment, the change must leave a space Rally can pay for (local policy,
    /// #556). `None` outside that Rally.
    pub(in crate::game) fn rally_management_refusal(&self, action: &str) -> Option<Said> {
        let rally = self.operations.rally()?;
        if rally.faction != SYNDICATE || !self.rally_payment_owed() {
            return None;
        }
        let mut after = self.clone();
        after.move_managed_piece(action).ok()?;
        if after.rally_space_payable(after.operations.rally()?) {
            return None;
        }
        let reason = if let Some(activity) = self.activity_owing_space() {
            Said::words(syndicate_activity::owed_policy(activity, Operation::Rally))
        } else {
            Said::words(format!(
                "Unpaid {} must keep a space it can pay for ({}).",
                if self.operations.limited() {
                    "Limited Rally"
                } else {
                    "Rally"
                },
                self.rally_policy()
            ))
        };
        Some(
            reason
                .then("Choose Done and pay for a space first.")
                .then("Then this action is available.")
                .gist(Gist::Until),
        )
    }

    /// Why Syndicate cannot move `action`'s pieces during its March: before the first move,
    /// the change must leave an affordable March move (local policy). `None` outside that March.
    pub(in crate::game) fn march_management_refusal(&self, action: &str) -> Option<Said> {
        let march = self.operations.march()?;
        if march.faction() != SYNDICATE || march.has_moved() || march.has_paid_ahead() {
            return None;
        }
        let mut after = self.clone();
        after.move_managed_piece(action).ok()?;
        if after
            .march_minimum_cost(SYNDICATE, None)
            .is_some_and(|cost| cost <= after.resources[SYNDICATE.index()])
        {
            return None;
        }
        let reason = if let Some(activity) = self.activity_owing_space() {
            Said::words(syndicate_activity::owed_policy(activity, Operation::March))
        } else {
            Said::words(
                "Keep a Guerrilla that can make an affordable March move after managing pieces (local policy).",
            )
        };
        Some(
            reason
                .then("Choose Done and move a group first.")
                .then("Then this action is available.")
                .gist(Gist::Until),
        )
    }

    /// Why Syndicate cannot move `action`'s pieces during its Terror: before the first Terror
    /// space resolves, the change must leave an affordable Terror space (local policy).
    /// `None` outside that Terror.
    pub(in crate::game) fn terror_management_refusal(&self, action: &str) -> Option<Said> {
        let terror = self.operations.terror()?;
        if terror.faction() != SYNDICATE || !terror.resolved().is_empty() {
            return None;
        }
        let mut after = self.clone();
        after.move_managed_piece(action).ok()?;
        if after
            .terror_minimum(SYNDICATE, None)
            .is_some_and(|cost| cost <= after.resources[SYNDICATE.index()])
        {
            return None;
        }
        let reason = if let Some(activity) = self.activity_owing_space() {
            Said::words(syndicate_activity::owed_policy(activity, Operation::Terror))
        } else {
            Said::words(format!(
                "Terror needs a space before it can finish, so keep an Underground Syndicate Guerrilla in an affordable space until Terror resolves one ({ORDINARY_POLICY})."
            ))
        };
        Some(
            reason
                .then("Choose Done and resolve Terror in a space first.")
                .then("Then this action is available.")
                .gist(Gist::Until),
        )
    }

    pub(in crate::game) fn apply_construct_management(
        &mut self,
        action: &str,
    ) -> Result<(), String> {
        if action == "done-removal" {
            self.removal = None;
            return Ok(());
        }
        self.move_managed_piece(action)?;
        self.operations.mark_side_effect();
        Ok(())
    }

    pub(in crate::game) fn move_managed_piece(&mut self, action: &str) -> Result<(), &'static str> {
        if let Some(selection) = action.strip_prefix(RETURN) {
            return self.return_pieces_with_cash(SYNDICATE, selection);
        }
        let (space, group, count) = action
            .strip_prefix(CLOSE)
            .and_then(piece_selection)
            .ok_or("Unknown Casino action.")?;
        if group != "open-casino" {
            return Err("Choose open Casinos to close.");
        }
        let target = self
            .spaces
            .iter_mut()
            .find(|s| s.id == space)
            .ok_or("Unknown Casino space.")?;
        target.close_casinos(count).map_err(|error| match error {
            CasinoFlipError::MissingSource => "No open Casinos here.",
            CasinoFlipError::InvalidQuantity => "Unknown Casino quantity.",
        })
    }

    pub(in crate::game) fn syndicate_event_management_preview(
        &self,
        after: &Self,
        action: &str,
    ) -> Option<ManagementPreview> {
        action
            .strip_prefix(CLOSE)
            .or_else(|| cash::plain_return(action).strip_prefix(RETURN))
            .and_then(piece_selection)?;
        Some(ManagementPreview {
            casinos_available: [self.casino_inventory(), after.casino_inventory()],
            construct_options: vec![],
        })
    }

    pub(in crate::game) fn management_preview(
        &self,
        after: &Self,
        action: &str,
    ) -> Option<ManagementPreview> {
        let (id, _, _) = action
            .strip_prefix(CLOSE)
            .or_else(|| cash::plain_return(action).strip_prefix(RETURN))
            .and_then(piece_selection)?;
        let was_legal = |game: &Self, here: &Space| {
            ConstructPlan::ALL
                .into_iter()
                .filter(|plan| {
                    game.construct_payment_requirement(here, *plan, game.construct_balance())
                        .is_ok()
                })
                .collect::<Vec<_>>()
        };
        let mut opened = vec![];
        let mut withheld = vec![];
        for (before, now) in self.spaces.iter().zip(&after.spaces) {
            let plans_before = was_legal(self, before);
            let plans_after = was_legal(after, now);
            for plan in ConstructPlan::ALL {
                if plans_before.contains(&plan) != plans_after.contains(&plan) {
                    let list = if plans_after.contains(&plan) {
                        &mut opened
                    } else {
                        &mut withheld
                    };
                    list.push(format!("{} in {}", plan.label(), now.name));
                }
            }
        }
        let mut construct_options = vec![];
        if !withheld.is_empty() {
            construct_options.push(format!("After Done, unavailable: {}.", withheld.join(", ")));
        }
        if !opened.is_empty() {
            construct_options.push(format!("After Done, available: {}.", opened.join(", ")));
        }
        if self.construct_paid().iter().any(|paid| paid.space == id) {
            let name = &self.spaces.iter().find(|s| s.id == id).unwrap().name;
            construct_options.push(format!("{name} stays a paid space."));
        }
        Some(ManagementPreview {
            casinos_available: [self.casino_inventory(), after.casino_inventory()],
            construct_options,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_affordable_space_blocks_management_until_paid() {
        last_affordable_space_blocks_management(&[
            "government:assault",
            "assault:havana:syndicate",
            assault::FINISH,
            "syndicate:limited-operation",
        ]);
    }

    /// An ordinary Construct's first paid space is kept the same way (local policy,
    /// #563): executing no space is no Operation.
    #[test]
    fn the_last_affordable_space_blocks_ordinary_management_until_paid() {
        last_affordable_space_blocks_management(&["government:pass", "syndicate:construct"]);
    }

    /// Card 18 opened after `opening`'s route, then Syndicate's Construct by `route`.
    fn last_affordable_space_blocks_management(route: &[&str]) {
        let mut game = Game::opening_with_seed(2);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "transfer",
            "give:0:4",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
        ]
        .iter()
        .chain(route)
        {
            game.apply(action).unwrap();
        }

        // Move Government's on-map pieces into Havana. Keep Havana and La Habana
        // full with two open Casinos each. Pinar's sole open Casino controls the
        // only remaining legal space.
        let mut government = vec![];
        for space in &mut game.spaces {
            space.pieces.retain(|group| {
                if group.faction == Faction::Government {
                    government.push(group.clone());
                    false
                } else {
                    true
                }
            });
        }
        let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for kind in [Kind::Troops, Kind::Police] {
            let count = total(&government, Faction::Government, kind);
            havana.pieces.push(Group {
                faction: Faction::Government,
                kind,
                state: State::Ordinary,
                count,
            });
        }
        for id in ["havana", "la-habana"] {
            let space = game.spaces.iter_mut().find(|space| space.id == id).unwrap();
            let casino = space
                .pieces
                .iter_mut()
                .find(|piece| piece.kind == Kind::Casino)
                .unwrap();
            casino.state = State::Open;
            casino.count = 2;
        }
        game.available
            .iter_mut()
            .find(|p| p.kind == Kind::Casino)
            .unwrap()
            .count -= 2;
        let legal: Vec<_> = game
            .choices()
            .into_iter()
            .filter(|c| c.supported && c.space().is_some())
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(legal, ["construct:pinar-del-rio:place"]);

        game.apply("remove").unwrap();
        let before = game.clone();
        for action in [
            "close-casino:pinar-del-rio:open-casino:1",
            "remove:pinar-del-rio:open-casino:1",
        ] {
            let id = format!("{}:{action}", game.revision);
            let error = game.submit(SYNDICATE, game.revision, &id).unwrap_err();
            assert!(
                error.contains("Choose Done and pay for a legal space first"),
                "{error}"
            );
            assert_eq!(game, before);
        }
        game.apply("done-removal").unwrap();
        game.apply("construct:pinar-del-rio:place").unwrap();
        game.apply("remove").unwrap();
        game.apply("close-casino:pinar-del-rio:open-casino:1")
            .unwrap();
        let place = game
            .spaces
            .iter()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap();
        assert_eq!(place.casino_count(State::Closed), 2);
        assert_eq!(place.control(), None);
        let available = game.casino_inventory();

        for count in [0, 1, 2, 3] {
            let mut branch = game.clone();
            let result = branch.apply(&format!("remove:pinar-del-rio:closed-casino:{count}"));
            if matches!(count, 0 | 3) {
                assert!(result.is_err());
                assert_eq!(branch, game);
                continue;
            }
            result.unwrap();
            let place = branch
                .spaces
                .iter()
                .find(|s| s.id == "pinar-del-rio")
                .unwrap();
            assert_eq!(place.casino_count(State::Closed), 2 - count);
            assert_eq!(branch.casino_inventory(), available + count);
            branch.apply("done-removal").unwrap();
            assert_eq!(branch.construct_paid()[0].space, "pinar-del-rio");
            assert!(branch.apply("construct:pinar-del-rio:place").is_err());
            branch.apply("end-construct").unwrap();
        }
    }
}
