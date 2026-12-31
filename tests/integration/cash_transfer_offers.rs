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
    // Either Police gives the other its Cash: one Police then holds 3. The Police with 2 Cash
    // can also split 1 Cash to bare Troops, bare Police or the Guerrilla.
    assert_eq!(
        moves(&garrison(&[(POLICE, 1), (POLICE, 2)])),
        [
            "government:police:1:to:government:troops",
            "government:police:1:to:government:police:1",
            "government:police:1:to:directorio:underground",
            "government:police:2:to:government:troops:amount:1",
            "government:police:2:to:government:troops",
            "government:police:2:to:government:police:amount:1",
            "government:police:2:to:directorio:underground:amount:1",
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
            "Transfer 1 of 2 Cash in Havana from Government Police to Government Troops",
            "Transfer 2 Cash in Havana from Government Police to Government Troops",
            "Transfer 1 of 2 Cash in Havana from Government Police to Government Troops · holding 1 Cash",
            "Transfer 2 Cash in Havana from Government Police to Government Troops · holding 1 Cash",
            "Transfer 1 of 2 Cash in Havana from Government Police to Government Police",
            "Transfer 1 of 2 Cash in Havana from Government Police to Directorio Guerrilla · Underground",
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
/// holds 1 Cash beside bare pieces like itself, which would leave the position as it was.
/// With 2 Cash beside another piece of the same group, splitting 1 Cash off is legal (R 4.5.2).
#[test]
fn cash_that_cannot_move_says_why() {
    let row = "cash-transfer:havana:government:police:1";
    for (police, cash, expected_label, why) in [
        (
            1,
            2,
            "Transfer 2 Cash in Havana from Government Police",
            "No other Guerrilla or cube is in Havana to receive the Cash of Government's Police (R 1.5.1, 4.5.2).",
        ),
        (
            3,
            1,
            "Transfer 1 Cash in Havana from Government Police",
            "Only pieces like the one that holds the Cash are in Havana, so a transfer would change nothing (R 1.5.1, 4.5.2).",
        ),
    ] {
        let played = havana(&[(POLICE, police)], &[(POLICE, cash)]);
        assert!(moves(&played).is_empty());
        assert_eq!(refused_rows(&played), [(row, why)]);
        let mut choices = played.now().choices.iter();
        let label = &choices.find(|c| c.action() == row).unwrap().label;
        assert_eq!(label, expected_label);
    }
    let split = havana(&[(POLICE, 3)], &[(POLICE, 2)]);
    assert_eq!(
        moves(&split),
        ["government:police:1:to:government:police:amount:1"]
    );
    assert_eq!(refused_rows(&split), []);
}

/// R 4.5.2 (#801): an owner of several Cash markers on one piece moves as many as it likes,
/// each to its own destination, including splitting onto another piece of the same group or
/// topping up another holder of the same group.
#[test]
fn a_holder_with_several_markers_splits_them_to_different_destinations() {
    let mut played = garrison(&[(POLICE, 3)]);
    let owner = played.now().owner;
    played.play(&[
        "cash-transfer:havana:government:police:1:to:directorio:underground:amount:1",
        "cash-transfer:havana:government:police:1:to:government:police:amount:1",
        "cash-transfer:havana:government:police:1:to:government:troops",
    ]);
    let after = played.now();
    assert_eq!(after.owner, owner);
    assert_eq!(after.cash_available, 1);
    let space = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    let mut held: Vec<_> = space
        .cash
        .iter()
        .map(|h| (h.faction, h.kind, h.cash))
        .collect();
    held.sort_by_key(|(f, k, c)| (f.index(), *k as u8, *c));
    assert_eq!(
        held,
        [
            (Government, Kind::Troops, 1),
            (Government, Kind::Police, 1),
            (Directorio, Kind::Guerrilla, 1),
        ]
    );

    // Splitting 1 of 3 Cash from Police holder 1 onto Police holder 2 (holding 1) leaves [2, 2].
    let mut stack = havana(&[(POLICE, 2)], &[(POLICE, 3), (POLICE, 1)]);
    stack.play(&["cash-transfer:havana:government:police:1:to:government:police:1:amount:1"]);
    let space = stack
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(
        space.cash.iter().map(|h| h.cash).collect::<Vec<_>>(),
        [2, 2]
    );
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

/// What the owners in `space` can make of it by R 4.5.2: any number of Cash markers (1..=held)
/// of one piece go to any other piece there. Whatever leaves the space as it was is no transfer.
fn within_the_rule(space: &Space) -> BTreeSet<Pieces> {
    let before = one_by_one(space);
    let mut results = BTreeSet::new();
    for from in 0..before.len() {
        for to in (0..before.len()).filter(|to| *to != from) {
            if before[from].1 == 0 {
                continue;
            }
            for amount in 1..=before[from].1 {
                let mut after = before.clone();
                after[to].1 += amount;
                after[from].1 -= amount;
                after.sort();
                results.insert(after);
            }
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
        let expected: Vec<Pieces> = within_the_rule(space).into_iter().collect();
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

/// The same in played games, whatever the card and the decision. These short games gather
/// little Cash; the drawn boards above have the rest.
#[test]
fn every_result_is_offered_once_in_played_games() {
    let mut boards = BTreeSet::new();
    let mut games: Vec<&Game> = explore::shuffled().iter().collect();
    games.retain(|game| {
        let view = game.observe();
        let cash = view.spaces.iter().filter(|space| !space.cash.is_empty());
        let board: Vec<_> = cash.map(|s| (s.id.clone(), one_by_one(s))).collect();
        !transfers(&view).is_empty() && boards.insert(board)
    });
    let offered = explore::parallel(&games, |_, game| each_result_once(game));
    assert!(offered.iter().filter(|n| **n > 1).count() > 20);
}

/// #801 (AC 5): A choice the acting faction is considering is worked out again if a full or
/// partial voluntary Cash transfer changes it — across Profit, Bribe, Kidnap, pending Base
/// exchange, March, Muscle, Transport, Assassinate and shaded Fangio — while the deciding
/// faction keeps its turn.
#[test]
fn pending_choices_recompute_when_cash_transfers_change_them() {
    use Faction::{M26, Syndicate};
    type Piece = (Faction, Kind, State);

    const TROOPS: Piece = (Government, Kind::Troops, State::Ordinary);
    const M26_U: Piece = (M26, Kind::Guerrilla, State::Underground);
    const M26_A: Piece = (M26, Kind::Guerrilla, State::Active);
    const DR_U: Piece = (Directorio, Kind::Guerrilla, State::Underground);
    const SYN_U: Piece = (Syndicate, Kind::Guerrilla, State::Underground);
    const SYN_A: Piece = (Syndicate, Kind::Guerrilla, State::Active);

    let start_with = |card: u8,
                      eligible: [bool; 4],
                      space_id: &str,
                      pieces: &[(Piece, u8)],
                      held: &[(Piece, u8)]| {
        let mut start = Start {
            current_card: card,
            draw_deck: vec![45],
            eligible,
            resources: [20; 4],
            ..Start::standard(1)
        };
        let space = start.spaces.iter_mut().find(|s| s.id == space_id).unwrap();
        for &(piece, count) in pieces {
            space.pieces.retain(|g| g.piece() != piece);
            if count > 0 {
                space.pieces.push(Group {
                    faction: piece.0,
                    kind: piece.1,
                    state: piece.2,
                    count,
                });
            }
        }
        space.cash = held
            .iter()
            .map(|&((faction, kind, state), cash)| CashHolder {
                faction,
                kind,
                state,
                cash,
            })
            .collect();
        Match::at(start.game().unwrap())
    };
    let choice = |m: &Match, action: &str| {
        m.now()
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} offered"))
            .clone()
    };

    // 1. Profit -> Close: splitting 1 of 2 selected Cash onto another Syndicate Guerrilla keeps
    // both selected (retargeting the 2nd item), while transferring 1 of 2 to Government drops it.
    let mut close_syn = start_with(
        7,
        [false, false, false, true],
        "havana",
        &[(SYN_U, 1), (SYN_A, 1), (POLICE, 1)],
        &[(SYN_U, 2)],
    );
    close_syn.play(&[
        "syndicate:construct",
        "profit",
        "profit:side:close",
        "profit:close:havana:cash:underground:1:1",
        "profit:close:havana:cash:underground:1:2",
        "cash-transfer:havana:syndicate:underground:1:to:syndicate:active:amount:1",
    ]);
    assert_eq!(close_syn.now().owner, Syndicate);
    let syn_before = close_syn.now().resources[Syndicate.index()];
    close_syn.play(&["profit:commit"]);
    assert_eq!(close_syn.now().resources[Syndicate.index()], syn_before + 6);
    assert_eq!(close_syn.now().cash_available, 4);

    let mut close_drop = start_with(
        7,
        [false, false, false, true],
        "havana",
        &[(SYN_U, 1), (POLICE, 1)],
        &[(SYN_U, 2)],
    );
    close_drop.play(&[
        "syndicate:construct",
        "profit",
        "profit:side:close",
        "profit:close:havana:cash:underground:1:1",
        "profit:close:havana:cash:underground:1:2",
        "cash-transfer:havana:syndicate:underground:1:to:government:police:amount:1",
    ]);
    assert_eq!(close_drop.now().owner, Syndicate);
    let syn_before = close_drop.now().resources[Syndicate.index()];
    close_drop.play(&["profit:commit"]);
    assert_eq!(
        close_drop.now().resources[Syndicate.index()],
        syn_before + 3
    );
    assert_eq!(close_drop.now().cash_available, 3);

    // 2. Profit -> Place: selecting Police holding 2 Cash follows partial (stays holder 1) and
    // full (becomes bare Police) Cash transfers by Government, while Syndicate keeps its turn.
    let mut place = start_with(
        7,
        [false, false, false, true],
        "havana",
        &[(POLICE, 1), (TROOPS, 1)],
        &[(POLICE, 2)],
    );
    place.play(&[
        "syndicate:construct",
        "profit",
        "profit:place:havana:government:police:1",
        "cash-transfer:havana:government:police:1:to:government:troops:amount:1",
    ]);
    assert_eq!(place.now().owner, Syndicate);
    assert_eq!(
        place.now().profit.as_ref().unwrap().placements[0].holder,
        Some(1)
    );
    place.play(&["cash-transfer:havana:government:police:1:to:government:troops:1"]);
    assert_eq!(place.now().owner, Syndicate);
    assert_eq!(
        place.now().profit.as_ref().unwrap().placements[0].holder,
        None
    );
    place.play(&["profit:commit"]);
    let havana = place
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(
        havana
            .cash
            .iter()
            .filter(|c| c.kind == Kind::Police)
            .map(|c| c.cash)
            .sum::<u8>(),
        1
    );

    // 3. Bribe: Flip follows partial transfer off a 2-Cash Guerrilla; Remove recomputes to
    // CashBlocked when Cash lands on the chosen Guerrilla and unblocks when moved back off.
    let mut bribe_flip = start_with(
        7,
        [false, false, false, true],
        "havana",
        &[(DR_U, 1), (POLICE, 1)],
        &[(DR_U, 2)],
    );
    bribe_flip.play(&[
        "syndicate:construct",
        "bribe",
        "bribe:flip:havana:directorio-underground:cash:2",
        "cash-transfer:havana:directorio:underground:1:to:government:police:amount:1",
    ]);
    assert_eq!(bribe_flip.now().owner, Syndicate);
    assert_eq!(bribe_flip.now().bribe.as_ref().unwrap().pieces[0].cash, 1);
    bribe_flip.play(&["bribe:commit"]);

    let mut bribe_remove = start_with(
        7,
        [false, false, false, true],
        "havana",
        &[(DR_U, 1), (POLICE, 1)],
        &[(POLICE, 1)],
    );
    bribe_remove.play(&[
        "syndicate:construct",
        "bribe",
        "bribe:remove:havana:directorio-underground",
    ]);
    assert!(choice(&bribe_remove, "bribe:commit").supported);
    bribe_remove.play(&["cash-transfer:havana:government:police:1:to:directorio:underground"]);
    assert_eq!(bribe_remove.now().owner, Syndicate);
    let blocked = choice(&bribe_remove, "bribe:commit");
    assert!(!blocked.supported);
    assert!(
        blocked.explanation.contains("Cash"),
        "{}",
        blocked.explanation
    );
    assert!(
        blocked
            .remedies
            .iter()
            .any(|r| r.contains("Directorio transfers its Cash")),
        "{:?}",
        blocked.remedies
    );
    bribe_remove.play(&["cash-transfer:havana:directorio:underground:1:to:government:police"]);
    assert!(choice(&bribe_remove, "bribe:commit").supported);

    // 4. Kidnap: open kidnap:roll recomputes to CashBlocked when target gains Cash in the space,
    // and unblocks when target gives its Cash back away; 26July keeps its turn throughout.
    let mut kidnap = start_with(
        17,
        [false, true, false, false],
        "santiago",
        &[(M26_U, 2), (POLICE, 1), (DR_U, 1)],
        &[(DR_U, 1)],
    );
    kidnap.play(&["terror", "kidnap:santiago:government"]);
    assert!(choice(&kidnap, "kidnap:roll").supported);
    kidnap.play(&["cash-transfer:santiago:directorio:underground:1:to:government:police"]);
    assert_eq!(kidnap.now().owner, M26);
    let blocked = choice(&kidnap, "kidnap:roll");
    assert!(!blocked.supported);
    assert!(
        blocked.explanation.contains("Cash"),
        "{}",
        blocked.explanation
    );
    assert!(
        blocked
            .remedies
            .iter()
            .any(|r| r.contains("Government transfers its Cash")),
        "{:?}",
        blocked.remedies
    );
    kidnap.play(&["cash-transfer:santiago:government:police:1:to:26july:underground"]);
    assert_eq!(kidnap.now().owner, M26);
    assert!(choice(&kidnap, "kidnap:roll").supported);

    // 5. Pending Base exchange: splitting 1 of 2 Cash onto the other returned Guerrilla asks for
    // both slots; moving all Cash off lets the exchange commit immediately with no Cash moves.
    let mut split_exchange = start_with(
        7,
        [false, false, true, false],
        "las-villas",
        &[(DR_U, 2), (POLICE, 1)],
        &[(DR_U, 2)],
    );
    split_exchange.play(&[
        "directorio:rally",
        "paid-rally:las-villas:base:2:holders:underground:1",
        "cash-transfer:las-villas:directorio:underground:1:to:directorio:underground:amount:1",
    ]);
    assert_eq!(split_exchange.now().owner, Directorio);
    split_exchange.play(&[
        "paid-rally:exchange:cash:1:government:police",
        "paid-rally:exchange:cash:2:available",
        "paid-rally:exchange:commit",
    ]);
    let las_villas = split_exchange
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "las-villas")
        .unwrap();
    assert_eq!(split_exchange.now().cash_available, 3);
    assert_eq!(las_villas.cash.len(), 1);
    assert_eq!(las_villas.cash[0].kind, Kind::Police);

    let mut emptied_exchange = start_with(
        7,
        [false, false, true, false],
        "las-villas",
        &[(DR_U, 2), (POLICE, 1)],
        &[(DR_U, 2)],
    );
    emptied_exchange.play(&[
        "directorio:rally",
        "paid-rally:las-villas:base:2:holders:underground:1",
        "cash-transfer:las-villas:directorio:underground:1:to:government:police",
    ]);
    assert_eq!(emptied_exchange.now().owner, Directorio);
    assert!(choice(&emptied_exchange, "paid-rally:exchange:commit").supported);
    emptied_exchange.play(&["paid-rally:exchange:commit"]);

    // 6. Planned March drops its stale group from the touched origin so the player re-plans with
    //    Cash (#802); Muscle and Transport recompute when Cash lands on the planned pieces.
    let mut march = start_with(
        7,
        [false, true, false, false],
        "havana",
        &[(M26_U, 2), (POLICE, 1)],
        &[(POLICE, 1)],
    );
    march.play(&[
        "march",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
    ]);
    assert!(choice(&march, "march:finish").supported);
    march.play(&["cash-transfer:havana:government:police:1:to:26july:underground"]);
    assert_eq!(march.now().owner, M26);
    assert!(
        !march
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:0"),
        "Cash transfer onto planned origin drops stale group"
    );
    assert!(!choice(&march, "march:finish").supported);
    march.play(&[
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0:cash:1:0",
        "march:finish",
    ]);
    let la_habana = march
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "la-habana")
        .unwrap();
    assert!(
        la_habana
            .cash
            .iter()
            .any(|h| h.faction == M26 && h.cash == 1)
    );

    let mut muscle = start_with(
        7,
        [false, false, false, true],
        "santiago",
        &[(POLICE, 1), (M26_U, 1)],
        &[(M26_U, 1)],
    );
    muscle.play(&[
        "syndicate:construct",
        "muscle",
        "muscle:to:havana",
        "muscle:take:santiago:1",
    ]);
    assert!(choice(&muscle, "muscle:commit").supported);
    muscle.play(&["cash-transfer:santiago:26july:underground:1:to:government:police"]);
    assert_eq!(muscle.now().owner, Syndicate);
    let blocked = choice(&muscle, "muscle:commit");
    assert!(!blocked.supported);
    assert!(
        blocked.explanation.contains("Cash"),
        "{}",
        blocked.explanation
    );
    assert!(
        blocked
            .remedies
            .iter()
            .any(|r| r.contains("Government transfers its Cash")),
        "{:?}",
        blocked.remedies
    );
    muscle.play(&["cash-transfer:santiago:government:police:1:to:26july:underground"]);
    assert!(choice(&muscle, "muscle:commit").supported);

    // When Santiago is the only Police origin outside Havana, Cash landing on it leaves no
    // other Police to choose, so `muscle:commit` names only the Cash transfer remedy.
    let mut sole_origin = Start {
        current_card: 7,
        draw_deck: vec![45],
        eligible: [false, false, false, true],
        resources: [10, 10, 10, 15],
        ..Start::standard(1)
    };
    for s in &mut sole_origin.spaces {
        if s.id == "santiago" {
            s.pieces
                .retain(|g| matches!(g.kind, Kind::Base | Kind::Casino));
            s.pieces.push(Group {
                faction: Government,
                kind: Kind::Police,
                state: State::Ordinary,
                count: 1,
            });
            s.pieces.push(Group {
                faction: M26,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 1,
            });
            s.cash.push(CashHolder {
                faction: M26,
                kind: Kind::Guerrilla,
                state: State::Underground,
                cash: 1,
            });
        } else if s.id != "havana" {
            s.pieces
                .retain(|g| !(g.faction == Government && g.kind == Kind::Police));
        }
    }
    let mut sole_muscle = Match::at(sole_origin.game().unwrap());
    sole_muscle.play(&[
        "syndicate:construct",
        "muscle",
        "muscle:to:havana",
        "muscle:take:santiago:1",
        "cash-transfer:santiago:26july:underground:1:to:government:police",
    ]);
    let blocked = choice(&sole_muscle, "muscle:commit");
    assert!(!blocked.supported);
    assert_eq!(blocked.remedies, ["Government transfers its Cash there"]);

    let mut transport = start_with(
        7,
        [true, false, false, false],
        "havana",
        &[(TROOPS, 2), (DR_U, 1)],
        &[(DR_U, 1)],
    );
    transport.play(&["government:assault", "transport", "transport:origin:havana"]);
    assert!(choice(&transport, "transport:move:la-habana:1").supported);
    transport.play(&["cash-transfer:havana:directorio:underground:1:to:government:troops"]);
    assert_eq!(transport.now().owner, Government);
    let blocked = choice(&transport, "transport:move:la-habana:1");
    assert!(!blocked.supported);
    assert!(
        blocked.explanation.contains("Cash"),
        "{}",
        blocked.explanation
    );
    assert!(
        blocked
            .remedies
            .iter()
            .any(|r| r.contains("Government transfers its Cash")),
        "{:?}",
        blocked.remedies
    );
    transport.play(&["cash-transfer:havana:government:troops:1:to:directorio:underground"]);
    assert!(choice(&transport, "transport:move:la-habana:1").supported);

    // 7. Assassinate::Cash: M26's Cash in the space cannot transfer onto the assassinated Troop
    // holder 1, CAN transfer onto Troop holder 2, and Government keeps the Assassinate question.
    let mut assassinate = start_with(
        7,
        [false, false, true, false],
        "camaguey-province",
        &[(DR_U, 2), (TROOPS, 2), (M26_A, 1), (POLICE, 0)],
        &[(TROOPS, 1), (TROOPS, 1), (M26_A, 1)],
    );
    assassinate.play(&[
        "directorio:terror",
        "directorio:assassinate",
        "directorio:assassinate:space:camaguey-province",
        "directorio:assassinate:target:government:troops:1",
    ]);
    assert_eq!(assassinate.now().owner, Government);
    let rev = assassinate.now().revision;
    assert!(
        assassinate
            .now
            .submit(
                M26,
                rev,
                &format!(
                    "{rev}:cash-transfer:camaguey-province:26july:active:1:to:government:troops:1"
                ),
            )
            .is_err()
    );
    assert!(
        choice(
            &assassinate,
            "cash-transfer:camaguey-province:26july:active:1:to:government:troops:2"
        )
        .supported
    );
    assassinate.play(&["cash-transfer:camaguey-province:26july:active:1:to:government:troops:2"]);
    assert_eq!(assassinate.now().owner, Government);

    // When Assassinate's target is the only other piece in the space, the refused Cash-transfer
    // row names Assassinate's Cash question instead of falsely claiming no other piece is there.
    let mut assassinate_alone = start_with(
        7,
        [false, false, true, false],
        "camaguey-province",
        &[(DR_U, 1), (TROOPS, 1)],
        &[(DR_U, 1), (TROOPS, 1)],
    );
    assassinate_alone.play(&[
        "directorio:terror",
        "directorio:assassinate",
        "directorio:assassinate:space:camaguey-province",
        "directorio:assassinate:target:government:troops:1",
    ]);
    let refused = choice(
        &assassinate_alone,
        "cash-transfer:camaguey-province:directorio:underground:1",
    );
    assert!(!refused.supported);
    assert!(
        refused.explanation.contains("Assassinate's target")
            && refused.explanation.contains("comes first"),
        "{}",
        refused.explanation
    );
    assert!(
        !refused.explanation.contains("No other Guerrilla or cube"),
        "{}",
        refused.explanation
    );

    // 8. Shaded Fangio PlaceCash follows partial (stays holder 1) and full (bare Troop) transfers.
    let mut fangio = start_with(
        21,
        [true, false, false, false],
        "havana",
        &[(TROOPS, 1), (POLICE, 1)],
        &[(TROOPS, 2)],
    );
    fangio.play(&[
        "event:shaded",
        "fangio:shaded:cash:havana:government:troops:1",
        "cash-transfer:havana:government:troops:1:to:government:police:amount:1",
    ]);
    assert_eq!(fangio.now().owner, Government);
    fangio.play(&[
        "cash-transfer:havana:government:troops:1:to:government:police:1",
        "fangio:shaded:cash:la-habana:26july:underground",
        "fangio:shaded:commit",
    ]);
    let havana = fangio
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "havana")
        .unwrap();
    assert_eq!(
        havana
            .cash
            .iter()
            .filter(|c| c.kind == Kind::Troops)
            .map(|c| c.cash)
            .sum::<u8>(),
        1
    );
}
