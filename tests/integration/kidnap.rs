//! #63: Kidnap in two steps. Opening shows the stakes and consumes no randomness; the
//! roll commits the die and its proceeds.
//!
//! Expected values come from the Living Rules (March 2019) and #8's accepted
//! position, not from the engine:
//! - R 4.3.3: Kidnap may take place in 1 space selected for Terror that is a City, EC
//!   or has an open Casino and has more 26July Guerrillas than Police. 26July targets
//!   Government in a City or EC (Santiago here). Roll a die and transfer that many
//!   Resources from the target; once it runs out, no more is transferred. So with
//!   Government at G the possible proceeds are `min(d, G)` for d = 1–6: 1–6 at G = 6,
//!   1–2 at G = 2, and only 0 at G = 0. The guaranteed minimum is `min(1, G)`.
//! - R 4.1: Kidnap accompanies Terror; an early roll owes Santiago Terror under the
//!   accepted commitment policy (#8), which also gates the roll on its feasibility.
//! - R 2.3.4, 5.2: after an Operation with Special Activity Directorio may execute card
//!   17's Event, either text.
//! - Going back to the action choice before the first effect is local policy (#58);
//!   the roll is an effect, opening and cancelling are not.
//!
//! The six die faces are #8's recorded shared-RNG faces for those seeds
//! (`tests/integration/terror.rs`), so a cancel that consumed randomness would change them.
use cuba_libre_unfolded::{CARD_17_SHADED, Faction, Game, KidnapStakes, save::Session};

pub(super) fn havana() -> cuba_libre_unfolded::Start {
    use Faction::*;
    use cuba_libre_unfolded::{Kind::*, State::*};
    let mut start = super::m26_march::board(
        &[14, 5],
        &[(
            "havana",
            2,
            &[
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Underground, 1),
                (M26, Guerrilla, Active, 1),
                (Syndicate, Casino, Open, 2),
            ],
        )],
    );
    start.random = 5;
    start.resources = [2, 0, 5, 15];
    start
}

/// R 4.1's zero-Resource example in a City with a choice of targets (R 4.3.3).
/// One Underground and one Active outnumber one Police. Even targeting Government closes
/// one Casino, and Syndicate's other Casino stays open. Seed 5 rolls 3 (#8).
#[test]
fn either_target_in_havana_pays_for_terror_and_one_casino_closes() {
    use super::{any_role::count, m26_march::playing};
    use Faction::*;
    use cuba_libre_unfolded::{
        Kind::Casino,
        State::{Closed, Open},
    };
    let start = havana();
    for (target, balances) in [(Government, [0, 2, 5, 15]), (Syndicate, [2, 3, 5, 12])] {
        let mut game = playing(start.clone());
        game.play(&["terror", &format!("kidnap:havana:{}", target.slug())]);
        let stakes = game.now().kidnap_stakes.as_ref().unwrap();
        assert_eq!((stakes.space.as_str(), stakes.target), ("havana", target));
        assert_eq!(count(&game, "havana", (Syndicate, Casino, Open)), 2);
        game.play(&["kidnap:roll"]);
        assert_eq!(game.now().resources, balances);
        assert_eq!(game.now().owed_terror.as_deref(), Some("havana"));
        assert_eq!(count(&game, "havana", (Syndicate, Casino, Open)), 1);
        assert_eq!(count(&game, "havana", (Syndicate, Casino, Closed)), 1);
        assert!(
            !game
                .now()
                .choices
                .iter()
                .any(|c| c.action().starts_with("kidnap"))
        );
        game.play(&["terror:havana", "terror:finish"]);
        assert_eq!(game.now().resources[M26.index()], balances[M26.index()] - 1);
    }
}

/// R 1.7, 4.3.3, 7.2–3. La Habana's one Guerrilla gains Control when
/// the open Casino closes. The standard three open Casinos become two.
/// Syndicate's 15 Resources can fall to 9–14, so its margin can be -21 to -16.
#[test]
fn closing_the_casino_previews_control_and_standings_without_predicting_the_die() {
    use super::{any_role::offered, shuffled_deck::dealt};
    let mut game = dealt(&[14, 5]);
    game.play(&["terror", "kidnap:la-habana:syndicate"]);
    let preview = offered(&game, "kidnap:roll").preview.as_ref().unwrap();
    assert_eq!(preview.control.len(), 1);
    let change = &preview.control[0];
    assert_eq!(
        (change.space.as_str(), change.from, change.to),
        ("la-habana", None, Some(Faction::M26))
    );
    let text: Vec<_> = preview
        .on_commit
        .iter()
        .map(|item| item.text.as_str())
        .collect();
    assert!(
        text.contains(&"La Habana: none → 26July Control"),
        "{text:?}"
    );
    assert!(
        text.contains(&"Syndicate 3 → 2 (margin -15 → -21 to -16)"),
        "{text:?}"
    );
    assert!(preview.resources.is_empty());
}

/// Santiago's lone Guerrilla cannot outnumber its two Police, and the
/// Guerrillas in Provinces have no open Casino to target (R 4.3.3).
#[test]
fn the_menu_does_not_promise_a_kidnap_where_none_can_open() {
    use super::{
        any_role::offered,
        m26_march::{board, playing},
    };
    let mut game = playing(board(&[14, 5], &[("la-habana", 1, &[])]));
    let option = offered(&game, "terror:kidnap");
    assert!(option.remedies.is_empty());
    assert!(option.explanation.contains("outnumber"));
    assert!(game.now().kidnap_stakes.is_none());
    game.play(&["terror"]);
    assert!(
        !game
            .now()
            .choices
            .iter()
            .any(|c| c.opens_kidnap() && c.supported)
    );
}

pub(super) fn havana_with_two_cash_holders() -> cuba_libre_unfolded::Start {
    use cuba_libre_unfolded::{CashHolder, Group, Kind, State};
    let mut start = havana();
    let city = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    city.pieces.push(Group {
        faction: Faction::Government,
        kind: Kind::Troops,
        state: State::Ordinary,
        count: 2,
    });
    city.cash = vec![
        CashHolder {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1
        };
        2
    ];
    start
}

/// "Transfer 1 Cash marker to a 26July Guerrilla there" (R 4.3.3): Government's other marker stays.
#[test]
fn a_ransom_takes_one_marker_of_two() {
    use super::{any_role::open, m26_march::playing};
    let mut start = havana_with_two_cash_holders();
    start.resources[Faction::M26.index()] = 1;
    let mut game = playing(start);
    game.play(&["terror", "kidnap:havana:government"]);
    assert!(!open(&game, "kidnap:roll"));
    game.play(&["kidnap:ransom:government:troops:1:to:26july:underground"]);
    let havana = game.now().spaces.iter().find(|s| s.id == "havana").unwrap();
    for faction in [Faction::Government, Faction::M26] {
        let held = havana.cash.iter().filter(|held| held.faction == faction);
        assert_eq!(held.map(|held| held.cash).sum::<u8>(), 1, "{faction:?}");
    }
}

/// Kidnap takes Cash from the target that holds some when it is carried out (R 4.3.3), so a transfer
/// after it opens changes the roll to a ransom. The other target still pays by the die.
#[test]
fn a_transfer_after_kidnap_opens_changes_what_it_takes() {
    use super::{any_role::open, m26_march::playing};
    use cuba_libre_unfolded::{CashHolder, Group, Kind, State};
    let mut start = havana();
    let city = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    city.pieces.push(Group {
        faction: Faction::Syndicate,
        kind: Kind::Guerrilla,
        state: State::Underground,
        count: 1,
    });
    city.cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    });
    // A ransom brings no Resources, so 26July needs its own for the Terror.
    start.resources[Faction::M26.index()] = 1;
    let ransom = "kidnap:ransom:syndicate:underground:1:to:26july:underground";
    let stakes = |game: &super::random_play::Match| {
        game.now().kidnap_stakes.as_ref().map(|stakes| stakes.cash)
    };
    let mut game = playing(start);
    game.play(&["terror", "kidnap:havana:syndicate"]);
    assert_eq!((open(&game, "kidnap:roll"), stakes(&game)), (true, Some(0)));
    game.play(&["cash-transfer:havana:government:police:1:to:syndicate:underground"]);
    assert_eq!(
        (open(&game, "kidnap:roll"), stakes(&game)),
        (false, Some(1))
    );
    assert!(open(&game, ransom));
    game.play(&["kidnap:cancel", "kidnap:havana:government"]);
    assert_eq!((open(&game, "kidnap:roll"), stakes(&game)), (true, Some(0)));
    assert!(!open(&game, ransom));
}

/// R 3.3.4, 4.3.3. An EC costs nothing even on a roll that pays nothing.
/// A Province with only a closed Casino has no target.
#[test]
fn an_empty_government_still_allows_the_free_economic_center() {
    use super::{
        any_role::open,
        m26_march::{board, playing},
    };
    use Faction::*;
    use cuba_libre_unfolded::{Kind::*, State::*};
    let hidden = (M26, Guerrilla, Underground, 1);
    let mut start = board(
        &[14, 5],
        &[
            ("ec-oriente-sierra", 0, &[hidden]),
            ("la-habana", 1, &[hidden, (Syndicate, Casino, Closed, 1)]),
            ("santiago", 1, &[hidden]),
        ],
    );
    start.resources = [0; 4];
    let mut game = playing(start);
    game.play(&["terror"]);
    assert!(!open(&game, "kidnap:santiago:government"));
    assert!(
        !game
            .now()
            .choices
            .iter()
            .any(|c| c.opens_kidnap() && c.space() == Some("la-habana"))
    );
    game.play(&["kidnap:ec-oriente-sierra:government", "kidnap:roll"]);
    assert_eq!(game.now().resources, [0; 4]);
    assert_eq!(game.now().owed_terror.as_deref(), Some("ec-oriente-sierra"));
    assert!(!open(&game, "terror:finish"));
    game.play(&["terror:ec-oriente-sierra", "terror:finish"]);
}

/// Removing Santiago's only Guerrilla loses that target alone. The sole remaining
/// row still names La Habana in its stakes even though its action id shortens.
#[test]
fn removing_one_target_keeps_the_other_in_the_preview_and_in_play() {
    use super::{
        any_role::offered,
        m26_march::{board, playing},
    };
    use cuba_libre_unfolded::{Kind::Guerrilla, State::Underground};
    let mut game = playing(board(
        &[14, 5],
        &[("santiago", 1, &[(Faction::M26, Guerrilla, Underground, 1)])],
    ));
    game.play(&["terror", "remove"]);
    let remove = "remove:santiago:underground:1";
    let preview = offered(&game, remove).preview.as_ref().unwrap();
    let lost: Vec<_> = preview
        .unavailable
        .iter()
        .filter(|u| u.choice.starts_with("kidnap"))
        .collect();
    assert_eq!(lost.len(), 1);
    assert_eq!(lost[0].choice, "kidnap:santiago:government");
    game.play(&[remove, "done-removal", "kidnap"]);
    let stakes = game.now().kidnap_stakes.as_ref().unwrap();
    assert_eq!(
        (stakes.space.as_str(), stakes.target),
        ("la-habana", Faction::Syndicate)
    );
}

/// A Province with an open Casino has only a Syndicate target. The last Underground
/// Guerrilla flips before Kidnap, but still outnumbers zero Police. Seed 5 rolls 3,
/// of which 26July can keep just the 1 it spent on Terror (R 1.8, 4.3.3).
#[test]
fn after_terror_syndicate_pays_even_the_excess() {
    use super::m26_march::playing;
    let mut start = havana();
    start.resources[1] = 49;
    let mut game = playing(start);
    game.play(&["terror", "terror:la-habana"]);
    let mut here = game
        .now()
        .choices
        .iter()
        .filter(|c| c.opens_kidnap() && c.space() == Some("la-habana"));
    assert_eq!(here.next().unwrap().action(), "kidnap:la-habana:syndicate");
    assert!(here.next().is_none());
    game.play(&["kidnap:la-habana:syndicate", "kidnap:roll"]);
    let view = game.now();
    let roll = view.kidnap.as_ref().unwrap();
    assert_eq!((roll.die, roll.proceeds, roll.lost()), (3, 3, 2));
    assert!(roll.closed_casino);
    assert_eq!(view.resources, [2, 49, 5, 12]);
    assert_eq!(view.owed_terror, None);
    game.play(&["terror:finish"]);
}

/// R 2.3.7, 4.1. Play a second Kidnap after sitting out card 5. Reopen at
/// each decision, including each choice of target and both completed rolls.
#[test]
fn another_card_allows_another_kidnap_and_remembers_its_own_target() {
    use super::session::act;
    let mut start = havana();
    start.draw_deck = vec![5, 17, 1];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("two.json");
    let mut session = Session::create_from(&path, start).unwrap();
    for action in [
        "terror",
        "kidnap:havana:government",
        "kidnap:roll",
        "terror:havana",
        "terror:finish",
        "government:pass",
        "directorio:pass",
        "syndicate:pass",
        "advance-card",
        "government:pass",
        "directorio:pass",
        "syndicate:pass",
        "advance-card",
        "terror",
        "terror:santiago:opposition",
        "kidnap:la-habana:syndicate",
        "kidnap:roll",
        "terror:la-habana",
        "terror:finish",
    ] {
        act(&mut session, action);
        let view = session.observe();
        drop(session);
        session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), view, "{action}");
        if action == "kidnap:roll" {
            let roll = view.kidnap.unwrap();
            let expected = match view.current_card {
                14 => ("havana", Faction::Government),
                17 => ("la-habana", Faction::Syndicate),
                card => panic!("unexpected Kidnap on {card}"),
            };
            assert_eq!((roll.space.as_str(), roll.target), expected);
        }
    }
}

fn choose(game: &mut Game, action: &str) {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|c| c.id == id)
        .map_or(view.owner, |c| c.owner);
    game.submit(owner, view.revision, &id)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
}

fn transfer(game: &mut Game, giver: Faction, recipient: Faction, amount: u8) {
    choose(game, "transfer");
    if giver == Faction::M26 {
        choose(game, &format!("give:{}:{amount}", recipient.index()));
    } else {
        choose(game, &format!("ask:{}:{amount}", giver.index()));
        choose(game, &format!("authorize:{amount}"));
    }
}

fn ids(game: &Game) -> Vec<String> {
    let view = game.observe();
    view.choices
        .iter()
        .map(|c| c.id.split_once(':').unwrap().1.to_owned())
        .collect()
}

fn stakes(game: &Game, action: &str) -> (KidnapStakes, Vec<String>) {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    let choice = view.choices.iter().find(|c| c.id == id).unwrap();
    let preview = choice.preview.clone().unwrap_or_else(|| panic!("{id}"));
    assert!(
        preview.resources.is_empty(),
        "no future result: {preview:?}"
    );
    (
        preview.kidnap.unwrap(),
        preview.notes.into_iter().map(String::from).collect(),
    )
}

/// Everything except the revision, which every published decision advances.
fn unrevised(game: &Game) -> serde_json::Value {
    let mut value = serde_json::to_value(game).unwrap();
    value["revision"] = 0.into();
    value
}

#[test]
fn opening_shows_the_stakes_and_cancelling_changes_neither_state_nor_randomness() {
    let mut game = crate::terror_chosen(Game::opening());
    let before = game.clone();
    let (open, notes) = stakes(&game, "kidnap");
    assert_eq!(game, before, "reading the preview changed the match");
    assert_eq!(open.target, Faction::Government);
    assert_eq!(open.space, "santiago");
    assert_eq!(open.target_resources, 6);
    assert_eq!(open.proceeds, [1, 2, 3, 4, 5, 6]);
    assert_eq!(open.minimum, 1);
    assert!(open.owes_terror);
    let notes = notes.join(" ");
    assert!(notes.contains("accepted commitment policy"), "{notes}");
    assert!(notes.contains(CARD_17_SHADED), "{notes}");
    assert!(notes.contains("R 2.3.4, 5.2"), "{notes}");

    choose(&mut game, "kidnap");
    let opened = game.observe();
    assert!(opened.kidnap_open);
    assert_eq!(opened.kidnap, None);
    assert_eq!(game.random_state(), before.random_state());
    assert_eq!(opened.resources, [6, 0, 5, 15]);
    // While open, only the roll and the cancel are offered.
    assert_eq!(ids(&game), ["kidnap:roll", "kidnap:cancel"]);
    let (roll, _) = stakes(&game, "kidnap:roll");
    assert_eq!(roll, open);
    assert!(opened.choices.iter().all(|c| c.owner == Faction::M26));

    choose(&mut game, "kidnap:cancel");
    assert_eq!(unrevised(&game), unrevised(&before));
    assert_eq!(game.random_state(), before.random_state());
    assert!(!game.observe().kidnap_open);
}

#[test]
fn the_preview_never_shows_a_future_result() {
    // Seeds 19 and 1 roll 1 and 6 (#8): their previews must not differ.
    let low = crate::terror_chosen(Game::opening_with_seed(19));
    let high = crate::terror_chosen(Game::opening_with_seed(1));
    let preview = |game: &Game| {
        let view = game.observe();
        view.choices
            .iter()
            .find(|c| c.id.ends_with(":kidnap"))
            .unwrap()
            .preview
            .clone()
    };
    assert_eq!(preview(&low), preview(&high));
    let (mut low, mut high) = (low, high);
    choose(&mut low, "kidnap");
    choose(&mut high, "kidnap");
    let roll = |game: &Game| {
        let view = game.observe();
        view.choices
            .iter()
            .find(|c| c.id.ends_with(":kidnap:roll"))
            .unwrap()
            .preview
            .clone()
    };
    assert_eq!(roll(&low), roll(&high));
}

#[test]
fn all_six_faces_from_8_hold_after_opening_and_cancelling_first() {
    for (seed, die) in [(19, 1), (0, 2), (5, 3), (3, 4), (2, 5), (1, 6)] {
        let mut game = crate::terror_chosen(Game::opening_with_seed(seed));
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:cancel");
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:roll");
        let view = game.observe();
        let rolled = view.kidnap.as_ref().unwrap();
        assert_eq!((rolled.die, rolled.proceeds), (die, die), "seed {seed}");
        assert_eq!(view.resources, [6 - die, die, 5, 15]);
        assert_eq!(view.owed_terror.as_deref(), Some("santiago"));
        assert!(!view.kidnap_open);
        // The roll is committed once: no second open or roll is offered.
        assert!(
            !ids(&game)
                .iter()
                .any(|id| id == "kidnap" || id.starts_with("kidnap:"))
        );
    }
}

#[test]
fn the_range_follows_governments_current_resources_down_to_zero() {
    // Government gives 4: 2 left, so a die takes 1 or 2 (R 4.3.3).
    let mut game = crate::terror_chosen(Game::opening_with_seed(1)); // #8's face 6
    transfer(&mut game, Faction::Government, Faction::M26, 4);
    let (two, _) = stakes(&game, "kidnap");
    assert_eq!(
        (two.target_resources, two.proceeds.clone(), two.minimum),
        (2, vec![1, 2], 1)
    );

    // Government gives away its whole balance: nothing to take, minimum 0.
    let mut game = crate::terror_chosen(Game::opening_with_seed(1));
    transfer(&mut game, Faction::Government, Faction::M26, 6);
    let (zero, _) = stakes(&game, "kidnap");
    assert_eq!(
        (zero.target_resources, zero.proceeds, zero.minimum),
        (0, vec![0], 0)
    );
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    let view = game.observe();
    let rolled = view.kidnap.as_ref().unwrap();
    assert_eq!((rolled.die, rolled.proceeds), (6, 0));
    assert_eq!(view.resources, [0, 6, 5, 15]);
}

#[test]
fn after_santiago_terror_the_roll_commits_nothing_further() {
    let mut game = crate::terror_chosen(Game::opening());
    transfer(&mut game, Faction::Directorio, Faction::M26, 1);
    choose(&mut game, "terror:santiago:opposition");
    let (late, notes) = stakes(&game, "kidnap");
    assert!(!late.owes_terror);
    assert!(!notes.join(" ").contains("accepted commitment policy"));
}

/// #75: the outnumbering terms give Santiago's 26July Guerrillas by state, as they
/// stand: #8's position has 2 Underground; a removal leaves 1; Santiago's Terror flips
/// 1 to Active (R 3.3.4). Police are 1 throughout.
#[test]
fn the_outnumbering_terms_count_guerrillas_by_their_state() {
    let kidnap = |game: &Game| {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.id.ends_with(":kidnap"))
            .unwrap()
            .explanation
    };
    let game = crate::terror_chosen(Game::opening());
    assert!(
        kidnap(&game).starts_with("2 Underground Guerrillas vs 1 Police; must outnumber."),
        "{}",
        kidnap(&game)
    );
    let mut removed = crate::terror_chosen(Game::opening());
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        choose(&mut removed, action);
    }
    choose(&mut removed, "remove");
    choose(&mut removed, "remove:santiago:underground:1");
    choose(&mut removed, "done-removal");
    assert!(
        kidnap(&removed).starts_with("1 Underground Guerrilla vs 1 Police; must outnumber."),
        "{}",
        kidnap(&removed)
    );
    let mut resolved = crate::terror_chosen(Game::opening());
    transfer(&mut resolved, Faction::Government, Faction::M26, 1);
    choose(&mut resolved, "terror:santiago:opposition");
    assert!(
        kidnap(&resolved)
            .starts_with("2 Guerrillas (1 Active, 1 Underground) vs 1 Police; must outnumber."),
        "{}",
        kidnap(&resolved)
    );
}

/// #75: with Government and 26July both at 0, a Resource transfer to 26July is the
/// one in-task step that guarantees Santiago's payment, so it is Kidnap's remedy. With
/// a Guerrilla removed, nothing here restores outnumbering, so there is none.
#[test]
fn kidnap_s_only_remedy_is_a_transfer_that_funds_its_commitment() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(5));
    transfer(&mut game, Faction::Government, Faction::M26, 6);
    transfer(&mut game, Faction::M26, Faction::Directorio, 6);
    let remedies = |game: &Game| {
        let v = game.observe();
        let k = v
            .choices
            .into_iter()
            .find(|c| c.id.ends_with(":kidnap"))
            .unwrap();
        (k.supported, k.remedies)
    };
    assert_eq!(
        remedies(&game),
        (false, vec!["Request a Resource transfer".to_owned()])
    );
    transfer(&mut game, Faction::Directorio, Faction::M26, 1);
    assert_eq!(remedies(&game), (true, vec![]));
    let mut removed = crate::terror_chosen(Game::opening());
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        choose(&mut removed, action);
    }
    choose(&mut removed, "remove");
    choose(&mut removed, "remove:santiago:underground:1");
    choose(&mut removed, "done-removal");
    assert_eq!(remedies(&removed), (false, vec![]));
}

#[test]
fn the_feasibility_and_outnumbering_refusals_are_unchanged_and_open_nothing() {
    // Government and 26July both at 0: an early roll could not pay Santiago.
    let mut game = crate::terror_chosen(Game::opening_with_seed(5));
    transfer(&mut game, Faction::Government, Faction::M26, 6);
    transfer(&mut game, Faction::M26, Faction::Directorio, 6);
    let before = game.clone();
    let v = game.observe();
    let kidnap = v
        .choices
        .iter()
        .find(|c| c.id.ends_with(":kidnap"))
        .unwrap();
    assert!(!kidnap.supported);
    assert!(kidnap.preview.is_none());
    assert!(
        kidnap.explanation.contains("guaranteed payment"),
        "{}",
        kidnap.explanation
    );
    let id = format!("{}:kidnap", v.revision);
    assert_eq!(
        game.submit(Faction::M26, v.revision, &id),
        Err(format!(
            "{} Remedies: Request a Resource transfer.",
            kidnap.explanation
        ))
    );
    assert_eq!(game, before);

    // One Santiago Guerrilla removed: 1 does not outnumber 1 Police.
    let mut game = crate::terror_chosen(Game::opening());
    // A removal waits for the Resource Terror's first space needs (#563).
    for action in ["transfer", "ask:3:1", "authorize:1"] {
        choose(&mut game, action);
    }
    choose(&mut game, "remove");
    choose(&mut game, "remove:santiago:underground:1");
    choose(&mut game, "done-removal");
    let before = game.clone();
    let v = game.observe();
    let kidnap = v
        .choices
        .iter()
        .find(|c| c.id.ends_with(":kidnap"))
        .unwrap();
    assert!(!kidnap.supported);
    assert!(
        kidnap.explanation.contains("must outnumber"),
        "{}",
        kidnap.explanation
    );
    let id = format!("{}:kidnap", v.revision);
    assert!(game.submit(Faction::M26, v.revision, &id).is_err());
    assert_eq!(game, before);
}

#[test]
fn while_open_other_steps_and_stale_or_foreign_submissions_are_refused() {
    let mut game = crate::terror_chosen(Game::opening());
    choose(&mut game, "kidnap");
    let before = game.clone();
    let r = game.observe().revision;
    for (owner, id) in [
        (Faction::M26, format!("{r}:terror:santiago:opposition")),
        (Faction::M26, format!("{r}:transfer")),
        (Faction::M26, format!("{r}:terror:finish")),
        (Faction::M26, format!("{r}:back-to-choice")),
        (Faction::M26, format!("{r}:kidnap")),
        (Faction::M26, format!("{}:kidnap:roll", r - 1)),
        (Faction::Government, format!("{r}:kidnap:roll")),
    ] {
        assert!(game.submit(owner, r, &id).is_err(), "accepted {id}");
        assert_eq!(game, before, "{id}");
    }
}

#[test]
fn opening_and_cancelling_is_no_effect_for_going_back_but_the_roll_is() {
    let mut game = Game::opening();
    choose(&mut game, "terror");
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:cancel");
    assert!(ids(&game).contains(&"back-to-choice".to_owned()));
    let (_, notes) = stakes(&game, "kidnap");
    assert!(notes.join(" ").contains("first effect"), "{notes:?}");
    choose(&mut game, "back-to-choice");
    choose(&mut game, "terror");
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    assert!(!ids(&game).contains(&"back-to-choice".to_owned()));
}

#[test]
fn an_opened_kidnap_and_a_committed_roll_survive_restart_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kidnap.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let act = |session: &mut Session, action: &str| {
        let v = session.observe();
        session
            .submit(
                Faction::M26,
                v.revision,
                &format!("{}:{action}", v.revision),
            )
            .unwrap();
    };
    act(&mut session, "terror");
    let random = session.game().random_state();
    act(&mut session, "kidnap");
    let opened = session.observe();
    assert!(opened.kidnap_open);
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), opened);
    assert_eq!(session.game().random_state(), random);
    act(&mut session, "kidnap:roll");
    let rolled = session.observe();
    let consumed = session.game().random_state();
    assert_ne!(consumed, random);
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), rolled);
    assert_eq!(session.game().random_state(), consumed);
    let bytes = std::fs::read(&path).unwrap();
    let r = opened.revision;
    assert!(
        session
            .submit(Faction::M26, r, &format!("{r}:kidnap:roll"))
            .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(session.observe(), rolled);
}

#[test]
fn admission_refuses_an_impossible_opened_kidnap() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("open.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in ["terror", "kidnap"] {
        let v = session.observe();
        session
            .submit(
                Faction::M26,
                v.revision,
                &format!("{}:{action}", v.revision),
            )
            .unwrap();
    }
    let record: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        record["payload"]["position"]["operations"][0]["steps"]["Terror"]["activity"]["Kidnap"]["Open"]
            ["space"],
        "santiago"
    );
    let reseal = |record: &serde_json::Value| {
        let identity = serde_json::from_value(record["identity"].clone()).unwrap();
        unfolded_record_replacement::save::seal(&identity, &record["payload"])
    };
    let mut cases = vec![];
    let mut altered = record.clone();
    altered["payload"]["position"]["transfer"] =
        serde_json::json!({"Selecting": {"faction": Faction::M26}});
    cases.push(altered); // open beside a transfer
    let mut altered = record.clone();
    altered["payload"]["position"]["removal"] =
        serde_json::json!({"Selecting": {"faction": Faction::M26}});
    cases.push(altered); // open beside a removal
    for altered in cases {
        let bytes = reseal(&altered);
        std::fs::write(&path, &bytes).unwrap();
        assert!(Session::open(&path, None).is_err(), "admitted {altered}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
}

/// #74: the die presentation chooses its tumble from the revision the roll created,
/// so the roll saves it. Opening and cancelling advance the revision like any decision;
/// the roll's own revision is the one after the submitted `kidnap:roll`.
#[test]
fn the_roll_saves_the_revision_it_created_and_a_restart_keeps_it() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(5));
    choose(&mut game, "kidnap"); // revision 1 -> 2
    choose(&mut game, "kidnap:cancel"); // 2 -> 3
    choose(&mut game, "kidnap"); // 3 -> 4
    choose(&mut game, "kidnap:roll"); // 4 -> 5
    let view = game.observe();
    assert_eq!(view.revision, 5);
    assert_eq!(view.kidnap.as_ref().unwrap().revision, 5);
    choose(&mut game, "terror:santiago:opposition");
    assert_eq!(game.observe().kidnap.as_ref().unwrap().revision, 5);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for (revision, action) in [(0, "0:terror"), (1, "1:kidnap"), (2, "2:kidnap:roll")] {
        session.submit(Faction::M26, revision, action).unwrap();
    }
    let rolled = session.observe();
    assert_eq!(rolled.kidnap.as_ref().unwrap().revision, 3);
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), rolled);
}

/// Spec #353: Kidnap's roll result is an ON COMMIT item before the roll and a DONE
/// item once rolled. Expected from R 4.3.3 and #8's faces: Government has 6, so the
/// die takes 1–6, at least 1; seed 3 rolls 4, so Government pays 4.
/// Rolling before Santiago's Terror reserves its Resource and Guerrilla (#8's
/// commitment policy), which opening does not.
#[test]
fn the_roll_is_an_on_commit_item_before_and_a_done_item_after() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(3));
    let items = |game: &Game, action: &str| -> Vec<String> {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let choice = view.choices.iter().find(|c| c.id == id).unwrap();
        let preview = choice.preview.as_ref().unwrap();
        preview.on_commit.iter().map(|i| i.text.clone()).collect()
    };
    // Opening rolls nothing, so it commits no item.
    assert!(items(&game, "kidnap").is_empty());
    choose(&mut game, "kidnap");
    assert_eq!(
        items(&game, "kidnap:roll"),
        [
            "26July takes 1–6 Resources from Government by the die, at least 1",
            "1 Resource and Santiago de Cuba's last Underground Guerrilla reserved for its Terror (accepted commitment policy, local)",
        ]
    );
    let (_, notes) = stakes(&game, "kidnap:roll");
    let notes = notes.join(" ");
    assert!(
        notes.contains("Finish Terror is refused until it resolves"),
        "{notes}"
    );
    assert!(!notes.contains("stay reserved"), "{notes}");
    choose(&mut game, "kidnap:roll");
    let rolled = game.observe().kidnap.unwrap();
    assert_eq!(
        rolled.done("Santiago de Cuba").text,
        "Kidnap in Santiago de Cuba · rolled 4 · Government paid 4 Resources"
    );

    // After Santiago's Terror the roll owes nothing: only the proceeds, here 1–2 once
    // Government has given 4 away.
    let mut late = crate::terror_chosen(Game::opening_with_seed(1));
    transfer(&mut late, Faction::Government, Faction::M26, 4);
    choose(&mut late, "terror:santiago:opposition");
    choose(&mut late, "kidnap");
    assert_eq!(
        items(&late, "kidnap:roll"),
        ["26July takes 1–2 Resources from Government by the die, at least 1"]
    );
}
