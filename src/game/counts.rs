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
