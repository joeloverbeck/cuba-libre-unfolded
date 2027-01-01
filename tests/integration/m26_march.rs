//! 26July's March and its Infiltrate in every role on any card (#791; R 2.3.4, 2.3.5, 3.3.2,
//! 4.3.1). Expected results are worked by hand from the Living Rules, never taken from the
//! game's own output.
use super::{
    any_role::{box_of, count, offered, open},
    card_17_legal::beside,
    explore::{self, Picks},
    random_play::Match,
    session::act,
    shuffled_deck::deal,
};
use cuba_libre_unfolded::{
    Choice, Faction, Game, Group, Kind, Observation, Refusal, Space, Start, State, save::Session,
};
use std::collections::{BTreeMap, BTreeSet};

use Faction::{Government, M26};
use Kind::{Guerrilla, Police, Troops};
use State::{Active, Ordinary, Underground};

const EC: &str = "ec-oriente-sierra";
const HIDDEN: (Faction, Kind, State) = (M26, Guerrilla, Underground);
const FACE_UP: (Faction, Kind, State) = (M26, Guerrilla, Active);

/// A space of a prepared board: its id, its level and its pieces.
pub(super) type Prepared<'a> = (&'a str, i8, &'a [(Faction, Kind, State, u8)]);

/// These cards from the standard set-up, with each of `spaces` as it says.
pub(super) fn board(cards: &[u8], spaces: &[Prepared]) -> Start {
    let mut start = deal(cards);
    for (id, support, pieces) in spaces {
        let space = start.spaces.iter_mut().find(|s| s.id == *id).unwrap();
        space.support = *support;
        let group = |&(faction, kind, state, count)| Group {
            faction,
            kind,
            state,
            count,
        };
        space.pieces = pieces.iter().map(group).collect();
    }
    start
}

pub(super) fn playing(start: Start) -> Match {
    Match::at(start.game().unwrap())
}

/// Plans a `group`, "2:1" for 2 Underground and 1 Active Guerrillas: all that have not moved in
/// `origin`, unless `quantities` first sets fewer.
fn plan(played: &mut Match, origin: &str, destination: &str, quantities: &[&str], group: &str) {
    played.play(&[
        &format!("march:origin:{origin}"),
        &format!("march:destination:{destination}"),
    ]);
    played.play(quantities);
    played.play(&[&format!("march:group:{group}")]);
}

/// R 3.3.2, and its printed example: "A group of 2 Underground 26July Guerrillas March from
/// Sierra Maestra to Oriente, which has Passive Support and where there are 1 Police and 1
/// Troops cubes", and "flip to Active". Beside them:
/// - 2 more go to the economic center with 2 Police, which Activates them at no cost;
/// - 1 from Matanzas and 1 from Pinar del Río enter La Habana, with Support and 2 cubes, as two
///   groups of one: neither exceeds 3, and the one destination costs 1 Resource;
/// - 4 into Las Villas meet 3 Troops, and stay Underground where nothing Supports.
#[test]
fn a_march_as_1st_eligible_pays_by_destination_and_activates_by_group() {
    // Operation Fisherman prints 26July first.
    let mut played = playing(board(
        &[14, 1],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 4)]),
            (
                "oriente",
                1,
                &[
                    (Government, Police, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
            (EC, 0, &[(Government, Police, Ordinary, 2)]),
            ("matanzas", -1, &[(M26, Guerrilla, Underground, 5)]),
            ("pinar-del-rio", 2, &[(M26, Guerrilla, Underground, 1)]),
            ("la-habana", 1, &[(Government, Police, Ordinary, 2)]),
        ],
    ));
    assert_eq!(played.now().owner, M26);
    played.play(&["march"]);
    let two = ["march:quantity:0:3", "march:quantity:0:2"];
    plan(&mut played, "sierra-maestra", "oriente", &two, "2:0");
    plan(&mut played, "sierra-maestra", EC, &[], "2:0");
    let one = [
        "march:quantity:0:4",
        "march:quantity:0:3",
        "march:quantity:0:2",
        "march:quantity:0:1",
    ];
    plan(&mut played, "matanzas", "la-habana", &one, "1:0");
    plan(&mut played, "matanzas", "las-villas", &[], "4:0");
    plan(&mut played, "pinar-del-rio", "la-habana", &[], "1:0");
    played.play(&["march:finish"]);

    assert_eq!(
        played.now().resources,
        [15, 7, 5, 15],
        "3 paid destinations"
    );
    for (space, hidden, up) in [
        ("sierra-maestra", 0, 0),
        ("oriente", 0, 2),
        (EC, 0, 2),
        ("la-habana", 2, 0),
        ("las-villas", 4, 0),
        ("matanzas", 0, 0),
        ("pinar-del-rio", 0, 0),
    ] {
        assert_eq!(count(&played, space, HIDDEN), hidden, "{space}");
        assert_eq!(count(&played, space, FACE_UP), up, "{space}");
    }
    assert_eq!(box_of(&played, M26), Some("Operation Only"));
}

/// The spaces that a March step offers in `seen`, such as its origins for "march:origin:".
fn steps<'a>(seen: &'a Observation, step: &str) -> BTreeSet<&'a str> {
    let choices = seen.choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(step))
        .collect()
}

/// A Government Operation that pays for one space and does nothing there.
pub(super) const SWEEP: [&str; 4] = [
    "government:sweep",
    "sweep:dest:add:las-villas",
    "sweep:commit",
    "sweep:finish",
];

/// Oriente between two spaces with 26July Guerrillas, and one more in Santiago, which borders
/// Sierra Maestra alone.
const AROUND_ORIENTE: [Prepared; 3] = [
    (
        "sierra-maestra",
        -2,
        &[
            (M26, Guerrilla, Underground, 1),
            (M26, Guerrilla, Active, 2),
        ],
    ),
    ("camaguey-province", -1, &[(M26, Guerrilla, Underground, 1)]),
    (
        "santiago",
        0,
        &[
            (Government, Police, Ordinary, 2),
            (M26, Guerrilla, Underground, 1),
        ],
    ),
];

/// A Limited March "can involve pieces from multiple spaces but only 1 destination space", with
/// no Special Activity (R 2.3.5). 26July gets it as 2nd Eligible in its printed place, and as
/// the faction that replaces one that Passed (R 2.3.3, 2.3.4).
#[test]
fn a_limited_march_brings_several_origins_to_one_destination() {
    // Armored Cars prints Government, 26July; Rolando Masferrer has Directorio between them.
    for (card, before) in [(1, &[][..]), (5, &["directorio:pass"])] {
        let mut played = playing(board(&[card, 2], &AROUND_ORIENTE));
        played.play(&SWEEP);
        played.play(before);
        assert_eq!(played.now().owner, M26, "card {card}");
        let march = offered(&played, "march");
        assert!(march.supported && march.label.contains("Limited Operation"));
        assert!(played.now().choices.iter().all(|c| c.accompanies.is_none()));

        played.play(&["march", "march:origin:camaguey-province"]);
        let around = [
            "las-villas",
            "camaguey-city",
            "oriente",
            "ec-las-villas-camaguey",
        ];
        assert_eq!(steps(played.now(), "march:destination:"), around.into());
        played.play(&["march:destination:oriente", "march:group:1:0"]);
        // From now on Oriente is the one destination. Santiago does not border it.
        assert_eq!(
            steps(played.now(), "march:origin:"),
            ["sierra-maestra"].into()
        );
        played.play(&["march:origin:sierra-maestra"]);
        assert_eq!(
            steps(played.now(), "march:destination:"),
            ["oriente"].into()
        );
        played.play(&["march:destination:oriente", "march:group:1:2"]);
        let infiltrate = offered(&played, "infiltrate");
        assert!(!infiltrate.supported && infiltrate.rule.contains("R 2.3.5"));
        played.play(&["march:finish"]);

        assert_eq!(played.now().resources[M26.index()], 9, "one destination");
        assert_eq!(count(&played, "oriente", HIDDEN), 2);
        assert_eq!(count(&played, "oriente", FACE_UP), 2);
        assert_eq!(count(&played, "sierra-maestra", HIDDEN), 0);
        assert_eq!(box_of(&played, M26), Some("Limited Operation"));
        // The second to act settles the card, and is Ineligible for the next (R 2.3.7).
        assert!(open(&played, "advance-card"));
        assert!(!played.now().eligible[M26.index()]);
    }
}

/// R 3.3.2: "0 Resources to move to ECs", so 26July without Resources can still take a Limited
/// March there. After an Operation with a Special Activity its box is the one it shares with
/// the Event (R 2.3.4).
#[test]
fn a_limited_march_into_an_economic_center_needs_no_resources() {
    let mut start = board(&[1, 2], &AROUND_ORIENTE);
    start.resources[M26.index()] = 0;
    // An Active Guerrilla that Government's Air Strike removes (R 4.2.2).
    let mut played = playing(start);
    let [sweep @ .., finish] = SWEEP;
    played.play(&sweep);
    played.play(&[
        "air-strike",
        "air-strike:strike:sierra-maestra:26july:guerrilla",
        finish,
    ]);
    played.play(&["march"]);
    plan(&mut played, "sierra-maestra", EC, &[], "1:1");
    played.play(&["march:finish"]);
    assert_eq!(played.now().resources[M26.index()], 0);
    assert_eq!(count(&played, EC, HIDDEN), 1);
    assert_eq!(count(&played, EC, FACE_UP), 1);
    assert_eq!(box_of(&played, M26), Some("Limited Operation or Event"));
}

/// 26July becomes 1st Eligible where the faction before it Passes, and may execute "An Operation
/// (3.0)—with or without a Special Activity (4.0)" (R 2.3.3, 2.3.4). R 4.1 lets Infiltrate come
/// immediately before, during or after the March, and R 4.3.1 in any space without Support
/// that has or adjoins an Underground 26July Guerrilla, "including an EC", Police first.
#[test]
fn infiltrate_comes_before_during_or_after_a_march_wherever_it_qualifies() {
    let start = board(
        &[1, 2],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 2)]),
            // Without Support: Police go first.
            (
                "santiago",
                0,
                &[
                    (Government, Police, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
            (EC, 0, &[(Government, Troops, Ordinary, 1)]),
            // With Support, though it adjoins Sierra Maestra.
            ("oriente", 1, &[(Government, Police, Ordinary, 1)]),
            // Without a 26July Guerrilla near, until one arrives in Matanzas.
            ("las-villas", 0, &[(Government, Troops, Ordinary, 3)]),
        ],
    );
    let first = {
        let mut played = playing(start);
        played.play(&["government:pass", "march"]);
        played
    };
    let targets = |played: &Match| -> BTreeSet<String> {
        let choices = played.now().choices.iter().filter(|c| c.supported);
        choices
            .filter_map(|c| {
                c.action()
                    .strip_prefix("infiltrate:")?
                    .strip_suffix(":remove")
            })
            .map(str::to_owned)
            .collect()
    };
    let police = |played: &Match, space| count(played, space, (Government, Police, Ordinary));
    let troops = |played: &Match, space| count(played, space, (Government, Troops, Ordinary));
    let ended = |played: &Match| {
        assert_eq!(box_of(played, M26), Some("Operation + Special Activity"));
        // The 2nd Eligible may now take the Event too (R 2.3.4).
        let options = &played.now().next.as_ref().unwrap().options;
        assert_eq!(options, &["Pass", "Limited Operation", "Event"]);
    };

    // Before: Santiago's Police, replaced. The new Guerrilla Marches too.
    let mut before = first.clone();
    before.play(&["infiltrate"]);
    assert_eq!(targets(&before), ["santiago", EC].map(String::from).into());
    before.play(&["infiltrate:santiago:replace"]);
    assert_eq!(
        (police(&before, "santiago"), troops(&before, "santiago")),
        (0, 1)
    );
    assert!(!open(&before, "back-to-choice"), "it took effect");
    assert!(!open(&before, "march:finish"), "no space yet (R 4.1)");
    plan(&mut before, "santiago", "sierra-maestra", &[], "1:0");
    before.play(&["march:finish"]);
    assert_eq!(count(&before, "sierra-maestra", HIDDEN), 3);
    assert_eq!(before.now().resources[M26.index()], 9);
    ended(&before);

    // During: the group in Matanzas opens Las Villas. A second group follows.
    let mut during = first.clone();
    plan(&mut during, "la-habana", "matanzas", &[], "1:0");
    during.play(&["march:resolve-plan", "infiltrate"]);
    assert!(targets(&during).contains("las-villas"));
    during.play(&["infiltrate:las-villas:remove"]);
    assert_eq!(troops(&during, "las-villas"), 2);
    assert_eq!(count(&during, "las-villas", HIDDEN), 0);
    assert!(!open(&during, "march:origin:matanzas"), "it has moved");
    plan(&mut during, "sierra-maestra", "santiago", &[], "2:0");
    during.play(&["march:finish"]);
    assert_eq!(during.now().resources[M26.index()], 8);
    ended(&during);

    // After: 1 Troop of the economic center, which the last group has just entered.
    let mut after = first.clone();
    plan(&mut after, "sierra-maestra", EC, &[], "2:0");
    after.play(&[
        "march:resolve-plan",
        "infiltrate",
        &format!("infiltrate:{EC}:replace"),
    ]);
    assert_eq!(troops(&after, EC), 0);
    // 2 Guerrillas and 1 Troop do not exceed 3, so nobody was Activated (R 3.3.2).
    assert_eq!(count(&after, EC, HIDDEN), 3);
    after.play(&["march:finish"]);
    assert_eq!(after.now().resources[M26.index()], 10);
    ended(&after);
}

/// R 1.5.1 lets Resources move while 26July executes, and R 1.4.1 lets it remove its own
/// pieces then, in every role: here as 1st Eligible and in a Limited Operation.
#[test]
fn a_march_takes_transfers_and_removals_in_either_role() {
    for (card, before) in [(14, &[][..]), (1, &SWEEP)] {
        let mut start = board(&[card, 2], &AROUND_ORIENTE);
        start.resources = [15, 0, 5, 15];
        let mut played = playing(start);
        played.play(before);
        let government = played.now().resources[Government.index()];
        played.play(&["march", "march:origin:sierra-maestra"]);
        played.play(&["march:destination:oriente", "march:group:1:2"]);
        assert!(!open(&played, "march:finish"), "it cannot pay");
        // Government gives 3, and 26July gives 1 of them to Directorio.
        played.play(&["transfer", "ask:0:3", "authorize:3", "transfer", "give:2:1"]);
        assert_eq!(played.now().resources[Government.index()], government - 3);
        assert_eq!(played.now().resources[M26.index()], 2);
        // It returns an Active Guerrilla of its own, which clears the plan (local policy).
        played.play(&["remove", "remove:sierra-maestra:active:1", "done-removal"]);
        assert_eq!(count(&played, "sierra-maestra", FACE_UP), 1);
        plan(&mut played, "sierra-maestra", "oriente", &[], "1:1");
        played.play(&["march:finish"]);
        assert_eq!(played.now().resources[M26.index()], 1);
        assert_eq!(count(&played, "oriente", HIDDEN), 1);
        assert_eq!(count(&played, "oriente", FACE_UP), 1);
    }
}

/// R 4.1 lets Infiltrate come "immediately before" the March, so it may place the very
/// Guerrilla that Marches (R 4.3.1). 26July has no Resources, and its one Guerrilla borders no
/// economic center, so no other March is free: each choice that leaves none is refused, since
/// a Special Activity needs its Operation "in at least 1 space" (R 4.1). With a Resource given
/// first, each is open (R 1.5.1).
#[test]
fn an_early_infiltrate_may_place_the_guerrilla_that_marches() {
    let troops = (Government, Troops, Ordinary, 1);
    let mut start = board(
        &[14, 1],
        &[
            ("matanzas", -1, &[(M26, Guerrilla, Underground, 1), troops]),
            ("las-villas", 0, &[troops]),
            ("sierra-maestra", -2, &[(M26, Kind::Base, Ordinary, 1)]),
            ("santiago", 0, &[]),
            ("la-habana", 1, &[]),
        ],
    );
    start.resources[M26.index()] = 0;
    let mut played = playing(start);
    played.play(&["march", "infiltrate"]);
    for (choice, leaves_a_march) in [
        ("infiltrate:las-villas:replace", true),
        ("infiltrate:las-villas:remove", false),
        // Matanzas borders La Habana and Las Villas, for 1 Resource each.
        ("infiltrate:matanzas:replace", false),
        ("infiltrate:matanzas:remove", false),
    ] {
        let row = offered(&played, choice);
        assert_eq!(row.supported, leaves_a_march, "{choice}");
        if !leaves_a_march {
            // The other factions could give 26July that Resource before it (R 1.5.1).
            assert_eq!(row.remedies, ["Go back and request a Resource transfer"]);
        }
    }
    let mut funded = played.clone();
    funded.play(&["infiltrate:cancel", "transfer", "ask:3:1", "authorize:1"]);
    funded.play(&["infiltrate"]);
    for space in ["las-villas", "matanzas"] {
        for procedure in ["remove", "replace"] {
            let choice = format!("infiltrate:{space}:{procedure}");
            assert!(offered(&funded, &choice).supported, "{choice}");
        }
    }

    played.play(&["infiltrate:las-villas:replace"]);
    let center = "ec-las-villas-camaguey";
    plan(&mut played, "las-villas", center, &[], "1:0");
    played.play(&["march:finish"]);
    assert_eq!(count(&played, center, HIDDEN), 1);
    assert_eq!(count(&played, "matanzas", HIDDEN), 1);
    assert_eq!(played.now().resources[M26.index()], 0);
    assert_eq!(box_of(&played, M26), Some("Operation + Special Activity"));
}

/// The Guerrilla that replaces a cube comes from Available Forces (R 1.4.1, 4.3.1), so with all
/// 15 on the map Infiltrate only removes one.
#[test]
fn infiltrate_only_removes_where_no_guerrilla_is_available() {
    let start = board(
        &[14, 1],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 15)]),
            ("santiago", 0, &[(Government, Police, Ordinary, 1)]),
            ("la-habana", 1, &[]),
        ],
    );
    let mut played = playing(start);
    played.play(&["march", "infiltrate"]);
    assert!(offered(&played, "infiltrate:santiago:remove").supported);
    assert!(!offered(&played, "infiltrate:santiago:replace").supported);
}

/// Without a Guerrilla on the map 26July has nothing to March (R 3.3.2), in either role, so no
/// step of its decision opens an Infiltrate with March (R 4.3.1).
#[test]
fn without_a_guerrilla_march_and_its_infiltrate_are_refused() {
    let none: [Prepared; 3] = [
        ("sierra-maestra", -2, &[(M26, Kind::Base, Ordinary, 1)]),
        ("santiago", 0, &[]),
        ("la-habana", 1, &[]),
    ];
    let first = playing(board(&[14, 1], &none));
    for row in ["march", "march:infiltrate"] {
        let row = offered(&first, row);
        assert!(!row.supported);
        assert_eq!(row.refusal, Some(Refusal::NoGuerrilla), "{}", row.label);
        assert_eq!(row.remedies, [""; 0], "{}", row.label);
    }
    let mut second = playing(board(&[1, 2], &none));
    second.play(&SWEEP);
    assert_eq!(
        offered(&second, "march").refusal,
        Some(Refusal::NoGuerrilla)
    );
}

type FaceMap<'a> = BTreeMap<&'a str, [u8; 2]>;
type CashMap<'a> = BTreeMap<&'a str, [Vec<u8>; 2]>;
type WorkedGroup<'a> = (&'a str, &'a str, [u8; 2], [Vec<u8>; 2]);

/// One March worked by R 3.3.2 & R 4.5.2 while it is planned, on the board `seen`.
struct Worked<'a> {
    seen: &'a Observation,
    /// "All moving Guerrillas must end in a single destination space" (R 2.3.5, 3.3.2).
    limited: bool,
    /// 26July's Guerrillas by face in each space, less those planned to leave.
    left: FaceMap<'a>,
    /// 26July's Cash-holding Guerrillas' Cash amounts by face in each space, less planned.
    left_cash: CashMap<'a>,
    /// Each planned group: its origin, its destination, its Guerrillas by face, and its Cash.
    groups: Vec<WorkedGroup<'a>>,
}

impl<'a> Worked<'a> {
    /// Where a group from `origin` may still go: "Guerrillas moving from a space to the same
    /// final destination move as a single group".
    fn destinations(&self, origin: &str) -> BTreeSet<&'a str> {
        let planned = |to| {
            self.groups
                .iter()
                .any(|(o, d, _, _)| (*o, *d) == (origin, to))
        };
        let single = |to| !self.limited || self.groups.iter().all(|(_, d, _, _)| *d == to);
        let ids = self.seen.spaces.iter().map(|space| space.id.as_str());
        ids.filter(|to| beside(origin, to) && !planned(*to) && single(*to))
            .collect()
    }

    /// The spaces with a Guerrilla that may still go somewhere.
    fn origins(&self) -> BTreeSet<&'a str> {
        let holding = self.left.iter().filter(|(_, faces)| **faces != [0, 0]);
        holding
            .map(|(id, _)| *id)
            .filter(|id| !self.destinations(id).is_empty())
            .collect()
    }

    /// "Pay 1 Resource per final destination City or Province (0 Resources to move to ECs)."
    fn cost(&self) -> u8 {
        let destinations = self.groups.iter().map(|(_, to, _, _)| *to);
        let paid = destinations.filter(|to| !to.starts_with("ec-"));
        paid.collect::<BTreeSet<_>>().len() as u8
    }

    /// Each space's 26July Guerrillas and Cash holders by face once all have moved. A group
    /// turns Active where it enters an economic center or a space with Support and "the moving
    /// group's number of Guerrillas plus the number of cubes in the entered space exceeds 3",
    /// and Cash stays with its piece (R 4.5.2).
    fn arrived(&self) -> (FaceMap<'a>, CashMap<'a>) {
        let mut now = self.left.clone();
        let mut now_cash = self.left_cash.clone();
        for (_, to, [hidden, up], cash) in &self.groups {
            let space = self.seen.spaces.iter().find(|s| s.id == *to).unwrap();
            let cubes = space.pieces.iter();
            let cubes = cubes.filter(|p| matches!(p.kind, Troops | Police));
            let met = hidden + up + cubes.map(|p| p.count).sum::<u8>();
            let watched = space.support > 0 || to.starts_with("ec-");
            let turned = watched && met > 3;
            let faces = now.get_mut(to).unwrap();
            let cfaces = now_cash.get_mut(to).unwrap();
            if turned {
                faces[1] += hidden + up;
                cfaces[1].extend_from_slice(&cash[0]);
                cfaces[1].extend_from_slice(&cash[1]);
            } else {
                faces[0] += hidden;
                faces[1] += up;
                cfaces[0].extend_from_slice(&cash[0]);
                cfaces[1].extend_from_slice(&cash[1]);
            }
        }
        for faces in now_cash.values_mut() {
            for c in faces {
                c.sort_unstable_by(|a, b| b.cmp(a));
            }
        }
        (now, now_cash)
    }
}

/// 26July's Guerrillas by face in each space.
fn guerrillas(seen: &Observation) -> BTreeMap<&str, [u8; 2]> {
    let of = |space: &Space, piece| {
        let alike = space.pieces.iter().filter(|p| p.piece() == piece);
        alike.map(|p| p.count).sum()
    };
    let spaces = seen.spaces.iter();
    spaces
        .map(|s| (s.id.as_str(), [of(s, HIDDEN), of(s, FACE_UP)]))
        .collect()
}

/// 26July's Cash holders by face in each space, sorted descending.
fn guerrilla_cash(seen: &Observation) -> BTreeMap<&str, [Vec<u8>; 2]> {
    let of = |space: &Space, piece| {
        let mut held: Vec<u8> = space
            .cash
            .iter()
            .filter(|h| h.piece() == piece)
            .map(|h| h.cash)
            .collect();
        held.sort_unstable_by(|a, b| b.cmp(a));
        held
    };
    seen.spaces
        .iter()
        .map(|s| (s.id.as_str(), [of(s, HIDDEN), of(s, FACE_UP)]))
        .collect()
}

/// What one random March turned out to be.
struct Played {
    limited: bool,
    affordable: bool,
    /// Whether a Guerrilla turned Active.
    turned: bool,
    /// Whether Cash moved with a Guerrilla.
    carried_cash: bool,
    groups: usize,
}

/// R 3.3.2 & R 4.5.2 "from any board": wherever 26July could choose March in the random games,
/// it plans random groups, with and without Cash. At each step the game offers the origins and
/// the destinations that the rules leave, and its Finish takes the price and leaves the faces
/// and Cash holders that they give.
#[test]
fn a_march_from_any_board_moves_pays_and_activates_as_the_rules_say() {
    let boards: Vec<Observation> = explore::shuffled().iter().map(Game::observe).collect();
    let marches: Vec<usize> = (0..boards.len())
        .filter(|&at| {
            let seen = &boards[at];
            if seen.launder.as_ref().is_some_and(|l| l.choosing()) {
                return false;
            }
            let Some(march) = seen.choices.iter().find(|c| c.action() == "march") else {
                return false;
            };
            // In every role it needs a Guerrilla, and no Resources yet (R 1.5.1).
            let any = guerrillas(seen).values().any(|faces| *faces != [0, 0]);
            assert_eq!(march.supported, any, "{seen:?}");
            any
        })
        .collect();
    // Each board is planned several times, since few let two groups of a Limited March meet.
    let planned: Vec<(usize, u64)> = (0..24)
        .flat_map(|round| marches.iter().map(move |&at| (at, round)))
        .collect();
    let played = explore::parallel(&planned, |_, &(at, round)| {
        let seen = &boards[at];
        let mut game = explore::shuffled()[at].clone();
        let mut picks = Picks(at as u64 + (round << 32));
        // Any Operation before it leaves a Limited one. No Event comes before it: each card
        // whose Event this build plays prints 26July first.
        let actions = &seen.eligibility.card_actions;
        let mut worked = Worked {
            seen,
            limited: actions.iter().any(|action| !action.kind.is_pass()),
            left: guerrillas(seen),
            left_cash: guerrilla_cash(seen),
            groups: vec![],
        };
        explore::choose(&mut game, "march");
        for _ in 0..=picks.below(6) {
            let origins = worked.origins();
            assert_eq!(steps(&game.observe(), "march:origin:"), origins);
            if origins.is_empty() {
                break;
            }
            let from = *origins.iter().nth(picks.below(origins.len())).unwrap();
            explore::choose(&mut game, &format!("march:origin:{from}"));
            let destinations = worked.destinations(from);
            assert_eq!(steps(&game.observe(), "march:destination:"), destinations);
            let to = picks.below(destinations.len());
            let to = *destinations.iter().nth(to).unwrap();
            explore::choose(&mut game, &format!("march:destination:{to}"));
            // The step starts with every Guerrilla that is left, bare and Cash-holding.
            let left = worked.left[from];
            let left_cash = worked.left_cash[from].clone();
            let mut bare = [
                left[0] - left_cash[0].len() as u8,
                left[1] - left_cash[1].len() as u8,
            ];
            let mut cash = left_cash.clone();
            let total_selected =
                |b: [u8; 2], c: &[Vec<u8>; 2]| b[0] + b[1] + c[0].len() as u8 + c[1].len() as u8;
            for face in 0..2 {
                let target_bare = picks.below(usize::from(bare[face]) + 1) as u8;
                while bare[face] > target_bare && total_selected(bare, &cash) > 1 {
                    bare[face] -= 1;
                    explore::choose(&mut game, &format!("march:quantity:{face}:{}", bare[face]));
                }
                let mut distinct = cash[face].clone();
                distinct.dedup();
                for held in distinct {
                    let cur = cash[face].iter().filter(|&&h| h == held).count() as u8;
                    let target = picks.below(usize::from(cur) + 1) as u8;
                    let mut n = cur;
                    while n > target && total_selected(bare, &cash) > 1 {
                        n -= 1;
                        let pos = cash[face].iter().position(|&h| h == held).unwrap();
                        cash[face].remove(pos);
                        explore::choose(
                            &mut game,
                            &format!("march:quantity:{face}:cash:{held}:{n}"),
                        );
                    }
                }
            }
            let group = [bare[0] + cash[0].len() as u8, bare[1] + cash[1].len() as u8];
            let group_id = if cash[0].is_empty() && cash[1].is_empty() {
                format!("march:group:{}:{}", group[0], group[1])
            } else {
                let slug = |v: &[u8]| {
                    if v.is_empty() {
                        "0".to_owned()
                    } else {
                        v.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
                    }
                };
                format!(
                    "march:group:{}:{}:cash:{}:{}",
                    group[0],
                    group[1],
                    slug(&cash[0]),
                    slug(&cash[1])
                )
            };
            explore::choose(&mut game, &group_id);
            let staying = [left[0] - group[0], left[1] - group[1]];
            let mut staying_cash = left_cash;
            for face in 0..2 {
                for &held in &cash[face] {
                    let pos = staying_cash[face].iter().position(|&h| h == held).unwrap();
                    staying_cash[face].remove(pos);
                }
            }
            worked.left.insert(from, staying);
            worked.left_cash.insert(from, staying_cash);
            worked.groups.push((from, to, group, cash));
        }
        let had = seen.resources[M26.index()];
        let affordable = worked.cost() <= had;
        let finish = offered_in(&game, "march:finish");
        assert_eq!(finish.supported, affordable, "{:?}", worked.groups);
        let mut turned = false;
        let carried_cash = worked
            .groups
            .iter()
            .any(|(_, _, _, c)| !c[0].is_empty() || !c[1].is_empty());
        if affordable {
            explore::choose(&mut game, "march:finish");
            let after = game.observe();
            let paid = had - after.resources[M26.index()];
            assert_eq!(paid, worked.cost(), "{:?}", worked.groups);
            let (arrived, arrived_cash) = worked.arrived();
            assert_eq!(guerrillas(&after), arrived, "{:?}", worked.groups);
            assert_eq!(guerrilla_cash(&after), arrived_cash, "{:?}", worked.groups);
            let active = |of: &BTreeMap<&str, [u8; 2]>| of.values().map(|f| f[1]).sum::<u8>();
            turned = active(&arrived) > active(&guerrillas(seen));
        }
        Played {
            limited: worked.limited,
            affordable,
            turned,
            carried_cash,
            groups: worked.groups.len(),
        }
    });
    let count = |case: fn(&Played) -> bool| played.iter().filter(|march| case(march)).count();
    let reached = [
        count(|m| !m.limited && m.affordable && m.groups > 1),
        count(|m| m.limited && m.affordable && m.groups > 1),
        count(|m| !m.limited && m.turned),
        count(|m| m.limited && m.turned),
        count(|m| !m.affordable),
        count(|m| m.affordable && m.carried_cash),
    ];
    assert!(reached.iter().all(|n| *n >= 5), "{reached:?}");
}

/// A choice of `game`'s decision, offered or refused.
fn offered_in(game: &Game, action: &str) -> Choice {
    let choices = game.observe().choices;
    choices.into_iter().find(|c| c.action() == action).unwrap()
}

/// A save keeps where Infiltrate acted, on which cube and when in its March, which the panels
/// list, also once the March has ended. A format-55 save, which kept only that Infiltrate was
/// used, is refused, and it and its `.previous` stay as they were (ADR 0003).
#[test]
fn a_committed_infiltrate_reopens_as_it_was_and_a_format_55_save_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-in-march.json");
    let mut play = Session::create_from(&path, deal(&[14, 1])).unwrap();
    for action in [
        "march",
        "march:origin:la-habana",
        "march:destination:matanzas",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:santiago:replace",
    ] {
        act(&mut play, action);
    }
    let open = play.observe();
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), open);
    act(&mut play, "march:finish");
    let ended = play.observe();
    drop(play);
    assert_eq!(Session::open(&path, None).unwrap().observe(), ended);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("55");
    std::fs::write(&path, super::persistence::reseal(&record)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    let why = "in format 55; this build reads format 69";
    assert!(error.contains(why), "{error}");
    assert_eq!(files(), before);
}
