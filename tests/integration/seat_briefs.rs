//! What each faction's seat brief says (#204; GLOSSARY.md, "Seat brief"); `seat_brief` is
//! the development seat's brief replies, another thing. Expectations are worked by hand
//! from the March 2019 Living Rules and the prepared position's inventory, never read from
//! the brief's own tables: each number's rule is beside it. That no brief holds anything
//! hidden is `faction_seats`' test, with the views.

use crate::{explore, faction_seats::later_positions};
use cuba_libre_unfolded::{
    Choice, Faction, Game, Kind, State,
    faction_seats::{Brief, Host, Pieces, Table},
    reports::Report,
    save::{Proclamation, Session},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use Faction::{Directorio, Government, M26, Syndicate};

/// Seed 5's Kidnap die is a 3.
fn played(actions: &[&str]) -> Game {
    let mut game = Game::opening_with_seed(5);
    for action in actions {
        explore::choose(&mut game, action);
    }
    game
}

fn brief(game: &Game, faction: Faction) -> Brief {
    Brief::of(&game.observe(), faction)
}

/// The prepared position, at 26July's decision on card 17 (tactical handoff, "Starting
/// position").
fn opening() -> Game {
    played(&[])
}

/// After the shaded text. Kidnap takes 3 Resources, which pay Terror in Santiago and Oriente
/// (R 4.3.3, 3.3.4). While the Event is executed the Syndicate gives Directorio 4 (R 1.5.1)
/// and Directorio removes its Guerrilla from Camagüey Province (R 1.4.1). Then every 26July
/// Guerrilla is Active (card 17, shaded).
fn after_shaded() -> Game {
    played(&[
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "terror:oriente",
        "end-terror",
        "event:shaded",
        "transfer",
        "ask:3:4",
        "authorize:4",
        "remove",
        "remove:camaguey-province:underground:1",
        "done-removal",
        "resolve-shaded",
    ])
}

/// After the unshaded text. Terror in Santiago alone; Directorio gives the Syndicate its 5
/// Resources (R 1.5.1) and grants 26July the free Rally, which places 4 Guerrillas in Sierra
/// Maestra: twice its 1 Base plus twice its 1 Population (R 3.3.1).
fn after_unshaded() -> Game {
    played(&[
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:unshaded",
        "transfer",
        "give:3:5",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:4",
    ])
}

/// What a faction's standing must be: its total, its margin (R 7.3) and what contributes,
/// in the map's space order.
struct Expected {
    faction: Faction,
    score: i16,
    margin: i16,
    contributions: &'static [&'static str],
}

/// Total Support: 2 × the Population in Active Support + 1 × that in Passive Support
/// (R 1.6.3): 12 + 1 + 2 + 1 = 16, and 16 − 18 = −2 (R 7.3). Nothing played in these
/// positions shifts a space at Support, so it stays so after either text.
const SUPPORT: Expected = Expected {
    faction: Government,
    score: 16,
    margin: -2,
    contributions: &[
        "Havana: 6 × 2 = 12",
        "Camagüey City: 1 × 1 = 1",
        "Pinar del Río: 1 × 2 = 2",
        "La Habana: 1 × 1 = 1",
    ],
};

fn positions() -> [(&'static str, Game, [Expected; 4]); 3] {
    const CASINOS: [&str; 3] = [
        "Havana: 1 Casino = 1",
        "Pinar del Río: 1 Casino = 1",
        "La Habana: 1 Casino = 1",
    ];
    [
        (
            "opening",
            opening(),
            [
                SUPPORT,
                // Total Opposition 1 + 1 + 2 + 2 = 6 (R 1.6.3) and 1 Base: 7 − 15 = −8.
                Expected {
                    faction: M26,
                    score: 7,
                    margin: -8,
                    contributions: &[
                        "Matanzas: 1 × 1 = 1",
                        "Camagüey Province: 1 × 1 = 1",
                        "Oriente: 2 × 1 = 2",
                        "Sierra Maestra: 1 × 2 = 2",
                        "Sierra Maestra: 1 Base = 1",
                    ],
                },
                // It alone is in Camagüey Province, Population 1; in Havana its 2 do not
                // exceed the Government's 10 and 1 open Casino (R 1.7). No Base: 1 − 9 = −8.
                Expected {
                    faction: Directorio,
                    score: 1,
                    margin: -8,
                    contributions: &["Camagüey Province: 1 × 1 = 1"],
                },
                // 3 open Casinos and 15 Resources: the lower of 3 − 7 and 15 − 30 (R 7.3).
                Expected {
                    faction: Syndicate,
                    score: 3,
                    margin: -15,
                    contributions: &[CASINOS[0], CASINOS[1], CASINOS[2], "Resources: 15"],
                },
            ],
        ),
        (
            "after the shaded text",
            after_shaded(),
            [
                SUPPORT,
                // Terror moved Santiago from Neutral to Passive and Oriente from Passive to
                // Active Opposition (R 3.3.4): 1 + 1 + 1 + 4 + 2 = 9 and 1 Base: 10 − 15.
                Expected {
                    faction: M26,
                    score: 10,
                    margin: -5,
                    contributions: &[
                        "Santiago de Cuba: 1 × 1 = 1",
                        "Matanzas: 1 × 1 = 1",
                        "Camagüey Province: 1 × 1 = 1",
                        "Oriente: 2 × 2 = 4",
                        "Sierra Maestra: 1 × 2 = 2",
                        "Sierra Maestra: 1 Base = 1",
                    ],
                },
                // Camagüey Province holds no piece, so nobody Controls it (R 1.7): 0 − 9.
                Expected {
                    faction: Directorio,
                    score: 0,
                    margin: -9,
                    contributions: &[],
                },
                // It gave 4 of its 15: the lower of 3 − 7 and 11 − 30.
                Expected {
                    faction: Syndicate,
                    score: 3,
                    margin: -19,
                    contributions: &[CASINOS[0], CASINOS[1], CASINOS[2], "Resources: 11"],
                },
            ],
        ),
        (
            "after the unshaded text",
            after_unshaded(),
            [
                SUPPORT,
                // Santiago at Passive Opposition: 1 + 1 + 1 + 2 + 2 = 7 and 1 Base: 8 − 15.
                // The placed Guerrillas add nothing (R 1.6.3).
                Expected {
                    faction: M26,
                    score: 8,
                    margin: -7,
                    contributions: &[
                        "Santiago de Cuba: 1 × 1 = 1",
                        "Matanzas: 1 × 1 = 1",
                        "Camagüey Province: 1 × 1 = 1",
                        "Oriente: 2 × 1 = 2",
                        "Sierra Maestra: 1 × 2 = 2",
                        "Sierra Maestra: 1 Base = 1",
                    ],
                },
                Expected {
                    faction: Directorio,
                    score: 1,
                    margin: -8,
                    contributions: &["Camagüey Province: 1 × 1 = 1"],
                },
                // It was given 5: the lower of 3 − 7 and 20 − 30.
                Expected {
                    faction: Syndicate,
                    score: 3,
                    margin: -10,
                    contributions: &[CASINOS[0], CASINOS[1], CASINOS[2], "Resources: 20"],
                },
            ],
        ),
    ]
}

/// All four briefs of each position give every faction's standing as worked from the rules:
/// the reader's own as its victory, the other three as its rivals'.
#[test]
fn every_standing_and_margin_is_worked_from_the_rules() {
    for (position, game, expected) in positions() {
        for faction in Faction::ALL {
            let brief = brief(&game, faction);
            assert_eq!(brief.faction, faction);
            assert_eq!(brief.revision, game.observe().revision, "{position}");
            let own = std::iter::once(&brief.victory);
            let told: Vec<_> = own.chain(&brief.rivals).collect();
            assert_eq!(told[0].standing.faction, faction);
            assert_eq!(told.len(), 4);
            for expected in &expected {
                let at = format!("{position}: {faction:?} is told of {:?}", expected.faction);
                let said = told
                    .iter()
                    .find(|said| said.standing.faction == expected.faction)
                    .expect(&at);
                assert_eq!(said.name, expected.faction.name(), "{at}");
                assert_eq!(said.standing.score, expected.score, "{at}");
                assert_eq!(said.standing.margin, expected.margin, "{at}");
                assert_eq!(said.standing.contributions, expected.contributions, "{at}");
            }
            // What the Government's margin leaves out of its condition: of the three Cities
            // only Havana is at Active Support (R 7.2).
            let government = told
                .iter()
                .find(|said| said.standing.faction == Government)
                .unwrap();
            assert_eq!(
                government.standing.extra,
                "Active Support cities 1/3 (not met)"
            );
        }
    }
}

/// A rival is told of in the words of its own brief's condition and standing, and nothing
/// else of that brief is in another's, so no brief holds text meant for another faction.
#[test]
fn a_rival_is_told_of_in_the_words_of_its_own_brief() {
    for (_, game, _) in positions() {
        let own = Faction::ALL.map(|faction| brief(&game, faction));
        for brief in &own {
            let rivals: BTreeSet<_> = brief
                .rivals
                .iter()
                .map(|rival| rival.standing.faction.index())
                .collect();
            assert_eq!(rivals.len(), 3);
            assert!(!rivals.contains(&brief.faction.index()));
            for rival in &brief.rivals {
                assert_eq!(*rival, own[rival.standing.faction.index()].victory);
            }
            assert!(brief.who.starts_with("You play "), "{}", brief.who);
            let whole = format!("{brief:?}");
            for other in own.iter().filter(|other| other.faction != brief.faction) {
                assert!(!whole.contains(other.who));
            }
        }
    }
}

type Piece<'a> = (Option<&'a str>, Kind, Option<State>, u8);

fn told(pieces: &[Pieces]) -> Vec<Piece<'_>> {
    pieces
        .iter()
        .map(|p| (p.space.as_deref(), p.kind, p.state, p.count))
        .collect()
}

/// A faction's own pieces by space, and its Available Forces: the chart of p. 20 less what
/// is on the map (R 1.4.1).
#[test]
fn its_pieces_and_available_forces_are_those_of_the_position() {
    use Kind::{Base, Casino, Guerrilla, Police, Troops};
    use State::{Active, Open, Ordinary, Underground};
    let on = |space, kind, state, count| (Some(space), kind, Some(state), count);
    let left = |kind, count| (None, kind, None, count);

    let opening = opening();
    let government = brief(&opening, Government);
    assert_eq!(
        told(&government.pieces),
        [
            on("Havana", Troops, Ordinary, 6),
            on("Havana", Police, Ordinary, 4),
            on("Camagüey City", Troops, Ordinary, 1),
            on("Camagüey City", Police, Ordinary, 2),
            on("Santiago de Cuba", Troops, Ordinary, 2),
            on("Santiago de Cuba", Police, Ordinary, 1),
            on("Las Villas", Troops, Ordinary, 3),
        ]
    );
    // 15 − 12 Troops, 15 − 7 Police, 2 Bases.
    assert_eq!(
        told(&government.available),
        [left(Troops, 3), left(Police, 8), left(Base, 2)]
    );
    let syndicate = brief(&opening, Syndicate);
    assert_eq!(
        told(&syndicate.pieces),
        [
            on("Havana", Casino, Open, 1),
            on("Pinar del Río", Casino, Open, 1),
            on("La Habana", Casino, Open, 1),
        ]
    );
    // 6 Guerrillas; 10 − 3 Casinos.
    assert_eq!(
        told(&syndicate.available),
        [left(Guerrilla, 6), left(Casino, 7)]
    );

    // All 26July Guerrillas are Active; 15 − 3 Guerrillas, 4 − 1 Bases.
    let shaded = after_shaded();
    let m26 = brief(&shaded, M26);
    assert_eq!(
        told(&m26.pieces),
        [
            on("Santiago de Cuba", Guerrilla, Active, 2),
            on("Oriente", Guerrilla, Active, 1),
            on("Sierra Maestra", Base, Ordinary, 1),
        ]
    );
    assert_eq!(told(&m26.available), [left(Guerrilla, 12), left(Base, 3)]);
    // Its removed Guerrilla went to Available: 15 − 2.
    let directorio = brief(&shaded, Directorio);
    assert_eq!(
        told(&directorio.pieces),
        [on("Havana", Guerrilla, Underground, 2)]
    );
    assert_eq!(
        told(&directorio.available),
        [left(Guerrilla, 13), left(Base, 4)]
    );

    // Santiago's Terror Activated one of two; the Rally placed four: 15 − 7.
    let m26 = brief(&after_unshaded(), M26);
    let mut pieces = told(&m26.pieces);
    pieces.sort_by_key(|piece| format!("{piece:?}"));
    assert_eq!(
        pieces,
        [
            on("Oriente", Guerrilla, Underground, 1),
            on("Santiago de Cuba", Guerrilla, Active, 1),
            on("Santiago de Cuba", Guerrilla, Underground, 1),
            on("Sierra Maestra", Base, Ordinary, 1),
            on("Sierra Maestra", Guerrilla, Underground, 4),
        ]
    );
    assert_eq!(told(&m26.available), [left(Guerrilla, 8), left(Base, 3)]);
}

const NOT: &str = "not in this build";
/// Card 17's unshaded text gives the free Rally to 26July or Directorio, in each space it
/// has a Base, as if Neutral; the executing faction selects which (R 5.1).
const FREE: &str = "on card 17, if the Event executor plays the unshaded Event and selects this faction (R 5.1): free, in each space where it has a Base, whatever the Support or Opposition there";
/// Directorio plays ordinary paid Rally on cards 19 and 21 in addition to card 17's
/// conditional Event grant. Card 17 offers its paid Rally as 1st Eligible after 26July's
/// Pass, after 26July's Event, and as a Limited Rally after its Operation (#523).
const DIRECTORIO_RALLY: &str = "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation, on card 19, and on card 21 as a paid Operation; and on card 17, if the Event executor plays the unshaded Event and selects this faction (R 5.1): free, in each space where it has a Base, whatever the Support or Opposition there";
/// R 2.3.4–5 and #550: card 17 offers Government's Train as 1st Eligible after two
/// Passes, as 2nd Eligible after the 1st Eligible's Event, and as a Limited Train after
/// its Operation.
const GOVERNMENT_TRAIN: &str = "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation";
/// R 2.3.4–5 and #524: card 17 offers Government's Assault as 1st Eligible after two
/// Passes, as 2nd Eligible after the 1st Eligible's Event, and as a Limited Assault after
/// its Operation; card 18 after 26July's Pass.
const GOVERNMENT_ASSAULT: &str = "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation, and on card 18";
const M26_RALLY: &str = "on cards 17 and 22 as a paid Operation; and on card 17, if the Event executor plays the unshaded Event and selects this faction (R 5.1): free, in each space where it has a Base, whatever the Support or Opposition there";

/// A name and its section, with where this build plays it.
type Operation = (&'static str, &'static str, &'static str);
/// A name, its section and what it may accompany, with where this build plays it.
type Activity = (&'static str, &'static str, &'static str, &'static str);

/// The Operations of R 3.2 and 3.3 and the Special Activities of R 4.2 to 4.5, faction by
/// faction.
const RULES: [(Faction, [Operation; 4], [Activity; 3]); 4] = [
    (
        Government,
        [
            ("Train", "R 3.2.1", GOVERNMENT_TRAIN),
            ("Garrison", "R 3.2.2", GOVERNMENT_TRAIN),
            ("Sweep", "R 3.2.3", GOVERNMENT_TRAIN),
            ("Assault", "R 3.2.4", GOVERNMENT_ASSAULT),
        ],
        [
            (
                "Transport",
                "R 4.2.1",
                "any Operation (R 4.1.1)",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
            (
                "Air Strike",
                "R 4.2.2",
                "Garrison, Sweep or Assault",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
            (
                "Reprisal",
                "R 4.2.3",
                "Garrison, Sweep or Assault",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
        ],
    ),
    (
        M26,
        [
            ("Rally", "R 3.3.1", M26_RALLY),
            ("March", "R 3.3.2", "on card 17"),
            ("Attack", "R 3.3.3", "on card 17"),
            ("Terror", "R 3.3.4", "on card 17"),
        ],
        [
            ("Infiltrate", "R 4.3.1", "Rally or March", "on card 17"),
            ("Ambush", "R 4.3.2", "Attack", "on card 17"),
            ("Kidnap", "R 4.3.3", "Terror", "on card 17"),
        ],
    ),
    (
        Directorio,
        [
            ("Rally", "R 3.3.1", DIRECTORIO_RALLY),
            (
                "March",
                "R 3.3.2",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation",
            ),
            (
                "Attack",
                "R 3.3.3",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation",
            ),
            (
                "Terror",
                "R 3.3.4",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation",
            ),
        ],
        [
            (
                "Subvert",
                "R 4.4.1",
                "Rally or March",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
            (
                "Ambush",
                "R 4.4.2",
                "Attack",
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
            ("Assassinate", "R 4.4.3", "Terror", NOT),
        ],
    ),
    (
        Syndicate,
        [
            (
                "Rally",
                "R 3.3.1",
                // Card 17 (#556): after three Passes, after the 1st Eligible's Event, and as
                // a Limited Rally after its Operation.
                "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation",
            ),
            ("March", "R 3.3.2", NOT),
            ("Terror", "R 3.3.4", NOT),
            (
                "Construct",
                "R 3.3.5",
                // Card 17 (#525): after three Passes, after the 1st Eligible's Event, and as
                // a Limited Construct after its Operation, which takes no Profit (R 2.3.5).
                "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation, on card 18, on card 20 (with or without Profit), and on card 22",
            ),
        ],
        [
            (
                "Profit",
                "R 4.5.1",
                "Rally, March or Construct",
                // Not with a Limited Construct (R 2.3.5).
                "on card 17 as 1st Eligible or 2nd Eligible after an Event, and on card 20",
            ),
            (
                "Muscle",
                "R 4.5.3",
                "Rally, March or Construct",
                // Not with a Limited Operation (R 2.3.5).
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
            (
                "Bribe",
                "R 4.5.4",
                "any Operation (R 4.1.1)",
                // Not with a Limited Operation (R 2.3.5).
                "on card 17 as 1st Eligible or 2nd Eligible after an Event",
            ),
        ],
    ),
];

#[test]
fn each_faction_has_the_operations_and_special_activities_of_the_rules() {
    for (faction, operations, activities) in RULES {
        let brief = brief(&opening(), faction);
        let told: Vec<_> = brief
            .operations
            .iter()
            .map(|o| (o.name, o.rule, o.played.as_str()))
            .collect();
        assert_eq!(told, operations, "{faction:?}");
        assert!(brief.operations.iter().all(|o| o.accompanies.is_none()));
        let told: Vec<_> = brief
            .special_activities
            .iter()
            .map(|a| (a.name, a.rule, a.accompanies.unwrap(), a.played.as_str()))
            .collect();
        assert_eq!(told, activities, "{faction:?}");
        for action in brief.operations.iter().chain(&brief.special_activities) {
            assert!(action.purpose.ends_with('.'), "{}", action.purpose);
        }
        assert!(brief.rules.edition.contains("March 2019"));
        assert!(
            brief
                .rules
                .read_at
                .ends_with("CL-RULES-2019-LivingRules.pdf")
        );
    }
}

/// The thresholds of R 7.2 and 7.3, and where the rules of one Operation differ by faction
/// (R 3.3.1, 3.3.4). The accepted reading of 26July's Terror is the tactical handoff's
/// "Direction reconciliation": toward Active Opposition only. The rest of the wording is
/// checked against the rules by its reviewer.
#[test]
fn what_differs_by_faction_in_the_rules_differs_in_the_briefs() {
    let cases = [
        (
            Government,
            "exceeds 18 (R 7.2)",
            "Total Support − 18 (R 7.3)",
            &[][..],
        ),
        (
            M26,
            "exceeds 15 (R 7.2)",
            "Bases − 15 (R 7.3)",
            &[
                ("Rally", "at Neutral or Opposition"),
                ("Rally", "replaces 2 with a Base"),
                ("Terror", "1 level toward Active Opposition"),
            ],
        ),
        (
            Directorio,
            "exceeds 9 (R 7.2)",
            "Bases − 9 (R 7.3)",
            &[
                ("Rally", "at Neutral, Passive Support or Passive Opposition"),
                ("Rally", "replaces 2 with a Base"),
                ("Terror", "1 level toward Neutral"),
            ],
        ),
        (
            Syndicate,
            "more than 7 open Casinos and Resources above 30 (R 7.2)",
            "open Casinos − 7 and Syndicate Resources − 30 (R 7.3)",
            &[
                ("Rally", "where it has an open Casino"),
                ("Terror", "1 level toward Neutral"),
            ],
        ),
    ];
    for (faction, condition, margin, wording) in cases {
        let brief = brief(&opening(), faction);
        let victory = &brief.victory;
        assert!(victory.condition.contains(condition), "{victory:?}");
        assert!(victory.margin_rule.contains(margin), "{victory:?}");
        for (name, said) in wording {
            let operation = brief.operations.iter().find(|o| o.name == *name).unwrap();
            assert!(operation.purpose.contains(said), "{operation:?}");
        }
    }
}

/// The Operations and Special Activities `choice` takes, if any; granting the Event's
/// Rally does not Rally anywhere. Every action the positions offer is named, so a new one
/// fails here until it is.
fn taken(choice: &Choice) -> Vec<(Faction, &'static str)> {
    match choice.action() {
        "attack:ambush" => vec![(choice.owner, "Ambush")],
        "attack" | "directorio:attack" => vec![(choice.owner, "Attack")],
        action if action.starts_with("attack:") => vec![],
        "government:train" => vec![(choice.owner, "Train")],
        "train:finish" => vec![],
        train if train.starts_with("train:") => vec![(Faction::Government, "Train")],
        "government:garrison" => vec![(choice.owner, "Garrison")],
        "garrison:finish" => vec![],
        garrison if garrison.starts_with("garrison:assault:") => {
            vec![
                (Faction::Government, "Garrison"),
                (Faction::Government, "Assault"),
            ]
        }
        garrison if garrison.starts_with("garrison:") => vec![(Faction::Government, "Garrison")],
        "government:sweep" => vec![(choice.owner, "Sweep")],
        sweep if sweep.starts_with("sweep:") => vec![(Faction::Government, "Sweep")],
        "government:assault" => vec![(choice.owner, "Assault")],
        "syndicate:limited-operation" | "syndicate:construct" => {
            vec![(choice.owner, "Construct")]
        }
        // Construct with Profit takes both Construct and Profit; Use Profit and Profit
        // mode's decisions take Profit.
        "syndicate:construct-profit" => {
            vec![(choice.owner, "Construct"), (choice.owner, "Profit")]
        }
        profit if profit == "profit" || profit.starts_with("profit:") => {
            vec![(choice.owner, "Profit")]
        }
        muscle if muscle == "muscle" || muscle.starts_with("muscle:") => {
            vec![(choice.owner, "Muscle")]
        }
        bribe if bribe == "bribe" || bribe.starts_with("bribe:") => {
            vec![(choice.owner, "Bribe")]
        }
        "directorio:rally"
        | "directorio:limited-operation"
        | "syndicate:rally"
        | "syndicate:limited-rally" => vec![(choice.owner, "Rally")],
        "directorio:terror" => vec![(choice.owner, "Terror")],
        terror if terror.starts_with("directorio:terror:") => vec![(Faction::Directorio, "Terror")],
        "march" | "directorio:march" => vec![(choice.owner, "March")],
        march if march.starts_with("march:") => vec![],
        "paid-rally:finish" => vec![],
        paid if paid.starts_with("paid-rally:") => vec![(choice.owner, "Rally")],
        "government:pass" | "syndicate:pass" | "directorio:pass" | "kidnap:cancel"
        | "m26:event" => vec![],
        beneficiary if beneficiary.starts_with("rally:beneficiary:") => vec![],
        action => match action.split(':').next().unwrap() {
            "terror" => vec![(choice.owner, "Terror")],
            "kidnap" => vec![(choice.owner, "Kidnap")],
            "infiltrate" => vec![(choice.owner, "Infiltrate")],
            "subvert" => vec![(choice.owner, "Subvert")],
            "transport" => vec![(choice.owner, "Transport")],
            "air-strike" => vec![(choice.owner, "Air Strike")],
            "reprisal" => vec![(choice.owner, "Reprisal")],
            "rally" => vec![(choice.owner, "Rally")],
            "assault" => vec![(choice.owner, "Assault")],
            "construct" => vec![(choice.owner, "Construct")],
            "pass" | "event" | "resolve-shaded" | "executor" | "transfer" | "give" | "ask"
            | "authorize" | "decline" | "wait" | "reopen" | "back" | "back-to-choice"
            | "remove" | "done-removal" | "end-terror" | "end-assault" | "end-construct"
            | "advance-card" | "manifesto" | "the-twelve" | "fangio" | "cash-transfer"
            | "keep-cash" | "withdraw-request" => vec![],
            _ => panic!("{action}"),
        },
    }
}

/// Parses an `Action.played` summary back into its claimed ordinary cards, any optional
/// Special Activity paired with a card, and whether it includes card 17's conditional
/// free Rally grant. Panics on unexpected wording so silent drift fails the check.
fn parse_played(played: &str) -> (BTreeSet<u8>, BTreeMap<u8, BTreeSet<String>>, bool) {
    if played == NOT {
        return (BTreeSet::new(), BTreeMap::new(), false);
    }
    if played == FREE {
        return (BTreeSet::new(), BTreeMap::new(), true);
    }
    let (ordinary_part, has_free) = if let Some(prefix) = played.strip_suffix(FREE) {
        let prefix = prefix
            .strip_suffix("; and ")
            .unwrap_or_else(|| panic!("unexpected free Rally joiner: {played}"));
        let prefix = prefix
            .strip_suffix(" as a paid Operation")
            .unwrap_or_else(|| panic!("missing paid Operation distinction: {played}"));
        (prefix, true)
    } else {
        (played, false)
    };
    let mut cards = BTreeSet::new();
    let mut optional: BTreeMap<u8, BTreeSet<String>> = BTreeMap::new();
    if let Some(rest) = ordinary_part.strip_prefix("on cards ") {
        for token in rest.replace(" and ", ", ").split(", ") {
            cards.insert(
                token
                    .parse::<u8>()
                    .unwrap_or_else(|_| panic!("unexpected card token {token:?} in {played}")),
            );
        }
    } else {
        for clause in ordinary_part.split(", and ").flat_map(|s| s.split(", ")) {
            let rest = clause
                .strip_prefix("on card ")
                .unwrap_or_else(|| panic!("unexpected clause {clause:?} in {played}"));
            // Card 17's roles, "as 1st Eligible or …", follow its number; an optional
            // activity there goes with the roles that allow it (R 2.3.5).
            let (rest, roles) = rest
                .find(" as ")
                .map_or((rest, ""), |at| (&rest[..at], &rest[at..]));
            if let Some((_, activity)) = roles.split_once(" (with or without ") {
                let card = rest
                    .parse::<u8>()
                    .unwrap_or_else(|_| panic!("unexpected card {rest:?} in {played}"));
                let activity = activity
                    .split_once(')')
                    .unwrap_or_else(|| panic!("unclosed optional activity in {played}"))
                    .0;
                cards.insert(card);
                optional
                    .entry(card)
                    .or_default()
                    .insert(activity.to_owned());
            } else if let Some((card, activity)) = rest.split_once(" (with or without ") {
                let card = card
                    .parse::<u8>()
                    .unwrap_or_else(|_| panic!("unexpected card {card:?} in {played}"));
                let activity = activity
                    .strip_suffix(')')
                    .unwrap_or_else(|| panic!("unclosed optional activity in {played}"));
                cards.insert(card);
                optional
                    .entry(card)
                    .or_default()
                    .insert(activity.to_owned());
            } else {
                cards.insert(
                    rest.parse::<u8>()
                        .unwrap_or_else(|_| panic!("unexpected card {rest:?} in {played}")),
                );
            }
        }
    }
    (cards, optional, has_free)
}

/// Replays the Havana tie route up to Manifesto's Directorio handoff, card 20 Syndicate's
/// handoff, card 21 Government's Fangio opening, and both Fangio Event endings (unshaded
/// and shaded) through Directorio's paid Rally handoff and open Rally.
fn later_card_routes() -> Vec<(&'static str, Game)> {
    let mut route = Vec::new();
    let mut game = Game::opening_with_seed(Session::KIDNAP_ROLLS_1);
    // Walk HAVANA_TIE_DECISIONS up to card 19 Directorio handoff (index 16) and open paid
    // Rally (index 17), then finish card 19 and enter card 20.
    for (step, action) in crate::routes::HAVANA_TIE_DECISIONS.iter().enumerate() {
        if step == 16 {
            assert_eq!(game.observe().current_card, 19);
            assert_eq!(game.observe().owner, Directorio);
            route.push(("card 19 Manifesto handoff", game.clone()));
        } else if step == 17 {
            assert_eq!(game.observe().current_card, 19);
            assert_eq!(game.observe().executing, Some(Directorio));
            route.push(("card 19 open paid Rally", game.clone()));
        }
        explore::choose(&mut game, action);
    }
    // Card 20: The Twelve shaded -> Syndicate handoff (plain Construct + Construct with Profit).
    let mut no_cash = game.clone();
    for action in crate::fangio_rally::NO_CASH_FANGIO
        .iter()
        .copied()
        .chain(["directorio:pass", "advance-card"])
    {
        explore::choose(&mut no_cash, action);
    }
    route.push(("card 22 Raúl 26July opening", no_cash.clone()));
    explore::choose(&mut no_cash, "rally");
    route.push(("card 22 open 26July paid Rally", no_cash));

    for action in ["event:shaded", crate::persistence::SPLIT] {
        explore::choose(&mut game, action);
    }
    assert_eq!(game.observe().current_card, 20);
    assert_eq!(game.observe().owner, Syndicate);
    route.push(("card 20 Syndicate handoff", game.clone()));

    let mut profit_open = game.clone();
    for action in ["syndicate:construct-profit", "profit"] {
        explore::choose(&mut profit_open, action);
        route.push(("card 20 Construct with Profit", profit_open.clone()));
    }

    // Advance to card 21 (Fangio) Government opening (accepted #403 route).
    for action in [
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:government:troops",
        "profit:commit",
        "end-construct",
        "advance-card",
    ] {
        explore::choose(&mut game, action);
    }
    assert_eq!(game.observe().current_card, 21);
    assert_eq!(game.observe().owner, Government);
    route.push(("card 21 Fangio Government opening", game.clone()));

    // Branch A: unshaded Fangio -> Directorio handoff -> open paid Rally.
    let mut unshaded = game.clone();
    for action in ["event:unshaded", "fangio:shift:havana"] {
        explore::choose(&mut unshaded, action);
    }
    assert_eq!(unshaded.observe().current_card, 21);
    assert_eq!(unshaded.observe().owner, Directorio);
    route.push(("card 21 unshaded Fangio handoff", unshaded.clone()));
    explore::choose(&mut unshaded, "directorio:rally");
    route.push(("card 21 unshaded open paid Rally", unshaded));

    // Branch B: shaded Fangio -> Directorio handoff -> open paid Rally.
    let mut shaded = game;
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
    ] {
        explore::choose(&mut shaded, action);
    }
    assert_eq!(shaded.observe().current_card, 21);
    assert_eq!(shaded.observe().owner, Directorio);
    route.push(("card 21 shaded Fangio handoff", shaded.clone()));
    explore::choose(&mut shaded, "directorio:rally");
    route.push(("card 21 shaded open paid Rally", shaded.clone()));

    // Card 22 Raúl with Government and Directorio Cash on the map: 26July opening and paid Rally.
    for action in [
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "paid-rally:decline-launder",
        "advance-card",
    ] {
        explore::choose(&mut shaded, action);
    }
    assert_eq!(shaded.observe().current_card, 22);
    assert_eq!(shaded.observe().owner, M26);
    route.push(("card 22 Raúl Cash-bearing 26July opening", shaded.clone()));
    explore::choose(&mut shaded, "rally");
    route.push(("card 22 Raúl Cash-bearing open paid Rally", shaded.clone()));
    // 26July has no Resource: its removal waits for one (local policy, #563), so the
    // route records the funded Rally where removing is offered.
    assert_eq!(shaded.observe().resources[M26.index()], 0);
    for action in ["transfer", "ask:0:1", "authorize:1"] {
        explore::choose(&mut shaded, action);
    }
    route.push(("card 22 Raúl funded open paid Rally", shaded.clone()));
    explore::finish_rally_placing_nothing(&mut shaded);
    assert_eq!(shaded.observe().owner, Syndicate);
    route.push((
        "card 22 Raúl Syndicate 2nd Eligible handoff",
        shaded.clone(),
    ));
    explore::choose(&mut shaded, "syndicate:limited-operation");
    route.push(("card 22 Raúl open Limited Construct", shaded));

    route
}

#[derive(Default)]
struct OfferedSummary {
    found_ordinary: BTreeMap<(usize, &'static str), BTreeSet<u8>>,
    found_optional: BTreeMap<(usize, &'static str), BTreeMap<u8, BTreeSet<String>>>,
    selected: BTreeSet<usize>,
    with_base: BTreeSet<usize>,
    saw_m26_free_rally: bool,
    saw_card_21_assault_inspection: bool,
    dealings: BTreeMap<&'static str, BTreeSet<(usize, u8)>>,
}

impl OfferedSummary {
    fn record(&mut self, game: &Game) {
        let seen = game.observe();
        for choice in &seen.choices {
            if seen.current_card == 21
                && choice.owner == Government
                && choice.action() == "government:assault"
            {
                assert!(
                    !choice.supported,
                    "Government Assault on Fangio must stay inspection-only"
                );
                self.saw_card_21_assault_inspection = true;
            }
            if !choice.supported {
                continue;
            }
            let is_free_rally_action = seen.current_card == 17
                && choice.action().starts_with("rally:")
                && !choice.action().starts_with("rally:beneficiary:");
            if is_free_rally_action {
                assert_eq!(choice.owner, M26);
                self.saw_m26_free_rally = true;
            } else {
                for (faction, name) in taken(choice) {
                    self.found_ordinary
                        .entry((faction.index(), name))
                        .or_default()
                        .insert(seen.current_card);
                }
            }
            if choice.action() == "syndicate:construct-profit" {
                assert!(
                    seen.choices
                        .iter()
                        .any(|c| c.action() == "syndicate:construct" && c.supported),
                    "Construct without Profit must also be supported alongside Construct with Profit"
                );
                self.found_optional
                    .entry((Syndicate.index(), "Construct"))
                    .or_default()
                    .entry(seen.current_card)
                    .or_default()
                    .insert("Profit".to_owned());
            }
            match choice.action() {
                "rally:beneficiary:26july" => {
                    self.selected.insert(M26.index());
                }
                "rally:beneficiary:directorio" => {
                    self.selected.insert(Directorio.index());
                }
                action @ ("transfer" | "remove" | "executor:transfer" | "executor:remove") => {
                    let name = if action.ends_with("remove") {
                        "remove"
                    } else {
                        "transfer"
                    };
                    let executing = if action.starts_with("executor:") {
                        seen.also_executing
                    } else {
                        seen.executing
                    };
                    let executing = executing.expect("R 1.5.1, 1.4.1");
                    assert_eq!(choice.owner, executing);
                    self.dealings
                        .entry(name)
                        .or_default()
                        .insert((executing.index(), seen.current_card));
                }
                _ => {}
            }
        }
        // The free Rally's Bases are those of card 17's positions.
        if seen.current_card == 17 {
            for group in seen.spaces.iter().flat_map(|space| &space.pieces) {
                if group.kind == Kind::Base && group.count > 0 {
                    self.with_base.insert(group.faction.index());
                }
            }
        }
    }

    fn merge(&mut self, other: Self) {
        for (key, cards) in other.found_ordinary {
            self.found_ordinary.entry(key).or_default().extend(cards);
        }
        for (key, by_card) in other.found_optional {
            let entry = self.found_optional.entry(key).or_default();
            for (card, activities) in by_card {
                entry.entry(card).or_default().extend(activities);
            }
        }
        self.selected.extend(other.selected);
        self.with_base.extend(other.with_base);
        self.saw_m26_free_rally |= other.saw_m26_free_rally;
        self.saw_card_21_assault_inspection |= other.saw_card_21_assault_inspection;
        for (name, places) in other.dealings {
            self.dealings.entry(name).or_default().extend(places);
        }
    }
}

/// A brief's marks are what the rules authority offers in play across cards 17–22. An
/// Operation or Special Activity names every card on which a reached position offers a
/// supported choice taking it (plus optional Profit on card 20 Construct), and keeps card
/// 17's conditional free Rally grant distinct from ordinary paid Operations. Negative
/// controls such as Government's inspection-only Assault on card 21 are never marked.
#[test]
fn what_a_brief_says_this_build_plays_is_what_the_authority_offers() {
    let mut summary = OfferedSummary::default();
    for explored in explore::all_explored() {
        for chunk in
            explore::parallel_chunks(&explored.nodes, OfferedSummary::default, |acc, _, node| {
                acc.record(&node.game);
            })
        {
            summary.merge(chunk);
        }
    }
    let later = later_positions();
    let routes = later_card_routes();
    for game in later
        .iter()
        .map(|history| history.last().unwrap())
        .chain(routes.iter().map(|(_, game)| game))
    {
        summary.record(game);
    }
    let OfferedSummary {
        found_ordinary,
        found_optional,
        selected,
        with_base,
        saw_m26_free_rally,
        saw_card_21_assault_inspection,
        dealings,
    } = summary;

    assert!(
        saw_m26_free_rally,
        "card 17 unshaded Event must offer 26July's conditional free Rally"
    );
    assert!(
        saw_card_21_assault_inspection,
        "negative control: card 21 must offer Government Assault as inspection-only"
    );

    let mut marked_ordinary: BTreeMap<(usize, &str), BTreeSet<u8>> = BTreeMap::new();
    let mut marked_optional: BTreeMap<(usize, &str), BTreeMap<u8, BTreeSet<String>>> =
        BTreeMap::new();
    let mut free = BTreeSet::new();
    for faction in Faction::ALL {
        let brief = brief(&opening(), faction);
        for action in brief.operations.iter().chain(&brief.special_activities) {
            let (cards, optional, has_free) = parse_played(&action.played);
            if !cards.is_empty() {
                marked_ordinary.insert((faction.index(), action.name), cards);
            }
            if !optional.is_empty() {
                marked_optional.insert((faction.index(), action.name), optional);
            }
            if has_free {
                assert_eq!(action.name, "Rally");
                free.insert(faction.index());
            }
        }
    }

    assert_eq!(marked_ordinary, found_ordinary);
    assert_eq!(marked_optional, found_optional);
    assert_eq!(free, selected);
    assert!(with_base.contains(&M26.index()));
    assert!(!with_base.contains(&Directorio.index()));

    // What every brief says of transfers and of removing one's own pieces across cards 17–22.
    let places: BTreeSet<_> = [
        (M26, 17),
        (Directorio, 17),
        (Government, 17),
        (Syndicate, 17),
        (Government, 18),
        (Syndicate, 18),
        (Directorio, 19),
        (Syndicate, 20),
        (Directorio, 21),
        (M26, 22),
        (Syndicate, 22),
    ]
    .map(|(faction, card)| (faction.index(), card))
    .into();
    assert_eq!(dealings["transfer"], places);
    assert_eq!(dealings["remove"], places);
}

struct ReadOnlyTable<'a>(&'a Game);

impl Table for ReadOnlyTable<'_> {
    fn game(&self) -> &Game {
        self.0
    }
    fn reports(&self) -> Vec<Report> {
        Vec::new()
    }
    fn proclamations(&self) -> &[Proclamation] {
        &[]
    }
    fn settled(&self) -> bool {
        true
    }
    fn commit(&mut self, _: Faction, _: u64, _: &str) -> Result<(), String> {
        unreachable!("join/rejoin brief inspection does not submit")
    }
    fn publish(&mut self, _: Faction, _: u64, _: u8, _: &str) -> Result<(), String> {
        unreachable!("join/rejoin brief inspection does not publish")
    }
}

fn join_and_rejoin_brief(game: &Game, faction: Faction) -> (Value, Value) {
    let mut host = Host::new();
    host.hand_over(faction);
    let mut table = ReadOnlyTable(game);
    let now = Instant::now();
    let mut ask = |request: Value| -> Value {
        let mut answers = host.receive(&request.to_string(), 1usize, &mut table, now);
        assert_eq!(answers.len(), 1, "{answers:?}");
        answers.pop().unwrap().1
    };
    let joined = ask(json!({"op": "join", "faction": faction.name()}));
    assert_eq!(joined["status"], "joined", "{joined}");
    let player = joined["player"].as_str().unwrap().to_owned();
    let rejoined = ask(json!({"op": "join", "faction": faction.name(), "player": player}));
    assert_eq!(rejoined["status"], "refused", "{rejoined}");
    assert!(
        rejoined["error"]
            .as_str()
            .unwrap()
            .contains("You already play"),
        "{rejoined}"
    );
    assert_eq!(
        joined["brief"], rejoined["brief"],
        "identity rejoin must return the same seat brief"
    );
    (joined["view"].clone(), joined["brief"].clone())
}

fn brief_action<'a>(brief: &'a Value, group: &str, name: &str) -> &'a Value {
    brief[group]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("{group} lacks {name}"))
}

/// At each reached handoff on cards 19, 20 and 21 (including both Fangio Event texts),
/// join and identity rejoin deliver the production seat brief beside the live offered
/// choices, and the brief reconciles with those offers while keeping build-wide support
/// distinct from the present decision.
#[test]
fn production_brief_reconciles_with_live_offers_at_manifesto_twelve_and_fangio_handoffs() {
    let routes: BTreeMap<&str, Game> = later_card_routes().into_iter().collect();

    // 1. Card 19 Directorio after Manifesto, plus both Fangio endings on card 21.
    for (label, card) in [
        ("card 19 Manifesto handoff", 19u8),
        ("card 21 unshaded Fangio handoff", 21u8),
        ("card 21 shaded Fangio handoff", 21u8),
    ] {
        let game = &routes[label];
        let seen = game.observe();
        assert_eq!(seen.current_card, card, "{label}");
        assert_eq!(seen.owner, Directorio, "{label}");
        assert!(
            seen.choices
                .iter()
                .any(|c| c.action() == "directorio:rally" && c.supported),
            "{label} must offer supported directorio:rally"
        );
        let (view, dr_brief) = join_and_rejoin_brief(game, Directorio);
        assert!(
            view["choices"].as_array().unwrap().iter().any(|c| c["id"]
                .as_str()
                .unwrap()
                .ends_with(":directorio:rally")
                && c["supported"] == true),
            "{label}: live view must offer supported directorio:rally"
        );
        let dr_rally = brief_action(&dr_brief, "operations", "Rally");
        assert_eq!(dr_rally["played"], DIRECTORIO_RALLY, "{label}");
        assert_eq!(
            dr_brief,
            serde_json::to_value(Brief::of(&seen, Directorio)).unwrap(),
            "{label}"
        );
        // 26July's ordinary paid Rally on Raúl and its conditional free grant are distinct.
        let (_, m26_brief) = join_and_rejoin_brief(game, M26);
        assert_eq!(
            brief_action(&m26_brief, "operations", "Rally")["played"],
            M26_RALLY,
            "{label}: 26July Rally must stay distinct from Directorio's paid Operation"
        );
    }

    // 2. Card 20 Syndicate after The Twelve: Construct without Profit and Construct with Profit.
    let card_20 = &routes["card 20 Syndicate handoff"];
    let seen_20 = card_20.observe();
    assert_eq!(seen_20.current_card, 20);
    assert_eq!(seen_20.owner, Syndicate);
    let (syn_view, syn_brief) = join_and_rejoin_brief(card_20, Syndicate);
    let syn_choices = syn_view["choices"].as_array().unwrap();
    assert!(syn_choices.iter().any(|c| {
        c["id"].as_str().unwrap().ends_with(":syndicate:construct") && c["supported"] == true
    }));
    assert!(syn_choices.iter().any(|c| {
        c["id"]
            .as_str()
            .unwrap()
            .ends_with(":syndicate:construct-profit")
            && c["supported"] == true
    }));
    let construct = brief_action(&syn_brief, "operations", "Construct");
    assert_eq!(
        construct["played"],
        "on card 17 as 1st Eligible or 2nd Eligible after an Event or a Limited Operation after an Operation, on card 18, on card 20 (with or without Profit), and on card 22"
    );
    assert!(
        construct["purpose"]
            .as_str()
            .unwrap()
            .contains("on card 20 after 26July's Event, as an Operation with or without Profit"),
        "Construct played must agree with its existing purpose"
    );
    assert_eq!(
        brief_action(&syn_brief, "special_activities", "Profit")["played"],
        "on card 17 as 1st Eligible or 2nd Eligible after an Event, and on card 20"
    );

    // 3. Card 21 Government opening on Fangio: inspection-only Assault negative control.
    let card_21_govt = &routes["card 21 Fangio Government opening"];
    let (govt_view, govt_brief) = join_and_rejoin_brief(card_21_govt, Government);
    assert!(
        govt_view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |c| c["id"].as_str().unwrap().ends_with(":government:assault")
                    && c["supported"] == false
            ),
        "Fangio opening must list Government Assault as inspection-only"
    );
    assert_eq!(
        brief_action(&govt_brief, "operations", "Assault")["played"],
        GOVERNMENT_ASSAULT,
        "inspection-only Assault on card 21 must not mark Assault played on card 21"
    );

    // 3b. Card 22 Raúl with Cash on the map: 26July ordinary Rally is live and its brief
    // purpose must not claim a stale no-Cash restriction (#455).
    let card_22_cash = &routes["card 22 Raúl Cash-bearing 26July opening"];
    let seen_22 = card_22_cash.observe();
    assert_eq!(seen_22.current_card, 22);
    assert_eq!(seen_22.owner, M26);
    assert!(seen_22.cash_available < 4, "Cash must be on the map");
    let (m26_view, m26_brief) = join_and_rejoin_brief(card_22_cash, M26);
    assert!(
        m26_view["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"].as_str().unwrap().ends_with(":rally") && c["supported"] == true),
        "card 22 Cash-bearing Raúl opening must offer supported 26July rally"
    );
    let m26_rally = brief_action(&m26_brief, "operations", "Rally");
    assert_eq!(m26_rally["played"], M26_RALLY);
    assert!(
        !m26_rally["purpose"].as_str().unwrap().contains("no Cash"),
        "26July Rally brief purpose must not retain stale no-Cash restriction: {}",
        m26_rally["purpose"]
    );

    // 4. Build-wide support stays identical across positions, distinct from the present decision.
    for faction in Faction::ALL {
        let opening_brief = brief(&opening(), faction);
        let opening_played: Vec<(&str, &str)> = opening_brief
            .operations
            .iter()
            .chain(&opening_brief.special_activities)
            .map(|a| (a.name, a.played.as_str()))
            .collect();
        for (label, game) in &routes {
            let here = brief(game, faction);
            let here_played: Vec<(&str, &str)> = here
                .operations
                .iter()
                .chain(&here.special_activities)
                .map(|a| (a.name, a.played.as_str()))
                .collect();
            assert_eq!(here_played, opening_played, "{faction:?} at {label}");
        }
    }
}

/// What every brief says of this build's decisions beside its lists: when a Special Activity
/// may accompany (R 4.1), what an act costs in eligibility (R 2.3.4, 2.3.7), transfers and
/// agreements (R 1.5.1), removing one's own pieces (R 1.4.1), and that no Propaganda Round
/// is played, where victory is checked (R 7.2).
#[test]
fn every_brief_says_what_bears_on_this_builds_decisions() {
    for faction in Faction::ALL {
        let brief = serde_json::to_value(brief(&opening(), faction)).unwrap();
        for (field, said) in [
            ("actions", "in its turn on an Event card (R 2.3)"),
            ("actions", "a free Operation that an Event grants"),
            ("actions", "Ineligible for the next card"),
            (
                "dealings",
                "only while the giver or the receiver executes an Operation, Special Activity or Event",
            ),
            ("dealings", "the giver decides"),
            ("dealings", "bind nobody"),
            ("dealings", "R 1.5.1"),
            ("dealings", "remove its own pieces"),
            (
                "dealings",
                "While the Syndicate executes Construct or an Event",
            ),
            ("dealings", "R 1.4.1"),
            (
                "dealings",
                "26July executes March, Attack, Terror, an Event, the Event's free Rally, or paid Rally on cards 17 and 22",
            ),
            ("dealings", "Directorio executes the Event"),
            (
                "dealings",
                "the Government executes Train, Assault or an Event",
            ),
            // #530: a giver learns that a transfer is not refunded.
            (
                "dealings",
                "a Resource transfer is not refunded if the receiver goes back",
            ),
            // #531: in an Operation that is not Limited too.
            ("dealings", "it commits no Operation, and a faction"),
            ("ranking", "no Propaganda Round"),
            ("ranking", "a standing and not a result"),
        ] {
            let text = brief[field].as_str().unwrap_or_default();
            assert!(text.contains(said), "{faction:?} {field}: {said}: {text}");
        }
    }
}

/// Build-scope availability lives in `Action::played` (which is derived from live menus and
/// reconciled above), never as stale restrictions inside `purpose`, and `ranking` stays free
/// of hardcoded played-card spans (#455 retrospective).
#[test]
fn action_purposes_stay_free_of_build_scope_caveats_and_ranking_stays_card_agnostic() {
    let mentions_card_number = |text: &str| {
        let words: Vec<&str> = text.split_whitespace().collect();
        words.windows(2).any(|pair| {
            let head = pair[0].trim_matches(|c: char| !c.is_ascii_alphanumeric());
            let next = pair[1].trim_matches(|c: char| !c.is_ascii_alphanumeric());
            (head.eq_ignore_ascii_case("card") || head.eq_ignore_ascii_case("cards"))
                && next.chars().next().is_some_and(|c| c.is_ascii_digit())
        })
    };
    for faction in Faction::ALL {
        let b = brief(&opening(), faction);
        assert!(
            b.ranking.contains("This build plays no Propaganda Round")
                && !mentions_card_number(b.ranking),
            "{faction:?} ranking must not hardcode a played-card span: {}",
            b.ranking
        );
        for action in b.operations.iter().chain(&b.special_activities) {
            let lower = action.purpose.to_ascii_lowercase();
            for forbidden in ["playable", "this build"] {
                assert!(
                    !lower.contains(forbidden),
                    "{faction:?} {} purpose must not embed build-scope caveat {forbidden:?}: {}",
                    action.name,
                    action.purpose
                );
            }
        }
    }
}

/// Each Operation and Special Activity the authority's own menus list is in the brief, by
/// the section the menu cites, and the brief lists no other. Directorio's menu names none.
#[test]
fn the_brief_and_the_authoritys_menus_name_the_same_actions() {
    const CARD_18: [&str; 9] = [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:pass",
    ];
    for (faction, game) in [
        (M26, opening()),
        (Government, played(&CARD_18[..8])),
        (Syndicate, played(&CARD_18)),
    ] {
        let seen = game.observe();
        assert_eq!(seen.owner, faction);
        let mut listed: BTreeMap<String, String> = BTreeMap::new();
        for choice in &seen.choices {
            let slug = choice.action().rsplit(':').next().unwrap();
            if !matches!(slug, "pass" | "event" | "unshaded" | "shaded") {
                let cites = listed.entry(slug.to_owned()).or_default();
                cites.push_str(&choice.explanation);
            }
        }
        let brief = brief(&game, faction);
        for action in brief.operations.iter().chain(&brief.special_activities) {
            let slug = action.name.to_lowercase().replace(' ', "-");
            let cites = listed.remove(&slug).unwrap_or_else(|| panic!("{slug}"));
            let section = action.rule.trim_start_matches("R ");
            // Assault's opening cites the rules of its cost, not its own section.
            assert!(
                cites.contains(section) || action.name == "Assault",
                "{slug}: {cites}"
            );
        }
        assert!(listed.is_empty(), "{faction:?}: {listed:?}");
    }
}
