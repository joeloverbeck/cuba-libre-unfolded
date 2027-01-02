//! #807: Each insurgent (26July, Directorio, Syndicate) Launders its own Cash inside its
//! Operation (R 2.3.6, 3.3.1–3.3.5, 4.5.2). Expected results are worked by hand from the Living
//! Rules and `docs/research/launder-and-cash-ransom.md`, never taken from the game's own output.
use super::{
    any_role::{count, offered},
    cash_removal::{assert_cash_clean, held_in, holding},
    explore,
    m26_march::{Prepared, board, playing},
    persistence::{record, reseal},
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{
    CardActionKind, CashDestination, CashPlacement, Faction, Game, Kind, Operation, Refusal, Start,
    State,
    faction_seats::{Player, View},
    reports::{Article, Reports},
    save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

fn ug(faction: Faction) -> (Faction, Kind, State) {
    (faction, Guerrilla, Underground)
}

fn card_for(faction: Faction) -> u8 {
    match faction {
        M26 => 17,        // MDGS: 26July 1st Eligible
        Directorio => 25, // DGMS: Directorio 1st Eligible
        Syndicate => 37,  // SGMD: Syndicate 1st Eligible
        Government => 1,
    }
}

fn resources(played: &Match, faction: Faction) -> u8 {
    played.now().resources[faction.index()]
}

fn closed(played: &Match, action: &str) -> String {
    let row = offered(played, action);
    assert!(!row.supported, "{action} is open");
    row.explanation.to_string()
}

fn is_offered(played: &Match, action: &str) -> bool {
    played
        .now()
        .choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

/// Prepared board for `faction` as 1st Eligible with plenty of Resources and the named spaces.
fn prepared(faction: Faction, spaces: &[Prepared]) -> Start {
    let mut start = board(&[card_for(faction), 5], spaces);
    start.resources = [20, 20, 20, 20];
    start
}

/// The printed example of R 2.3.6: "The Syndicate after executing a Rally removes a Cash marker,
/// then executes a March to 1 space at no Resource cost."
fn printed_example_start() -> Start {
    let start = prepared(
        Syndicate,
        &[
            ("havana", 0, &[(Syndicate, Casino, Open, 1)]),
            (
                "pinar-del-rio",
                0,
                &[(Syndicate, Guerrilla, Underground, 2)],
            ),
            ("la-habana", 0, &[]),
        ],
    );
    holding(start, "pinar-del-rio", &[(ug(Syndicate), 1)])
}

const PRINTED_EXAMPLE_ACTIONS: [&str; 9] = [
    "syndicate:rally",
    "paid-rally:havana:place:1",
    "launder",
    "syndicate:march",
    "march:origin:pinar-del-rio",
    "march:destination:la-habana",
    "march:group:2:0",
    "march:finish",
    "paid-rally:finish",
];

/// Positions inside insurgent Launder for seat-view coverage (`faction_seats.rs`): the printed
/// example (Syndicate Rally → Launder → free March), a 26July pay-ahead Terror Launder, and a
/// Syndicate pay-ahead Construct Launder (covering `ahead` and `construct_ahead`).
pub(super) fn positions() -> Vec<Vec<Game>> {
    let printed = {
        let mut game = printed_example_start().game().unwrap();
        let mut out = vec![game.clone()];
        for action in PRINTED_EXAMPLE_ACTIONS {
            explore::choose(&mut game, action);
            out.push(game.clone());
        }
        out
    };
    let ahead = {
        let mut start = prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 2)]),
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 2)]),
            ],
        );
        start = holding(start, "oriente", &[(ug(M26), 1)]);
        start = holding(start, "sierra-maestra", &[(ug(M26), 1)]);
        let mut game = start.game().unwrap();
        let mut out = vec![game.clone()];
        for action in [
            "terror",
            "launder:terror:oriente",
            "launder:cash:sierra-maestra:26july:underground:1",
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "terror:oriente:opposition",
            "terror:finish",
        ] {
            explore::choose(&mut game, action);
            out.push(game.clone());
        }
        out
    };
    let construct_ahead = {
        let start = holding(
            prepared(
                Syndicate,
                &[
                    (
                        "havana",
                        0,
                        &[
                            (Syndicate, Guerrilla, Underground, 2),
                            (Syndicate, Casino, Closed, 1),
                        ],
                    ),
                    ("la-habana", 0, &[]),
                ],
            ),
            "havana",
            &[(ug(Syndicate), 1)],
        );
        let mut game = start.game().unwrap();
        let mut out = vec![game.clone()];
        for action in [
            "syndicate:construct",
            "launder:construct:havana",
            "syndicate:limited-rally",
            "paid-rally:la-habana:place:1",
            "paid-rally:finish",
            "construct:havana:open",
            "end-construct",
        ] {
            explore::choose(&mut game, action);
            out.push(game.clone());
        }
        out
    };
    let rally_ahead = {
        let start = holding(
            prepared(
                Directorio,
                &[
                    (
                        "camaguey-province",
                        0,
                        &[(Directorio, Guerrilla, Underground, 1)],
                    ),
                    ("oriente", 0, &[]),
                ],
            ),
            "camaguey-province",
            &[(ug(Directorio), 1)],
        );
        let mut game = start.game().unwrap();
        let mut out = vec![game.clone()];
        for action in [
            "directorio:rally",
            "launder:rally:oriente",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
            "paid-rally:oriente:place:1",
            "paid-rally:finish",
        ] {
            explore::choose(&mut game, action);
            out.push(game.clone());
        }
        out
    };
    vec![printed, ahead, construct_ahead, rally_ahead]
}

/// R 2.3.6 printed example: "The Syndicate after executing a Rally removes a Cash marker, then
/// executes a March to 1 space at no Resource cost."
#[test]
fn printed_example_syndicate_rally_launders_into_free_limited_march() {
    let mut played = playing(printed_example_start());
    let before = resources(&played, Syndicate);

    // 1. Syndicate pays 1 Resource for Rally in Havana (places 1 Underground Guerrilla).
    played.play(&["syndicate:rally", "paid-rally:havana:place:1"]);
    assert_eq!(resources(&played, Syndicate), before - 1);
    assert_eq!(count(&played, "havana", ug(Syndicate)), 1);
    assert!(offered(&played, "launder").supported);

    // 2. Syndicate opens Launder (its sole Cash marker is chosen automatically) and picks March.
    played.play(&["launder"]);
    assert!(
        closed(&played, "syndicate:limited-operation").contains("never be executed as a free"),
        "Construct must show as never free (R 3.3.5)"
    );
    played.play(&["syndicate:march"]);
    assert_eq!(
        held_in(&played, "pinar-del-rio"),
        [(Syndicate, Guerrilla, Underground, 1)]
    );
    assert_eq!(played.now().cash_available, 3);

    // 3. Free Limited March to 1 space (La Habana, a Province: normally 1 Resource, now 0).
    // Because effective_space hides the spent Cash while planning, the 2 Guerrillas move bare.
    played.play(&[
        "march:origin:pinar-del-rio",
        "march:destination:la-habana",
        "march:group:2:0",
    ]);
    let on_commit: Vec<&str> = offered(&played, "march:finish")
        .on_commit()
        .iter()
        .map(|item| item.text.as_str())
        .collect();
    assert_eq!(
        on_commit[0],
        "Launder · Pinar del Río: 1 Cash leaves Syndicate's Guerrilla for Available"
    );
    played.play(&["march:finish"]);
    assert_eq!(
        resources(&played, Syndicate),
        before - 1,
        "free March costs 0"
    );
    assert_eq!(played.now().cash_available, 4);
    assert_eq!(held_in(&played, "pinar-del-rio"), []);
    assert_eq!(held_in(&played, "la-habana"), []);
    assert_eq!(count(&played, "la-habana", ug(Syndicate)), 2);

    // 4. Returns to Syndicate's Rally; Special Activities and a second Launder are closed.
    assert_eq!(played.now().owner, Syndicate);
    assert!(closed(&played, "launder").contains("already used Launder"));
    for sa in ["profit", "muscle", "bribe"] {
        assert!(closed(&played, sa).contains("has used Launder"), "{sa}");
    }
    played.play(&["paid-rally:finish"]);
    assert_eq!(
        played.now().eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(Operation::Rally)
    );
    assert_cash_clean(played.now());
}

/// R 2.3.6, 3.3.1–3.3.5: every pair of paid and free Operations for each insurgent
/// (26July 4×4 = 16, Directorio 4×4 = 16, Syndicate 4×3 = 12), and Construct is refused as never
/// free (R 3.3.5).
#[test]
fn every_paid_and_free_operation_pair_for_each_insurgent_and_construct_never_free() {
    #[derive(Clone, Copy, Debug)]
    enum Paid {
        Rally,
        March,
        Attack,
        Terror,
        Construct,
    }
    #[derive(Clone, Copy, Debug)]
    enum Free {
        Rally,
        March,
        Attack,
        Terror,
    }

    let open_id = |faction: Faction, op: Paid| -> &'static str {
        match (faction, op) {
            (M26, Paid::Rally) => "rally",
            (M26, Paid::March) => "march",
            (M26, Paid::Attack) => "attack",
            (M26, Paid::Terror) => "terror",
            (Directorio, Paid::Rally) => "directorio:rally",
            (Directorio, Paid::March) => "directorio:march",
            (Directorio, Paid::Attack) => "directorio:attack",
            (Directorio, Paid::Terror) => "directorio:terror",
            (Syndicate, Paid::Rally) => "syndicate:rally",
            (Syndicate, Paid::March) => "syndicate:march",
            (Syndicate, Paid::Terror) => "syndicate:terror",
            (Syndicate, Paid::Construct) => "syndicate:construct",
            _ => unreachable!(),
        }
    };
    let launder_open_id = |faction: Faction, op: Free| -> &'static str {
        match (faction, op) {
            (M26, Free::Rally) => "rally",
            (M26, Free::March) => "march",
            (M26, Free::Attack) => "attack",
            (M26, Free::Terror) => "terror",
            (Directorio, Free::Rally) => "directorio:limited-operation",
            (Directorio, Free::March) => "directorio:march",
            (Directorio, Free::Attack) => "directorio:attack",
            (Directorio, Free::Terror) => "directorio:terror",
            (Syndicate, Free::Rally) => "syndicate:limited-rally",
            (Syndicate, Free::March) => "syndicate:march",
            (Syndicate, Free::Terror) => "syndicate:terror",
            _ => unreachable!(),
        }
    };
    let expected_op = |op: Paid| match op {
        Paid::Rally => Operation::Rally,
        Paid::March => Operation::March,
        Paid::Attack => Operation::Attack,
        Paid::Terror => Operation::Terror,
        Paid::Construct => Operation::Construct,
    };

    let mut pairs_tested = 0usize;
    let specs: [(Faction, &[Paid], &[Free]); 3] = [
        (
            M26,
            &[Paid::Rally, Paid::March, Paid::Attack, Paid::Terror],
            &[Free::Rally, Free::March, Free::Attack, Free::Terror],
        ),
        (
            Directorio,
            &[Paid::Rally, Paid::March, Paid::Attack, Paid::Terror],
            &[Free::Rally, Free::March, Free::Attack, Free::Terror],
        ),
        (
            Syndicate,
            &[Paid::Rally, Paid::March, Paid::Terror, Paid::Construct],
            &[Free::Rally, Free::March, Free::Terror],
        ),
    ];

    for (faction, paids, frees) in specs {
        let enemy = if faction == M26 { Directorio } else { M26 };
        for &paid in paids {
            for &free in frees {
                // Prepared board where every paid and free Operation has a clean non-overlapping
                // space, and the Cash marker sits on an idle Guerrilla in Matanzas. Keep total
                // Syndicate Guerrillas <= 5 (inventory is 6, leaving >= 1 Available for Rally).
                let count_here = if faction == Syndicate { 1 } else { 2 };
                let mut start = prepared(
                    faction,
                    &[
                        // Havana: Syndicate Control (1 open Casino + 1 closed Casino, leaving
                        // 2 Syndicate Guerrillas Available for paid Rally + free Rally).
                        (
                            "havana",
                            0,
                            &[(Syndicate, Casino, Open, 1), (Syndicate, Casino, Closed, 1)],
                        ),
                        // Pinar del Río: Rally / Attack / Terror space with enemy piece.
                        (
                            "pinar-del-rio",
                            0,
                            &[
                                (faction, Guerrilla, Underground, count_here),
                                (enemy, Guerrilla, Active, 1),
                            ],
                        ),
                        // La Habana: March destination & free Rally/Terror/Attack space.
                        (
                            "la-habana",
                            0,
                            &[
                                (faction, Guerrilla, Underground, count_here),
                                (enemy, Guerrilla, Active, 1),
                            ],
                        ),
                        // Oriente: free March origin beside Camagüey Province.
                        (
                            "oriente",
                            0,
                            &[
                                (faction, Guerrilla, Underground, count_here),
                                (enemy, Guerrilla, Active, 1),
                            ],
                        ),
                        ("camaguey-province", 0, &[]),
                        // Matanzas: holds the faction's 1 Cash marker to Launder.
                        ("matanzas", 0, &[(faction, Guerrilla, Underground, 1)]),
                    ],
                );
                start = holding(start, "matanzas", &[(ug(faction), 1)]);
                let mut played = playing(start);
                let start_res = resources(&played, faction);

                // Execute 1 paid step of `paid`.
                let march_group = format!("march:group:{count_here}:0");
                let paid_cost = match paid {
                    Paid::Rally => {
                        played.play(&[open_id(faction, paid), "paid-rally:pinar-del-rio:place:1"]);
                        1
                    }
                    Paid::March => {
                        played.play(&[
                            open_id(faction, paid),
                            "march:origin:pinar-del-rio",
                            "march:destination:la-habana",
                            &march_group,
                            "march:resolve-plan",
                        ]);
                        1
                    }
                    Paid::Attack => {
                        played.play(&[
                            open_id(faction, paid),
                            "attack:pinar-del-rio",
                            "attack:roll",
                        ]);
                        if is_offered(&played, "attack:remove-no-more") {
                            played.play(&["attack:remove-no-more"]);
                        }
                        if is_offered(&played, "attack:place") {
                            played.play(&["attack:place"]);
                        }
                        1
                    }
                    Paid::Terror => {
                        let step = if faction == M26 {
                            "terror:pinar-del-rio:opposition"
                        } else {
                            "terror:pinar-del-rio"
                        };
                        played.play(&[open_id(faction, paid), step]);
                        1
                    }
                    Paid::Construct => {
                        played.play(&[open_id(faction, paid), "construct:havana:open"]);
                        5
                    }
                };
                assert_eq!(
                    resources(&played, faction),
                    start_res - paid_cost,
                    "{faction:?} {paid:?} → {free:?}"
                );

                // Open Launder and check Syndicate's Construct refusal.
                played.play(&["launder"]);
                if faction == Syndicate {
                    let construct = offered(&played, "syndicate:limited-operation");
                    assert!(!construct.supported, "Construct is never free (R 3.3.5)");
                    assert_eq!(construct.rule, "R 2.3.6, 3.3.5");
                }
                played.play(&[launder_open_id(faction, free)]);

                // Inside the free Operation: no second Launder, no Special Activity.
                assert!(
                    closed(&played, "launder").contains("leads to no second Launder"),
                    "{faction:?} {paid:?} → {free:?}"
                );
                for sa in [
                    "infiltrate",
                    "subvert",
                    "profit",
                    "muscle",
                    "bribe",
                    "directorio:assassinate",
                ] {
                    assert!(
                        !is_offered(&played, sa),
                        "{sa} must stay absent in free {free:?} for {faction:?}"
                    );
                }

                // Execute 1 free step of `free` and finish it.
                let before_free = resources(&played, faction);
                match free {
                    Free::Rally => {
                        played.play(&["paid-rally:camaguey-province:place:1"]);
                        // Limited: no second space offered.
                        assert!(
                            !played
                                .now()
                                .choices
                                .iter()
                                .any(|c| c.supported
                                    && c.action().starts_with("paid-rally:oriente:")),
                            "free Limited Rally takes at most 1 space"
                        );
                        played.play(&["paid-rally:finish"]);
                    }
                    Free::March => {
                        played.play(&[
                            "march:origin:oriente",
                            "march:destination:camaguey-province",
                            &march_group,
                        ]);
                        // Limited March has no `march:resolve-plan`; finishes in one click.
                        assert!(!is_offered(&played, "march:resolve-plan"));
                        played.play(&["march:finish"]);
                    }
                    Free::Attack => {
                        played.play(&["attack:oriente"]);
                        // No Ambush in a free Limited Attack (R 2.3.5–6).
                        assert!(
                            !is_offered(&played, "attack:ambush"),
                            "Ambush must stay closed in free Attack"
                        );
                        played.play(&["attack:roll"]);
                        if is_offered(&played, "attack:remove-no-more") {
                            played.play(&["attack:remove-no-more"]);
                        }
                        if is_offered(&played, "attack:place") {
                            played.play(&["attack:place"]);
                        }
                        // Limited: no second Attack space offered.
                        assert!(!is_offered(&played, "attack:la-habana"));
                        played.play(&["attack:finish"]);
                    }
                    Free::Terror => {
                        let step = if faction == M26 {
                            "terror:oriente:opposition"
                        } else {
                            "terror:oriente"
                        };
                        played.play(&[step]);
                        assert!(!is_offered(&played, "terror:la-habana"));
                        played.play(&["terror:finish"]);
                    }
                }

                // Free Operation spent 0 Resources and removed the 1 Cash marker.
                assert_eq!(
                    resources(&played, faction),
                    before_free,
                    "free {free:?} must cost 0 Resources ({faction:?} {paid:?})"
                );
                assert_eq!(played.now().cash_available, 4);
                assert_eq!(held_in(&played, "matanzas"), []);

                // Finish the interrupted Operation and verify the track box records it alone.
                let finish = match paid {
                    Paid::Rally => "paid-rally:finish",
                    Paid::March => "march:finish",
                    Paid::Attack => "attack:finish",
                    Paid::Terror => "terror:finish",
                    Paid::Construct => "end-construct",
                };
                played.play(&[finish]);
                assert_eq!(
                    played.now().eligibility.card_actions[0].kind,
                    CardActionKind::OperationOnly(expected_op(paid)),
                    "{faction:?} {paid:?} → {free:?}"
                );
                assert_cash_clean(played.now());
                pairs_tested += 1;
            }
        }
    }
    assert_eq!(pairs_tested, 16 + 16 + 12);
}

/// R 2.3.6: an Operation that has paid 0 Resources (Terror only in Economic Centers, or March
/// only into Economic Centers) opens no Launder until it pays for a City or Province.
#[test]
fn zero_cost_operation_opens_no_launder_until_it_pays() {
    // 1. 26July Terror in an Economic Center costs 0: Launder stays refused (PayFirst) until
    // 26July pays 1 Resource for a Province.
    let terror_start = holding(
        prepared(
            M26,
            &[
                ("ec-oriente-sierra", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut terror = playing(terror_start);
    terror.play(&["terror", "terror:ec-oriente-sierra"]);
    let row = offered(&terror, "launder");
    assert!(!row.supported);
    assert_eq!(row.refusal, Some(Refusal::PayFirst));
    assert!(row.explanation.contains("paid nothing for Terror yet"));
    // No pay-ahead Launder on an EC either.
    assert!(!is_offered(&terror, "launder:terror:ec-oriente-sierra"));
    // Paying 1 Resource for Oriente opens Launder.
    terror.play(&["terror:oriente:opposition"]);
    assert!(offered(&terror, "launder").supported);

    // 2. Syndicate March only into an Economic Center costs 0: Launder stays refused until a
    // City or Province destination is planned or entered.
    let march_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "pinar-del-rio",
                    0,
                    &[(Syndicate, Guerrilla, Underground, 2)],
                ),
                ("ec-pinar-la-habana", 0, &[]),
                ("la-habana", 0, &[]),
            ],
        ),
        "pinar-del-rio",
        &[(ug(Syndicate), 1)],
    );
    let mut march = playing(march_start);
    march.play(&[
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:ec-pinar-la-habana",
        "march:quantity:0:cash:1:0",
        "march:group:1:0",
    ]);
    // Unpaid EC destination costs 0 → Launder still closed (PayFirst).
    assert_eq!(offered(&march, "launder").refusal, Some(Refusal::PayFirst));
    march.play(&["march:resolve-plan"]);
    assert_eq!(offered(&march, "launder").refusal, Some(Refusal::PayFirst));

    // Planning a move into La Habana (1 Resource) opens "Launder · pay 1 first".
    march.play(&[
        "march:origin:pinar-del-rio",
        "march:destination:la-habana",
        "march:group:1:0:cash:1:0",
    ]);
    let ahead = offered(&march, "launder");
    assert!(ahead.supported);
    assert_eq!(ahead.label, "Launder · pay 1 first");
}

/// R 2.3.6, 3.3.3, 4.5.2: Cash that Attack captures from a removed enemy piece in the same
/// Operation can immediately pay for Launder, even when the attacker began the card with no Cash.
#[test]
fn attack_captured_cash_pays_for_launder_in_the_same_operation() {
    for (faction, open_attack, free_rally) in [
        (M26, "attack", "rally"),
        (
            Directorio,
            "directorio:attack",
            "directorio:limited-operation",
        ),
    ] {
        // 6 Guerrillas guarantee every die roll (1–6) succeeds without depending on the RNG seed.
        let start = holding(
            prepared(
                faction,
                &[
                    (
                        "santiago",
                        0,
                        &[
                            (faction, Guerrilla, Underground, 6),
                            (Government, Troops, Ordinary, 1),
                        ],
                    ),
                    ("oriente", 0, &[]),
                ],
            ),
            "santiago",
            &[((Government, Troops, Ordinary), 1)],
        );
        let mut played = playing(start);
        played.play(&[open_attack, "attack:santiago"]);
        // Before resolving Santiago the attacker owns no Cash, and could only ask Government.
        let mut before = played.clone();
        before.play(&["launder"]);
        let launders = before.now().choices.iter().map(|c| c.action());
        let launders: Vec<_> = launders
            .filter(|action| action.starts_with("launder:"))
            .collect();
        assert_eq!(launders, ["launder:ask:government", "launder:back"]);

        // Roll (guaranteed hit), remove the Government Troop. Since only the attacker's Active
        // Guerrillas remain in Santiago, every Cash outcome hands the Cash to the attacker's
        // Active Guerrilla directly (or asks Government when another surviving piece exists).
        played.play(&["attack:roll", "attack:remove:government:troops"]);
        if played.now().owner == Government {
            played.play(&["attack:cash:remove"]);
        }
        if let Some(take) = played
            .now()
            .choices
            .iter()
            .find(|c| c.supported && c.action().starts_with("attack:take:"))
            .map(|c| c.action().to_owned())
        {
            played.play(&[&take]);
        }
        if is_offered(&played, "attack:place") {
            played.play(&["attack:place"]);
        }
        assert_eq!(
            held_in(&played, "santiago"),
            [(faction, Guerrilla, Active, 1)]
        );

        // Now Launder is immediately open using that very captured Cash!
        assert!(offered(&played, "launder").supported);
        let before_free = resources(&played, faction);
        played.play(&[
            "launder",
            free_rally,
            "paid-rally:oriente:place:1",
            "paid-rally:finish",
        ]);
        assert_eq!(resources(&played, faction), before_free);
        assert_eq!(held_in(&played, "santiago"), []);
        assert_eq!(played.now().cash_available, 4);
        assert_eq!(count(&played, "oriente", ug(faction)), 1);

        played.play(&["attack:finish"]);
        assert_eq!(
            played.now().eligibility.card_actions[0].kind,
            CardActionKind::OperationOnly(Operation::Attack)
        );
        assert_cash_clean(played.now());
    }
}

/// R 2.3.6: all three timing points (after paying for a space and before resolving, between
/// spaces, and after the last), plus 2nd-Eligible Limited Operations and Operation after Event.
#[test]
fn all_three_timing_points_and_second_eligible_roles() {
    // 1. Pay-ahead before resolution for Rally, Terror, Construct, and Attack (before roll).
    // Rally pay-ahead:
    let rally_start = holding(
        prepared(
            Directorio,
            &[
                (
                    "camaguey-province",
                    0,
                    &[(Directorio, Guerrilla, Underground, 1)],
                ),
                ("oriente", 0, &[]),
            ],
        ),
        "camaguey-province",
        &[(ug(Directorio), 1)],
    );
    let mut rally = playing(rally_start);
    let before = resources(&rally, Directorio);
    rally.play(&[
        "directorio:rally",
        "launder:rally:oriente",
        "directorio:limited-operation",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&rally, Directorio), before - 1);
    // Resumed Rally is locked to Oriente (already paid) and Finish is blocked until resolved.
    assert!(!is_offered(&rally, "paid-rally:finish"));
    assert!(!is_offered(&rally, "paid-rally:havana:place:1"));
    assert!(is_offered(&rally, "paid-rally:oriente:place:1"));
    rally.play(&["paid-rally:oriente:place:1", "paid-rally:finish"]);
    assert_eq!(resources(&rally, Directorio), before - 1);

    // Terror pay-ahead:
    let terror_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "sierra-maestra",
        &[(ug(M26), 1)],
    );
    let mut terror = playing(terror_start);
    let before = resources(&terror, M26);
    terror.play(&[
        "terror",
        "launder:terror:oriente",
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&terror, M26), before - 1);
    assert!(!is_offered(&terror, "terror:finish"));
    assert!(!is_offered(&terror, "terror:sierra-maestra:opposition"));
    terror.play(&["terror:oriente:opposition", "terror:finish"]);
    assert_eq!(resources(&terror, M26), before - 1);

    // Construct pay-ahead (pays 5 upfront):
    let construct_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "havana",
                    0,
                    &[
                        (Syndicate, Guerrilla, Underground, 2),
                        (Syndicate, Casino, Closed, 1),
                    ],
                ),
                ("la-habana", 0, &[]),
            ],
        ),
        "havana",
        &[(ug(Syndicate), 1)],
    );
    let mut construct = playing(construct_start);
    let before = resources(&construct, Syndicate);
    construct.play(&[
        "syndicate:construct",
        "launder:construct:havana",
        "syndicate:limited-rally",
        "paid-rally:la-habana:place:1",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&construct, Syndicate), before - 5);
    assert!(!is_offered(&construct, "end-construct"));
    construct.play(&["construct:havana:open", "end-construct"]);
    assert_eq!(resources(&construct, Syndicate), before - 5);
    assert_eq!(count(&construct, "havana", (Syndicate, Casino, Open)), 1);

    // Attack: pays for space, Launders BEFORE rolling/Ambush, then resumes at attack:roll with
    // Ambush closed!
    let attack_start = holding(
        prepared(
            M26,
            &[
                (
                    "santiago",
                    0,
                    &[
                        (M26, Guerrilla, Underground, 2),
                        (Government, Troops, Ordinary, 1),
                    ],
                ),
                ("oriente", 0, &[]),
            ],
        ),
        "santiago",
        &[(ug(M26), 1)],
    );
    let mut attack = playing(attack_start);
    attack.play(&[
        "attack",
        "attack:santiago",
        "launder",
        "rally",
        "paid-rally:oriente:place:1",
        "paid-rally:finish",
    ]);
    assert!(is_offered(&attack, "attack:roll"));
    assert!(closed(&attack, "attack:ambush").contains("has used Launder"));
    attack.play(&["attack:roll"]);
    if is_offered(&attack, "attack:remove-no-more") {
        attack.play(&["attack:remove-no-more"]);
    }
    if is_offered(&attack, "attack:place") {
        attack.play(&["attack:place"]);
    }
    attack.play(&["attack:finish"]);

    // 2. Between two spaces (26July Rally in Oriente → Launder → Rally in Sierra Maestra).
    let between_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("sierra-maestra", -1, &[]),
                ("camaguey-province", 0, &[]),
            ],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut between = playing(between_start);
    let before = resources(&between, M26);
    between.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&between, M26), before - 2);
    assert_eq!(count(&between, "oriente", ug(M26)), 2);
    assert_eq!(count(&between, "camaguey-province", ug(M26)), 1);
    assert_eq!(count(&between, "sierra-maestra", ug(M26)), 1);

    // 3. 2nd-Eligible Limited Operation (card 17: 26July Rally Only → Directorio Limited Rally →
    // Launder → free Limited Terror).
    let limited_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                (
                    "camaguey-province",
                    0,
                    &[(Directorio, Guerrilla, Underground, 1)],
                ),
                ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ],
        ),
        "camaguey-province",
        &[(ug(Directorio), 1)],
    );
    let mut limited = playing(limited_start);
    limited.play(&["rally", "paid-rally:oriente:place:1", "paid-rally:finish"]);
    assert_eq!(limited.now().owner, Directorio);
    let dir_before = resources(&limited, Directorio);
    limited.play(&[
        "directorio:limited-operation",
        "paid-rally:camaguey-province:place:1",
        "launder",
        "directorio:terror",
        "terror:las-villas",
        "terror:finish",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&limited, Directorio), dir_before - 1);
    assert_eq!(
        limited.now().eligibility.card_actions[1].kind,
        CardActionKind::LimitedOperation(Operation::Rally)
    );

    // 4. Operation after Event (card 17: 26July shaded Event → Directorio Rally → Launder).
    let after_event_start = holding(
        prepared(
            M26,
            &[
                (
                    "camaguey-province",
                    0,
                    &[(Directorio, Guerrilla, Underground, 1)],
                ),
                ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ],
        ),
        "camaguey-province",
        &[(ug(Directorio), 1)],
    );
    let mut after_event = playing(after_event_start);
    after_event.play(&["event:shaded", "resolve-shaded"]);
    assert_eq!(after_event.now().owner, Directorio);
    let dir_before = resources(&after_event, Directorio);
    after_event.play(&[
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "launder",
        "directorio:terror",
        "terror:las-villas",
        "terror:finish",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&after_event, Directorio), dir_before - 1);
    assert_eq!(
        after_event.now().eligibility.card_actions[1].kind,
        CardActionKind::OperationAfterEvent {
            operation: Operation::Rally,
            special_activity: None,
        }
    );
}

/// Criterion 5 (R 2.3.6, 4.5.2): when the spent Cash holder had been chosen for something else
/// (a waiting March plan, a free March moving that very holder, a free Rally Base exchange, a
/// waiting March whose already-moved Guerrilla is flipped by the free Op, or a paid-ahead space
/// emptied by the free Op), that choice is worked out again cleanly without losing Cash or
/// panicking.
#[test]
fn spent_cash_holder_reworks_prior_choices_and_handles_ahead_fallbacks() {
    // 1. Waiting March plan dropped & re-planned when Launder spends its origin's Cash holder.
    let march_plan_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 2)]),
                ("camaguey-province", 0, &[]),
                ("sierra-maestra", -1, &[]),
            ],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut march_plan = playing(march_plan_start);
    let before = resources(&march_plan, M26);
    march_plan.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:2:0:cash:1:0",
        "launder", // pays 1 ahead for Camagüey Province
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
    ]);
    assert_eq!(resources(&march_plan, M26), before - 1);
    assert_eq!(held_in(&march_plan, "oriente"), []);
    // The planned group from Oriente was cleared because Oriente's Cash changed!
    assert!(
        !march_plan
            .now()
            .choices
            .iter()
            .any(|c| c.action().starts_with("march:undo:")),
        "waiting March plan from the spent Cash's space must be cleared and re-planned"
    );
    // Re-planning into Camagüey Province (now without Cash) costs 0 extra Resources!
    march_plan.play(&[
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:2:0",
        "march:finish",
    ]);
    assert_eq!(resources(&march_plan, M26), before - 1);
    assert_eq!(count(&march_plan, "camaguey-province", ug(M26)), 2);

    // 2. Free March moving a Guerrilla with 2 Cash (1 spent by Launder) arrives carrying ONLY 1.
    let free_march_start = holding(
        prepared(
            Syndicate,
            &[
                ("havana", 0, &[]),
                (
                    "pinar-del-rio",
                    0,
                    &[(Syndicate, Guerrilla, Underground, 1)],
                ),
                ("la-habana", 0, &[]),
            ],
        ),
        "pinar-del-rio",
        &[(ug(Syndicate), 2)],
    );
    let mut free_march = playing(free_march_start);
    free_march.play(&[
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "launder",
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:la-habana",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    assert_eq!(held_in(&free_march, "pinar-del-rio"), []);
    assert_eq!(
        held_in(&free_march, "la-habana"),
        [(Syndicate, Guerrilla, Underground, 1)],
        "1 of the 2 Cash paid for Launder, so only 1 Cash moved with the Guerrilla"
    );
    assert_eq!(free_march.now().cash_available, 3);
    free_march.play(&["paid-rally:finish"]);
    assert_cash_clean(free_march.now());

    // 3. Free Rally Base exchange on the spent Cash holder:
    // (a) With 1 Cash (the chosen Launder marker), `base:2` commits directly without asking Cash!
    let base_one_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 2)]),
            ],
        ),
        "sierra-maestra",
        &[(ug(M26), 1)],
    );
    let mut base_one = playing(base_one_start);
    base_one.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:sierra-maestra:base:2",
    ]);
    assert!(
        base_one.now().cash_question.is_none(),
        "sole Cash left with Launder so Base exchange needs no Cash custody prompt"
    );
    assert_eq!(count(&base_one, "sierra-maestra", (M26, Base, Ordinary)), 1);
    assert_eq!(held_in(&base_one, "sierra-maestra"), []);
    assert_eq!(base_one.now().cash_available, 4);
    base_one.play(&["paid-rally:finish", "paid-rally:finish"]);

    // (b) With 2 Cash on the holder, 1 pays for Launder and Base exchange asks about ONLY 1 Cash!
    let base_two_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 2)]),
            ],
        ),
        "sierra-maestra",
        &[(ug(M26), 2)],
    );
    let mut base_two = playing(base_two_start);
    base_two.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:sierra-maestra:base:2:holders:underground:1",
    ]);
    // Exchange asks about the remaining 1 Cash (not 2!).
    assert!(is_offered(
        &base_two,
        "paid-rally:exchange:cash:1:available"
    ));
    assert!(!is_offered(
        &base_two,
        "paid-rally:exchange:cash:2:available"
    ));
    base_two.play(&[
        "paid-rally:exchange:cash:1:available",
        "paid-rally:exchange:commit",
        "paid-rally:finish",
        "paid-rally:finish",
    ]);
    assert_eq!(base_two.now().cash_available, 4);
    assert_eq!(held_in(&base_two, "sierra-maestra"), []);

    // 4. Waiting March whose already-moved Guerrilla is flipped Active by free Terror does not
    // underflow or allow moving that Guerrilla a second time.
    let flip_moved_start = holding(
        prepared(
            M26,
            &[
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 1)]),
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut flip_moved = playing(flip_moved_start);
    flip_moved.play(&[
        "march",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
        "march:group:1:0",
        "march:resolve-plan",
        "launder",
        "terror",
        // Oriente now has 2 Underground Guerrillas (1 already moved, 1 bare/holder); activate one.
        "terror:oriente:opposition",
        "terror:finish",
    ]);
    // In Oriente there is 1 Underground (unmoved) and 1 Active (moved): March must NOT let the
    // flipped already-moved Active Guerrilla march out of Oriente!
    flip_moved.play(&["march:origin:oriente", "march:destination:sierra-maestra"]);
    // Only 1 Underground Guerrilla can march, not 2 and not 1 Active.
    assert!(is_offered(&flip_moved, "march:group:1:0"));
    assert!(!is_offered(&flip_moved, "march:group:1:1"));
    assert!(!is_offered(&flip_moved, "march:group:0:1"));
    flip_moved.play(&["march:cancel-selection", "march:finish"]);

    // 5. Paid-ahead fallbacks when the free Operation empties the paid space:
    // (a) Paid-ahead Terror whose sole Underground Guerrilla is Activated by free Terror:
    let terror_ahead_start = holding(
        prepared(M26, &[("oriente", 0, &[(M26, Guerrilla, Underground, 1)])]),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut terror_ahead = playing(terror_ahead_start);
    terror_ahead.play(&[
        "terror",
        "launder:terror:oriente",
        "terror",
        "terror:oriente:opposition",
        "terror:finish",
    ]);
    // No Underground Guerrilla left in Oriente → fallback choice resolves cleanly.
    assert!(is_offered(&terror_ahead, "terror:oriente:none"));
    terror_ahead.play(&["terror:oriente:none", "terror:finish"]);

    // (b) Paid-ahead Construct whose Control is lost when free March moves Syndicate Guerrillas:
    let construct_ahead_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "la-habana",
                    0,
                    &[
                        (Syndicate, Guerrilla, Underground, 2),
                        (M26, Guerrilla, Underground, 1),
                        (Syndicate, Casino, Closed, 1),
                    ],
                ),
                ("matanzas", 0, &[]),
            ],
        ),
        "la-habana",
        &[(ug(Syndicate), 1)],
    );
    let mut construct_ahead = playing(construct_ahead_start);
    construct_ahead.play(&[
        "syndicate:construct",
        "launder:construct:la-habana",
        "syndicate:march",
        "march:origin:la-habana",
        "march:destination:matanzas",
        "march:group:2:0",
        "march:finish",
    ]);
    // 26July now Controls La Habana → Construct offers `construct:la-habana:none` cleanly.
    assert!(is_offered(&construct_ahead, "construct:la-habana:none"));
    construct_ahead.play(&["construct:la-habana:none", "end-construct"]);

    // (c) Paid-ahead Rally when the free Rally places the last Available Guerrilla elsewhere:
    let rally_ahead_start = holding(
        prepared(
            Syndicate,
            &[
                ("havana", 0, &[(Syndicate, Guerrilla, Underground, 5)]),
                ("la-habana", 0, &[]),
                ("matanzas", 0, &[]),
            ],
        ),
        "havana",
        &[(ug(Syndicate), 1)],
    );
    // Syndicate has 6 total Guerrillas; 5 in Havana leaves exactly 1 Available!
    let mut rally_ahead = playing(rally_ahead_start.clone());
    assert_eq!(
        rally_ahead
            .now()
            .available
            .iter()
            .filter(|g| g.faction == Syndicate && g.kind == Guerrilla)
            .map(|g| g.count)
            .sum::<u8>(),
        1
    );
    rally_ahead.play(&[
        "syndicate:rally",
        "launder:rally:la-habana",
        "syndicate:limited-rally",
        "paid-rally:matanzas:place:1",
        "paid-rally:finish",
    ]);
    assert!(is_offered(&rally_ahead, "paid-rally:la-habana:place:0"));
    rally_ahead.play(&["paid-rally:la-habana:place:0", "paid-rally:finish"]);
    // Also keep unused warning away if start cloned.
    drop(rally_ahead_start);
}

/// Going back before the free Operation's first effect keeps Cash and Special Activities open;
/// reports narrate Launder and its free Operation inside the enclosing Operation; and saves reopen
/// at every decision inside insurgent Launder while refusing format 68 intact.
#[test]
fn back_reports_and_saves_reopen_at_every_decision_and_refuse_format_68() {
    // 1. Multi-holder Cash choice, Back from Launder and Back from free Operation keep Cash & SAs.
    let mut multi = prepared(
        M26,
        &[
            ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            (
                "sierra-maestra",
                -1,
                &[
                    (M26, Guerrilla, Underground, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
        ],
    );
    multi = holding(multi, "oriente", &[(ug(M26), 1)]);
    multi = holding(multi, "sierra-maestra", &[(ug(M26), 1)]);
    let mut backed = playing(multi.clone());
    backed.play(&["rally", "paid-rally:oriente:place:1", "launder"]);
    assert!(is_offered(
        &backed,
        "launder:cash:oriente:26july:underground:1"
    ));
    assert!(is_offered(
        &backed,
        "launder:cash:sierra-maestra:26july:underground:1"
    ));
    backed.play(&["launder:back"]);
    // Cash still on map and Infiltrate still open!
    assert_eq!(backed.now().cash_available, 2);
    assert!(is_offered(&backed, "infiltrate"));

    // Choose a holder, open a free Rally, then go back before its first effect.
    backed.play(&[
        "launder",
        "launder:cash:oriente:26july:underground:1",
        "rally",
        "back-to-choice",
        "launder:back",
    ]);
    assert_eq!(backed.now().cash_available, 2);
    assert!(is_offered(&backed, "infiltrate"));
    assert!(is_offered(&backed, "launder"));

    // 2. Reports for the printed example (Syndicate Rally → Launder → one-click free March).
    let mut game = printed_example_start().game().unwrap();
    let mut reports = Reports::new(&game.observe());
    for action in PRINTED_EXAMPLE_ACTIONS {
        explore::choose(&mut game, action);
        reports.record_decision(&game.observe(), action);
    }
    let all = reports.all();
    let report = all.last().unwrap();
    assert_eq!(report.headline, "Syndicate executes Rally in Havana");
    let article = |title: &str| -> Vec<String> {
        let found = report.articles.iter().find(|a: &&Article| a.title == title);
        let titles = || report.articles.iter().map(|a| &a.title).collect::<Vec<_>>();
        let found = found.unwrap_or_else(|| panic!("no {title}: {:?}", titles()));
        found.lines.clone()
    };
    assert_eq!(
        article("Launder in Pinar del Río"),
        [
            "1 Cash leaves Syndicate's Guerrilla to pay for a free Limited Operation.",
            "Cash Available 3 → 4.",
        ]
    );
    let march_lines = article("Launder · March");
    assert_eq!(
        march_lines,
        [
            "Pinar del Río → La Habana · 2 Underground",
            "Syndicate paid 0 Resources.",
        ]
    );
    article("Syndicate Rallies in Havana");

    // 3. Save & reopen at EVERY decision inside insurgent Launder (printed example + multi-holder
    // pay-ahead Terror Launder), and refuse format 68 intact.
    let mut ahead_start = prepared(
        M26,
        &[
            ("oriente", 0, &[(M26, Guerrilla, Underground, 2)]),
            ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 2)]),
        ],
    );
    ahead_start = holding(ahead_start, "oriente", &[(ug(M26), 1)]);
    ahead_start = holding(ahead_start, "sierra-maestra", &[(ug(M26), 1)]);
    let ahead_actions = vec![
        "terror",
        "launder:terror:oriente",
        "launder:cash:sierra-maestra:26july:underground:1",
        "rally",
        "back-to-choice",
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "terror:oriente:opposition",
        "terror:finish",
    ];
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    for (name, start, actions) in [
        (
            "printed.json",
            printed_example_start(),
            PRINTED_EXAMPLE_ACTIONS.to_vec(),
        ),
        ("ahead.json", ahead_start, ahead_actions),
    ] {
        let path = path(name);
        let mut session = Session::create_from(&path, start).unwrap();
        for action in actions {
            act(&mut session, action);
            let seen = session.observe();
            drop(session);
            session = Session::open(&path, None).unwrap();
            assert_eq!(session.observe(), seen, "after {action}");
        }
    }

    let path = path("printed.json");
    let previous = unfolded_record_replacement::previous_path(&path);
    let mut saved = record(&path);
    saved["identity"]["format"] = serde_json::json!("68");
    std::fs::write(&path, reseal(&saved)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 68; this build reads format 70"),
        "{error}"
    );
    assert_eq!(files(), before);
}

/// Regression tests for code-review findings on #807:
/// 1. `March::reconcile_spaces` on a free Attack roll of 1 (activating all moved Underground
///    Guerrillas and immediately placing 1 new Underground Guerrilla) never allows an
///    already-moved Active Guerrilla to March twice, and lets the new Underground Guerrilla move.
/// 2. `March::reconcile_spaces` removes/departs moved Guerrillas first so a surviving unmoved
///    Guerrilla keeps its March move.
/// 3. Clicking `Back to Launder` from a planned free Limited March emits no bogus `Launder` or
///    `Launder · March` report article.
/// 4. Paid-ahead Terror (`terror.ahead`) after `launder:back` allows Assassinate at 0 Resources
///    left and reserves 0 Resources for Kidnap.
/// 5. Ordinary March does not offer `march:resolve-plan` ("Move before <SA>") after Launder.
/// 6. Free Limited March planning hides the spent Cash marker and restores it on `Back to Launder`.
/// 7. Free Limited Rally is refused in the Launder menu when 0 Guerrillas are Available and no
///    space has a qualifying Base/open Casino/Base exchange (avoiding a dead end).
#[test]
fn review_regressions_reconcile_reports_terror_ahead_march_sa_and_empty_rally() {
    // 1. Free Attack roll of 1 activating 2 moved Underground Guerrillas and immediately placing
    // 1 new Underground Guerrilla (only a closed Casino is present, so no removal step intervenes).
    // Find a deterministic seed whose first Attack die roll is 1.
    let mut rolled_one = false;
    for seed in 1u64..200 {
        let mut start = prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 2)]),
                ("sierra-maestra", -1, &[(Syndicate, Casino, Closed, 1)]),
            ],
        );
        start.random = seed;
        let start = holding(start, "oriente", &[(ug(M26), 1)]);
        let mut g = playing(start);
        g.play(&[
            "march",
            "march:origin:oriente",
            "march:destination:sierra-maestra",
            "march:group:2:0:cash:1:0",
            "march:resolve-plan",
            "launder",
            "attack",
            "attack:sierra-maestra",
            "attack:roll",
        ]);
        let roll = g
            .now()
            .attack
            .as_ref()
            .and_then(|a| a.spaces().first())
            .and_then(|s| s.result.as_ref())
            .and_then(|r| r.face);
        if roll != Some(1) {
            continue;
        }
        rolled_one = true;
        // 2 Underground became Active (already moved) and 1 brand-new Underground was placed.
        assert_eq!(count(&g, "sierra-maestra", (M26, Guerrilla, Active)), 2);
        assert_eq!(count(&g, "sierra-maestra", ug(M26)), 1);
        g.play(&["attack:finish"]);
        // On resuming March, only the brand-new Underground Guerrilla can move out of Sierra
        // Maestra; neither already-moved Active Guerrilla may move a second time (R 3.3.2).
        g.play(&["march:origin:sierra-maestra", "march:destination:oriente"]);
        assert!(is_offered(&g, "march:group:1:0"));
        assert!(!is_offered(&g, "march:group:1:1"));
        assert!(!is_offered(&g, "march:group:0:1"));
        assert!(!is_offered(&g, "march:group:1:2"));
        break;
    }
    assert!(rolled_one, "expected a seed in 1..200 to roll 1 on Attack");

    // 2. Free March departing 1 Underground Guerrilla from a space with 1 moved + 1 unmoved
    // Underground Guerrilla takes the moved one first, preserving the unmoved one's March move.
    let depart_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("sierra-maestra", -1, &[(M26, Guerrilla, Underground, 1)]),
                ("santiago", 0, &[]),
            ],
        ),
        "sierra-maestra",
        &[(ug(M26), 1)],
    );
    let mut depart = playing(depart_start);
    depart.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:resolve-plan",
        "launder",
        "march",
        "march:origin:sierra-maestra",
        "march:destination:santiago",
        "march:quantity:0:1",
        "march:group:1:0",
        "march:finish",
    ]);
    assert_eq!(count(&depart, "sierra-maestra", ug(M26)), 1);
    assert!(
        is_offered(&depart, "march:origin:sierra-maestra"),
        "surviving unmoved Underground Guerrilla in Sierra Maestra must still be able to March"
    );

    // 3. Planning a move in a free Limited March and clicking `Back to Launder` emits no bogus
    // `Launder` or `Launder · March` report article.
    let mut back_game = printed_example_start().game().unwrap();
    let mut reports = Reports::new(&back_game.observe());
    for action in [
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "launder",
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:la-habana",
        "march:group:2:0",
        "back-to-choice",
        "launder:back",
        "paid-rally:finish",
    ] {
        explore::choose(&mut back_game, action);
        reports.record_decision(&back_game.observe(), action);
    }
    let all_reports = reports.all();
    let last_report = all_reports.last().unwrap();
    assert!(
        !last_report
            .articles
            .iter()
            .any(|a| a.title.starts_with("Launder")),
        "Back to Launder must not emit any Launder or Launder · March article: {:?}",
        last_report
            .articles
            .iter()
            .map(|a| &a.title)
            .collect::<Vec<_>>()
    );
    assert_eq!(back_game.observe().cash_available, 3);

    // 4a. Paid-ahead Terror (`terror.ahead`) + `launder:back` allows Directorio Assassinate even
    // with 0 Resources remaining.
    let mut assassinate_start = holding(
        prepared(
            Directorio,
            &[(
                "camaguey-province",
                0,
                &[
                    (Directorio, Guerrilla, Underground, 2),
                    (Government, Police, Ordinary, 1),
                ],
            )],
        ),
        "camaguey-province",
        &[(ug(Directorio), 1)],
    );
    assassinate_start.resources[Directorio.index()] = 1;
    let mut assassinate = playing(assassinate_start);
    assassinate.play(&[
        "directorio:terror",
        "launder:terror:camaguey-province",
        "launder:back",
    ]);
    assert_eq!(resources(&assassinate, Directorio), 0);
    assert!(
        is_offered(&assassinate, "directorio:assassinate"),
        "paid-ahead Terror space must let Directorio Assassinate with 0 Resources left"
    );

    // 4b. Paid-ahead Terror (`terror.ahead`) + `launder:back` reserves 0 Resources for Kidnap.
    let mut kidnap_start = holding(
        prepared(
            M26,
            &[(
                "santiago",
                0,
                &[
                    (M26, Guerrilla, Underground, 2),
                    (Government, Police, Ordinary, 1),
                ],
            )],
        ),
        "santiago",
        &[(ug(M26), 1)],
    );
    kidnap_start.resources[M26.index()] = 2;
    let mut kidnap = playing(kidnap_start);
    kidnap.play(&[
        "terror",
        "launder:terror:santiago",
        "launder:back",
        "kidnap:santiago:government",
    ]);
    let roll_choice = offered(&kidnap, "kidnap:roll");
    assert!(
        !roll_choice
            .on_commit()
            .iter()
            .any(|item| item.text.contains("1 Resource and")),
        "Kidnap in a paid-ahead Terror space must not claim 1 Resource is reserved: {:?}",
        roll_choice.on_commit()
    );

    // 5. Ordinary March must NOT offer `march:resolve-plan` ("Move before <SA>") after Launder.
    let march_sa_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "pinar-del-rio",
                    0,
                    &[(Syndicate, Guerrilla, Underground, 2)],
                ),
                ("la-habana", 0, &[]),
                ("matanzas", 0, &[]),
            ],
        ),
        "pinar-del-rio",
        &[(ug(Syndicate), 1)],
    );
    let mut march_sa = playing(march_sa_start);
    march_sa.play(&[
        "syndicate:march",
        "march:origin:pinar-del-rio",
        "march:destination:la-habana",
        "march:quantity:0:cash:1:0",
        "march:group:1:0",
        "march:resolve-plan",
        "launder",
        "syndicate:limited-rally",
        "paid-rally:matanzas:place:1",
        "paid-rally:finish",
        "march:origin:pinar-del-rio",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0",
    ]);
    assert!(
        !is_offered(&march_sa, "march:resolve-plan"),
        "ordinary March must not offer Move before Special Activity after Launder (R 2.3.6)"
    );

    // 6. Free Limited March planning hides the spent Cash marker (no Cash-carrying picks, no
    // "Cash moves with it" wording), and `Back to Launder` keeps the Cash on the board.
    let mut hide_cash = playing(printed_example_start());
    hide_cash.play(&[
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "launder",
        "syndicate:march",
    ]);
    let origin_choice = offered(&hide_cash, "march:origin:pinar-del-rio");
    assert!(
        !origin_choice.explanation.contains("Cash"),
        "free March origin must not advertise the spent Launder Cash: {}",
        origin_choice.explanation
    );
    hide_cash.play(&["march:origin:pinar-del-rio", "march:destination:la-habana"]);
    assert!(
        !hide_cash
            .now()
            .choices
            .iter()
            .any(|c| c.action().contains(":cash:")),
        "free March quantity selection must not offer the spent Launder Cash as carried"
    );
    hide_cash.play(&["march:cancel-selection", "back-to-choice", "launder:back"]);
    assert_eq!(
        held_in(&hide_cash, "pinar-del-rio"),
        [(Syndicate, Guerrilla, Underground, 1)]
    );

    // 7. Free Limited Rally is refused in the Launder menu when 0 Guerrillas are Available and
    // no space has an open Casino (avoiding an unplayable dead end while removals wait).
    let mut empty_rally_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "pinar-del-rio",
                    0,
                    &[(Syndicate, Guerrilla, Underground, 6)],
                ),
                ("la-habana", 0, &[]),
            ],
        ),
        "pinar-del-rio",
        &[(ug(Syndicate), 1)],
    );
    // Clear any open Casinos so Syndicate has 0 Available Guerrillas and 0 open Casinos.
    for space in &mut empty_rally_start.spaces {
        space
            .pieces
            .retain(|g| !(g.faction == Syndicate && g.kind == Casino));
    }
    let mut empty_rally = playing(empty_rally_start);
    empty_rally.play(&["syndicate:terror", "terror:pinar-del-rio", "launder"]);
    assert!(
        !is_offered(&empty_rally, "syndicate:limited-rally"),
        "free Limited Rally must be refused when 0 Guerrillas are Available and no open Casino exists"
    );

    // 8. Finished March with an unmoved paid-ahead destination no longer displays "not resolved yet".
    let unused_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("camaguey-province", 0, &[]),
                ("sierra-maestra", -1, &[]),
            ],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut unused = playing(unused_start);
    unused.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:1:0:cash:1:0",
        "launder", // pays 1 ahead for Camagüey Province
        "march",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:finish",
        "march:finish",
    ]);
    assert!(unused.now().eligibility.next_card.is_some() || unused.now().owner != M26);
}

/// #900: `Observation::paid_rally` never publishes a paused outer Paid Rally underneath a
/// Launder's free Limited Operation, nor a finished Launder free Rally, while preserving a
/// 1st Eligible faction's finished non-laundered Paid Rally across a 2nd Eligible's Operation
/// and settlement so reports and Back stay intact.
#[test]
fn paused_outer_paid_rally_is_hidden_during_laundered_operations_and_preserved_elsewhere() {
    use cuba_libre_unfolded::faction_seats::{Player, View};

    // 1. All three insurgents: Rally -> Launder -> Terror, March, and (26July/Directorio) Attack.
    for (faction, open_rally, open_terror, open_march, open_attack) in [
        (M26, "rally", "terror", "march", Some("attack")),
        (
            Directorio,
            "directorio:rally",
            "directorio:terror",
            "directorio:march",
            Some("directorio:attack"),
        ),
        (
            Syndicate,
            "syndicate:rally",
            "syndicate:terror",
            "syndicate:march",
            None,
        ),
    ] {
        let enemy = if faction == M26 { Directorio } else { M26 };
        let start = holding(
            prepared(
                faction,
                &[
                    ("oriente", 0, &[]),
                    (
                        "sierra-maestra",
                        0,
                        &[
                            (faction, Guerrilla, Underground, 1),
                            (enemy, Guerrilla, Active, 1),
                        ],
                    ),
                    ("matanzas", 0, &[(faction, Guerrilla, Underground, 1)]),
                    ("las-villas", 0, &[]),
                ],
            ),
            "matanzas",
            &[(ug(faction), 1)],
        );

        // 1a. Rally -> Launder -> Terror: hidden before/after space, seat note clean, Back and
        // Finish both restore outer Rally, and reports neither drop nor duplicate Rally.
        let mut base = playing(start.clone());
        base.play(&[open_rally, "paid-rally:oriente:place:1", "launder"]);
        assert!(
            base.now()
                .paid_rally
                .as_ref()
                .is_some_and(|r| r.payment_open())
        );

        let mut terror = base.clone();
        terror.play(&[open_terror]);
        assert!(
            terror.now().paid_rally.is_none(),
            "{faction:?} Rally->Terror must hide paused outer Rally"
        );

        // Going Back before first effect restores the outer Rally with its resolution intact.
        let mut back = terror.clone();
        back.play(&["back-to-choice", "launder:back"]);
        let resumed = back
            .now()
            .paid_rally
            .as_ref()
            .expect("outer Rally restored after Back");
        assert!(resumed.payment_open());
        assert_eq!(resumed.resolutions.len(), 1);
        assert_eq!(resumed.resolutions[0].space, "oriente");

        // Resolve one Terror space: still hidden during the inner Operation.
        let terror_act = terror
            .now()
            .choices
            .iter()
            .find(|c| c.supported && c.space() == Some("sierra-maestra"))
            .expect("supported Terror space in Sierra Maestra")
            .action()
            .to_owned();
        terror.play(&[&terror_act]);
        assert!(
            terror.now().paid_rally.is_none(),
            "{faction:?} Rally->Terror after resolving space must still hide paused outer Rally"
        );

        // Side decision (transfer) inside Laundered Terror: seat view omits "remains open" and
        // keeps the Launder waiting note.
        let mut tx = terror.clone();
        tx.play(&["transfer", "ask:0:1"]);
        for seat in [Government, faction] {
            let view = View::of(tx.now(), vec![], &[], seat, [Player::Human; 4]);
            assert!(view.state.paid_rally.is_none(), "{faction:?} {seat:?}");
            assert!(
                !view
                    .decision
                    .note
                    .contains("Rally remains open during this decision."),
                "{faction:?} {seat:?}: {}",
                view.decision.note
            );
            assert!(
                view.decision
                    .note
                    .contains("Rally waits while it Launders, and goes on afterwards (R 2.3.6)."),
                "{faction:?} {seat:?}: {}",
                view.decision.note
            );
        }

        // Finishing Terror restores outer Rally; finishing outer Rally reports Oriente once.
        terror.play(&["terror:finish"]);
        let resumed = terror
            .now()
            .paid_rally
            .as_ref()
            .expect("outer Rally restored after Terror finish");
        assert!(resumed.payment_open());
        assert_eq!(resumed.resolutions.len(), 1);
        assert_eq!(resumed.resolutions[0].space, "oriente");

        terror.play(&["paid-rally:finish"]);
        let done = terror
            .now()
            .paid_rally
            .as_ref()
            .expect("finished outer Rally retained on card");
        assert!(!done.payment_open());
        assert_eq!(done.resolutions.len(), 1);
        let report = terror.last();
        let oriente_rally_phrase = format!("{} Rallies in Oriente", faction.name());
        assert_eq!(
            report
                .articles
                .iter()
                .filter(|a| a.title == oriente_rally_phrase)
                .count(),
            1,
            "{faction:?} report must record outer Oriente Rally once: {:?}",
            report.articles
        );

        // 1b. Rally -> Launder -> March: hidden while open, restored on Finish.
        let mut march = base.clone();
        march.play(&[open_march]);
        assert!(
            march.now().paid_rally.is_none(),
            "{faction:?} Rally->March must hide paused outer Rally"
        );
        march.play(&[
            "march:origin:sierra-maestra",
            "march:destination:oriente",
            "march:group:1:0",
            "march:finish",
        ]);
        let resumed = march
            .now()
            .paid_rally
            .as_ref()
            .expect("outer Rally restored after March finish");
        assert!(resumed.payment_open());
        assert_eq!(resumed.resolutions.len(), 1);

        // 1c. Rally -> Launder -> Attack (26July / Directorio): hidden before/after space/roll.
        if let Some(open_attack) = open_attack {
            let mut attack = base.clone();
            attack.play(&[open_attack]);
            assert!(
                attack.now().paid_rally.is_none(),
                "{faction:?} Rally->Attack must hide paused outer Rally"
            );
            attack.play(&["attack:sierra-maestra"]);
            assert!(attack.now().paid_rally.is_none());
            attack.play(&["attack:roll"]);
            assert!(attack.now().paid_rally.is_none());
            // Clear any removal choice if the die hit, then finish Attack.
            if is_offered(&attack, "attack:remove-no-more") {
                attack.play(&["attack:remove-no-more"]);
            }
            if is_offered(&attack, "attack:place-none") {
                attack.play(&["attack:place-none"]);
            }
            attack.play(&["attack:finish"]);
            let resumed = attack
                .now()
                .paid_rally
                .as_ref()
                .expect("outer Rally restored after Attack finish");
            assert!(resumed.payment_open());
            assert_eq!(resumed.resolutions.len(), 1);
        }
    }

    // 2. Paid-ahead `launder:rally:<space>` -> Terror & March: no `ahead` leak, restored cleanly,
    // and reports record paid-ahead and resolution once each.
    let ahead_start = holding(
        prepared(
            Directorio,
            &[
                ("oriente", 0, &[]),
                (
                    "sierra-maestra",
                    0,
                    &[(Directorio, Guerrilla, Underground, 1)],
                ),
                ("matanzas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ],
        ),
        "matanzas",
        &[(ug(Directorio), 1)],
    );
    let mut ahead_base = playing(ahead_start);
    ahead_base.play(&["directorio:rally", "launder:rally:oriente"]);
    assert_eq!(
        ahead_base
            .now()
            .paid_rally
            .as_ref()
            .and_then(|r| r.ahead.as_deref()),
        Some("oriente")
    );

    let mut ahead_march = ahead_base.clone();
    ahead_march.play(&["directorio:march"]);
    assert!(ahead_march.now().paid_rally.is_none());
    ahead_march.play(&["back-to-choice", "launder:back"]);
    assert_eq!(
        ahead_march
            .now()
            .paid_rally
            .as_ref()
            .and_then(|r| r.ahead.as_deref()),
        Some("oriente")
    );

    let mut ahead_terror = ahead_base;
    ahead_terror.play(&["directorio:terror"]);
    assert!(ahead_terror.now().paid_rally.is_none());
    ahead_terror.play(&["terror:sierra-maestra"]);
    assert!(ahead_terror.now().paid_rally.is_none());
    ahead_terror.play(&["terror:finish"]);
    let resumed = ahead_terror
        .now()
        .paid_rally
        .as_ref()
        .expect("outer paid-ahead Rally restored");
    assert!(resumed.payment_open());
    assert_eq!(resumed.ahead.as_deref(), Some("oriente"));
    ahead_terror.play(&["paid-rally:oriente:place:1", "paid-rally:finish"]);
    let ahead_report = ahead_terror.last();
    assert_eq!(
        ahead_report
            .articles
            .iter()
            .filter(|a| a.title == "Payment for Oriente")
            .count(),
        1,
        "paid-ahead step must not duplicate on resume: {:?}",
        ahead_report.articles
    );
    assert_eq!(
        ahead_report
            .articles
            .iter()
            .filter(|a| a.title == "Directorio Rallies in Oriente")
            .count(),
        1,
        "Oriente Rally must appear once: {:?}",
        ahead_report.articles
    );

    // 3. Rally -> Launder -> free Limited Rally publishes the inner free Rally while open,
    // restores the outer Rally on finish, and settles on the outer Rally; March -> Launder ->
    // free Limited Rally does NOT leave the finished free Rally in `paid_rally`.
    let rally_same_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("camaguey-province", 0, &[]),
                ("sierra-maestra", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("matanzas", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "matanzas",
        &[(ug(M26), 1)],
    );
    let mut rally_into_rally = playing(rally_same_start.clone());
    rally_into_rally.play(&["rally", "paid-rally:oriente:place:1", "launder", "rally"]);
    let inner_rally = rally_into_rally
        .now()
        .paid_rally
        .as_ref()
        .expect("inner free Rally published while open");
    assert!(inner_rally.payment_open());
    assert!(
        inner_rally.resolutions.is_empty(),
        "inner free Rally must start empty, not show outer Rally's resolutions"
    );
    rally_into_rally.play(&["paid-rally:camaguey-province:place:1", "paid-rally:finish"]);
    let outer_resumed = rally_into_rally
        .now()
        .paid_rally
        .as_ref()
        .expect("outer Rally restored after inner free Rally finishes");
    assert!(outer_resumed.payment_open());
    assert_eq!(outer_resumed.resolutions.len(), 1);
    assert_eq!(outer_resumed.resolutions[0].space, "oriente");
    rally_into_rally.play(&["paid-rally:finish"]);
    let settled_outer = rally_into_rally
        .now()
        .paid_rally
        .as_ref()
        .expect("finished outer Rally stays on card");
    assert!(!settled_outer.payment_open());
    assert_eq!(settled_outer.resolutions.len(), 1);
    assert_eq!(settled_outer.resolutions[0].space, "oriente");

    let mut march_into_rally = playing(rally_same_start);
    march_into_rally.play(&[
        "march",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
        "march:group:1:0",
        "launder",
        "rally",
    ]);
    assert!(
        march_into_rally
            .now()
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.payment_open()),
        "free Limited Rally from March must be published while open"
    );
    march_into_rally.play(&["paid-rally:camaguey-province:place:1", "paid-rally:finish"]);
    assert!(
        march_into_rally.now().paid_rally.is_none(),
        "finished Launder free Rally must not remain published after returning to March"
    );
    march_into_rally.play(&["march:finish"]);
    assert!(
        march_into_rally.now().paid_rally.is_none(),
        "finished Launder free Rally must not appear after outer March finishes"
    );

    // 4. 1st Eligible finished Paid Rally stays published across 2nd Eligible's Operation and
    // 2nd Eligible's Rally -> Launder -> Terror, without re-emitting 1st Eligible's Rally.
    let two_faction_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("camaguey-province", 0, &[]),
                ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
                ("matanzas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ],
        ),
        "matanzas",
        &[(ug(Directorio), 1)],
    );
    let mut after_first = playing(two_faction_start);
    after_first.play(&["rally", "paid-rally:oriente:place:1", "paid-rally:finish"]);
    let first_rally = after_first
        .now()
        .paid_rally
        .clone()
        .expect("1st Eligible finished Rally");
    assert_eq!(first_rally.faction, M26);
    assert!(!first_rally.payment_open());
    let dir_rev = after_first.revision();

    // 4a. 2nd Eligible March: 1st Eligible's finished Rally stays published continuously, so
    // Directorio's report never re-emits 26July's Oriente Rally.
    let mut second_march = after_first.clone();
    second_march.play(&["directorio:march"]);
    assert_eq!(second_march.now().paid_rally, Some(first_rally.clone()));
    second_march.play(&[
        "march:origin:las-villas",
        "march:destination:camaguey-province",
        "march:group:1:0",
        "march:finish",
    ]);
    assert_eq!(second_march.now().paid_rally, Some(first_rally.clone()));
    let dir_march_report = second_march.last_since(dir_rev);
    assert!(
        !dir_march_report
            .articles
            .iter()
            .any(|a| a.title == "26July Rallies in Oriente"),
        "2nd Eligible report must not re-emit 1st Eligible's finished Rally: {:?}",
        dir_march_report.articles
    );

    // 4b. 2nd Eligible Limited Rally -> Launder -> Terror: while Directorio's free Terror runs,
    // `paid_rally` falls back to 26July's finished Rally (`payment_open() == false`), never
    // Directorio's paused Rally (`payment_open() == true`), then resumes Directorio's Rally.
    let mut second_launder = after_first;
    second_launder.play(&[
        "directorio:limited-operation",
        "paid-rally:camaguey-province:place:1",
        "launder",
        "directorio:terror",
    ]);
    assert_eq!(second_launder.now().paid_rally, Some(first_rally));
    assert!(
        !second_launder
            .now()
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.payment_open())
    );
    second_launder.play(&["terror:las-villas", "terror:finish"]);
    let dir_resumed = second_launder
        .now()
        .paid_rally
        .as_ref()
        .expect("Directorio outer Rally resumed");
    assert_eq!(dir_resumed.faction, Directorio);
    assert!(dir_resumed.payment_open());
    second_launder.play(&["paid-rally:finish"]);
    let dir_settled = second_launder
        .now()
        .paid_rally
        .as_ref()
        .expect("Directorio finished Rally retained at settlement");
    assert_eq!(dir_settled.faction, Directorio);
    assert!(!dir_settled.payment_open());
    let dir_launder_report = second_launder.last_since(dir_rev);
    assert!(
        !dir_launder_report
            .articles
            .iter()
            .any(|a| a.title == "26July Rallies in Oriente"),
        "2nd Eligible Launder report must not re-emit 1st Eligible's Rally: {:?}",
        dir_launder_report.articles
    );
    assert_eq!(
        dir_launder_report
            .articles
            .iter()
            .filter(|a| a.title == "Directorio Rallies in Camagüey Province")
            .count(),
        1,
        "Directorio Rally must appear once: {:?}",
        dir_launder_report.articles
    );
}

fn space_reason<'a>(view: &'a cuba_libre_unfolded::Observation, space: &str) -> Option<&'a str> {
    view.space_reasons
        .iter()
        .find(|r| r.space == space)
        .map(|r| r.reason.as_str())
}

/// #902: Free Limited Rally from a Launder reports `"Free Rally resolved (R 3.1)."` for its
/// resolved space across placement, flip, and Base exchange (and across 26July, Directorio, and
/// Syndicate), while paid Rally spaces keep `"Rally paid here (R 3.1)."`.
#[test]
fn free_limited_rally_resolved_space_reason_distinguishes_free_from_paid() {
    // 1. 26July: placement, flip, and Base exchange in a Laundered Free Limited Rally.
    let m26_start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                (
                    "sierra-maestra",
                    0,
                    &[(M26, Base, Ordinary, 1), (M26, Guerrilla, Active, 1)],
                ),
                ("santiago", 0, &[(M26, Guerrilla, Underground, 3)]),
                ("camaguey-province", 0, &[]),
            ],
        ),
        "santiago",
        &[(ug(M26), 1), (ug(M26), 1)],
    );

    // 1a. Placement in a Free Limited Rally (from outer paid Rally) + paid control before Launder
    // and on resume.
    let mut placed = playing(m26_start.clone());
    placed.play(&["rally", "paid-rally:oriente:place:1"]);
    assert_eq!(
        space_reason(placed.now(), "oriente"),
        Some("Rally paid here (R 3.1)."),
        "ordinary paid Rally space keeps paid reason"
    );
    placed.play(&["launder", "rally", "paid-rally:sierra-maestra:place:1"]);
    assert_eq!(placed.now().operation_cost, 0);
    assert_eq!(
        placed.now().paid_rally.as_ref().unwrap().resolutions[0].paid,
        0
    );
    assert_eq!(
        space_reason(placed.now(), "sierra-maestra"),
        Some("Free Rally resolved (R 3.1).")
    );
    assert_eq!(
        space_reason(placed.now(), "camaguey-province"),
        Some("Limited Rally: 1 space (R 2.3.5).")
    );
    placed.play(&["paid-rally:finish"]);
    assert_eq!(
        space_reason(placed.now(), "oriente"),
        Some("Rally paid here (R 3.1)."),
        "resumed outer paid Rally space keeps paid reason"
    );

    // 1b. Flip Underground in a Free Limited Rally.
    let mut flipped = playing(m26_start.clone());
    flipped.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:sierra-maestra:flip:1",
    ]);
    assert_eq!(
        space_reason(flipped.now(), "sierra-maestra"),
        Some("Free Rally resolved (R 3.1).")
    );

    // 1c. Base exchange (with Cash-holding Guerrilla) in a Free Limited Rally.
    let mut exchanged = playing(m26_start.clone());
    exchanged.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:santiago:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:available",
        "paid-rally:exchange:commit",
    ]);
    assert_eq!(
        space_reason(exchanged.now(), "santiago"),
        Some("Free Rally resolved (R 3.1).")
    );
    assert_eq!(
        space_reason(exchanged.now(), "camaguey-province"),
        Some("Limited Rally: 1 space (R 2.3.5).")
    );

    // 1d. Paid-ahead Rally space resolved after Launder keeps `"Rally paid here (R 3.1)."`.
    let mut paid_ahead = playing(m26_start);
    paid_ahead.play(&[
        "rally",
        "launder:rally:oriente",
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "paid-rally:oriente:place:1",
    ]);
    assert_eq!(
        space_reason(paid_ahead.now(), "oriente"),
        Some("Rally paid here (R 3.1).")
    );

    // 2. Directorio: Free Limited Rally via placement, plus Paid Limited Rally control.
    let dir_start = holding(
        prepared(
            Directorio,
            &[
                ("camaguey-province", 0, &[]),
                ("las-villas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
                ("matanzas", 0, &[]),
            ],
        ),
        "las-villas",
        &[(ug(Directorio), 1)],
    );
    let mut dir = playing(dir_start);
    dir.play(&[
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "launder",
        "directorio:limited-operation",
        "paid-rally:matanzas:place:1",
    ]);
    assert_eq!(
        space_reason(dir.now(), "matanzas"),
        Some("Free Rally resolved (R 3.1).")
    );
    assert_eq!(
        space_reason(dir.now(), "las-villas"),
        Some("Limited Rally: 1 space (R 2.3.5).")
    );

    // Paid Limited Rally control (2nd Eligible Directorio after 26July Operation Only).
    let paid_lim_start = prepared(
        M26,
        &[
            ("oriente", 0, &[]),
            ("camaguey-province", 0, &[]),
            ("matanzas", 0, &[]),
        ],
    );
    let mut paid_lim = playing(paid_lim_start);
    paid_lim.play(&[
        "rally",
        "paid-rally:oriente:place:1",
        "paid-rally:finish",
        "directorio:limited-operation",
        "paid-rally:camaguey-province:place:1",
    ]);
    assert_eq!(
        space_reason(paid_lim.now(), "camaguey-province"),
        Some("Rally paid here (R 3.1).")
    );

    // 3. Syndicate: Free Limited Rally via placement and flip at an open Casino.
    let syn_start = holding(
        prepared(
            Syndicate,
            &[
                (
                    "havana",
                    0,
                    &[
                        (Syndicate, Casino, Open, 1),
                        (Syndicate, Guerrilla, Active, 1),
                    ],
                ),
                (
                    "pinar-del-rio",
                    0,
                    &[(Syndicate, Guerrilla, Underground, 1)],
                ),
                ("la-habana", 0, &[]),
            ],
        ),
        "pinar-del-rio",
        &[(ug(Syndicate), 1)],
    );
    let mut syn_place = playing(syn_start.clone());
    syn_place.play(&[
        "syndicate:rally",
        "paid-rally:la-habana:place:1",
        "launder",
        "syndicate:limited-rally",
        "paid-rally:pinar-del-rio:place:1",
    ]);
    assert_eq!(
        space_reason(syn_place.now(), "pinar-del-rio"),
        Some("Free Rally resolved (R 3.1).")
    );
    assert_eq!(
        space_reason(syn_place.now(), "havana"),
        Some("Limited Rally: 1 space (R 2.3.5).")
    );
    let mut syn_flip = playing(syn_start);
    syn_flip.play(&[
        "syndicate:rally",
        "paid-rally:la-habana:place:1",
        "launder",
        "syndicate:limited-rally",
        "paid-rally:havana:flip:1",
    ]);
    assert_eq!(
        space_reason(syn_flip.now(), "havana"),
        Some("Free Rally resolved (R 3.1).")
    );
}

/// #902: Submitting a second Rally space during a Laundered Free Limited Rally refuses without
/// claiming payment or that Finish records a Limited Operation, and names the interrupted outer
/// Operation; Paid Limited Rally keeps its paid refusal.
#[test]
fn free_limited_rally_second_space_refusal_names_resume_not_payment() {
    let start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("sierra-maestra", 0, &[]),
                ("camaguey-province", 0, &[]),
                ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "santiago",
        &[(ug(M26), 1)],
    );

    let assert_refused =
        |start: Start, actions: &[&str], actor: Faction, rejected: &str, expected: &str| {
            let mut game = start.game().unwrap();
            for action in actions {
                explore::choose(&mut game, action);
            }
            let snap = game.clone();
            let rev = game.observe().revision;
            let err = game
                .submit(actor, rev, &format!("{rev}:{rejected}"))
                .unwrap_err();
            assert_eq!(err, expected);
            assert_eq!(game, snap, "refused second space must not mutate state");
        };

    // 1. Outer Rally -> Launder -> Free Limited Rally: second space names resuming Rally.
    assert_refused(
        start.clone(),
        &[
            "rally",
            "paid-rally:oriente:place:1",
            "launder",
            "rally",
            "paid-rally:sierra-maestra:place:1",
        ],
        M26,
        "paid-rally:camaguey-province:place:1",
        "Free Limited Rally resolves in just one space, and Sierra Maestra is resolved (R 2.3.5, 2.3.6). Finish to go on with Rally.",
    );

    // 2. Outer Terror -> Launder -> Free Limited Rally: second space names resuming Terror.
    assert_refused(
        start,
        &[
            "terror",
            "terror:oriente:opposition",
            "launder",
            "rally",
            "paid-rally:sierra-maestra:place:1",
        ],
        M26,
        "paid-rally:camaguey-province:place:1",
        "Free Limited Rally resolves in just one space, and Sierra Maestra is resolved (R 2.3.5, 2.3.6). Finish to go on with Terror.",
    );

    // 3. Control: Paid Limited Rally keeps its existing paid refusal.
    assert_refused(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("camaguey-province", 0, &[]),
                ("matanzas", 0, &[]),
            ],
        ),
        &[
            "rally",
            "paid-rally:oriente:place:1",
            "paid-rally:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
        ],
        Directorio,
        "paid-rally:matanzas:place:1",
        "Limited Rally pays in just one space, and Camagüey Province is paid. Finish Rally to record the Limited Operation (R 2.3.5).",
    );
}

/// #902: Cash-holding Base exchange offers say `"before the Base is placed."` (matching Event
/// Free Rally) when Rally is free or already paid ahead, and keep `"before paying."` when paying
/// 1 Resource.
#[test]
fn free_and_paid_ahead_rally_cash_exchange_omits_before_paying() {
    let start = holding(
        prepared(
            M26,
            &[
                ("oriente", 0, &[]),
                ("sierra-maestra", 0, &[]),
                ("santiago", 0, &[(M26, Guerrilla, Underground, 3)]),
            ],
        ),
        "santiago",
        &[(ug(M26), 1), (ug(M26), 1)],
    );
    let exchange_action = "paid-rally:santiago:base:2:holders:underground:1";

    // 1. Control: normal paid Rally keeps `"before paying."`.
    let mut paid = playing(start.clone());
    paid.play(&["rally"]);
    let paid_choice = offered(&paid, exchange_action);
    assert!(
        paid_choice.explanation.contains("before paying."),
        "paid Rally exchange should keep before paying: {}",
        paid_choice.explanation
    );
    assert!(
        paid_choice
            .explanation
            .contains("R 3.3.1. Pay 1 Resource and use this space."),
        "{}",
        paid_choice.explanation
    );

    // 2. Laundered Free Limited Rally: `"before the Base is placed."` + `"Free."`.
    let mut free = playing(start.clone());
    free.play(&["rally", "paid-rally:oriente:place:1", "launder", "rally"]);
    let free_choice = offered(&free, exchange_action);
    assert!(
        free_choice
            .explanation
            .contains("before the Base is placed."),
        "free Rally exchange should say before the Base is placed: {}",
        free_choice.explanation
    );
    assert!(
        !free_choice.explanation.contains("before paying."),
        "free Rally exchange must not say before paying: {}",
        free_choice.explanation
    );
    assert!(
        free_choice.explanation.contains("R 3.1.2, 3.3.1. Free."),
        "{}",
        free_choice.explanation
    );

    // 3. Paid-ahead Rally space (`ahead == Some("santiago")`): `"before the Base is placed."` + `"Already paid."`.
    let mut ahead = playing(start);
    ahead.play(&[
        "rally",
        "launder:rally:santiago",
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
    ]);
    let ahead_choice = offered(&ahead, exchange_action);
    assert!(
        ahead_choice
            .explanation
            .contains("before the Base is placed."),
        "paid-ahead Rally exchange should say before the Base is placed: {}",
        ahead_choice.explanation
    );
    assert!(
        !ahead_choice.explanation.contains("before paying."),
        "paid-ahead Rally exchange must not say before paying: {}",
        ahead_choice.explanation
    );
    assert!(
        ahead_choice.explanation.contains("R 3.3.1. Already paid."),
        "{}",
        ahead_choice.explanation
    );
}

fn assert_choosing_operation_unveiled(played: &Match, actor: Faction, context: &str) {
    use cuba_libre_unfolded::{
        LaunderPhase,
        faction_seats::{Player, View},
        targets::space_targets,
    };

    let view = played.now();
    assert_eq!(
        view.launder.as_ref().map(|l| (l.faction, l.phase)),
        Some((actor, LaunderPhase::ChoosingOperation)),
        "{context}: expected ChoosingOperation for {}",
        actor.name()
    );
    assert!(
        view.space_reasons.is_empty(),
        "{context}: ChoosingOperation must emit no space_reasons, got {:?}",
        view.space_reasons
    );
    assert!(
        space_targets(view).is_none(),
        "{context}: ChoosingOperation must leave the map untargeted/unveiled"
    );
    let seat = View::of(view, vec![], &[], actor, [Player::Human; 4]);
    assert!(
        seat.state.space_reasons.is_empty(),
        "{context}: faction seat view must receive no space_reasons, got {:?}",
        seat.state.space_reasons
    );
}

fn assert_choosing_cash_targets(
    played: &Match,
    actor: Faction,
    cash_spaces: &[&str],
    context: &str,
) {
    use cuba_libre_unfolded::{
        LaunderPhase,
        targets::{SpaceState, space_targets},
    };

    let view = played.now();
    assert_eq!(
        view.launder.as_ref().map(|l| (l.faction, l.phase)),
        Some((actor, LaunderPhase::ChoosingCash)),
        "{context}: expected ChoosingCash for {}",
        actor.name()
    );
    let expected_reason = format!("No {} Cash here", actor.name());
    let targets = space_targets(view).expect("ChoosingCash must activate map targeting");
    assert_eq!(targets.len(), view.spaces.len(), "{context}");
    assert_eq!(
        view.space_reasons.len(),
        view.spaces.len() - cash_spaces.len(),
        "{context}: only spaces without actor Cash emit a reason"
    );
    for target in &targets {
        if cash_spaces.contains(&target.space.as_str()) {
            assert_eq!(
                target.state,
                SpaceState::Selectable,
                "{context}: {}",
                target.space
            );
            assert_eq!(
                space_reason(view, &target.space),
                None,
                "{context}: Cash space {} should carry no refusal reason",
                target.space
            );
        } else {
            assert_eq!(
                target.state,
                SpaceState::NotInvolved,
                "{context}: {}",
                target.space
            );
            assert_eq!(
                space_reason(view, &target.space),
                Some(expected_reason.as_str()),
                "{context}: non-Cash space {}",
                target.space
            );
        }
    }
}

/// #912: Opening Launder into `ChoosingOperation` from Paid Rally (ordinary direct or via
/// `ChoosingCash`, pay-ahead, 2nd-Eligible Limited, across 26July, Directorio, and Syndicate)
/// emits empty `space_reasons`, `space_targets == None`, and empty faction-seat `space_reasons`,
/// while preserving `ChoosingCash`, `launder:back` restoration, `LaunderPhase::Playing`, and
/// non-Launder Paid Rally pauses.
#[test]
fn paid_rally_launder_choosing_operation_clears_space_reasons_and_map_targeting() {
    use cuba_libre_unfolded::{LaunderPhase, targets::space_targets};

    let m26_one_cash = holding(
        prepared(
            M26,
            &[
                ("sierra-maestra", 0, &[]),
                ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "santiago",
        &[(ug(M26), 1)],
    );

    // 1. 26July ordinary Paid Rally -> direct ChoosingOperation (1 Cash holder in santiago),
    // plus Playing (Free Limited Rally & Free Limited Terror) and transfer/removal controls.
    {
        let mut played = playing(m26_one_cash.clone());
        played.play(&["rally", "paid-rally:sierra-maestra:place:1", "launder"]);
        assert_choosing_operation_unveiled(&played, M26, "26July ordinary Paid Rally direct");

        // Free Limited Rally inside outer Paid Rally emits its own reasons and resolves cleanly.
        let mut free_rally = played.clone();
        free_rally.play(&["rally"]);
        assert_eq!(
            free_rally.now().launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::Playing)
        );
        assert!(space_targets(free_rally.now()).is_some());
        assert_eq!(
            space_reason(free_rally.now(), "sierra-maestra"),
            Some("Rally is free (R 3.1.2).")
        );
        free_rally.play(&["paid-rally:sierra-maestra:place:1"]);
        assert_eq!(
            space_reason(free_rally.now(), "sierra-maestra"),
            Some("Free Rally resolved (R 3.1).")
        );
        free_rally.play(&["paid-rally:finish"]);
        assert_eq!(
            space_reason(free_rally.now(), "sierra-maestra"),
            Some("Rally paid here (R 3.1).")
        );

        // Free Limited Terror inside outer Paid Rally emits Terror's own targeting and reasons.
        let mut free_terror = played.clone();
        free_terror.play(&["terror"]);
        assert_eq!(
            free_terror.now().launder.as_ref().map(|l| l.phase),
            Some(LaunderPhase::Playing)
        );
        assert!(space_targets(free_terror.now()).is_some());
        assert!(!free_terror.now().space_reasons.is_empty());

        // Transfer and removal pauses inside Paid Rally remain unveiled.
        let mut paused = playing(m26_one_cash.clone());
        paused.play(&["rally", "paid-rally:sierra-maestra:place:1", "transfer"]);
        assert!(paused.now().space_reasons.is_empty());
        assert!(space_targets(paused.now()).is_none());
        paused.play(&["back", "remove"]);
        assert!(paused.now().space_reasons.is_empty());
        assert!(space_targets(paused.now()).is_none());
    }

    // 2. 26July ordinary Paid Rally -> ChoosingCash (2 Cash holders) -> ChoosingOperation.
    {
        let mut start = prepared(
            M26,
            &[
                ("sierra-maestra", 0, &[]),
                ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        );
        start = holding(start, "santiago", &[(ug(M26), 1)]);
        start = holding(start, "oriente", &[(ug(M26), 1)]);
        let mut played = playing(start);
        played.play(&["rally", "paid-rally:sierra-maestra:place:1", "launder"]);
        assert_choosing_cash_targets(
            &played,
            M26,
            &["santiago", "oriente"],
            "26July Paid Rally ChoosingCash",
        );
        played.play(&["launder:cash:santiago:26july:underground:1"]);
        assert_choosing_operation_unveiled(
            &played,
            M26,
            "26July Paid Rally ChoosingCash -> ChoosingOperation",
        );
    }

    // 3. 26July Paid Rally pay-ahead (`launder:rally:sierra-maestra`) -> ChoosingOperation -> Back.
    {
        let mut played = playing(m26_one_cash);
        played.play(&["rally", "launder:rally:sierra-maestra"]);
        assert_choosing_operation_unveiled(&played, M26, "26July Paid Rally pay-ahead");
        played.play(&["launder:back"]);
        assert!(space_targets(played.now()).is_some());
        assert_eq!(
            space_reason(played.now(), "sierra-maestra"),
            Some("Paid · resolve Rally here")
        );
        assert_eq!(
            space_reason(played.now(), "santiago"),
            Some("Resolve the paid space first")
        );
    }

    // 4. 2nd-Eligible Directorio Paid Limited Rally (after its 1st & only space) -> ChoosingOperation -> Back.
    {
        let start = holding(
            prepared(
                M26,
                &[
                    ("oriente", 0, &[]),
                    (
                        "camaguey-province",
                        0,
                        &[(Directorio, Guerrilla, Underground, 1)],
                    ),
                ],
            ),
            "camaguey-province",
            &[(ug(Directorio), 1)],
        );
        let assert_limited_rally_reasons = |view: &cuba_libre_unfolded::Observation| {
            assert!(view.choices.iter().all(|c| c.site.is_none()));
            assert!(space_targets(view).is_some());
            assert_eq!(
                space_reason(view, "camaguey-province"),
                Some("Rally paid here (R 3.1).")
            );
            assert_eq!(
                space_reason(view, "oriente"),
                Some("Limited Rally: 1 space (R 2.3.5).")
            );
        };
        let mut played = playing(start);
        played.play(&[
            "rally",
            "paid-rally:oriente:place:1",
            "paid-rally:finish",
            "directorio:limited-operation",
            "paid-rally:camaguey-province:place:1",
        ]);
        assert_limited_rally_reasons(played.now());

        played.play(&["launder"]);
        assert_choosing_operation_unveiled(
            &played,
            Directorio,
            "Directorio 2nd-Eligible Paid Limited Rally",
        );

        played.play(&["launder:back"]);
        assert_limited_rally_reasons(played.now());
    }

    // 5. Syndicate Paid Rally (printed R 2.3.6 example) -> ChoosingOperation.
    {
        let mut played = playing(printed_example_start());
        played.play(&["syndicate:rally", "paid-rally:havana:place:1", "launder"]);
        assert_choosing_operation_unveiled(&played, Syndicate, "Syndicate Paid Rally (R 2.3.6)");
    }
}

/// #912 controls: all 8 other outer Operations (Terror, March, Attack, Construct, Train,
/// Garrison, Sweep, Assault) continue to return empty `space_reasons`, `space_targets == None`,
/// and empty faction-seat `space_reasons` in `ChoosingOperation`, and Government Assault serves
/// as the non-Rally `ChoosingCash` (`"No Government Cash here"`) -> `ChoosingOperation` control.
#[test]
fn other_outer_operations_keep_choosing_operation_unveiled_and_choosing_cash_reasons() {
    let govt_start = holding(
        prepared(
            Government,
            &[
                (
                    "havana",
                    0,
                    &[
                        (Government, Troops, Ordinary, 2),
                        (Government, Police, Ordinary, 2),
                        (M26, Guerrilla, Active, 1),
                    ],
                ),
                ("la-habana", 0, &[(M26, Guerrilla, Underground, 1)]),
            ],
        ),
        "havana",
        &[((Government, Troops, Ordinary), 1)],
    );

    let cases: [(&str, Faction, Start, &[&str]); 7] = [
        (
            "26July Terror pay-ahead",
            M26,
            holding(
                prepared(M26, &[("oriente", 0, &[(M26, Guerrilla, Underground, 1)])]),
                "oriente",
                &[(ug(M26), 1)],
            ),
            &["terror", "launder:terror:oriente"],
        ),
        (
            "26July March",
            M26,
            holding(
                prepared(
                    M26,
                    &[
                        ("sierra-maestra", 0, &[(M26, Guerrilla, Underground, 1)]),
                        ("oriente", 0, &[]),
                    ],
                ),
                "sierra-maestra",
                &[(ug(M26), 1)],
            ),
            &[
                "march",
                "march:origin:sierra-maestra",
                "march:destination:oriente",
                "march:group:1:0:cash:1:0",
                "launder",
            ],
        ),
        (
            "Syndicate Construct pay-ahead",
            Syndicate,
            holding(
                prepared(
                    Syndicate,
                    &[("havana", 0, &[(Syndicate, Guerrilla, Underground, 1)])],
                ),
                "havana",
                &[(ug(Syndicate), 1)],
            ),
            &["syndicate:construct", "launder:construct:havana"],
        ),
        (
            "Government Train",
            Government,
            govt_start.clone(),
            &["government:train", "train:select:havana", "launder"],
        ),
        (
            "Government Garrison",
            Government,
            govt_start.clone(),
            &["government:garrison", "launder"],
        ),
        (
            "Government Sweep",
            Government,
            govt_start.clone(),
            &["government:sweep", "sweep:dest:add:la-habana", "launder"],
        ),
        (
            "Government Assault pay-ahead",
            Government,
            govt_start.clone(),
            &["government:assault", "launder:assault:havana"],
        ),
    ];

    for (context, actor, start, actions) in cases {
        let mut played = playing(start);
        played.play(actions);
        assert_choosing_operation_unveiled(&played, actor, context);
    }

    // 26July Attack (die roll may offer enemy removal before Launder).
    let attack_start = holding(
        prepared(
            M26,
            &[(
                "oriente",
                0,
                &[
                    (M26, Guerrilla, Underground, 2),
                    (Government, Troops, Ordinary, 1),
                ],
            )],
        ),
        "oriente",
        &[(ug(M26), 1)],
    );
    let mut attack = playing(attack_start);
    attack.play(&["attack", "attack:oriente", "attack:roll"]);
    if is_offered(&attack, "attack:remove-no-more") {
        attack.play(&["attack:remove-no-more"]);
    }
    attack.play(&["launder"]);
    assert_choosing_operation_unveiled(&attack, M26, "26July Attack");

    // Non-Rally ChoosingCash control (Government Assault with 2 Cash holders in havana and la-habana).
    let mut govt_two_cash = prepared(
        Government,
        &[
            (
                "havana",
                0,
                &[
                    (Government, Troops, Ordinary, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            ("la-habana", 0, &[(Government, Police, Ordinary, 1)]),
        ],
    );
    govt_two_cash = holding(
        govt_two_cash,
        "havana",
        &[((Government, Troops, Ordinary), 1)],
    );
    govt_two_cash = holding(
        govt_two_cash,
        "la-habana",
        &[((Government, Police, Ordinary), 1)],
    );
    let mut assault_cash = playing(govt_two_cash);
    assault_cash.play(&["government:assault", "launder:assault:havana"]);
    assert_choosing_cash_targets(
        &assault_cash,
        Government,
        &["havana", "la-habana"],
        "Government Assault ChoosingCash",
    );
    assault_cash.play(&["launder:cash:havana:government:troops:1"]);
    assert_choosing_operation_unveiled(
        &assault_cash,
        Government,
        "Government Assault ChoosingCash -> ChoosingOperation",
    );
}

/// #919 (R 2.3.6, 3.3.1, 4.5.2; spec #353; ADR 0003): when a free Rally's first effect is a
/// Base exchange, ON COMMIT lists the Launder payment and the exchange's Cash movement distinctly
/// and emits the combined Cash Available balance change once in both `Choice::on_commit()` and
/// the faction-seat offer, while preserving `Preview::exchanged_cash`, Back before first effect,
/// and same-build exact replay.
#[test]
fn free_rally_base_exchange_shows_cash_available_once_with_launder() {
    let sierra_start = |police: bool, cash: u8| {
        let pieces: Vec<(Faction, Kind, State, u8)> = if police {
            vec![
                (M26, Guerrilla, Underground, 2),
                (Government, Police, Ordinary, 1),
            ]
        } else {
            vec![(M26, Guerrilla, Underground, 2)]
        };
        holding(
            prepared(M26, &[("oriente", 0, &[]), ("sierra-maestra", -1, &pieces)]),
            "sierra-maestra",
            &[(ug(M26), cash)],
        )
    };
    let on_commit_and_seat = |played: &Match,
                              action: &str|
     -> (Vec<String>, Option<cuba_libre_unfolded::ExchangedCash>) {
        let seen = played.now();
        let choice = offered(played, action);
        let choice_items: Vec<String> = choice
            .on_commit()
            .iter()
            .map(|item| item.text.clone())
            .collect();
        let seat = View::of(seen, vec![], &[], M26, [Player::Human; 4]);
        let offer = seat
            .choices
            .iter()
            .find(|offer| offer.id == choice.id)
            .unwrap_or_else(|| panic!("26July seat offer missing for {action}"));
        let seat_items: Vec<String> = offer
            .preview
            .as_ref()
            .map(|preview| {
                preview
                    .on_commit
                    .iter()
                    .map(|item| item.text.clone())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            seat_items, choice_items,
            "seat offer ON COMMIT must match Choice::on_commit() for {action}"
        );
        let exchanged = choice
            .preview
            .as_ref()
            .and_then(|preview| preview.exchanged_cash.clone());
        (choice_items, exchanged)
    };
    fn cash_available_lines(items: &[String]) -> Vec<&str> {
        items
            .iter()
            .map(String::as_str)
            .filter(|text| text.starts_with("Cash Available "))
            .collect()
    }
    let police_dest = CashDestination::Holder(CashPlacement {
        space: "sierra-maestra".into(),
        faction: Government,
        kind: Police,
        state: Ordinary,
        holder: None,
    });
    let launder_line = "Launder · Sierra Maestra: 1 Cash leaves 26July's Guerrilla for Available";
    let dir = tempfile::tempdir().unwrap();

    // Repro 1: 2 Cash on returned holder -> 1 pays Launder, 1 returns to Available (2 -> 4).
    let repro1_start = sierra_start(false, 2);
    let mut repro1 = playing(repro1_start.clone());
    let repro1_prefix = [
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:sierra-maestra:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:available",
    ];
    repro1.play(&repro1_prefix);
    let (items, exchanged) = on_commit_and_seat(&repro1, "paid-rally:exchange:commit");
    assert!(items.iter().any(|text| text == launder_line), "{items:?}");
    assert!(
        items
            .iter()
            .any(|text| text == "Sierra Maestra: 1 Cash goes back to Available"),
        "{items:?}"
    );
    assert_eq!(
        cash_available_lines(&items),
        ["Cash Available 2 → 4"],
        "{items:?}"
    );
    let exchanged = exchanged.expect("Rally grid exchanged_cash preserved");
    assert_eq!(exchanged.holders, [(1, CashDestination::Available)]);
    assert_eq!(exchanged.available, [2, 4]);

    // Going Back before the free Operation's first effect keeps both Cash markers on the holder.
    let mut back = repro1.clone();
    back.play(&["paid-rally:exchange:cancel", "back-to-choice"]);
    assert_eq!(
        held_in(&back, "sierra-maestra"),
        [(M26, Guerrilla, Underground, 2)]
    );
    assert_eq!(back.now().cash_available, 2);
    back.play(&["launder:back"]);
    assert_eq!(
        held_in(&back, "sierra-maestra"),
        [(M26, Guerrilla, Underground, 2)]
    );
    assert_eq!(back.now().cash_available, 2);
    assert_cash_clean(back.now());

    // Committing and reopening via same-build exact replay (ADR 0003).
    let path1 = dir.path().join("repro1.json");
    let mut session1 = Session::create_from(&path1, repro1_start).unwrap();
    for action in repro1_prefix.iter().chain(&["paid-rally:exchange:commit"]) {
        act(&mut session1, action);
    }
    assert_eq!(session1.observe().cash_available, 4);
    let reopened1 = Session::open(&path1, None).unwrap();
    assert_eq!(reopened1.observe().cash_available, 4);
    assert_eq!(reopened1.observe().spaces, session1.observe().spaces);
    assert_cash_clean(&reopened1.observe());

    // Repro 2: 2 Cash on returned holder -> 1 pays Launder, 1 goes to Government Police (2 -> 3).
    let repro2_start = sierra_start(true, 2);
    let mut repro2 = playing(repro2_start.clone());
    let repro2_prefix = [
        "rally",
        "paid-rally:oriente:place:1",
        "launder",
        "rally",
        "paid-rally:sierra-maestra:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:government:police",
    ];
    repro2.play(&repro2_prefix);
    let (items, exchanged) = on_commit_and_seat(&repro2, "paid-rally:exchange:commit");
    assert!(items.iter().any(|text| text == launder_line), "{items:?}");
    assert!(
        items.iter().any(|text| text
            == "Sierra Maestra: 1 Cash goes under Government's Police, Government owns it"),
        "{items:?}"
    );
    assert_eq!(
        cash_available_lines(&items),
        ["Cash Available 2 → 3"],
        "{items:?}"
    );
    let exchanged = exchanged.expect("Rally grid exchanged_cash preserved");
    assert_eq!(exchanged.holders, [(1, police_dest.clone())]);
    assert_eq!(exchanged.available, [2, 3]);

    let path2 = dir.path().join("repro2.json");
    let mut session2 = Session::create_from(&path2, repro2_start).unwrap();
    for action in repro2_prefix.iter().chain(&["paid-rally:exchange:commit"]) {
        act(&mut session2, action);
    }
    assert_eq!(session2.observe().cash_available, 3);
    let reopened2 = Session::open(&path2, None).unwrap();
    assert_eq!(reopened2.observe().cash_available, 3);
    assert_eq!(reopened2.observe().spaces, session2.observe().spaces);
    let sm_cash: Vec<_> = reopened2
        .observe()
        .spaces
        .iter()
        .find(|s| s.id == "sierra-maestra")
        .unwrap()
        .cash
        .iter()
        .map(|h| (h.faction, h.kind, h.state, h.cash))
        .collect();
    assert_eq!(sm_cash, [(Government, Police, Ordinary, 1)]);
    assert_cash_clean(&reopened2.observe());

    // Comparison 1: ordinary Rally Base exchange returning 1 Cash to Available (3 -> 4).
    let mut ordinary_avail = playing(sierra_start(false, 1));
    ordinary_avail.play(&[
        "rally",
        "paid-rally:sierra-maestra:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:available",
    ]);
    let (items, exchanged) = on_commit_and_seat(&ordinary_avail, "paid-rally:exchange:commit");
    assert!(
        !items.iter().any(|text| text.starts_with("Launder")),
        "{items:?}"
    );
    assert!(
        items
            .iter()
            .any(|text| text == "Sierra Maestra: 1 Cash goes back to Available"),
        "{items:?}"
    );
    assert_eq!(
        cash_available_lines(&items),
        ["Cash Available 3 → 4"],
        "{items:?}"
    );
    let exchanged = exchanged.expect("ordinary exchange keeps Rally grid data");
    assert_eq!(exchanged.holders, [(1, CashDestination::Available)]);
    assert_eq!(exchanged.available, [3, 4]);

    // Comparison 2: free Rally Base exchange spending its sole Cash marker for Launder (3 -> 4).
    let mut free_sole = playing(sierra_start(false, 1));
    free_sole.play(&["rally", "paid-rally:oriente:place:1", "launder", "rally"]);
    let (items, exchanged) = on_commit_and_seat(&free_sole, "paid-rally:sierra-maestra:base:2");
    assert!(items.iter().any(|text| text == launder_line), "{items:?}");
    assert_eq!(
        cash_available_lines(&items),
        ["Cash Available 3 → 4"],
        "{items:?}"
    );
    assert!(exchanged.is_none());

    // Comparison 3: ordinary Rally Base exchange passing 1 Cash to Government Police (no balance change).
    let mut ordinary_police = playing(sierra_start(true, 1));
    ordinary_police.play(&[
        "rally",
        "paid-rally:sierra-maestra:base:2:holders:underground:1",
        "paid-rally:exchange:cash:1:government:police",
    ]);
    let (items, exchanged) = on_commit_and_seat(&ordinary_police, "paid-rally:exchange:commit");
    assert!(
        !items.iter().any(|text| text.starts_with("Launder")),
        "{items:?}"
    );
    assert!(
        items.iter().any(|text| text
            == "Sierra Maestra: 1 Cash goes under Government's Police, Government owns it"),
        "{items:?}"
    );
    assert_eq!(
        cash_available_lines(&items),
        Vec::<&str>::new(),
        "{items:?}"
    );
    let exchanged = exchanged.expect("ordinary Police exchange keeps Rally grid data");
    assert_eq!(exchanged.holders, [(1, police_dest)]);
    assert_eq!(exchanged.available, [3, 3]);
}
