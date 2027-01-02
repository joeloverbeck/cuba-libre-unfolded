//! The newspaper's editions (#208): one prints each report the human is to be told, and
//! nothing is decided meanwhile. Which reports those are is seam 1 of #197, in
//! `super::untold`, whose table and lines of play these tests use.
use super::untold::{Table, lines};
use cuba_libre_unfolded::{Faction, Faction::Government, editions::Editions};

/// Has the newspaper print what the human was not told yet, as the app's table does.
fn print(editions: &mut Editions, table: &mut Table) {
    editions.print(table.seen().current_card, table.take());
}

/// Whoever the human plays, all sixteen ways: each report they are to be told is one
/// edition, in order, and holds every decision until it is put away. The pile is the
/// card's.
#[test]
fn every_report_the_human_is_told_is_one_edition() {
    let mut printed = 0;
    for line in lines() {
        for humans in 0..16_u8 {
            let humans: Vec<Faction> = Faction::ALL
                .into_iter()
                .filter(|faction| humans & (1 << faction.index()) != 0)
                .collect();
            let mut table = Table::new(&humans);
            let mut editions = Editions::default();
            let mut of_card = 0;
            for action in line.iter().flat_map(|(_, actions)| actions) {
                if *action == "advance-card" {
                    of_card = 0;
                }
                table.play(&[action]);
                let told = table.take();
                editions.print(table.seen().current_card, told.clone());
                for report in told {
                    of_card += 1;
                    assert!(editions.due() && editions.holds());
                    editions.open_next();
                    let (open, edition) = editions.open().unwrap();
                    assert!(!open.reopened && editions.holds());
                    assert_eq!((edition.number, &edition.report), (of_card, &report));
                    editions.put_away();
                    printed += 1;
                }
                assert!(!editions.due() && !editions.holds());
                assert_eq!(editions.pile(), of_card, "{humans:?} {action}");
            }
        }
    }
    // Counted by hand in `untold::an_agents_action_is_told_as_it_ends_and_as_the_human_decides`.
    assert_eq!(printed, 11 * 8 + 7 * 4);
}

/// The current card's editions are read again, the latest first, and leave with the card.
/// Nothing is reopened before the first was put away.
#[test]
fn the_cards_editions_are_reopened() {
    let mut table = Table::new(&[Government]);
    let mut editions = Editions::default();
    let editions = &mut editions;
    table.play(&lines()[2][0].1[..4]);
    table.play(&["transfer", "ask:0:2"]);
    print(editions, &mut table);
    editions.reopen();
    assert!(editions.open().is_none() && editions.pile() == 0);
    editions.open_next();
    assert_eq!(editions.pile(), 0, "the open one is not on the pile yet");
    editions.put_away();
    table.play(&["decline", "terror:finish"]);
    print(editions, &mut table);
    editions.open_next();
    assert_eq!(editions.pile(), 1);
    // One just out stays: no tab turns it to another.
    editions.show(1);
    editions.step(false);
    let (open, edition) = editions.open().unwrap();
    assert!(!open.reopened && edition.number == 2);
    editions.put_away();
    assert_eq!(editions.pile(), 2);
    let number = |editions: &Editions| {
        let (open, edition) = editions.open().unwrap();
        assert!(open.reopened);
        edition.number
    };
    editions.reopen();
    assert_eq!(number(editions), 2);
    assert_eq!(editions.pile(), 2, "a reopened one is still of the pile");
    assert!(editions.holds());
    for (back, expected) in [(false, 1), (false, 2), (true, 1), (true, 2)] {
        editions.step(back);
        assert_eq!(number(editions), expected);
    }
    editions.show(1);
    assert_eq!(number(editions), 1);
    for wrong in [0, 3] {
        editions.show(wrong);
        assert_eq!(number(editions), 1);
    }
    // Its pages: no further than the last, nor before the first.
    let page = |editions: &Editions| editions.open().unwrap().0.page;
    for (back, expected) in [(true, 0), (false, 1), (false, 1), (true, 0)] {
        editions.turn(back, 2);
        assert_eq!(page(editions), expected);
    }
    editions.turn(false, 2);
    editions.show(2);
    assert_eq!(page(editions), 0);
    editions.put_away();
    assert!(!editions.holds());
    let numbers: Vec<usize> = editions.latest_first().map(|e| e.number).collect();
    assert_eq!(numbers, [2, 1]);

    table.play(&["event:shaded", "resolve-shaded"]);
    print(editions, &mut table);
    editions.open_next();
    editions.put_away();
    // Of three, the latest first: to the older ones and round, or back.
    for back in [false, true] {
        editions.reopen();
        let mut seen = vec![number(editions)];
        for _ in 0..3 {
            editions.step(back);
            seen.push(number(editions));
        }
        assert_eq!(seen, if back { [3, 1, 2, 3] } else { [3, 2, 1, 3] });
        editions.put_away();
    }
    table.play(&["advance-card"]);
    print(editions, &mut table);
    assert!(editions.pile() == 0 && !editions.due());
    editions.reopen();
    assert!(editions.open().is_none());
}
