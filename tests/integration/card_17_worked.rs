//! #561: positions of card 17 worked by hand from the March 2019 Living Rules, each written
//! down before the game was run. `card_17_whole` checks that every choice family is played;
//! these check what some of them give on a board that earlier choices changed.
//!
//! The prepared opening: Resources Government 6, 26July 0, Directorio 5, Syndicate 15; the
//! board is in `card_17_whole`'s heading. Available (R p. 20's chart less the map): 12
//! 26July Guerrillas and 3 Bases, 12 Directorio Guerrillas, 3 Troops and 8 Police, 7
//! Casinos. US Alliance Firm: a Government space costs 2 (R 6.3.1).
use super::{
    card_17_advance::advance_to_pact,
    session::{act, refused, refused_action},
};
use cuba_libre_unfolded::{Faction, Kind, Observation, State, save::Session};
use std::{collections::BTreeSet, path::PathBuf};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Base, Casino, Guerrilla, Police, Troops};
use State::{Active, Underground};

/// A match with `actions` played, and its save.
fn played(actions: &[&str]) -> (tempfile::TempDir, PathBuf, Session) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("worked.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    play(&mut session, actions);
    (dir, path, session)
}

fn play(session: &mut Session, actions: &[&str]) {
    for action in actions {
        act(session, action);
    }
}

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|c| c.supported && c.action() == action)
}

/// What `start` may be followed by among the choices that can be made now.
fn options(view: &Observation, start: &str) -> BTreeSet<String> {
    let choices = view.choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(start))
        .map(str::to_owned)
        .collect()
}

fn set<const N: usize>(names: [&str; N]) -> BTreeSet<String> {
    names.map(str::to_owned).into()
}

/// How many of a faction's pieces of one kind, in one state or any, are in a space.
fn pieces(
    view: &Observation,
    space: &str,
    faction: Faction,
    kind: Kind,
    state: Option<State>,
) -> u8 {
    let space = view.spaces.iter().find(|s| s.id == space).unwrap();
    let groups = space.pieces.iter();
    groups
        .filter(|g| g.faction == faction && g.kind == kind && state.is_none_or(|s| g.state == s))
        .map(|g| g.count)
        .sum()
}

fn available(view: &Observation, faction: Faction, kind: Kind) -> u8 {
    let groups = view.available.iter();
    groups
        .filter(|g| g.faction == faction && g.kind == kind)
        .map(|g| g.count)
        .sum()
}

/// 26July's Rally with Infiltrate gives it a second Base space and Guerrillas at the first,
/// so the free Rally that Directorio then grants has choices the opening's has not.
///
/// R 3.3.1: Santiago's 2 Guerrillas become a Base (1 Resource); Sierra Maestra takes 3 of
/// the 4 its Base and Population 1 allow (1 Resource). R 4.3.1: Santiago is Neutral and
/// borders Underground Guerrillas in Sierra Maestra, and its Police goes before its Troops.
/// The free Rally (R 3.1.2) is in each of the two Base spaces. Up to 2 x 1 Base + 2 x
/// Population 1 = 4 may be placed in either; only Sierra Maestra has 2 Guerrillas to
/// replace, and room for a 2nd Base (R 1.4.2). No Guerrilla is Active, so there is none to
/// flip.
#[test]
fn a_rally_with_infiltrate_changes_what_the_free_rally_offers() {
    let (_dir, _, opening) = played(&["event:unshaded", "rally:beneficiary:26july"]);
    assert_eq!(
        options(&opening.observe(), "rally:"),
        set([
            "sierra-maestra:place:0",
            "sierra-maestra:place:1",
            "sierra-maestra:place:2",
            "sierra-maestra:place:3",
            "sierra-maestra:place:4",
        ])
    );

    let (_dir, path, mut session) = played(&[
        "rally",
        "transfer",
        "ask:3:2",
        "authorize:2",
        "paid-rally:santiago:base:2",
        "paid-rally:sierra-maestra:place:3",
        "infiltrate",
        "infiltrate:santiago:replace",
        "paid-rally:finish",
        "event:unshaded",
        "rally:beneficiary:26july",
    ]);
    let free = session.observe();
    assert_eq!(free.resources, [6, 0, 5, 13]);
    assert_eq!(pieces(&free, "santiago", M26, Base, None), 1);
    assert_eq!(
        pieces(&free, "santiago", M26, Guerrilla, Some(Underground)),
        1
    );
    assert_eq!(pieces(&free, "santiago", Government, Police, None), 0);
    assert_eq!(pieces(&free, "santiago", Government, Troops, None), 2);
    assert_eq!(pieces(&free, "sierra-maestra", M26, Guerrilla, None), 3);
    assert_eq!(available(&free, M26, Guerrilla), 10);
    assert_eq!(available(&free, M26, Base), 2);
    assert_eq!(available(&free, Government, Police), 9);
    assert_eq!(
        options(&free, "rally:"),
        set([
            "santiago:place:0",
            "santiago:place:1",
            "santiago:place:2",
            "santiago:place:3",
            "santiago:place:4",
            "sierra-maestra:place:0",
            "sierra-maestra:place:1",
            "sierra-maestra:place:2",
            "sierra-maestra:place:3",
            "sierra-maestra:place:4",
            "sierra-maestra:base:2",
        ])
    );

    play(
        &mut session,
        &["rally:sierra-maestra:base:2", "rally:santiago:place:4"],
    );
    // Two factions have acted: the card is over. Neither the free Rally nor the grant costs
    // Resources, and Government and Syndicate stay Eligible (R 2.3.7, 5.5).
    let pact = advance_to_pact(&mut session, &path, &[Government, Syndicate]);
    assert_eq!(pact.resources, [6, 0, 5, 13]);
    assert_eq!(pieces(&pact, "sierra-maestra", M26, Base, None), 2);
    assert_eq!(pieces(&pact, "sierra-maestra", M26, Guerrilla, None), 1);
    assert_eq!(pieces(&pact, "santiago", M26, Base, None), 1);
    assert_eq!(
        pieces(&pact, "santiago", M26, Guerrilla, Some(Underground)),
        5
    );
    assert_eq!(available(&pact, M26, Guerrilla), 8);
    assert_eq!(available(&pact, M26, Base), 1);
}

/// 26July's March brings two origins into Sierra Maestra for 1 Resource, "per final
/// destination" (R 3.3.2). At Active Opposition nothing Activates. Infiltrate removes
/// Santiago's Police, and Directorio's Pass hands the Event to Government. The free Rally
/// may then replace 2 of the 3 Guerrillas or place up to 4.
#[test]
fn a_march_with_infiltrate_changes_what_the_free_rally_offers() {
    let (_dir, path, mut session) = played(&[
        "march",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:2:0",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:santiago:remove",
        "march:finish",
        "directorio:pass",
        "event:unshaded",
        "rally:beneficiary:26july",
    ]);
    let free = session.observe();
    assert_eq!(free.resources, [6, 0, 6, 14]);
    assert_eq!(pieces(&free, "santiago", M26, Guerrilla, None), 0);
    assert_eq!(pieces(&free, "santiago", Government, Police, None), 0);
    assert_eq!(pieces(&free, "oriente", M26, Guerrilla, None), 0);
    let sierra =
        |view: &Observation| pieces(view, "sierra-maestra", M26, Guerrilla, Some(Underground));
    assert_eq!(sierra(&free), 3);
    assert_eq!(
        options(&free, "rally:"),
        set([
            "sierra-maestra:place:0",
            "sierra-maestra:place:1",
            "sierra-maestra:place:2",
            "sierra-maestra:place:3",
            "sierra-maestra:place:4",
            "sierra-maestra:base:2",
        ])
    );
    act(&mut session, "rally:sierra-maestra:place:4");
    let pact = advance_to_pact(&mut session, &path, &[Directorio, Syndicate]);
    assert_eq!(pact.resources, [6, 0, 6, 14]);
    assert_eq!(sierra(&pact), 7);
    assert_eq!(available(&pact, M26, Guerrilla), 8);
    assert_eq!(available(&pact, Government, Police), 9);
}

/// "All 26July Guerrillas Active. 26July Ineligible through next card": wherever 26July's
/// March and Infiltrate have put them, an Economic Center too.
#[test]
fn the_shaded_text_activates_26julys_guerrillas_where_they_marched() {
    let (_dir, path, mut session) = played(&[
        "march",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:2:0",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:santiago:replace",
        "march:finish",
    ]);
    let groups = [
        ("sierra-maestra", 2),
        ("ec-oriente-sierra", 1),
        ("santiago", 1),
    ];
    let moved = session.observe();
    for (space, count) in groups {
        let hidden = pieces(&moved, space, M26, Guerrilla, Some(Underground));
        assert_eq!(hidden, count, "{space}");
    }
    play(&mut session, &["event:shaded", "resolve-shaded"]);
    let pact = advance_to_pact(&mut session, &path, &[Government, Syndicate]);
    for (space, count) in groups {
        assert_eq!(
            pieces(&pact, space, M26, Guerrilla, Some(Active)),
            count,
            "{space}"
        );
        assert_eq!(pieces(&pact, space, M26, Guerrilla, None), count, "{space}");
    }
    // The March to Sierra Maestra cost 1 and the Economic Center nothing.
    assert_eq!(pact.resources, [6, 0, 5, 14]);
    let restriction = pact.eligibility.event_restriction.unwrap();
    assert_eq!((restriction.faction, restriction.through_card), (M26, 18));
}

/// R 1.4.1: Directorio returns Havana's 2 Guerrillas while it executes Terror, and R 3.3.4
/// leaves it only Camagüey Province, whose Passive Opposition its Terror makes Neutral.
#[test]
fn directorios_removal_leaves_its_terror_one_space() {
    let (_dir, _, mut session) = played(&["pass", "directorio:terror"]);
    assert_eq!(
        options(&session.observe(), "directorio:terror:"),
        set(["havana", "camaguey-province"])
    );
    play(
        &mut session,
        &["remove", "remove:havana:underground:2", "done-removal"],
    );
    let removed = session.observe();
    assert_eq!(available(&removed, Directorio, Guerrilla), 14);
    assert_eq!(removed.resources, [6, 1, 5, 15]);
    assert_eq!(
        options(&removed, "directorio:terror:"),
        set(["camaguey-province"])
    );
    act(&mut session, "directorio:terror:camaguey-province");
    let after = session.observe();
    assert_eq!(after.resources, [6, 1, 4, 15]);
    let camaguey = after.spaces.iter().find(|s| s.id == "camaguey-province");
    let camaguey = camaguey.unwrap();
    assert_eq!((camaguey.support, camaguey.terror), (0, 1));
}

/// R 6.3.2: Civic Action needs "both Troops and Police". Returning Camagüey City's only
/// Troop during Train closes it there, and leaves its 2 Police for a Base (R 3.2.1).
#[test]
fn governments_removal_closes_civic_action_and_leaves_a_base() {
    let (_dir, _, mut session) = played(&[
        "pass",
        "directorio:pass",
        "government:train",
        "train:select:camaguey-city",
        "train:place:confirm",
    ]);
    let trained = session.observe();
    assert_eq!(trained.resources, [4, 1, 6, 15]);
    assert!(offered(&trained, "train:followup:civic-action"));
    play(
        &mut session,
        &["remove", "remove:camaguey-city:troops:1", "done-removal"],
    );
    let removed = session.observe();
    assert_eq!(available(&removed, Government, Troops), 4);
    assert!(!offered(&removed, "train:followup:civic-action"));
    play(
        &mut session,
        &["train:followup:base", "train:base:space:camaguey-city"],
    );
    assert_eq!(options(&session.observe(), "train:base:mix:"), set(["2p"]));
    act(&mut session, "train:base:mix:2p");
    let based = session.observe();
    assert_eq!(pieces(&based, "camaguey-city", Government, Base, None), 1);
    assert_eq!(pieces(&based, "camaguey-city", Government, Police, None), 0);
    assert_eq!(available(&based, Government, Police), 10);
    // The Base is free (R 3.2.1 charges only the selected space).
    assert_eq!(based.resources, [4, 1, 6, 15]);
}

/// R 3.3.5: Construct needs a space that Government or Syndicate Controls, and R 1.7 counts
/// only open Casinos. Syndicate alone holds Pinar del Río and La Habana, each by 1 Casino.
/// It returns the first and closes the second, so it Controls neither; Government still
/// Controls Havana, where Syndicate closes its Casino and may open it again.
#[test]
fn syndicates_casino_removals_change_where_it_may_construct() {
    let (_dir, _, mut session) = played(&[
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
    ]);
    assert_eq!(
        options(&session.observe(), "construct:"),
        set([
            "havana:place",
            "camaguey-city:place",
            "santiago:place",
            "las-villas:place",
            "pinar-del-rio:place",
            "la-habana:place",
        ])
    );
    play(
        &mut session,
        &[
            "remove",
            "remove:pinar-del-rio:open-casino:1",
            "close-casino:la-habana:open-casino:1",
            "close-casino:havana:open-casino:1",
            "done-removal",
        ],
    );
    let managed = session.observe();
    assert_eq!(available(&managed, Syndicate, Casino), 8);
    assert_eq!(
        options(&managed, "construct:"),
        set([
            "havana:place",
            "havana:open",
            "camaguey-city:place",
            "santiago:place",
            "las-villas:place",
        ])
    );
    act(&mut session, "construct:havana:open");
    let opened = session.observe();
    assert_eq!(opened.resources, [9, 1, 6, 10]);
    assert_eq!(
        pieces(&opened, "havana", Syndicate, Casino, Some(State::Open)),
        1
    );
}

/// R 1.5.1 and 1.8: Resources move to and from the faction that executes, during each
/// faction's Operation, and the Operation pays from the balance they leave.
#[test]
fn resources_move_both_ways_during_each_factions_operation() {
    type Step<'a> = (&'a [&'a str], [u8; 4]);
    let operations: [(&[&str], &[Step], &str); 4] = [
        (
            &["rally"],
            &[
                (&["transfer", "ask:3:2", "authorize:2"], [6, 2, 5, 13]),
                (&["transfer", "give:0:1"], [7, 1, 5, 13]),
                (&["paid-rally:santiago:place:1"], [7, 0, 5, 13]),
            ],
            "paid-rally:oriente:place:1",
        ),
        // 26July's Pass gave it 1 (R 2.3.3).
        (
            &["pass", "directorio:rally"],
            &[
                (&["transfer", "give:1:3"], [6, 4, 2, 15]),
                (&["transfer", "ask:1:4", "authorize:4"], [6, 0, 6, 15]),
                (&["transfer", "give:3:5"], [6, 0, 1, 20]),
                (&["paid-rally:camaguey-province:place:1"], [6, 0, 0, 20]),
            ],
            "paid-rally:matanzas:place:1",
        ),
        // An Assault space costs 2: with 1 none is offered, and Directorio's 1 is enough.
        (
            &["pass", "directorio:pass", "government:assault"],
            &[
                (&["transfer", "give:3:5"], [1, 1, 6, 20]),
                (&["transfer", "ask:2:1", "authorize:1"], [2, 1, 5, 20]),
                (&["assault:havana:syndicate"], [0, 1, 5, 20]),
            ],
            "assault:santiago:none",
        ),
        // Construct costs 5. Government's Pass gave it 3. Directorio, asked for 6, gives 1.
        (
            &[
                "pass",
                "directorio:pass",
                "government:pass",
                "syndicate:construct",
            ],
            &[
                (&["transfer", "give:0:12"], [21, 1, 6, 3]),
                (&["transfer", "ask:1:1", "authorize:1"], [21, 0, 6, 4]),
                (&["transfer", "ask:2:6", "authorize:1"], [21, 0, 5, 5]),
                (&["construct:camaguey-city:place"], [21, 0, 5, 0]),
            ],
            "construct:santiago:place",
        ),
    ];
    for (opening, steps, unpaid) in operations {
        let (_dir, path, mut session) = played(opening);
        for (actions, balances) in steps {
            play(&mut session, actions);
            assert_eq!(session.observe().resources, *balances, "{actions:?}");
        }
        // Nothing is left for another space.
        let view = session.observe();
        assert!(!offered(&view, unpaid), "{unpaid}");
        refused_action(&mut session, &path, view.owner, view.revision, unpaid);
    }
}

/// R 1.5.1 lets Resources move while the giver or the receiver "is executing an Operation,
/// Special Activity, or Event". While 26July makes the free Rally that Directorio's Event
/// grants it, 26July executes an Operation (R 5.5) and Directorio still executes the Event.
/// This build lets Directorio open a transfer only until it names 26July, and 26July from
/// then on (`docs/local-rule-policies.md`, "A faction gives Resources only when asked").
#[test]
fn the_free_rally_lets_only_its_beneficiary_open_a_transfer() {
    let (_dir, path, mut session) = played(&["pass", "event:unshaded"]);
    let opener = |session: &Session| {
        let view = session.observe();
        let mut openers = view.choices.iter().filter(|c| c.action() == "transfer");
        let opener = openers.next().map(|c| (c.owner, c.supported));
        assert_eq!(openers.next(), None);
        opener
    };
    assert_eq!(opener(&session), Some((Directorio, true)));
    act(&mut session, "rally:beneficiary:26july");
    assert_eq!(opener(&session), Some((M26, true)));
    let view = session.observe();
    assert!(view.choices.iter().all(|c| c.owner == M26));
    let id = format!("{}:transfer", view.revision);
    refused(&mut session, &path, Directorio, view.revision, &id);

    // 26July may still give to Directorio or ask it: only what Directorio would give to, or
    // ask of, Government or Syndicate is lost.
    play(
        &mut session,
        &["transfer", "give:2:1", "transfer", "ask:2:2"],
    );
    let asked = session.observe();
    assert_eq!(asked.resources, [6, 0, 6, 15]);
    assert!(asked.choices.iter().all(|c| c.owner == Directorio));
    act(&mut session, "authorize:2");
    assert_eq!(session.observe().resources, [6, 2, 4, 15]);
}
