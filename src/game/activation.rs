//! Government's Activation of Underground Guerrillas in a space, as Garrison and Sweep do it
//! (R 3.2.2, 3.2.3): how many of each faction's turn (R 3.1, 1.4.1), and which of them where some
//! hold Cash (R 4.5.2).
use super::{
    counts::ordered_target_plans,
    garrison::{faction_key, format_target_spec, guerrillas_by_faction, target_plan_label},
    rally::guerrilla,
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
    /// "Activate 1 26July".
    pub label: String,
    /// What tells the Guerrillas that it turns from others that it could: "holding 2 Cash".
    pub pick: Option<String>,
    /// Which Guerrillas turn.
    picks: Vec<Pick>,
}

impl Activation {
    /// Every Activation of `capacity` Guerrillas in `space`.
    pub fn all(space: &Space, capacity: u8) -> Vec<Self> {
        let hidden = guerrillas_by_faction(space, State::Underground);
        let allocations = ordered_target_plans(&hidden, capacity).into_iter();
        allocations.flat_map(|n| Self::ways(space, n)).collect()
    }

    /// Every pick of the Guerrillas of one `allocation` that leaves another position.
    fn ways(space: &Space, allocation: Vec<(Faction, u8)>) -> Vec<Self> {
        let hidden = |faction| guerrilla(faction, State::Underground);
        // Government takes all it can of one faction before another's (R 3.1), so it leaves some
        // of one faction at most.
        let mut some = allocation.iter().copied();
        let some = some.find(|&(faction, count)| count < space.count(hidden(faction)));
        let whole = allocation.iter().map(|&(faction, _)| faction);
        let whole = whole.filter(|&faction| some.is_none_or(|(split, _)| split != faction));
        let whole: Vec<Pick> = whole.map(|f| Pick::all(space, hidden(f))).collect();
        let Some((faction, count)) = some else {
            return vec![Self {
                spec: format_target_spec(&allocation),
                label: target_plan_label("Activate", &allocation),
                pick: None,
                picks: whole,
                allocation,
            }];
        };
        let ways = Pick::ways(space, hidden(faction), count);
        let several = ways.len() > 1;
        let named = |pick: Pick| {
            let holders = pick.holders.iter();
            let holders = holders.map(|k| format!("{}:{k}", faction_key(faction)));
            let holders = holders.collect::<Vec<_>>().join(",");
            let mut spec = format_target_spec(&allocation);
            if several && !holders.is_empty() {
                spec += &format!("{HOLDERS}{holders}");
            }
            let words = several.then(|| match allocation.len() {
                1 => pick.words(space),
                _ => format!("{} {}", faction.name(), pick.words(space)),
            });
            Self {
                spec,
                label: target_plan_label("Activate", &allocation),
                pick: words,
                picks: [&whole[..], &[pick]].concat(),
                allocation: allocation.clone(),
            }
        };
        ways.into_iter().map(named).collect()
    }
}

impl Game {
    /// Turns the Guerrillas in the space `id` that `spec` names Active, each with its Cash, and
    /// says how many of each faction those are. Government may Activate as many as `capacity`
    /// there, or with "none" no one.
    pub(super) fn activate(
        &mut self,
        id: &str,
        capacity: u8,
        spec: &str,
    ) -> Result<Vec<(Faction, u8)>, String> {
        if spec == "none" {
            return Ok(vec![]);
        }
        let mut spaces = self.spaces.iter_mut();
        let space = spaces.find(|space| space.id == id);
        let space = space.ok_or("Unknown space.")?;
        let mut all = Activation::all(space, capacity).into_iter();
        let named = all.find(|activation| activation.spec == spec);
        let named =
            named.ok_or("That Activation target allocation is not legal under R 3.1 / 1.4.1.")?;
        // The picks are of different factions, so none renumbers another's holders.
        for pick in &named.picks {
            space.turn(pick, State::Active)?;
        }
        Ok(named.allocation)
    }
}
