use super::Faction;

pub(super) const ENEMIES: [Faction; 3] = [Faction::M26, Faction::Directorio, Faction::Syndicate];

/// Every division of `remaining` within the ordered limits, in ascending
/// lexicographic order. Each division has one count per limit, including zeros.
pub(super) fn divisions(limits: &[u8], remaining: u8) -> Vec<Vec<u8>> {
    let Some((&limit, rest)) = limits.split_first() else {
        return if remaining == 0 { vec![vec![]] } else { vec![] };
    };
    // Demand fits in a u8, so a suffix with more supply than that can be clamped.
    let rest_supply = rest.iter().copied().fold(0, u8::saturating_add);
    let least = remaining.saturating_sub(rest_supply);
    let most = remaining.min(limit);
    (least..=most)
        .flat_map(|count| {
            divisions(rest, remaining - count)
                .into_iter()
                .map(move |mut suffix| {
                    suffix.insert(0, count);
                    suffix
                })
        })
        .collect()
}

/// Every legal multi-faction outcome under Living Rules §§3.1 & 1.4.1 (BGG #1237024,
/// #3555816): Government chooses an ordered subset of enemy factions present with
/// eligible pieces, and affects each targeted faction to the maximum extent possible
/// before any leftover cube capacity spills to the next targeted faction.
///
/// Deduplicates identical resulting allocations in canonical `ENEMIES` order (`M26`,
/// `Directorio`, `Syndicate`) so equivalent orderings appear as one choice.
pub(crate) fn ordered_target_plans(
    present: &[(Faction, u8)],
    capacity: u8,
) -> Vec<Vec<(Faction, u8)>> {
    if capacity == 0 || present.is_empty() {
        return vec![];
    }
    let mut results: Vec<Vec<(Faction, u8)>> = vec![];
    let n = present.len();
    let mut used = vec![false; n];
    let mut current: Vec<(Faction, u8)> = vec![];

    fn backtrack(
        present: &[(Faction, u8)],
        used: &mut [bool],
        current: &mut Vec<(Faction, u8)>,
        rem: u8,
        results: &mut Vec<Vec<(Faction, u8)>>,
    ) {
        if !current.is_empty() {
            let mut canonical = current.clone();
            canonical
                .sort_by_key(|(f, _)| ENEMIES.iter().position(|e| e == f).expect("enemy faction"));
            if !results.contains(&canonical) {
                results.push(canonical);
            }
        }
        if rem == 0 {
            return;
        }
        for i in 0..present.len() {
            if used[i] {
                continue;
            }
            let (faction, avail) = present[i];
            if avail == 0 {
                continue;
            }
            let take = rem.min(avail);
            used[i] = true;
            current.push((faction, take));
            backtrack(present, used, current, rem - take, results);
            current.pop();
            used[i] = false;
        }
    }

    backtrack(present, &mut used, &mut current, capacity, &mut results);
    results.sort_by(|a, b| {
        a.len().cmp(&b.len()).then_with(|| {
            let key = |list: &[(Faction, u8)]| -> Vec<(usize, std::cmp::Reverse<u8>)> {
                list.iter()
                    .map(|(f, c)| {
                        (
                            ENEMIES.iter().position(|e| e == f).unwrap(),
                            std::cmp::Reverse(*c),
                        )
                    })
                    .collect()
            };
            key(a).cmp(&key(b))
        })
    });
    results
}

#[cfg(test)]
mod tests {
    use super::divisions;

    #[test]
    fn divides_an_exact_total_within_ordered_limits() {
        assert_eq!(
            divisions(&[2, 1, 2], 4),
            [vec![1, 1, 2], vec![2, 0, 2], vec![2, 1, 1]]
        );
        assert_eq!(divisions(&[2, 0, 1], 3), [vec![2, 0, 1]]);
        assert_eq!(divisions(&[2], 1), [vec![1]]);
        assert_eq!(divisions(&[2, 1, 2], 0), [vec![0, 0, 0]]);
        assert_eq!(divisions(&[], 0), [Vec::<u8>::new()]);
        assert!(divisions(&[1, 2], 4).is_empty());
        assert!(divisions(&[], 1).is_empty());
    }

    #[test]
    fn suffix_supply_can_exceed_the_largest_demand() {
        assert_eq!(
            divisions(&[0, u8::MAX, 1], 1),
            [vec![0, 0, 1], vec![0, 1, 0]]
        );
    }
}
