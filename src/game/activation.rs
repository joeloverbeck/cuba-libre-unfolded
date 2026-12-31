//! Government's Activation of Underground Guerrillas in a space, as Garrison and Sweep do it
//! (R 3.2.2, 3.2.3): how many of each faction's turn (R 3.1, 1.4.1), and which of them where some
//! hold Cash (R 4.5.2).
use super::{
    counts::ordered_target_plans,
    garrison::{faction_key, format_target_spec, guerrillas_by_faction, target_plan_label},
    *,
};

/// Before the holders that an Activation turns, `<faction>:<k>` each, where Government could turn
/// others of their faction instead.
const HOLDERS: &str = ":holders:";

/// One Activation that Government may choose in a space.
pub(super) struct Activation {
    /// How many Guerrillas of each faction turn.
    pub allocation: Vec<(Faction, u8)>,
    /// What follows the space in its action.
    pub spec: String,
    /// "Activate 1 26July · holding 2 Cash".
    pub label: String,
    /// Which Guerrillas turn.
    picks: Vec<Pick>,
}

impl Activation {
    /// Every Activation of `capacity` Guerrillas in `space`.
    pub fn all(space: &Space, capacity: u8) -> Vec<Self> {
        let underground = guerrillas_by_faction(space, State::Underground);
        let allocations = ordered_target_plans(&underground, capacity).into_iter();
        allocations.flat_map(|n| Self::ways(space, n)).collect()
    }

    /// The Activation that `spec` names in `space`, where it turns any.
    pub fn named(space: &Space, capacity: u8, spec: &str) -> Option<Self> {
        let mut all = Self::all(space, capacity).into_iter();
        all.find(|activation| activation.spec == spec)
    }

    /// Every pick of the Guerrillas of one `allocation` that leaves another position.
    fn ways(space: &Space, allocation: Vec<(Faction, u8)>) -> Vec<Self> {
        let picks = |&(faction, count): &(Faction, u8)| {
            Pick::ways(space, (faction, Kind::Guerrilla, State::Underground), count)
        };
        let picks: Vec<Vec<Pick>> = allocation.iter().map(picks).collect();
        let mut ways = vec![vec![]];
        for faction in &picks {
            let with = |way: &Vec<Pick>| {
                let more = faction
                    .iter()
                    .map(|pick| [&way[..], &[pick.clone()]].concat());
                more.collect::<Vec<_>>()
            };
            ways = ways.iter().flat_map(with).collect();
        }
        let named = |way: Vec<Pick>| {
            // Only a faction with more than one pick has something to tell.
            let told = way.iter().zip(&picks).filter(|(_, picks)| picks.len() > 1);
            let told: Vec<&Pick> = told.map(|(pick, _)| pick).collect();
            let holders = told.iter().flat_map(|pick| {
                let faction = faction_key(pick.piece.0);
                pick.holders.iter().map(move |k| format!("{faction}:{k}"))
            });
            let holders = holders.collect::<Vec<_>>().join(",");
            let mut spec = format_target_spec(&allocation);
            if !holders.is_empty() {
                spec += &format!("{HOLDERS}{holders}");
            }
            let words = told.iter().map(|pick| match allocation.len() {
                1 => pick.words(space),
                _ => format!("{} {}", pick.piece.0.name(), pick.words(space)),
            });
            let label = [target_plan_label("Activate", &allocation)];
            Self {
                spec,
                label: label
                    .into_iter()
                    .chain(words)
                    .collect::<Vec<_>>()
                    .join(" · "),
                allocation: allocation.clone(),
                picks: way,
            }
        };
        ways.into_iter().map(named).collect()
    }

    /// Turns its Guerrillas in `space` Active, each with its Cash.
    pub fn apply(&self, space: &mut Space) -> Result<(), String> {
        // The picks are of different factions, so none renumbers another's holders.
        for pick in &self.picks {
            space.turn(pick, State::Active)?;
        }
        Ok(())
    }
}
