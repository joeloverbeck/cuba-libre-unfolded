//! Government's Activation of Underground Guerrillas in a space, as Garrison and Sweep do it
//! (R 3.2.2, 3.2.3): how many of each faction's turn (R 3.1, 1.4.1), and which of them where some
//! hold Cash (R 4.5.2).
use super::{
    counts::ordered_target_plans,
    garrison::{faction_key, format_target_spec, guerrillas_by_faction, target_plan_label},
    rally::guerrilla,
    *,
};

/// Before the holders that an Activation or Assault picks, `<faction>:<k>` each, where
/// Government could pick others of their faction instead.
const HOLDERS: &str = ":holders:";

/// One way to choose `allocation` Guerrillas of `state` in a space when R 3.1 leaves at most
/// one faction partially selected and some of its Guerrillas hold Cash (R 4.5.2).
pub(super) struct PickedAllocation {
    /// Optional `:holders:<faction_key>:<k>,...` suffix when multiple holder picks exist and at
    /// least one holder is chosen.
    pub suffix: String,
    /// Human-readable distinguisher when multiple holder picks exist (`"no Cash"`, `"holding 1 Cash"`).
    pub pick: Option<String>,
    /// Exact picks across all factions in `allocation`.
    pub picks: Vec<Pick>,
}

/// Every distinct holder pick for `allocation` of `state` Guerrillas in `space` (R 3.1, 4.5.2).
pub(super) fn pick_allocation_ways(
    space: &Space,
    state: State,
    allocation: &[(Faction, u8)],
) -> Vec<PickedAllocation> {
    let group = |faction| guerrilla(faction, state);
    // Government takes all it can of one faction before another's (R 3.1), so it leaves some
    // of one faction at most.
    let some = allocation
        .iter()
        .copied()
        .find(|&(faction, count)| count < space.count(group(faction)));
    let Some((faction, count)) = some else {
        let picks = allocation
            .iter()
            .map(|&(f, _)| Pick::all(space, group(f)))
            .collect();
        return vec![PickedAllocation {
            suffix: String::new(),
            pick: None,
            picks,
        }];
    };
    let ways = Pick::ways(space, group(faction), count);
    let several = ways.len() > 1;
    ways.into_iter()
        .map(|pick| {
            let holders = pick
                .holders
                .iter()
                .map(|k| format!("{}:{k}", faction_key(faction)))
                .collect::<Vec<_>>()
                .join(",");
            let suffix = if several && !holders.is_empty() {
                format!("{HOLDERS}{holders}")
            } else {
                String::new()
            };
            let words = several.then(|| match allocation.len() {
                1 => pick.words(space),
                _ => format!("{} {}", faction.name(), pick.words(space)),
            });
            let picks = allocation
                .iter()
                .map(|&(f, _)| {
                    if f == faction {
                        pick.clone()
                    } else {
                        Pick::all(space, group(f))
                    }
                })
                .collect();
            PickedAllocation {
                suffix,
                pick: words,
                picks,
            }
        })
        .collect()
}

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
        let base_spec = format_target_spec(&allocation);
        pick_allocation_ways(space, State::Underground, &allocation)
            .into_iter()
            .map(|way| Self {
                spec: format!("{base_spec}{}", way.suffix),
                label: target_plan_label("Activate", &allocation),
                pick: way.pick,
                picks: way.picks,
                allocation: allocation.clone(),
            })
            .collect()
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
