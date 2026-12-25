//! Launder after closing a supported paid Operation (R 2.3.6, 4.5.2).
use super::{CASH_MARKERS, Choice, Faction, Game, Refusal, Said, results};

/// The rules a Launder inspection falls under: Launder after an Operation without a
/// Special Activity (2.3.6), with a Cash marker (4.5.2).
const LAUNDER_RULE: &str = "R 2.3.6, 4.5.2";

pub(super) struct LaunderActions {
    pub(super) decline: &'static str,
    pub(super) own: &'static str,
    pub(super) other: &'static str,
}

impl Game {
    /// At Finish, the supported route supplies whether it actually paid Resources.
    pub(super) fn launder_opportunity(&self, paid: bool) -> bool {
        paid && self.cash_available() < CASH_MARKERS
    }

    /// Cash markers currently owned by `faction` on the map, and the distinct space
    /// names where those markers sit (in map order).
    fn cash_holdings_of(&self, faction: Faction) -> (u8, Vec<&str>) {
        let mut count = 0u8;
        let mut spaces = Vec::new();
        for space in &self.spaces {
            let here: u8 = space
                .cash
                .iter()
                .filter(|held| held.faction == faction)
                .map(|held| held.cash)
                .sum();
            if here > 0 {
                count += here;
                spaces.push(space.name.as_str());
            }
        }
        (count, spaces)
    }

    /// Offers the committed decline under `decline_rule`, the applicable Launder
    /// inspections, and Cash transfer inspection.
    pub(super) fn launder_choices(
        &self,
        faction: Faction,
        operation: &str,
        actions: LaunderActions,
        decline_rule: &'static str,
        decline_explanation: String,
    ) -> Vec<Choice> {
        let name = faction.name();
        let mut choices = vec![self.offer(
            actions.decline,
            "Finish without laundering",
            true,
            decline_rule,
            decline_explanation,
        )];
        let (own_count, own_spaces) = self.cash_holdings_of(faction);
        if own_count > 0 {
            let places = own_spaces.join(", ");
            choices.push(self.offer(
                actions.own,
                format!("Launder · {name} Cash"),
                false,
                LAUNDER_RULE,
                Said::colon(format!(
                    "{name} holds {own_count} Cash in {places} and paid Resources for {operation} without a Special Activity, so it may remove 1 of its own Cash markers to immediately execute 1 additional, free Limited Operation of any type except Construct (R 3.3.5; at most 1 Cash marker per card). Taking Launder is not executable in this build."
                )),
            )
            .refused_as(Refusal::NotBuilt));
        }
        let others: Vec<(Faction, u8, Vec<&str>)> = Faction::ALL
            .into_iter()
            .filter(|&f| f != faction)
            .filter_map(|f| {
                let (count, spaces) = self.cash_holdings_of(f);
                (count > 0).then_some((f, count, spaces))
            })
            .collect();
        if !others.is_empty() {
            let label = match others.as_slice() {
                [(faction, ..)] => format!("Launder · {} Cash", faction.name()),
                _ => "Launder · other factions' Cash".into(),
            };
            let holdings: Vec<String> = others
                .iter()
                .map(|(faction, count, spaces)| {
                    format!(
                        "{} holds {count} Cash in {}",
                        faction.name(),
                        spaces.join(", ")
                    )
                })
                .collect();
            let summary = results::either_and(&holdings);
            choices.push(self.offer(
                actions.other,
                label,
                false,
                LAUNDER_RULE,
                Said::colon(format!(
                    "{summary}. Another faction may remove 1 of its own Cash markers to enable {name} to immediately execute 1 additional, free Limited Operation of any type except Construct (R 3.3.5; at most 1 Cash marker per card). Authorizing another faction's Cash and taking Launder are not executable in this build."
                )),
            )
            .refused_as(Refusal::NotBuilt));
        }
        choices.extend(self.voluntary_cash_transfer_choice());
        choices
    }
}
