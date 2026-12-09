//! #507: one Sequence of Play record for the current card across cards 17–22 (R 2.3).
//!
//! The played route through every card this build reaches: each completed faction action
//! appends exactly one chronological entry, each committed Pass carries the engine's
//! balances into both the record and `recorded_resources`, the record empties on every
//! card advance, and the save reopens by exact replay after every decision.
use super::persistence::{HAVANA_TIE_DECISIONS, SPLIT, act};
use cuba_libre_unfolded::{
    CardAction, CardActionKind, EventText, Faction, Operation, ResourceChange, SpecialActivity,
    save::Session,
};

/// After the Havana tie (card 20's 1st Eligible): The Twelve, Construct, Fangio, Directorio's
/// Pass, Raúl's Rally and Syndicate's 2nd Eligible Pass.
const LATER: &[&str] = &[
    "event:shaded",
    SPLIT,
    "syndicate:construct",
    "construct:las-villas:place",
    "end-construct",
    "advance-card",
    "event:unshaded",
    "fangio:shift:havana",
    "directorio:pass",
    "advance-card",
    "rally",
    "paid-rally:finish",
    "syndicate:pass",
];

/// Pass income from the rules, independent of the engine: Government gains 3 and the
/// Insurgents 1, never above 49 (R 1.8, 2.3.3).
fn expected_pass(faction: Faction, from: u8) -> u8 {
    let income = if faction == Faction::Government { 3 } else { 1 };
    (from + income).min(49)
}

#[test]
fn the_action_record_follows_cards_17_to_22_and_reopens_after_every_decision() {
    use CardActionKind::{Event, OperationOnly, OperationWithSpecialActivity, Pass};
    use Faction::{Directorio, Government, M26, Syndicate};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sequence.json");
    let mut session = Session::create_seeded(&path, Session::KIDNAP_ROLLS_1).unwrap();
    assert!(session.observe().eligibility.card_actions.is_empty());
    let mut recorded = vec![];
    for action in HAVANA_TIE_DECISIONS.iter().chain(LATER) {
        let before = session.observe();
        act(&mut session, action);
        let after = session.observe();
        let actions = &after.eligibility.card_actions;
        if *action == "advance-card" {
            let adjusted = before
                .eligibility
                .next_card
                .unwrap_or_else(|| panic!("card {} settled before advancing", before.current_card));
            assert_eq!(after.current_card, before.current_card + 1);
            assert_eq!(after.eligibility.eligible, adjusted.map(|r| r.eligible));
            assert!(
                actions.is_empty(),
                "card {}: {actions:?}",
                after.current_card
            );
            assert!(after.recorded_resources.is_empty());
            assert_eq!(after.passed, [false; 4]);
        } else {
            let earlier = &before.eligibility.card_actions;
            assert!(
                actions.starts_with(earlier),
                "{action}: {earlier:?} → {actions:?}"
            );
            assert!(actions.len() <= earlier.len() + 1, "{action}: {actions:?}");
            if let Some(&new) = actions.get(earlier.len()) {
                if let Pass { from, to } = new.kind {
                    assert_eq!(from, before.resources[new.faction.index()]);
                    assert_eq!(to, expected_pass(new.faction, from));
                    assert_eq!(to, after.resources[new.faction.index()]);
                }
                recorded.push((after.current_card, new));
            }
        }
        let passes: Vec<_> = actions
            .iter()
            .filter_map(|a| match a.kind {
                Pass { from, to } => Some(ResourceChange {
                    faction: a.faction,
                    from,
                    to,
                }),
                _ => None,
            })
            .collect();
        assert_eq!(after.recorded_resources, passes, "{action}");
        assert_eq!(
            after.passed,
            Faction::ALL.map(|f| actions.iter().any(|a| a.faction == f && a.kind.is_pass())),
            "{action}"
        );
        let reopened = Session::open(&path, None).unwrap_or_else(|e| panic!("{action}: {e}"));
        assert_eq!(reopened.observe(), after, "{action}: exact-replay reopen");
    }

    // Pass balances were checked as they were recorded; compare the rest whole.
    let shape = |kind: CardActionKind| match kind {
        Pass { .. } => Pass { from: 0, to: 0 },
        kind => kind,
    };
    let action =
        |card: u8, faction: Faction, kind: CardActionKind| (card, CardAction { faction, kind });
    assert_eq!(
        recorded
            .into_iter()
            .map(|(card, a)| action(card, a.faction, shape(a.kind)))
            .collect::<Vec<_>>(),
        [
            action(
                17,
                M26,
                OperationWithSpecialActivity {
                    operation: Operation::Terror,
                    special_activity: Some(SpecialActivity::Kidnap),
                },
            ),
            action(17, Directorio, Event(Some(EventText::Shaded))),
            action(18, Government, Pass { from: 0, to: 0 }),
            action(18, Syndicate, Pass { from: 0, to: 0 }),
            action(19, M26, Event(None)),
            action(19, Directorio, OperationOnly(Operation::Rally)),
            action(20, M26, Event(Some(EventText::Shaded))),
            action(
                20,
                Syndicate,
                OperationWithSpecialActivity {
                    operation: Operation::Construct,
                    special_activity: None,
                },
            ),
            action(21, Government, Event(Some(EventText::Unshaded))),
            action(21, Directorio, Pass { from: 0, to: 0 }),
            action(22, M26, OperationOnly(Operation::Rally)),
            action(22, Syndicate, Pass { from: 0, to: 0 }),
        ]
    );
}
