//! #561: positions of card 17 worked by hand from the March 2019 Living Rules, each with its
//! working. `card_17_whole` checks that every choice family is played;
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
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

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

/// Who Controls a space (R 1.7).
fn control(view: &Observation, space: &str) -> Option<Faction> {
    view.spaces
        .iter()
        .find(|s| s.id == space)
        .unwrap()
        .control()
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

    // With 0 Resources 26July can pay for none of the 6 Neutral or Opposition Provinces and
    // Cities. Support closes 4 spaces to it, and the 3 Economic Centers are neither.
    let (_dir, path, mut session) = played(&["rally"]);
    let opened = session.observe();
    let mut reasons: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for there in &opened.space_reasons {
        let spaces = reasons.entry(there.reason.as_str()).or_default();
        spaces.insert(there.space.as_str());
    }
    assert_eq!(
        reasons,
        BTreeMap::from([
            (
                "Needs 1 26July Resource.",
                BTreeSet::from([
                    "santiago",
                    "matanzas",
                    "las-villas",
                    "camaguey-province",
                    "oriente",
                    "sierra-maestra",
                ])
            ),
            (
                "Active Support blocks Rally.",
                BTreeSet::from(["havana", "pinar-del-rio"])
            ),
            (
                "Passive Support blocks Rally.",
                BTreeSet::from(["camaguey-city", "la-habana"])
            ),
            (
                "No Rally in economic centers.",
                BTreeSet::from([
                    "ec-pinar-la-habana",
                    "ec-las-villas-camaguey",
                    "ec-oriente-sierra",
                ])
            ),
        ])
    );
    for (actions, balances) in [
        (&["transfer", "ask:3:2", "authorize:2"][..], [6, 2, 5, 13]),
        (&["paid-rally:santiago:base:2"], [6, 1, 5, 13]),
        (&["paid-rally:sierra-maestra:place:3"], [6, 0, 5, 13]),
    ] {
        play(&mut session, actions);
        assert_eq!(session.observe().resources, balances, "{actions:?}");
    }
    play(
        &mut session,
        &[
            "infiltrate",
            "infiltrate:santiago:replace",
            "paid-rally:finish",
        ],
    );
    // R 2.3.4: after an Operation with a Special Activity, a Limited Operation or the Event.
    let handoff = session.observe();
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(
        options(&handoff, ""),
        set([
            "directorio:pass",
            "directorio:limited-operation",
            "directorio:march",
            "directorio:attack",
            "directorio:terror",
            "event:unshaded",
            "event:shaded",
        ])
    );
    play(
        &mut session,
        &["event:unshaded", "rally:beneficiary:26july"],
    );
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

/// Government's Sweep Activates 26July's Guerrillas in Santiago, and its Reprisal sends one to
/// 26July's Base, where the free Rally that Syndicate then grants may turn it over.
pub(super) const FREE_FLIP: [&str; 13] = [
    "pass",
    "directorio:pass",
    "government:sweep",
    "sweep:dest:add:santiago",
    "sweep:commit",
    "sweep:activate:santiago:m26=2",
    "reprisal",
    "reprisal:space:santiago",
    "reprisal:move:sierra-maestra:26july:active",
    "sweep:finish",
    "event:unshaded",
    "rally:beneficiary:26july",
    "rally:sierra-maestra:flip",
];

/// Passes give 26July and Directorio 1 each (R 2.3.3), and Sweep costs Government 2. Santiago's
/// 2 Troops and 1 Police Activate both Guerrillas there (R 3.2.3). Government Controls it, 3
/// to 2, so Reprisal may place a Terror marker and relocate one, still Active, to Sierra
/// Maestra (R 4.2.3). Syndicate, 2nd Eligible after a Special Activity, may execute the Event.
/// At the Base the free Rally may place up to 4 or "Flip all its Guerrillas there Underground"
/// (R 3.3.1); 1 Guerrilla is too few for a 2nd Base, and Santiago has no Base to Rally at.
#[test]
fn the_free_rally_flips_the_guerrilla_that_reprisal_relocated() {
    let (flip, before) = FREE_FLIP.split_last().unwrap();
    let (_dir, path, mut session) = played(before);
    let free = session.observe();
    assert_eq!(free.resources, [4, 1, 6, 15]);
    let guerrillas = |view: &Observation, space: &str| {
        [Active, Underground].map(|state| pieces(view, space, M26, Guerrilla, Some(state)))
    };
    let terror = |view: &Observation, space: &str| {
        view.spaces.iter().find(|s| s.id == space).unwrap().terror
    };
    assert_eq!(guerrillas(&free, "santiago"), [1, 0]);
    assert_eq!(guerrillas(&free, "sierra-maestra"), [1, 0]);
    assert_eq!(terror(&free, "santiago"), 1);
    assert_eq!(
        options(&free, "rally:"),
        set([
            "sierra-maestra:place:0",
            "sierra-maestra:place:1",
            "sierra-maestra:place:2",
            "sierra-maestra:place:3",
            "sierra-maestra:place:4",
            "sierra-maestra:flip",
        ])
    );

    act(&mut session, flip);
    // Sweep and the Event make Government and Syndicate Ineligible; the free Rally leaves
    // 26July Eligible (R 2.3.7, 3.1.2).
    let pact = advance_to_pact(&mut session, &path, &[M26, Directorio]);
    assert_eq!(guerrillas(&pact, "sierra-maestra"), [0, 1]);
    assert_eq!(pieces(&pact, "sierra-maestra", M26, Base, None), 1);
    assert_eq!(guerrillas(&pact, "santiago"), [1, 0]);
    assert_eq!(available(&pact, M26, Guerrilla), 12);
    assert_eq!(available(&pact, M26, Base), 3);
    assert_eq!(terror(&pact, "santiago"), 1);
    assert_eq!(pact.resources, [4, 1, 6, 15]);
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
        let underground = pieces(&moved, space, M26, Guerrilla, Some(Underground));
        assert_eq!(underground, count, "{space}");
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
        // An Assault space costs 2: Government gives all but 1, and Directorio's 1 is enough.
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

/// 26July and Directorio gain 1 by passing and Government 3 (R 2.3.3), so Syndicate executes the
/// Event as 1st Eligible at 9/1/6/15 and grants 26July the free Rally.
const SYNDICATE_GRANTS: [&str; 5] = [
    "pass",
    "directorio:pass",
    "government:pass",
    "event:unshaded",
    "rally:beneficiary:26july",
];

/// R 5.5: the free Rally "interrupts the usual sequence of play", so Syndicate still executes
/// the Event while 26July Rallies. It may "remove or close Casinos (1.4.1)" (R 1.4.5) and have
/// Resources transferred to it (R 1.5.1). Its Casino is the only piece in La Habana, and
/// "Casinos count only if open" (R 1.7), so closing it leaves La Habana uncontrolled.
/// Sierra Maestra has a Base and Population 1, so 26July places up to 2 + 2 there (R 3.3.1).
/// It is 26July's only Base, so the Rally then ends, and with it the card: the others Passed.
/// Only Syndicate executed, "see also Free Operations" (R 2.3.7, 3.1.2), so it alone is
/// Ineligible for card 18.
#[test]
fn syndicate_closes_a_casino_and_asks_for_resources_during_the_free_rally() {
    let (_dir, path, mut session) = played(&SYNDICATE_GRANTS);
    let start = session.observe();
    assert_eq!(start.resources, [9, 1, 6, 15]);
    assert_eq!(control(&start, "la-habana"), Some(Syndicate));

    play(
        &mut session,
        &[
            "executor:remove",
            "close-casino:la-habana:open-casino:1",
            "done-removal",
            "executor:transfer",
            "ask:0:3",
        ],
    );
    let asked = session.observe();
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), asked);
    assert_eq!(asked.owner, Government);
    assert_only_the_giver_answers(&asked, Government, Syndicate);

    let answered = act(&mut session, "authorize:3");
    assert_eq!(answered.owner, Government);
    let back = session.observe();
    assert_eq!(back.owner, M26);
    assert_eq!(back.resources, [6, 1, 6, 18]);
    let casinos = |view: &Observation| {
        [State::Open, State::Closed]
            .map(|state| pieces(view, "la-habana", Syndicate, Casino, Some(state)))
    };
    assert_eq!(casinos(&back), [0, 1]);
    assert_eq!(control(&back, "la-habana"), None);
    assert_eq!(available(&back, Syndicate, Casino), 7);
    assert_eq!(
        options(&back, "rally:sierra-maestra:"),
        set(["place:0", "place:1", "place:2", "place:3", "place:4"])
    );

    act(&mut session, "rally:sierra-maestra:place:4");
    let pact = advance_to_pact(&mut session, &path, &[M26, Directorio, Government]);
    assert_eq!(pact.resources, [6, 1, 6, 18]);
    assert_eq!(casinos(&pact), [0, 1]);
    assert_eq!(pieces(&pact, "sierra-maestra", M26, Guerrilla, None), 4);
    assert_eq!(available(&pact, M26, Guerrilla), 8);
}

/// Each other executor of the unshaded text, with the decisions that grant 26July the free
/// Rally and the Resources then (R 2.3.3). Government acts first of the two after two Passes.
const DIRECTORIO_GRANTS: [&str; 3] = ["pass", "event:unshaded", "rally:beneficiary:26july"];
const GOVERNMENT_GRANTS: [&str; 4] = [
    "pass",
    "directorio:pass",
    "event:unshaded",
    "rally:beneficiary:26july",
];
const GRANTS: [(Faction, &[&str], [u8; 4]); 3] = [
    (Directorio, &DIRECTORIO_GRANTS, [6, 1, 5, 15]),
    (Government, &GOVERNMENT_GRANTS, [6, 1, 6, 15]),
    (Syndicate, &SYNDICATE_GRANTS, [9, 1, 6, 15]),
];

/// Submits each choice of the position as each faction that does not own it: every one is
/// refused, with the save unchanged.
#[track_caller]
fn refuses_every_other_faction(session: &mut Session, path: &Path) {
    let view = session.observe();
    for choice in &view.choices {
        for faction in Faction::ALL.into_iter().filter(|&f| f != choice.owner) {
            refused(session, path, faction, view.revision, &choice.id);
        }
    }
}

/// While `giver` has not answered a request, every choice is its own but one: `asker`
/// withdraws the request and goes on with the Event (R 1.5.1, "The rules do not bind players
/// to agreements"; local policy, #757).
#[track_caller]
fn assert_only_the_giver_answers(asked: &Observation, giver: Faction, asker: Faction) {
    let others = asked.choices.iter().filter(|c| c.owner != giver);
    let others: Vec<_> = others.map(|c| (c.owner, c.action())).collect();
    assert_eq!(others, [(asker, "withdraw-request")]);
}

/// Every choice that is not a Rally choice, by its owner.
fn side_choices(view: &Observation) -> BTreeSet<(&'static str, String)> {
    let choices = view.choices.iter();
    choices
        .filter(|c| c.supported && !c.action().starts_with("rally:"))
        .map(|c| (c.owner.name(), c.action().to_owned()))
        .collect()
}

/// During the free Rally both 26July (R 3.1.2, "executed by a Faction other than the one
/// playing an Event") and `executor` (R 5.5) execute, so each may remove its own pieces and
/// open a transfer, and the other two factions neither. The Rally's own choices are 26July's.
#[track_caller]
fn assert_both_may_act(view: &Observation, executor: Faction) {
    assert_eq!(view.owner, M26);
    assert_eq!(
        [view.executing, view.also_executing],
        [Some(M26), Some(executor)]
    );
    assert_eq!(
        side_choices(view),
        BTreeSet::from([
            ("26July", "transfer".to_owned()),
            ("26July", "remove".to_owned()),
            (executor.name(), "executor:transfer".to_owned()),
            (executor.name(), "executor:remove".to_owned()),
        ])
    );
    let rally = view.choices.iter();
    let rally = rally.filter(|c| c.action().starts_with("rally:"));
    assert!(rally.map(|c| c.owner).all(|owner| owner == M26));
    let named = |c: &cuba_libre_unfolded::Choice| c.label.starts_with(c.owner.name());
    for choice in &view.choices {
        assert!(choice.action().starts_with("rally:") || named(choice));
    }
}

/// R 1.5.1: Resources move "at any time that the giving or receiving Faction is executing".
/// Each executor gives 1 to 26July, asks it for 1 back, and asks a faction that executes
/// nothing for 2. That faction opens nothing itself: it only answers.
#[test]
fn both_executing_factions_open_a_resource_transfer_during_the_free_rally() {
    for (executor, grant, balances) in GRANTS {
        let (_dir, path, mut session) = played(grant);
        let start = session.observe();
        assert_eq!(start.resources, balances, "{executor:?}");
        assert_both_may_act(&start, executor);
        refuses_every_other_faction(&mut session, &path);

        act(&mut session, "executor:transfer");
        let modal = session.observe();
        assert!(modal.choices.iter().all(|c| c.owner == executor));
        refuses_every_other_faction(&mut session, &path);
        assert_eq!(
            [modal.executing, modal.also_executing],
            [Some(executor), Some(M26)]
        );
        for start in ["give:", "ask:"] {
            let others: BTreeSet<usize> = options(&modal, start)
                .iter()
                .map(|option| option.split(':').next().unwrap().parse().unwrap())
                .collect();
            let expected = Faction::ALL.into_iter().filter(|&f| f != executor);
            assert_eq!(others, expected.map(Faction::index).collect(), "{start}");
        }
        act(&mut session, "give:1:1");
        assert_both_may_act(&session.observe(), executor);
        // What 26July saw before the transfer is stale after it.
        let stale = format!("{}:rally:sierra-maestra:place:1", start.revision);
        refused(&mut session, &path, M26, start.revision, &stale);

        let third = if executor == Government {
            Directorio
        } else {
            Government
        };
        let mut expected = balances;
        expected[executor.index()] += 2;
        expected[third.index()] -= 2;
        for (giver, amount) in [(M26, 1), (third, 2)] {
            let ask = format!("ask:{}:{amount}", giver.index());
            play(&mut session, &["executor:transfer", &ask]);
            let asked = session.observe();
            assert_eq!(asked.owner, giver);
            assert_only_the_giver_answers(&asked, giver, executor);
            refuses_every_other_faction(&mut session, &path);
            act(&mut session, &format!("authorize:{amount}"));
            assert_both_may_act(&session.observe(), executor);
        }
        assert_eq!(session.observe().resources, expected, "{executor:?}");

        // 26July's own transfer is as it was, and so is a request declined or withdrawn.
        play(&mut session, &["transfer", "back"]);
        play(&mut session, &["executor:transfer", "back"]);
        let ask = format!("ask:{}:1", third.index());
        play(&mut session, &["executor:transfer", &ask]);
        let asked = session.observe();
        let decline = asked.choices.iter().find(|c| c.action() == "decline");
        assert_eq!(
            decline.unwrap().explanation,
            "Nothing moves, and 26July decides again: a request binds no one (R 1.5.1)."
        );
        act(&mut session, "decline");
        let after = session.observe();
        assert_eq!(after.resources, expected, "{executor:?}");
        assert_both_may_act(&after, executor);

        // What the executor saw before 26July's own transfer is stale after it.
        let give = format!("give:{}:1", executor.index());
        play(&mut session, &["transfer", &give]);
        for action in ["executor:transfer", "executor:remove"] {
            let stale = format!("{}:{action}", after.revision);
            refused(&mut session, &path, executor, after.revision, &stale);
        }
        assert_both_may_act(&session.observe(), executor);
    }
}

/// R 1.4.1: a faction executing an Event "may remove its own pieces (including Casinos)", and
/// the Syndicate may instead close Casinos (R 1.4.5). The pieces are the prepared board's.
#[test]
fn each_executor_removes_its_own_pieces_and_no_others_during_the_free_rally() {
    type Group = (&'static str, &'static str, u8);
    let groups: [(Faction, &[Group]); 3] = [
        (
            Directorio,
            &[
                ("havana", "underground", 2),
                ("camaguey-province", "underground", 1),
            ],
        ),
        (
            Government,
            &[
                ("havana", "troops", 6),
                ("havana", "police", 4),
                ("camaguey-city", "troops", 1),
                ("camaguey-city", "police", 2),
                ("santiago", "troops", 2),
                ("santiago", "police", 1),
                ("las-villas", "troops", 3),
            ],
        ),
        (
            Syndicate,
            &[
                ("havana", "open-casino", 1),
                ("pinar-del-rio", "open-casino", 1),
                ("la-habana", "open-casino", 1),
            ],
        ),
    ];
    for ((executor, grant, _), (faction, groups)) in GRANTS.into_iter().zip(groups) {
        assert_eq!(executor, faction);
        let mut expected = BTreeSet::from(["done-removal".to_owned()]);
        for (space, group, count) in groups {
            for n in 1..=*count {
                expected.insert(format!("remove:{space}:{group}:{n}"));
                if executor == Syndicate {
                    expected.insert(format!("close-casino:{space}:{group}:{n}"));
                }
            }
        }
        let (_dir, path, mut session) = played(grant);
        act(&mut session, "executor:remove");
        let mode = session.observe();
        assert_eq!(options(&mode, ""), expected, "{executor:?}");
        assert!(mode.choices.iter().all(|c| c.owner == executor));
        refuses_every_other_faction(&mut session, &path);
        act(&mut session, "done-removal");
        assert_both_may_act(&session.observe(), executor);

        // 26July's own removal is of its own pieces, as it was.
        act(&mut session, "remove");
        let mode = session.observe();
        assert!(mode.choices.iter().all(|c| c.owner == M26));
        assert_eq!(
            options(&mode, "remove:"),
            set([
                "santiago:underground:1",
                "santiago:underground:2",
                "oriente:underground:1",
                "sierra-maestra:base:1",
            ])
        );
    }
}

/// Supply, Control, standings, Available Forces and Casinos after a removal during the free
/// Rally are those of the same removal before 26July is named: neither the rules nor the
/// board differ between the two. The last Government case empties Santiago of cubes, so
/// 26July's 2 Guerrillas there Control it (R 1.7).
#[test]
fn a_removal_during_the_free_rally_does_what_it_does_before_it() {
    let removals: [(Faction, &[&str]); 5] = [
        (Directorio, &["remove:havana:underground:2"]),
        (Government, &["remove:havana:police:3"]),
        (
            Government,
            &["remove:santiago:troops:2", "remove:santiago:police:1"],
        ),
        (Syndicate, &["remove:havana:open-casino:1"]),
        (Syndicate, &["close-casino:pinar-del-rio:open-casino:1"]),
    ];
    for (executor, removals) in removals {
        let grant = GRANTS.iter().find(|grant| grant.0 == executor).unwrap().1;
        let (name, before) = grant.split_last().unwrap();
        let removing = |open| [&[open], removals, &["done-removal"]].concat();
        let (_dir, _, mut early) = played(before);
        play(&mut early, &removing("remove"));
        act(&mut early, name);
        let (_dir, path, mut late) = played(grant);
        play(&mut late, &removing("executor:remove"));

        let (before, during) = (early.observe(), late.observe());
        assert_eq!(during.spaces, before.spaces, "{removals:?}");
        assert_eq!(during.available, before.available, "{removals:?}");
        assert_eq!(during.standings, before.standings, "{removals:?}");
        assert_eq!(during.resources, before.resources, "{removals:?}");
        assert_eq!(during.choices.len(), before.choices.len(), "{removals:?}");
        assert_eq!(options(&during, ""), options(&before, ""), "{removals:?}");
        if removals.len() == 2 {
            assert_eq!(control(&during, "santiago"), Some(M26));
            assert_eq!(available(&during, Government, Troops), 5);
            assert_eq!(available(&during, Government, Police), 9);
        }
        drop(late);
        assert_eq!(Session::open(&path, None).unwrap().observe(), during);
    }
}

/// 26July's Rally with Infiltrate, which `a_rally_with_infiltrate_changes_what_the_free_rally_offers`
/// works out, and Directorio's grant: 26July then has a Base in Santiago and in Sierra Maestra.
const TWO_BASES: [&str; 11] = [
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
];

/// After 26July's Rally with Infiltrate it has two Base spaces (see
/// `a_rally_with_infiltrate_changes_what_the_free_rally_offers`), so Directorio can act
/// between them. Its removal leaves the spaces 26July has still to resolve as they were, and
/// its choices end when 26July resolves the last one.
#[test]
fn the_executor_acts_between_the_free_rallys_spaces_and_not_after_it() {
    let (_dir, path, mut session) = played(&TWO_BASES);
    assert_both_may_act(&session.observe(), Directorio);
    act(&mut session, "rally:sierra-maestra:place:1");
    let between = session.observe();
    assert_both_may_act(&between, Directorio);
    play(
        &mut session,
        &["executor:remove", "remove:havana:underground:1"],
    );
    play(&mut session, &["done-removal", "executor:transfer"]);
    play(&mut session, &["give:0:5"]);
    let acted = session.observe();
    assert_both_may_act(&acted, Directorio);
    assert_eq!(options(&acted, "rally:"), options(&between, "rally:"));
    assert_eq!(acted.resources, [11, 0, 0, 13]);
    assert_eq!(available(&acted, Directorio, Guerrilla), 13);

    act(&mut session, "rally:santiago:place:0");
    let ended = session.observe();
    assert_eq!(ended.also_executing, None);
    assert_eq!(options(&ended, "executor:"), set([]));
    assert_eq!(options(&ended, "transfer"), set([]));
    let late = format!("{}:executor:transfer", ended.revision);
    refused(&mut session, &path, Directorio, ended.revision, &late);
    // 26July's Rally and Directorio's Event make both Ineligible (R 2.3.7).
    advance_to_pact(&mut session, &path, &[Government, Syndicate]);
}

/// 26July may remove its only Base while it Rallies, which ends the Rally and the Event at
/// Done (R 3.3.1, 5.1.3). Directorio's choices end with them.
#[test]
fn the_executors_choices_end_when_26july_gives_up_its_base() {
    let (_dir, _, mut session) = played(&DIRECTORIO_GRANTS);
    play(&mut session, &["remove", "remove:sierra-maestra:base:1"]);
    act(&mut session, "done-removal");
    let ended = session.observe();
    assert_eq!(ended.owner, Government);
    assert_eq!([ended.executing, ended.also_executing], [None, None]);
    assert_eq!(options(&ended, "executor:"), set([]));
}

/// Where 26July executes the Event and Rallies itself one faction executes, so it is offered
/// each side choice once.
#[test]
fn nothing_is_offered_twice_when_26july_rallies_in_its_own_event() {
    let (_dir, _, session) = played(&["event:unshaded", "rally:beneficiary:26july"]);
    let own = session.observe();
    assert_eq!([own.executing, own.also_executing], [Some(M26), None]);
    let sides = own.choices.iter().map(|c| c.action());
    let sides: Vec<&str> = sides.filter(|a| !a.starts_with("rally:")).collect();
    assert_eq!(sides, ["transfer", "remove"]);
    assert!(own.choices.iter().all(|c| c.owner == M26));
}

/// A reopened save names who decides. The two factions' open decisions look alike but for
/// the faction that opened them, so each is reopened as it opens, and a transfer again once
/// its request is set aside.
#[test]
fn an_open_side_decision_of_either_faction_reopens_as_its_own() {
    for (executor, grant, _) in GRANTS {
        for (open, owner) in [
            ("remove", M26),
            ("executor:remove", executor),
            ("transfer", M26),
            ("executor:transfer", executor),
        ] {
            let (_dir, path, mut session) = played(grant);
            act(&mut session, open);
            let opened = session.observe();
            assert_eq!(opened.owner, owner, "{executor:?} {open}");
            assert!(opened.choices.iter().all(|c| c.owner == owner));
            drop(session);
            let mut session = Session::open(&path, None).unwrap();
            assert_eq!(session.observe(), opened, "{executor:?} {open}");
            if open.ends_with("transfer") {
                let giver = if owner == Syndicate {
                    Government
                } else {
                    Syndicate
                };
                play(&mut session, &[&format!("ask:{}:1", giver.index()), "wait"]);
                let waiting = session.observe();
                assert_eq!(waiting.owner, giver);
                drop(session);
                session = Session::open(&path, None).unwrap();
                assert_eq!(session.observe(), waiting, "{executor:?} {open}");
                play(&mut session, &["reopen", "decline"]);
            } else {
                act(&mut session, "done-removal");
            }
            assert_both_may_act(&session.observe(), executor);
        }
    }
}
