//! What the rules offer an owner of Cash where several pieces of a space hold some (#824,
//! R 4.5.2): every different position that a transfer can leave, each once. The positions are
//! described, and what each may offer is worked out by hand from the rule, never from the
//! game's own output.
use super::{
    explore::{self, Picks},
    random_play::Match,
};
use cuba_libre_unfolded::{
    CashHolder, Choice, Faction, Game, Group, Kind, Observation, Space, Start, State,
};
use std::collections::BTreeSet;

use Faction::{Directorio, Government};

const TROOPS: (Faction, Kind, State) = (Government, Kind::Troops, State::Ordinary);
const POLICE: (Faction, Kind, State) = (Government, Kind::Police, State::Ordinary);
const DIRECTORIO: (Faction, Kind, State) = (Directorio, Kind::Guerrilla, State::Underground);

/// Card 7, Government 1st Eligible, with `pieces` alone in Havana and `held` under them.
fn havana(pieces: &[((Faction, Kind, State), u8)], held: &[((Faction, Kind, State), u8)]) -> Match {
    let mut start = Start {
        current_card: 7,
        draw_deck: vec![45],
        ..Start::standard(1)
    };
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.pieces = pieces
        .iter()
        .map(|&((faction, kind, state), count)| Group {
            faction,
            kind,
            state,
            count,
        })
        .collect();
    havana.cash = held
        .iter()
        .map(|&((faction, kind, state), cash)| CashHolder {
            faction,
            kind,
            state,
            cash,
        })
        .collect();
    Match::at(start.game().unwrap())
}

/// 3 Troops, 4 Police and an Underground Directorio Guerrilla: every holder below has another
/// piece of its own kind beside it, and may give its Cash to two other kinds.
fn garrison(held: &[((Faction, Kind, State), u8)]) -> Match {
    havana(&[(TROOPS, 3), (POLICE, 4), (DIRECTORIO, 1)], held)
}

fn transfers(view: &Observation) -> Vec<&Choice> {
    let choices = view.choices.iter();
    choices
        .filter(|c| c.supported && c.action().starts_with("cash-transfer:"))
        .collect()
}

/// The transfers offered now, by the holder and the receiver that each names in Havana.
fn moves(played: &Match) -> Vec<&str> {
    let offered = transfers(played.now()).into_iter();
    offered
        .map(|c| c.action().strip_prefix("cash-transfer:havana:").unwrap())
        .collect()
}

/// Pieces of one kind and face are alike, so which of them gives or takes the Cash shows only
/// in the amounts. Two Police with 1 Cash each may do no more than one of them could.
#[test]
fn transfers_that_leave_the_same_position_are_offered_once() {
    // From the Troops: to a bare Police, to a holding one, to the Guerrilla. From one of the
    // two Police: to bare Troops, to the holding one, to the other Police, to the Guerrilla.
    assert_eq!(
        moves(&garrison(&[(TROOPS, 1), (POLICE, 1), (POLICE, 1)])),
        [
            "government:troops:1:to:government:police",
            "government:troops:1:to:government:police:1",
            "government:troops:1:to:directorio:underground",
            "government:police:1:to:government:troops",
            "government:police:1:to:government:troops:1",
            "government:police:1:to:government:police:1",
            "government:police:1:to:directorio:underground",
        ]
    );
    // Either Police gives the other its Cash: one Police then holds 3.
    assert_eq!(
        moves(&garrison(&[(POLICE, 1), (POLICE, 2)])),
        [
            "government:police:1:to:government:troops",
            "government:police:1:to:government:police:1",
            "government:police:1:to:directorio:underground",
            "government:police:2:to:government:troops",
            "government:police:2:to:directorio:underground",
        ]
    );
    assert_eq!(
        moves(&garrison(&[(POLICE, 1); 4])),
        [
            "government:police:1:to:government:troops",
            "government:police:1:to:government:police:1",
            "government:police:1:to:directorio:underground",
        ]
    );
}

/// The rows of `played` that no player can take: what each says, and why.
fn refused_rows(played: &Match) -> Vec<(&str, &str)> {
    let choices = played.now().choices.iter();
    choices
        .filter(|c| !c.supported && c.action().starts_with("cash-transfer:"))
        .map(|c| (c.action(), c.explanation.as_str()))
        .collect()
}

/// A player who names the second of two like Police is told that the first one's transfer does
/// the same, and nothing changes. That holder has no row of its own, since it is not stuck.
#[test]
fn a_transfer_that_repeats_another_is_refused_with_its_reason() {
    let played = garrison(&[(POLICE, 1), (POLICE, 1)]);
    let before = played.now.clone();
    for (action, why) in [
        (
            "cash-transfer:havana:government:police:2:to:government:troops",
            "Another transfer offered here leaves the same position: pieces of one kind and face are alike (R 4.5.2).",
        ),
        // The holding Police left once the 2nd gives its Cash is the 1st.
        (
            "cash-transfer:havana:government:police:2:to:government:police:1",
            "Another transfer offered here leaves the same position: pieces of one kind and face are alike (R 4.5.2).",
        ),
        // Unlike a holder that is not there.
        (
            "cash-transfer:havana:government:police:3:to:government:troops",
            "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2).",
        ),
    ] {
        let mut after = before.clone();
        let revision = after.observe().revision;
        let id = format!("{revision}:{action}");
        let error = after.submit(Government, revision, &id).unwrap_err();
        assert_eq!(error, why, "{action}");
        assert_eq!(after, before, "{action}");
    }
    assert_eq!(refused_rows(&played), []);
    // Two Police alone: either gives the other its Cash, which is one transfer.
    let pair = havana(&[(POLICE, 2)], &[(POLICE, 1), (POLICE, 1)]);
    assert_eq!(moves(&pair), ["government:police:1:to:government:police:1"]);
    assert_eq!(refused_rows(&pair), []);
}

/// While a question about Cash is open, the transfer that a repeat repeats may wait for its
/// answer too. The refusal then says what comes first, not that another transfer is offered.
#[test]
fn a_repeat_says_which_question_comes_first() {
    let syndicate = |state| (Faction::Syndicate, Kind::Guerrilla, state);
    let group = |((faction, kind, state), count)| Group {
        faction,
        kind,
        state,
        count,
    };
    let refused = |mut game: Game, steps: &[&str], action: &str| {
        for step in steps {
            explore::choose(&mut game, step);
        }
        let revision = game.observe().revision;
        let id = format!("{revision}:{action}");
        game.submit(Faction::Syndicate, revision, &id).unwrap_err()
    };

    // Assassinate asks about the first of two like Guerrillas in Las Villas.
    let active = syndicate(State::Active);
    let mut start = Start::prepared(5);
    start.eligible = [false, false, true, true];
    start.resources[2] = 3;
    let las_villas = start.spaces.iter_mut().find(|s| s.id == "las-villas");
    let las_villas = las_villas.unwrap();
    las_villas.pieces = [(DIRECTORIO, 3), (active, 2)].map(group).to_vec();
    let holder = CashHolder {
        faction: active.0,
        kind: active.1,
        state: active.2,
        cash: 1,
    };
    las_villas.cash = vec![holder.clone(), holder];
    assert_eq!(
        refused(
            start.game().unwrap(),
            &[
                "directorio:terror",
                "directorio:assassinate",
                "directorio:assassinate:space:las-villas",
                "directorio:assassinate:target:syndicate:active:1",
            ],
            "cash-transfer:las-villas:syndicate:active:2:to:directorio:underground",
        ),
        "Assassinate asks where the Cash of this piece goes; that answer comes first (R 4.4.3, 4.5.2)."
    );

    // Syndicate's Finish asks Government about its Police in Havana.
    let hidden = syndicate(State::Underground);
    let board = havana(
        &[(POLICE, 1), (DIRECTORIO, 1), (hidden, 2)],
        &[(POLICE, 1), (hidden, 1), (hidden, 1)],
    );
    assert_eq!(
        refused(
            board.now,
            &[
                "government:pass",
                "directorio:pass",
                "syndicate:rally",
                "paid-rally:havana:place:1",
                "paid-rally:finish",
                "paid-rally:decline-launder",
            ],
            "cash-transfer:havana:syndicate:underground:2:to:directorio:underground",
        ),
        "Syndicate has finished. First, Government transfers its Cash or keeps it (local policy; R 4.5.2)."
    );
}

fn labels(played: &Match) -> Vec<&str> {
    let offered = transfers(played.now()).into_iter();
    offered.map(|c| c.label.as_str()).collect()
}

/// A row says how much Cash moves and from which piece, so that Troops and Police with the same
/// owner read apart, as do two Police with different amounts, whichever end they stand at.
#[test]
fn each_transfer_names_the_piece_that_gives_the_cash_and_how_much_it_holds() {
    let played = garrison(&[(TROOPS, 1), (POLICE, 1), (POLICE, 2)]);
    assert_eq!(
        labels(&played),
        [
            "Transfer 1 Cash in Havana from Government Troops to Government Police",
            "Transfer 1 Cash in Havana from Government Troops to Government Police · holding 1 Cash",
            "Transfer 1 Cash in Havana from Government Troops to Government Police · holding 2 Cash",
            "Transfer 1 Cash in Havana from Government Troops to Directorio Guerrilla · Underground",
            "Transfer 1 Cash in Havana from Government Police to Government Troops",
            "Transfer 1 Cash in Havana from Government Police to Government Troops · holding 1 Cash",
            "Transfer 1 Cash in Havana from Government Police to Government Police · holding 2 Cash",
            "Transfer 1 Cash in Havana from Government Police to Directorio Guerrilla · Underground",
            "Transfer 2 Cash in Havana from Government Police to Government Troops",
            "Transfer 2 Cash in Havana from Government Police to Government Troops · holding 1 Cash",
            "Transfer 2 Cash in Havana from Government Police to Directorio Guerrilla · Underground",
        ]
    );
    // An insurgent's faces are told apart at both ends too.
    let active = (Directorio, Kind::Guerrilla, State::Active);
    let faces = havana(
        &[(DIRECTORIO, 1), (active, 1)],
        &[(DIRECTORIO, 1), (active, 1)],
    );
    assert_eq!(
        labels(&faces),
        [
            "Transfer 1 Cash in Havana from Directorio Guerrilla · Underground to Directorio Guerrilla · Active · holding 1 Cash",
            "Transfer 1 Cash in Havana from Directorio Guerrilla · Active to Directorio Guerrilla · Underground · holding 1 Cash",
        ]
    );
}

/// Cash that no transfer can move keeps a row that says why: its holder stands alone, or
/// beside pieces like itself, which would leave the position as it was.
#[test]
fn cash_that_cannot_move_says_why() {
    let row = "cash-transfer:havana:government:police:1";
    for (police, why) in [
        (
            1,
            "No other Guerrilla or cube is in Havana to receive the Cash of Government's Police (R 1.5.1, 4.5.2).",
        ),
        (
            3,
            "Only pieces like the one that holds the Cash are in Havana, so a transfer would change nothing (R 1.5.1, 4.5.2).",
        ),
    ] {
        let played = havana(&[(POLICE, police)], &[(POLICE, 2)]);
        assert!(moves(&played).is_empty());
        assert_eq!(refused_rows(&played), [(row, why)]);
        let mut choices = played.now().choices.iter();
        let label = &choices.find(|c| c.action() == row).unwrap().label;
        assert_eq!(label, "Transfer 2 Cash in Havana from Government Police");
    }
}

/// Every Guerrilla and cube of a space, one by one, with the Cash it holds. Sorted, so that two
/// lists are equal where the same pieces hold the same Cash, whichever of like pieces it is.
type Pieces = Vec<(String, u8)>;

fn one_by_one(space: &Space) -> Pieces {
    let mut pieces = vec![];
    let holds = |g: &&Group| matches!(g.kind, Kind::Troops | Kind::Police | Kind::Guerrilla);
    for group in space.pieces.iter().filter(holds) {
        let held = space.cash.iter().filter(|c| c.piece() == group.piece());
        let mut cash: Vec<u8> = held.map(|c| c.cash).collect();
        cash.resize(usize::from(group.count), 0);
        let name = format!("{:?}", group.piece());
        pieces.extend(cash.into_iter().map(|cash| (name.clone(), cash)));
    }
    pieces.sort();
    pieces
}

/// What the owners in `space` can make of it by R 4.5.2: the Cash of one piece goes to any
/// other piece there. Whatever leaves the space as it was is no transfer.
fn within_the_rule(space: &Space, owner: Option<Faction>) -> BTreeSet<Pieces> {
    let before = one_by_one(space);
    let owned = |name: &str| owner.is_none_or(|f| name.starts_with(&format!("({f:?},")));
    let mut results = BTreeSet::new();
    for from in 0..before.len() {
        for to in (0..before.len()).filter(|to| *to != from) {
            if before[from].1 == 0 || !owned(&before[from].0) {
                continue;
            }
            let mut after = before.clone();
            after[to].1 += after[from].1;
            after[from].1 = 0;
            after.sort();
            results.insert(after);
        }
    }
    results.remove(&before);
    results
}

/// Checks what `game` offers against the rule, space by space, and returns how many transfers
/// it offers.
fn each_result_once(game: &Game) -> usize {
    let view = game.observe();
    let offered = transfers(&view);
    for (at, space) in view.spaces.iter().enumerate() {
        let here = format!("cash-transfer:{}:", space.id);
        let mut results: Vec<Pieces> = vec![];
        for choice in offered.iter().filter(|c| c.action().starts_with(&here)) {
            let mut after = game.clone();
            after
                .submit(choice.owner, view.revision, &choice.id)
                .unwrap();
            results.push(one_by_one(&after.observe().spaces[at]));
        }
        results.sort();
        let expected: Vec<Pieces> = within_the_rule(space, view.cash_ask).into_iter().collect();
        assert_eq!(results, expected, "{}: {:?}", space.name, space.cash);
    }
    let labels: BTreeSet<&str> = offered.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels.len(), offered.len(), "{labels:#?}");
    offered.len()
}

/// The rule itself, over boards nobody chose: the standard set-up with every insurgent's
/// Guerrillas spread over Havana, and the 4 Cash markers under pieces drawn at random.
#[test]
fn every_result_the_rule_allows_is_offered_once_wherever_the_cash_lies() {
    let seeds: Vec<u64> = (0..150).collect();
    let offered = explore::parallel(&seeds, |_, &seed| {
        let mut picks = Picks(seed);
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            ..Start::standard(1)
        };
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for faction in [Faction::M26, Directorio, Faction::Syndicate] {
            for state in [State::Underground, State::Active] {
                let count = picks.below(3) as u8;
                let there = (faction, Kind::Guerrilla, state);
                havana.pieces.retain(|g| g.piece() != there);
                havana.pieces.extend((count > 0).then_some(Group {
                    faction,
                    kind: Kind::Guerrilla,
                    state,
                    count,
                }));
            }
        }
        // Three markers in Havana and one anywhere, each under a new piece or an old holder.
        for marker in 0..4 {
            let space = if marker < 3 {
                start.spaces.iter_mut().find(|s| s.id == "havana").unwrap()
            } else {
                let held: Vec<usize> = (0..start.spaces.len())
                    .filter(|&s| !one_by_one(&start.spaces[s]).is_empty())
                    .collect();
                &mut start.spaces[held[picks.below(held.len())]]
            };
            let pieces: Vec<(Faction, Kind, State)> = space
                .pieces
                .iter()
                .filter(|g| matches!(g.kind, Kind::Troops | Kind::Police | Kind::Guerrilla))
                .flat_map(|g| vec![g.piece(); usize::from(g.count)])
                .collect();
            let drawn = picks.below(pieces.len());
            let nth = pieces[..drawn]
                .iter()
                .filter(|p| **p == pieces[drawn])
                .count();
            let held = |c: &&mut CashHolder| c.piece() == pieces[drawn];
            match space.cash.iter_mut().filter(held).nth(nth) {
                Some(holder) => holder.cash += 1,
                None => {
                    let (faction, kind, state) = pieces[drawn];
                    space.cash.push(CashHolder {
                        faction,
                        kind,
                        state,
                        cash: 1,
                    });
                }
            }
        }
        each_result_once(&start.game().unwrap())
    });
    let most = offered.into_iter().max().unwrap();
    assert!(
        most > 20,
        "the boards are too plain: {most} transfers at most"
    );
}

/// The same in played games, whatever the card and the decision, the question at Finish
/// included. These short games gather little Cash; the drawn boards above have the rest.
#[test]
fn every_result_is_offered_once_in_played_games() {
    let mut boards = BTreeSet::new();
    let mut games: Vec<&Game> = explore::shuffled().iter().collect();
    games.retain(|game| {
        let view = game.observe();
        let cash = view.spaces.iter().filter(|space| !space.cash.is_empty());
        let board: Vec<_> = cash.map(|s| (s.id.clone(), one_by_one(s))).collect();
        !transfers(&view).is_empty() && boards.insert((board, view.cash_ask.map(Faction::slug)))
    });
    let offered = explore::parallel(&games, |_, game| each_result_once(game));
    assert!(offered.iter().filter(|n| **n > 1).count() > 20);
}
