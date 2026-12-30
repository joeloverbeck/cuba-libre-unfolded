//! #559: Syndicate's Bribe on *Alberto Bayo* (card 17), with its Rally and its Construct,
//! in every role card 17's Sequence of Play gives them (R 2.3.4–2.3.7, 4.1, 4.5.4).
//!
//! Independent expectations from the March 2019 Living Rules and the prepared opening:
//! - For 3 Resources, in 1 space, Bribe removes up to 2 cubes, removes or flips up to 2
//!   Guerrillas, or removes an enemy Base (R 4.5.4).
//! - Removing an enemy's piece, or Activating its Guerrilla, takes two where that faction
//!   has two (this build's reading of R 1.4.1, #559).
//! - Santiago de Cuba holds 2 Troops and 1 Police against 2 Underground 26July Guerrillas;
//!   Havana 6 Troops and 4 Police against 2 Underground Directorio Guerrillas and 1 open
//!   Casino; Camagüey City 1 Troop and 2 Police; Las Villas 3 Troops; Oriente 1 26July and
//!   Camagüey Province 1 Directorio Guerrilla; Sierra Maestra 26July's Base. Syndicate has 15
//!   Resources and no Guerrilla on the map.
//! - Control is more pieces than all others together, Casinos included while open (R 1.7).
use super::card_17_muscle::{
    THREE_PASSES, Table, economic_centers, offered, on_commit, reason, spot, supported,
};
use super::session::{refused, refused_action};
use cuba_libre_unfolded::{
    Choice, Faction, Kind, Observation, SequenceBox, SpecialActivity, State,
};

use Faction::{Directorio, Government, M26, Syndicate};

/// Each Operation with its opener, its cost, a payment in Havana and its Finish.
const OPERATIONS: [(&str, &str, u8, &str, &str); 2] = [
    (
        "syndicate:rally",
        "Rally",
        1,
        "paid-rally:havana:place:1",
        "paid-rally:finish",
    ),
    (
        "syndicate:construct",
        "Construct",
        5,
        "construct:havana:place",
        "end-construct",
    ),
];
/// Bribe on 2 of Santiago's cubes, before its commit.
const TWO_CUBES: [&str; 3] = [
    "bribe",
    "bribe:remove:santiago:troops",
    "bribe:remove:santiago:police",
];

type Pieces = Vec<(Faction, Kind, State, u8)>;

/// The pieces in `space`, Casinos and Bases included, in a fixed order.
fn pieces(view: &Observation, space: &str) -> Pieces {
    let mut found: Pieces = spot(view, space)
        .pieces
        .iter()
        .map(|p| (p.faction, p.kind, p.state, p.count))
        .collect();
    found.sort_by_key(|&(faction, kind, state, _)| (faction.index(), kind as u8, state as u8));
    found
}

/// Every piece of the game, on the map or Available: Bribe keeps the number of each.
fn inventory(view: &Observation) -> Vec<(Faction, Kind, u8)> {
    let mut all: Vec<(Faction, Kind, u8)> = vec![];
    let groups = view
        .spaces
        .iter()
        .flat_map(|space| &space.pieces)
        .chain(&view.available);
    for group in groups {
        match all
            .iter_mut()
            .find(|(faction, kind, _)| (*faction, *kind) == (group.faction, group.kind))
        {
            Some((.., count)) => *count += group.count,
            None => all.push((group.faction, group.kind, group.count)),
        }
    }
    all.sort_by_key(|&(faction, kind, _)| (faction.index(), kind as u8));
    all
}

fn last_activity(view: &Observation) -> Option<SpecialActivity> {
    view.eligibility
        .card_actions
        .last()
        .unwrap()
        .kind
        .special_activity()
}

/// A position reached from `route`, Bribe's choices there, and what they lead to in one
/// space: its pieces and its Control.
struct Worked {
    name: &'static str,
    route: &'static [&'static str],
    space: &'static str,
    picks: &'static [&'static str],
    left: &'static [(Faction, Kind, State, u8)],
    control: Option<Faction>,
}

const fn guerrillas(faction: Faction, state: State, count: u8) -> (Faction, Kind, State, u8) {
    (faction, Kind::Guerrilla, state, count)
}

const SHADED: [&str; 4] = [
    "event:shaded",
    "resolve-shaded",
    "directorio:pass",
    "government:pass",
];
/// 26July's unshaded Event, with its free Rally of 4 Guerrillas in Sierra Maestra.
const UNSHADED: [&str; 5] = [
    "event:unshaded",
    "rally:beneficiary:26july",
    "rally:sierra-maestra:place:4",
    "directorio:pass",
    "government:pass",
];

const TROOPS: Kind = Kind::Troops;
const POLICE: Kind = Kind::Police;
const PLAIN: State = State::Ordinary;
const UNDERGROUND: State = State::Underground;
const ACTIVE: State = State::Active;

/// The brief's worked positions, each after its route and with Rally open.
const WORKED: [Worked; 11] = [
    Worked {
        name: "2 of Santiago's cubes",
        route: &THREE_PASSES,
        space: "santiago",
        picks: &[
            "bribe:remove:santiago:troops",
            "bribe:remove:santiago:police",
        ],
        left: &[
            (Government, TROOPS, PLAIN, 1),
            (M26, Kind::Guerrilla, UNDERGROUND, 2),
        ],
        control: Some(M26),
    },
    Worked {
        name: "both 26July Guerrillas in Santiago removed",
        route: &THREE_PASSES,
        space: "santiago",
        picks: &[
            "bribe:remove:santiago:26july-underground",
            "bribe:remove:santiago:26july-underground",
        ],
        left: &[
            (Government, TROOPS, PLAIN, 2),
            (Government, POLICE, PLAIN, 1),
        ],
        control: Some(Government),
    },
    Worked {
        name: "one 26July Guerrilla in Santiago removed and the other Activated",
        route: &THREE_PASSES,
        space: "santiago",
        picks: &[
            "bribe:remove:santiago:26july-underground",
            "bribe:flip:santiago:26july-underground",
        ],
        left: &[
            (Government, TROOPS, PLAIN, 2),
            (Government, POLICE, PLAIN, 1),
            (M26, Kind::Guerrilla, ACTIVE, 1),
        ],
        control: Some(Government),
    },
    Worked {
        name: "2 of Havana's cubes",
        route: &THREE_PASSES,
        space: "havana",
        picks: &["bribe:remove:havana:troops", "bribe:remove:havana:troops"],
        left: &[
            (Government, TROOPS, PLAIN, 4),
            (Government, POLICE, PLAIN, 4),
            (Directorio, Kind::Guerrilla, UNDERGROUND, 2),
            (Syndicate, Kind::Casino, State::Open, 1),
        ],
        control: Some(Government),
    },
    Worked {
        name: "a Troop and a Police cube in Camagüey City",
        route: &THREE_PASSES,
        space: "camaguey-city",
        picks: &[
            "bribe:remove:camaguey-city:troops",
            "bribe:remove:camaguey-city:police",
        ],
        left: &[(Government, POLICE, PLAIN, 1)],
        control: Some(Government),
    },
    Worked {
        name: "Oriente's only Guerrilla",
        route: &THREE_PASSES,
        space: "oriente",
        picks: &["bribe:remove:oriente:26july-underground"],
        left: &[],
        control: None,
    },
    Worked {
        name: "26July's lone Base in Sierra Maestra",
        route: &THREE_PASSES,
        space: "sierra-maestra",
        picks: &["bribe:remove:sierra-maestra:26july-base"],
        left: &[],
        control: None,
    },
    Worked {
        name: "26July's Base beside 4 of its Guerrillas",
        route: &UNSHADED,
        space: "sierra-maestra",
        picks: &["bribe:remove:sierra-maestra:26july-base"],
        left: &[(M26, Kind::Guerrilla, UNDERGROUND, 4)],
        control: Some(M26),
    },
    Worked {
        name: "one of Santiago's Active Guerrillas flipped Underground alone",
        route: &SHADED,
        space: "santiago",
        picks: &["bribe:flip:santiago:26july-active"],
        left: &[
            (Government, TROOPS, PLAIN, 2),
            (Government, POLICE, PLAIN, 1),
            (M26, Kind::Guerrilla, UNDERGROUND, 1),
            (M26, Kind::Guerrilla, ACTIVE, 1),
        ],
        control: Some(Government),
    },
    Worked {
        name: "one Active Guerrilla removed and the other flipped Underground",
        route: &SHADED,
        space: "santiago",
        picks: &[
            "bribe:remove:santiago:26july-active",
            "bribe:flip:santiago:26july-active",
        ],
        left: &[
            (Government, TROOPS, PLAIN, 2),
            (Government, POLICE, PLAIN, 1),
            (M26, Kind::Guerrilla, UNDERGROUND, 1),
        ],
        control: Some(Government),
    },
    Worked {
        name: "both Active Guerrillas flipped Underground",
        route: &SHADED,
        space: "santiago",
        picks: &[
            "bribe:flip:santiago:26july-active",
            "bribe:flip:santiago:26july-active",
        ],
        left: &[
            (Government, TROOPS, PLAIN, 2),
            (Government, POLICE, PLAIN, 1),
            (M26, Kind::Guerrilla, UNDERGROUND, 2),
        ],
        control: Some(Government),
    },
];

/// `faction`'s victory total, as the observation states it.
fn total(view: &Observation, faction: Faction) -> i16 {
    view.standings
        .iter()
        .find(|standing| standing.faction == faction)
        .unwrap()
        .score
}

/// Each worked position: the preview states how many pieces are removed and flipped, and the
/// Control and every faction's total that the commit leads to. 26July's total falls by 1 for
/// its Base alone, 3 Resources are paid once, and no piece leaves the game.
#[test]
fn the_worked_positions_hold_in_the_preview_and_after_the_commit() {
    for worked in WORKED {
        let name = worked.name;
        let mut table = Table::after(worked.route);
        table.play(&["syndicate:rally", "bribe"]);
        let before = table.view();
        table.play(worked.picks);
        let chosen = table.view();
        // Nothing is paid or moved before the commit.
        assert_eq!(chosen.spaces, before.spaces, "{name}");
        assert_eq!(chosen.resources, before.resources, "{name}");
        let commit = offered(&chosen, "bribe:commit").clone();
        assert!(commit.supported, "{name}: {}", commit.explanation);
        let items = on_commit(&chosen, "bribe:commit");
        let paid = format!(
            "Syndicate Resources {} → {}",
            before.resources[3],
            before.resources[3] - 3
        );
        assert!(items.contains(&paid), "{name}: {items:?}");
        let held = table.control(worked.space);
        let preview = commit.preview.unwrap();
        let told = preview
            .control
            .iter()
            .find(|change| change.space == worked.space)
            .map_or(held, |change| change.to);
        assert_eq!(told, worked.control, "{name}: previewed Control");
        let removed: u8 = preview.removed.iter().map(|r| r.count).sum();
        let flipped: u8 = preview.flips.iter().map(|f| f.count).sum();
        let picked = |effect: &str| {
            let effect = format!("bribe:{effect}:");
            worked
                .picks
                .iter()
                .filter(|pick| pick.starts_with(&effect))
                .count()
        };
        assert_eq!(
            (usize::from(removed), usize::from(flipped)),
            (picked("remove"), picked("flip")),
            "{name}"
        );
        // Opposition + Bases is 26July's total; no worked position changes Opposition.
        let base = worked.picks.iter().any(|pick| pick.ends_with("-base"));
        let expected = total(&before, M26) - i16::from(base);
        let previewed = [Government, M26, Directorio, Syndicate].map(|faction| {
            preview
                .standings
                .iter()
                .find(|standing| standing.faction == faction)
                .map_or(total(&before, faction), |standing| standing.score_to)
        });
        assert_eq!(previewed[1], expected, "{name}: previewed 26July total");

        table.play(&["bribe:commit"]);
        let after = table.view();
        assert_eq!(pieces(&after, worked.space), worked.left, "{name}");
        assert_eq!(table.control(worked.space), worked.control, "{name}");
        assert_eq!(after.resources[3], before.resources[3] - 3, "{name}");
        assert_eq!(inventory(&after), inventory(&before), "{name}");
        assert_eq!(
            [Government, M26, Directorio, Syndicate].map(|faction| total(&after, faction)),
            previewed,
            "{name}: totals after the commit"
        );
        for space in after.spaces.iter().filter(|s| s.id != worked.space) {
            assert_eq!(space, spot(&before, &space.id), "{name}");
        }
        assert_eq!(after.special_activity.as_deref(), Some("Bribe"));
        table.reopens();
    }
}

/// 26July's Opposition + Bases loses the Base of Sierra Maestra, and it is Available again.
#[test]
fn removing_sierra_maestra_s_base_lowers_26july_s_total_by_one() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&[
        "syndicate:rally",
        "bribe",
        "bribe:remove:sierra-maestra:26july-base",
    ]);
    let view = table.view();
    let preview = offered(&view, "bribe:commit").preview.clone().unwrap();
    let standing = preview
        .standings
        .iter()
        .find(|standing| standing.faction == M26)
        .expect("26July's standing changes");
    assert_eq!(standing.score_to, standing.score_from - 1);
    assert!(
        on_commit(&view, "bribe:commit")
            .iter()
            .any(|item| item == "Sierra Maestra: 1 26July Base returns to Available"),
    );
    let available = |view: &Observation| {
        view.available
            .iter()
            .filter(|p| p.faction == M26 && p.kind == Kind::Base)
            .map(|p| p.count)
            .sum::<u8>()
    };
    let before = available(&view);
    table.play(&["bribe:commit"]);
    assert_eq!(available(&table.view()), before + 1);
}

/// One piece commits alone where its faction has more there: 2 Troops, 1 Police and 2 26July
/// Guerrillas in Santiago ("up to 2", R 4.5.4; #845).
#[test]
fn one_piece_is_enough_where_its_faction_has_more() {
    for (route, pick, left) in [
        (
            &THREE_PASSES[..],
            "bribe:remove:santiago:troops",
            &[
                (Government, TROOPS, PLAIN, 1),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 2),
            ][..],
        ),
        (
            &THREE_PASSES[..],
            "bribe:remove:santiago:police",
            &[
                (Government, TROOPS, PLAIN, 2),
                (M26, Kind::Guerrilla, UNDERGROUND, 2),
            ],
        ),
        (
            &THREE_PASSES[..],
            "bribe:remove:santiago:26july-underground",
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 1),
            ],
        ),
        (
            &THREE_PASSES[..],
            "bribe:flip:santiago:26july-underground",
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 1),
                (M26, Kind::Guerrilla, ACTIVE, 1),
            ],
        ),
        (
            &SHADED[..],
            "bribe:remove:santiago:26july-active",
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, ACTIVE, 1),
            ],
        ),
    ] {
        let mut table = Table::after(route);
        table.play(&["syndicate:rally", "bribe", pick]);
        let chosen = table.view();
        let commit = offered(&chosen, "bribe:commit");
        assert!(commit.supported, "{pick}: {}", commit.explanation);
        assert_eq!(chosen.bribe.as_ref().unwrap().unselected, None);
        table.play(&["bribe:commit"]);
        let view = table.view();
        assert_eq!(pieces(&view, "santiago"), left, "{pick}");
        assert_eq!(view.resources[3], chosen.resources[3] - 3);
        table.reopens();
    }
}

/// The Construct route: 2 cubes leave Santiago, whose Control passes to 26July, so
/// Construct cannot pay there; it pays in Havana. The record names Bribe, the card settles
/// once, and card 18 opens with the pieces where they are.
#[test]
fn two_cubes_leave_santiago_before_construct_pays_in_havana() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&["syndicate:construct"]);
    let open = table.view();
    assert!(supported(&open, "construct:santiago:place"));
    for activity in ["profit", "muscle", "bribe"] {
        assert!(supported(&open, activity), "{activity}");
    }
    table.play(&["bribe"]);
    let mode = table.view();
    // Where no cube, Guerrilla or enemy Base stands, Bribe has no row and says why.
    let empty: Vec<String> = ["pinar-del-rio", "la-habana", "matanzas"]
        .map(str::to_owned)
        .into_iter()
        .chain(economic_centers(&mode))
        .collect();
    assert_eq!(empty.len(), 6);
    for space in &empty {
        assert!(
            mode.choices.iter().all(|c| c.space() != Some(space)),
            "{space}"
        );
        assert_eq!(reason(&mode, space), "Nothing to Bribe (R 4.5.4)");
    }
    assert_eq!(reason(&mode, "santiago"), "Bribe can act here");
    table.play(&TWO_CUBES[1..]);
    let chosen = table.view();
    assert_eq!(reason(&chosen, "santiago"), "Selected · 2 pieces");
    assert_eq!(reason(&chosen, "havana"), "Bribe is in another space");
    let items = on_commit(&chosen, "bribe:commit");
    for item in [
        "Syndicate Resources 15 → 12",
        "Santiago de Cuba: 1 Government Troop returns to Available",
        "Santiago de Cuba: 1 Government Police cube returns to Available",
        "Santiago de Cuba: Government Control → 26July Control",
    ] {
        assert!(items.iter().any(|i| i == item), "{item}: {items:?}");
    }
    table.reopens();
    table.play(&["bribe:commit"]);
    let bribed = table.view();
    assert_eq!(bribed.resources[3], 12);
    assert_eq!(bribed.special_activity.as_deref(), Some("Bribe"));
    let done: Vec<_> = bribed.bribe.as_ref().unwrap().done.iter().collect();
    assert_eq!(
        done.iter()
            .map(|item| item.text.as_str())
            .collect::<Vec<_>>(),
        [
            "Bribe in Santiago de Cuba · paid 3 Resources",
            "Bribe · 1 Government Troop removed",
            "Bribe · 1 Government Police cube removed",
        ]
    );
    table.reopens();
    table.refuse("construct:santiago:place");
    table.refuse("back-to-choice");
    // One Special Activity (R 4.1): none is offered again.
    for activity in ["profit", "muscle", "bribe"] {
        table.refuse(activity);
    }

    table.play(&["construct:havana:place"]);
    assert_eq!(table.view().resources[3], 7);
    assert_eq!(
        offered(&table.view(), "end-construct")
            .preview
            .as_ref()
            .and_then(|p| p.records),
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    table.play(&["end-construct"]);
    let settled = table.view();
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(last_activity(&settled), Some(SpecialActivity::Bribe));
    assert_eq!(
        settled
            .choices
            .iter()
            .map(Choice::action)
            .collect::<Vec<_>>(),
        ["advance-card"]
    );
    table.play(&["advance-card"]);
    let pact = table.view();
    assert_eq!(pact.current_card, 18);
    // Everyone but Syndicate Passed, so 26July, printed first, is 1st Eligible (R 2.3.3, 2.3.7).
    assert_eq!(pact.owner, M26);
    assert_eq!(pact.bribe, None);
    assert_eq!(
        pieces(&pact, "santiago"),
        [
            (Government, TROOPS, PLAIN, 1),
            guerrillas(M26, UNDERGROUND, 2)
        ]
    );
    assert_eq!(pact.resources[3], 7);
    table.reopens();
}

/// The Rally route: Rally places a Guerrilla in Camagüey Province (1 against 1), then Bribe
/// removes Directorio's there, with or without Activating Syndicate's own. Syndicate then
/// Controls it.
#[test]
fn rally_s_new_guerrilla_shares_a_bribe_with_directorio_s() {
    const DIRECTORIO: &str = "bribe:remove:camaguey-province:directorio-underground";
    const OWN: &str = "bribe:flip:camaguey-province:syndicate-underground";
    for (picks, face) in [
        (&[DIRECTORIO, OWN][..], ACTIVE),
        (&[DIRECTORIO][..], UNDERGROUND),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&["syndicate:rally", "paid-rally:camaguey-province:place:1"]);
        let paid = table.view();
        assert_eq!(paid.resources[3], 14);
        assert_eq!(table.control("camaguey-province"), None);
        table.play(&["bribe"]);
        table.play(picks);
        let items = on_commit(&table.view(), "bribe:commit");
        let mut expected = vec![
            "Syndicate Resources 14 → 11",
            "Camagüey Province: 1 Underground Directorio Guerrilla returns to Available",
            "Camagüey Province: none → Syndicate Control",
        ];
        if face == ACTIVE {
            expected.push("Camagüey Province: 1 Syndicate Guerrilla Underground → Active");
        }
        for item in expected {
            assert!(items.iter().any(|i| i == item), "{item}: {items:?}");
        }
        table.play(&["bribe:commit"]);
        let view = table.view();
        assert_eq!(view.resources[3], 11);
        assert_eq!(
            pieces(&view, "camaguey-province"),
            [guerrillas(Syndicate, face, 1)]
        );
        assert_eq!(table.control("camaguey-province"), Some(Syndicate));
        // A space is already paid, so nothing is owed, and another may follow.
        assert!(supported(&view, "paid-rally:finish"));
        table.play(&["paid-rally:havana:place:1", "paid-rally:finish"]);
        let settled = table.view();
        assert_eq!(settled.resources[3], 10);
        assert_eq!(last_activity(&settled), Some(SpecialActivity::Bribe));
        table.reopens();
    }
}

/// Removing or Activating Syndicate's own Guerrilla alone is allowed, and so is taking it
/// together with one of an enemy's 2 (R 1.4.1 binds "an enemy Faction"; #845).
#[test]
fn syndicate_s_own_guerrilla_may_be_bribed_alone_or_beside_an_enemy_s() {
    for (picks, left) in [
        (
            &["bribe:flip:santiago:syndicate-underground"][..],
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 2),
                (Syndicate, Kind::Guerrilla, ACTIVE, 1),
            ][..],
        ),
        (
            &["bribe:remove:santiago:syndicate-underground"],
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 2),
            ],
        ),
        (
            &[
                "bribe:remove:santiago:26july-underground",
                "bribe:flip:santiago:syndicate-underground",
            ],
            &[
                (Government, TROOPS, PLAIN, 2),
                (Government, POLICE, PLAIN, 1),
                (M26, Kind::Guerrilla, UNDERGROUND, 1),
                (Syndicate, Kind::Guerrilla, ACTIVE, 1),
            ],
        ),
    ] {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&["syndicate:rally", "paid-rally:santiago:place:1", "bribe"]);
        table.play(picks);
        table.play(&["bribe:commit"]);
        assert_eq!(pieces(&table.view(), "santiago"), left, "{picks:?}");
    }
}

/// Every submission outside the rule, out of turn or at a stale revision is refused and
/// changes neither the match nor its files.
#[test]
fn a_direct_submission_outside_the_rule_changes_nothing() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&["syndicate:construct"]);
    // Before Bribe mode opens.
    for action in [
        "bribe:remove:santiago:troops",
        "bribe:commit",
        "bribe:clear",
        "bribe:leave",
    ] {
        table.refuse(action);
    }
    table.play(&["bribe"]);
    for action in [
        "bribe",        // already open
        "bribe:commit", // nothing selected
        "bribe:clear",
        "bribe:drop:remove:troops",
        "bribe:remove:matanzas:troops",          // no piece there
        "bribe:remove:la-habana:syndicate-base", // a Casino
        "bribe:remove:havana:casino",
        "bribe:remove:oriente:26july-active", // its Guerrilla is Underground
        "bribe:flip:oriente:26july-active",
        "bribe:flip:santiago:troops", // a cube has no other face
        "bribe:flip:sierra-maestra:26july-base",
        "bribe:remove:nowhere:troops",
        "bribe:remove:santiago",
        "bribe:remove:santiago:troops:2",
        // Construct waits while Bribe mode is open.
        "construct:havana:place",
        "end-construct",
        "transfer",
        "remove",
        "profit",
        "muscle",
    ] {
        table.refuse(action);
    }
    table.play(&["bribe:remove:santiago:troops"]);
    for (action, says) in [
        ("bribe:remove:havana:troops", "occurs in 1 space"),
        (
            "bribe:remove:santiago:26july-underground",
            "never two of these",
        ),
        (
            "bribe:flip:santiago:26july-underground",
            "never two of these",
        ),
    ] {
        let refusal = table.refuse(action);
        assert!(refusal.contains(says), "{action}: {refusal}");
    }
    table.refuse("bribe:drop:remove:police"); // not selected
    table.play(&["bribe:remove:santiago:police"]);
    // A third piece.
    assert!(
        table
            .refuse("bribe:remove:santiago:troops")
            .contains("at most 2 cubes")
    );
    let revision = table.view().revision;
    // Another faction, and Syndicate at a stale revision.
    for faction in [M26, Directorio, Government] {
        refused_action(
            &mut table.session,
            &table.path,
            faction,
            revision,
            "bribe:commit",
        );
    }
    refused(
        &mut table.session,
        &table.path,
        Syndicate,
        revision - 1,
        &format!("{}:bribe:commit", revision - 1),
    );
    // The same Guerrilla is not chosen twice: Oriente has one.
    table.play(&["bribe:clear", "bribe:remove:oriente:26july-underground"]);
    for again in [
        "bribe:remove:oriente:26july-underground",
        "bribe:flip:oriente:26july-underground",
    ] {
        assert!(table.refuse(again).contains("no other here"), "{again}");
    }
    // One Base, and nothing beside it.
    table.play(&["bribe:clear", "bribe:remove:sierra-maestra:26july-base"]);
    assert!(
        table
            .refuse("bribe:remove:sierra-maestra:26july-base")
            .contains("removes 1 Base")
    );
    table.play(&["bribe:commit"]);
}

/// Opening Bribe and leaving it closes none of the three (R 4.1), and clearing or dropping
/// a piece changes only the selection. A selection partly made reopens as it was.
/// Committing one of the three closes the other two.
#[test]
fn an_operation_takes_one_special_activity_and_leaving_bribe_closes_none() {
    for (open, _, _, pay, finish) in OPERATIONS {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open]);
        let before = table.view();
        for step in TWO_CUBES {
            table.play(&[step]);
            table.reopens();
        }
        table.play(&["bribe:drop:remove:troops"]);
        let dropped = table.view().bribe.unwrap().pieces;
        assert_eq!(
            dropped
                .iter()
                .map(|row| (row.kind, row.count))
                .collect::<Vec<_>>(),
            [(POLICE, 1)]
        );
        table.play(&["bribe:drop:remove:police"]);
        assert_eq!(table.view().bribe.as_ref().unwrap().space, None);
        table.play(&["bribe:remove:santiago:troops", "bribe:clear"]);
        let again = table.view();
        assert_eq!(again.bribe.as_ref().unwrap().space, None);
        assert!(supported(&again, "bribe:remove:havana:troops"));
        table.play(&["bribe:leave", "muscle", "muscle:leave", "profit"]);
        table.play(&["profit:leave"]);
        let left = table.view();
        assert_eq!(left.spaces, before.spaces);
        assert_eq!(left.resources, before.resources);
        assert_eq!(left.special_activity, None);
        for activity in ["profit", "muscle", "bribe"] {
            assert!(supported(&left, activity), "{open}: {activity}");
        }
        // Nothing has committed, so Back is still open.
        assert!(supported(&left, "back-to-choice"));

        // Muscle or Profit closes Bribe.
        table.play(&[
            pay,
            "muscle",
            "muscle:to:havana",
            "muscle:take:camaguey-city:1",
            "muscle:commit",
        ]);
        table.refuse("bribe");
        assert_eq!(table.view().bribe, None);
        table.play(&[finish]);
        assert_eq!(last_activity(&table.view()), Some(SpecialActivity::Muscle));

        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open, pay, "profit"]);
        let row = super::card_17_muscle::choices(&table.view(), "profit:place:havana:")[0].clone();
        table.play(&[&format!("profit:place:havana:{row}"), "profit:commit"]);
        table.refuse("bribe");
        assert_eq!(table.view().bribe, None);

        // Bribe closes them.
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open, pay]);
        table.play(&TWO_CUBES);
        table.play(&["bribe:commit"]);
        for activity in ["profit", "muscle", "bribe"] {
            table.refuse(activity);
        }
        let view = table.view();
        assert_eq!((view.profit, view.muscle), (None, None));
    }
}

/// Bribe commits between two paid spaces and after the last one, at the board the paid
/// spaces left.
#[test]
fn bribe_commits_between_and_after_paid_spaces() {
    for (open, _, cost, pay, finish) in OPERATIONS {
        for second in [None, Some(pay.replace("havana", "las-villas"))] {
            let mut table = Table::after(&THREE_PASSES);
            table.play(&[open, pay]);
            table.play(&TWO_CUBES);
            table.play(&["bribe:commit"]);
            let mut held = 15 - cost - 3;
            assert_eq!(table.view().resources[3], held, "{open}");
            if let Some(second) = second {
                table.play(&[&second]);
                held -= cost;
            }
            table.play(&[finish]);
            let settled = table.view();
            assert_eq!(settled.resources[3], held);
            assert_eq!(last_activity(&settled), Some(SpecialActivity::Bribe));
            table.reopens();
        }
    }
}

/// An early Bribe leaves its Operation a space to pay for (local policy, #559): Finish and
/// Back are refused, the debt survives a reopen, a transfer keeps the cost, and the first
/// paid space ends it.
#[test]
fn an_early_bribe_owes_a_space_until_one_is_paid() {
    for (open, name, cost, pay, finish) in OPERATIONS {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open]);
        table.play(&TWO_CUBES);
        let commit = offered(&table.view(), "bribe:commit").clone();
        assert!(
            commit
                .explanation
                .contains(&format!("{name} must then pay for a space before Finish")),
            "{}",
            commit.explanation
        );
        table.play(&["bribe:commit"]);
        table.reopens();
        let refusal = table.refuse(finish);
        assert!(
            refusal.contains(&format!("Bribe needs {name} in at least one space"))
                && refusal.contains("local policy, #559"),
            "{refusal}"
        );
        table.refuse("back-to-choice");
        table.play(&["transfer"]);
        let terms = |view: &Observation| {
            let t = view
                .transfer_terms
                .iter()
                .find(|t| t.giver == Syndicate && t.recipient == Government)
                .unwrap();
            (t.balance, t.reserved, t.limit)
        };
        assert_eq!(terms(&table.view()), (12, cost, 12 - cost));
        assert!(
            table.refuse("give:0:12").contains(&format!(
                "Bribe is committed, so {name} must still pay for a space"
            )),
            "{name}"
        );
        table.play(&["back", pay, "transfer"]);
        assert_eq!(terms(&table.view()), (12 - cost, 0, 12 - cost));
        table.play(&["back", finish]);
    }
}

/// Before the first paid space Bribe needs its own 3 Resources and the Operation's cost: it
/// is refused at 3 with Rally and at 7 with Construct, and accepted at 4 and at 8, where the
/// owed space can then be paid. The refusal names the transfer that helps (local policy, #559).
#[test]
fn an_early_bribe_needs_its_own_cost_and_a_space_s() {
    for (open, _, cost, pay, finish) in OPERATIONS {
        let mut table = Table::after(&THREE_PASSES);
        table.play(&[open, "transfer", &format!("give:0:{}", 15 - (cost + 2))]);
        let short = table.view();
        assert_eq!(short.resources[3], cost + 2);
        let bribe = offered(&short, "bribe");
        assert!(!bribe.supported);
        assert_eq!(bribe.remedies, ["Request a Resource transfer"]);
        assert!(
            bribe.explanation.contains(&format!(
                "needs {} Resources: 3 for Bribe (R 4.5.4), then {cost} for",
                cost + 3
            )) && bribe.explanation.contains("local policy, #559"),
            "{}",
            bribe.explanation
        );
        table.refuse("bribe");
        // Performing the remedy makes Bribe available, down to the last Resource.
        table.play(&["transfer", "ask:0:1", "authorize:1"]);
        assert_eq!(table.view().resources[3], cost + 3);
        table.play(&TWO_CUBES);
        table.play(&["bribe:commit", pay, finish]);
        assert_eq!(table.view().resources[3], 0);
    }
}

/// Once Construct has paid for three spaces, 15 → 0, Bribe is refused for its own cost
/// alone, and the transfer it names allows it.
#[test]
fn after_three_paid_spaces_bribe_waits_for_its_cost() {
    let mut table = Table::after(&THREE_PASSES);
    table.play(&[
        "syndicate:construct",
        "construct:havana:place",
        "construct:las-villas:place",
        "construct:camaguey-city:place",
    ]);
    let spent = table.view();
    assert_eq!(spent.resources[3], 0);
    let bribe = offered(&spent, "bribe");
    assert!(!bribe.supported);
    assert_eq!(
        bribe.explanation,
        "Bribe costs 3 Resources, and Syndicate has 0 Resources (R 4.5.4)."
    );
    assert_eq!(bribe.remedies, ["Request a Resource transfer"]);
    table.refuse("bribe");
    for (ask, held) in [("ask:0:2", 2), ("ask:0:1", 3)] {
        let amount = ask.rsplit_once(':').unwrap().1;
        table.play(&["transfer", ask, &format!("authorize:{amount}")]);
        assert_eq!(table.view().resources[3], held);
        assert_eq!(supported(&table.view(), "bribe"), held == 3);
    }
    table.play(&TWO_CUBES);
    table.play(&["bribe:commit", "end-construct"]);
    assert_eq!(table.view().resources[3], 0);
}

/// Every role after the 1st Eligible's Event takes Bribe in the Operation after the Event
/// box, whichever text it executed (R 2.3.4).
#[test]
fn bribe_accompanies_either_operation_after_each_event_text() {
    for route in [&SHADED[..], &UNSHADED[..]] {
        for (open, _, _, pay, finish) in OPERATIONS {
            for early in [false, true] {
                let mut table = Table::after(route);
                table.play(&[open]);
                if !early {
                    table.play(&[pay]);
                }
                table.play(&TWO_CUBES);
                table.play(&["bribe:commit"]);
                if early {
                    table.refuse(finish);
                    table.play(&[pay]);
                }
                // Finish's explanation names the Bribe it records.
                let paid = table.view();
                let last = offered(&paid, finish);
                assert!(last.supported);
                assert!(
                    last.explanation.contains("Bribe")
                        && !last.explanation.contains("without a Special Activity"),
                    "{}",
                    last.explanation
                );
                table.play(&[finish]);
                let settled = table.view();
                assert_eq!(
                    settled.eligibility.syndicate_box,
                    Some(SequenceBox::OperationAfterEvent)
                );
                assert_eq!(last_activity(&settled), Some(SpecialActivity::Bribe));
            }
        }
    }
}

/// After the 1st Eligible's Operation, with or without its Special Activity, Syndicate's
/// Limited Rally and Limited Construct take no Special Activity (R 2.3.5).
#[test]
fn limited_rally_and_limited_construct_refuse_bribe() {
    const TERROR: [&str; 8] = [
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:santiago:opposition",
        "terror:finish",
        "directorio:pass",
        "government:pass",
    ];
    const KIDNAP: [&str; 7] = [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "directorio:pass",
        "government:pass",
    ];
    for route in [&TERROR[..], &KIDNAP[..]] {
        for (open, pay) in [
            ("syndicate:limited-rally", "paid-rally:havana:place:1"),
            ("syndicate:limited-operation", "construct:havana:place"),
        ] {
            let mut table = Table::after(route);
            table.play(&[open]);
            for paid in [false, true] {
                if paid {
                    table.play(&[pay]);
                }
                let view = table.view();
                assert_eq!(view.bribe, None);
                let row = offered(&view, "bribe");
                assert!(!row.supported);
                assert_eq!(
                    row.explanation,
                    "A Limited Operation takes no Special Activity."
                );
                table.refuse("bribe");
                table.refuse("bribe:remove:santiago:troops");
            }
        }
    }
}

/// At card 17's action choice, Bribe names Rally, March, Terror or Construct as its remedy,
/// and choosing an open one makes it available.
#[test]
fn the_action_choice_names_the_operations_that_open_bribe() {
    let mut table = Table::after(&THREE_PASSES);
    let row = offered(&table.view(), "syndicate:bribe").clone();
    assert!(!row.supported);
    assert_eq!(row.remedies, ["Choose Rally, March, Terror or Construct"]);
    assert!(
        !row.explanation.contains("inspection only"),
        "{}",
        row.explanation
    );
    table.refuse("syndicate:bribe");
    for (open, ..) in OPERATIONS {
        table.play(&[open]);
        assert!(supported(&table.view(), "bribe"));
        table.play(&["back-to-choice"]);
    }
}

/// The Edition of Syndicate's action reports Bribe where it happened, between the paid
/// spaces: its space, its cost and what happened to each piece.
#[test]
fn an_edition_reports_bribe_between_the_spaces_it_came_between() {
    use cuba_libre_unfolded::editions::Editions;
    let mut table = Table::after(&[]);
    let mut editions = Editions::from(&table.view());
    for action in THREE_PASSES.into_iter().chain([
        "syndicate:rally",
        "paid-rally:camaguey-province:place:1",
        "bribe",
        "bribe:remove:camaguey-province:directorio-underground",
        "bribe:flip:camaguey-province:syndicate-underground",
        "bribe:commit",
        "paid-rally:havana:place:1",
        "paid-rally:finish",
    ]) {
        let owner = offered(&table.view(), action).owner;
        table.play(&[action]);
        editions.decided(
            &table.view(),
            owner,
            |revision| table.session.reports_since(revision),
            [true, false, false, false],
        );
    }
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    let edition = editions
        .latest_first()
        .find(|e| e.report.faction == Syndicate)
        .expect("an Edition of Syndicate's action");
    let articles = &edition.report.articles;
    let titles: Vec<_> = articles.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Syndicate Rallies in Camagüey Province",
            "Bribe in Camagüey Province",
            "Syndicate Rallies in Havana"
        ]
    );
    assert_eq!(
        articles[1].lines,
        [
            "Syndicate pays 3 Resources, 14 → 11.",
            "Directorio: 1 Underground Guerrilla returns to Available Forces.",
            "Syndicate: 1 Guerrilla turns Underground → Active.",
        ]
    );
}

/// A format-47 save, from before Bribe, is refused by name.
#[test]
fn a_format_47_save_is_refused_and_both_files_stay() {
    Table::after(&THREE_PASSES).refuses_as_format("47");
}

/// The refusal of a piece that holds Cash (local policy, #559) guards a case not found in
/// play: wherever the explored card-17 graph offers Bribe, no piece on the map holds Cash.
/// The graph prunes branches other modules cover, so positions only they reach are not
/// examined.
#[test]
fn no_cash_is_on_the_map_wherever_bribe_is_offered() {
    let mut offered_somewhere = 0;
    for explored in crate::explore::explored() {
        for node in &explored.nodes {
            if node.supported.contains(&(Syndicate, "bribe".to_owned())) {
                offered_somewhere += 1;
                assert!(
                    node.game.observe().spaces.iter().all(|s| s.cash.is_empty()),
                    "{}: Cash on the map while Bribe is offered",
                    explored.start
                );
            }
        }
    }
    assert!(
        offered_somewhere > 0,
        "the explored graph never offers Bribe"
    );
}
