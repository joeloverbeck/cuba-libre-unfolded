//! #805: an insurgent's action that removes another faction's piece takes its Cash, after the
//! owner was asked (R 3.3.3, 4.3.1, 4.3.2, 4.4.3, 4.5.2, 4.5.4), and Kidnap takes a marker as
//! ransom instead of rolling (R 4.3.3). Expected results are worked by hand from the Living Rules
//! and the recorded rulings, never taken from the game's own output.
use super::{
    any_role::{count, offered, open},
    cash_removal::{assert_cash_clean, held_in, holding},
    m26_march::{board, playing},
    persistence::{record, reseal},
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{
    CashQuestionAction, CashQuestionPhase, Faction, Kind, State, save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

/// Random states by the first die that each rolls.
const ROLLS_1: u64 = 19;
const ROLLS_2: u64 = 0;

/// The supported choices now whose ids begin with `prefix`, without it.
fn answers<'a>(played: &'a Match, prefix: &str) -> Vec<&'a str> {
    let choices = played.now().choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(prefix))
        .collect()
}

/// What the last action's report says under `title`.
fn told(played: &Match, title: &str) -> Vec<String> {
    let report = played.last();
    let mut articles = report.articles.into_iter().filter(|a| a.title == title);
    articles.next().map_or(vec![], |article| article.lines)
}

fn asks(played: &Match) -> Option<(CashQuestionAction, CashQuestionPhase, Faction)> {
    let question = played.now().cash_question.as_ref()?;
    Some((question.action, question.phase, played.now().owner))
}

/// R 3.3.3 "Captured goods": Cash removed with a piece goes with a Guerrilla of the attacker in
/// the space, unless its owner first gives it to another piece there (R 4.5.2).
#[test]
fn an_attack_takes_the_cash_that_the_owner_of_a_removed_piece_lets_go() {
    // Card 14 prints 26July first. Its 3 Guerrillas succeed on the 2 that this state rolls, which
    // places no Guerrilla. One of the 2 Police holds Cash, and Directorio's Guerrilla could keep it.
    let police = (Government, Police, Ordinary);
    let mut start = board(
        &[14, 5],
        &[(
            "camaguey-city",
            1,
            &[
                (Government, Police, Ordinary, 2),
                (Directorio, Guerrilla, Active, 1),
                (M26, Guerrilla, Underground, 3),
            ],
        )],
    );
    start.random = ROLLS_2;
    let start = holding(start, "camaguey-city", &[(police, 1)]);
    let mut played = playing(start);
    played.play(&["attack", "attack:camaguey-city", "attack:roll"]);

    // The attacker chooses between the Police with Cash and the one without.
    let bare = offered(&played, "attack:remove:government:police");
    let holder = offered(&played, "attack:remove:government:police:holder:1");
    assert!(bare.supported && holder.supported, "{bare:?} {holder:?}");
    assert_eq!(bare.pick.as_deref(), Some("no Cash"));
    assert_eq!(holder.pick.as_deref(), Some("holding 1 Cash"));
    let mut without = played.clone();
    without.play(&["attack:remove:government:police"]);
    assert_eq!(asks(&without), None);
    assert_eq!(
        held_in(&without, "camaguey-city"),
        [(Government, Police, Ordinary, 1)]
    );
    // Its other Police has to be the second piece, with its Cash (R 3.1).
    assert!(open(&without, "attack:remove:government:police"));
    assert!(!open(&without, "attack:remove:directorio:active"));

    // Government is asked before its Police leaves, and may give the Cash to any piece that stays.
    played.play(&["attack:remove:government:police:holder:1"]);
    let owner = (CashQuestionAction::Attack, CashQuestionPhase::Owner);
    assert_eq!(asks(&played), Some((owner.0, owner.1, Government)));
    assert_eq!(count(&played, "camaguey-city", police), 2);
    assert_eq!(
        answers(&played, "attack:cash:"),
        [
            "transfer:government:police",
            "transfer:directorio:active",
            "transfer:26july:active",
            "remove"
        ]
    );

    // Government saves it.
    let mut saved = played.clone();
    saved.play(&["attack:cash:transfer:directorio:active"]);
    assert_eq!(asks(&saved), None);
    assert_eq!(saved.now().owner, M26);
    assert_eq!(count(&saved, "camaguey-city", police), 1);
    assert_eq!(
        held_in(&saved, "camaguey-city"),
        [(Directorio, Guerrilla, Active, 1)]
    );
    assert_cash_clean(saved.now());

    // Government lets it go. 26July's 3 Guerrillas are alike, so it is not asked which one.
    let mut taken = played;
    taken.play(&["attack:cash:remove"]);
    assert_eq!(asks(&taken), None);
    assert_eq!(taken.now().owner, M26);
    assert_eq!(count(&taken, "camaguey-city", police), 1);
    assert_eq!(
        held_in(&taken, "camaguey-city"),
        [(M26, Guerrilla, Active, 1)]
    );
    assert_cash_clean(taken.now());
    // The second piece still comes from Government, whose Police is left (R 3.1).
    assert!(open(&taken, "attack:remove:government:police"));
    assert!(!open(&taken, "attack:remove:directorio:active"));
    assert_eq!(
        told(&taken, "Cash in Camagüey City"),
        ["Captured Goods: 26July placed 1 Cash under 26July's Guerrilla."]
    );
    taken.play(&["attack:remove:government:police", "attack:finish"]);
    assert_eq!(count(&taken, "camaguey-city", police), 0);
}

/// "If the roll was a \"1\", place 1 of the executing Faction's Available Guerrillas (1.4.1) there. If a
/// Cash marker was removed (4.5.2), place it in the space with a Guerrilla of the executing Faction"
/// (R 3.3.3): the one that a 1 places may take it, as the one that attacked may.
#[test]
fn a_guerrilla_that_a_1_places_may_take_the_cash() {
    let police = (Government, Police, Ordinary);
    let pieces = &[
        (Government, Police, Ordinary, 1),
        (M26, Guerrilla, Underground, 1),
    ];
    let mut start = board(&[14, 5], &[("camaguey-city", 1, pieces)]);
    start.random = ROLLS_1;
    let start = holding(start, "camaguey-city", &[(police, 2)]);
    let mut played = playing(start);
    played.play(&["attack", "attack:camaguey-city", "attack:roll"]);

    // Government could give its 2 Cash only to the attacker, and lets both markers go.
    played.play(&["attack:remove:government:police"]);
    assert_eq!(
        asks(&played),
        Some((
            CashQuestionAction::Attack,
            CashQuestionPhase::Owner,
            Government
        ))
    );
    played.play(&["attack:cash:remove", "attack:cash:remove"]);
    assert_eq!(
        asks(&played),
        Some((CashQuestionAction::Attack, CashQuestionPhase::Take, M26))
    );
    let mut to = answers(&played, "attack:take:");
    to.sort_unstable();
    assert_eq!(to, ["26july:active", "26july:underground"]);
    played.play(&[
        "attack:take:26july:underground",
        "attack:take:26july:active",
    ]);
    assert_eq!(count(&played, "camaguey-city", police), 0);
    assert_eq!(count(&played, "camaguey-city", (M26, Guerrilla, Active)), 1);
    assert_eq!(
        count(&played, "camaguey-city", (M26, Guerrilla, Underground)),
        1
    );
    let mut held = held_in(&played, "camaguey-city");
    held.sort_unstable_by_key(|held| held.2 == Underground);
    assert_eq!(
        held,
        [
            (M26, Guerrilla, Active, 1),
            (M26, Guerrilla, Underground, 1)
        ]
    );
    assert_cash_clean(played.now());
}

/// An Ambush succeeds and captures goods as an Attack that rolled a 1 (R 4.3.2, 4.4.2): it places
/// 1 Available Guerrilla, "If a Cash marker was removed (4.5.2), place it in the space with a
/// Guerrilla of the executing Faction" (R 3.3.3), and that Guerrilla is one.
#[test]
fn an_ambush_takes_cash_with_the_guerrilla_that_it_places() {
    // Card 26 prints Directorio first. Its Ambush turns its one Guerrilla there Active.
    let hidden = |faction| (faction, Guerrilla, Underground);
    let start = board(
        &[26, 5],
        &[(
            "las-villas",
            0,
            &[
                (M26, Guerrilla, Underground, 1),
                (Syndicate, Guerrilla, Underground, 1),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let start = holding(start, "las-villas", &[(hidden(M26), 2)]);
    let mut played = playing(start);
    let available = |played: &Match| {
        let mut supply = played.now().available.iter();
        let group = supply.find(|g| (g.faction, g.kind) == (Directorio, Guerrilla));
        group.map_or(0, |g| g.count)
    };
    let before = available(&played);
    played.play(&[
        "directorio:attack",
        "attack:las-villas",
        "attack:ambush",
        "attack:remove:26july:underground",
    ]);
    let ambush = CashQuestionAction::Ambush;
    assert_eq!(asks(&played), Some((ambush, CashQuestionPhase::Owner, M26)));

    // Saved: 26July gives both markers away, so no Cash was removed.
    let mut saved = played.clone();
    let give = "attack:cash:transfer:syndicate:underground";
    saved.play(&[give, &format!("{give}:1")]);
    assert_eq!(
        held_in(&saved, "las-villas"),
        [(Syndicate, Guerrilla, Underground, 2)]
    );
    saved.play(&["attack:remove-no-more"]);
    assert_eq!(count(&saved, "las-villas", hidden(Directorio)), 1);
    assert_cash_clean(saved.now());

    // Taken: 26July is asked for each marker, then Directorio places each with one of its own.
    let mut taken = played;
    taken.play(&["attack:cash:remove", "attack:cash:remove"]);
    assert_eq!(
        asks(&taken),
        Some((ambush, CashQuestionPhase::Take, Directorio))
    );
    let mut to: Vec<_> = answers(&taken, "attack:take:");
    to.sort_unstable();
    assert_eq!(to, ["directorio:active", "directorio:underground"]);
    taken.play(&["attack:take:directorio:underground"]);
    let mut to: Vec<_> = answers(&taken, "attack:take:");
    to.sort_unstable();
    assert_eq!(to, ["directorio:active", "directorio:underground:1"]);
    taken.play(&["attack:take:directorio:active"]);
    assert_eq!(
        held_in(&taken, "las-villas"),
        [
            (Directorio, Guerrilla, Underground, 1),
            (Directorio, Guerrilla, Active, 1)
        ]
    );
    assert_eq!(count(&taken, "las-villas", hidden(Directorio)), 1);
    assert_eq!(available(&taken), before - 1);
    // The Ambush may still take its second piece, and places no second Guerrilla after it.
    taken.play(&["attack:remove:syndicate:underground", "attack:finish"]);
    assert_eq!(count(&taken, "las-villas", hidden(Directorio)), 1);
    assert_eq!(available(&taken), before - 1);
    assert_cash_clean(taken.now());
}

/// R 4.3.1 "Commandeer": "Place any Cash removed (4.5.2) with a 26July Guerrilla in the space."
/// The Guerrilla that replaces the cube is one.
#[test]
fn infiltrate_commandeers_what_government_lets_go() {
    let police = (Government, Police, Ordinary);
    let start = board(
        &[14, 5],
        &[(
            "santiago",
            0,
            &[
                (Government, Police, Ordinary, 2),
                (Directorio, Guerrilla, Underground, 1),
                (M26, Guerrilla, Underground, 1),
                (M26, Guerrilla, Active, 1),
            ],
        )],
    );
    let start = holding(start, "santiago", &[(police, 2)]);
    let mut played = playing(start);
    played.play(&["rally", "infiltrate"]);

    // 26July chooses which Police it takes.
    let bare = offered(&played, "infiltrate:santiago:replace");
    let holder = offered(&played, "infiltrate:santiago:replace:holder:1");
    assert!(bare.supported && holder.supported, "{bare:?} {holder:?}");
    assert_eq!(bare.pick.as_deref(), Some("no Cash"));
    assert_eq!(holder.pick.as_deref(), Some("holding 2 Cash"));
    assert!(open(&played, "infiltrate:santiago:remove:holder:1"));
    let mut without = played.clone();
    without.play(&["infiltrate:santiago:replace"]);
    assert_eq!(asks(&without), None);
    assert_eq!(
        held_in(&without, "santiago"),
        [(Government, Police, Ordinary, 2)]
    );

    // Government saves both markers with the Police that stays.
    let infiltrate = CashQuestionAction::Infiltrate;
    played.play(&["infiltrate:santiago:replace:holder:1"]);
    assert_eq!(
        asks(&played),
        Some((infiltrate, CashQuestionPhase::Owner, Government))
    );
    let mut saved = played.clone();
    let give = "infiltrate:cash:transfer:government:police";
    saved.play(&[give, &format!("{give}:1")]);
    assert_eq!(
        held_in(&saved, "santiago"),
        [(Government, Police, Ordinary, 2)]
    );
    assert_eq!(count(&saved, "santiago", police), 1);
    assert_eq!(count(&saved, "santiago", (M26, Guerrilla, Underground)), 2);
    assert_cash_clean(saved.now());

    // Government lets both go. The Guerrilla that replaces the Police is Underground beside the
    // one that is there, and 26July gives each marker to an Active or an Underground one.
    let mut taken = played;
    taken.play(&["infiltrate:cash:remove", "infiltrate:cash:remove"]);
    assert_eq!(
        asks(&taken),
        Some((infiltrate, CashQuestionPhase::Take, M26))
    );
    let mut to: Vec<_> = answers(&taken, "infiltrate:take:");
    to.sort_unstable();
    assert_eq!(to, ["26july:active", "26july:underground"]);
    taken.play(&[
        "infiltrate:take:26july:underground",
        // The second marker may join it, or go to the other Underground Guerrilla.
        "infiltrate:take:26july:underground",
    ]);
    assert_eq!(
        held_in(&taken, "santiago"),
        [
            (M26, Guerrilla, Underground, 1),
            (M26, Guerrilla, Underground, 1)
        ]
    );
    assert_eq!(count(&taken, "santiago", police), 1);
    assert_eq!(count(&taken, "santiago", (M26, Guerrilla, Underground)), 2);
    assert_cash_clean(taken.now());
    assert_eq!(
        told(&taken, "Infiltrate in Santiago de Cuba")[1..],
        ["Commandeer: 26July placed 1 Cash under 26July's Guerrilla."; 2]
    );
    // The Rally that it accompanies goes on, and Infiltrate is used.
    assert_eq!(taken.now().owner, M26);
    assert!(!open(&taken, "infiltrate"));
}

/// Infiltrate reaches a space from beside it (R 4.3.1). With only the cube there, its owner has no
/// piece to give the Cash to (R 4.5.2). The Guerrilla that replaces the cube takes it, and where
/// the cube is only removed no 26July Guerrilla is there to take it.
#[test]
fn a_guerrilla_that_replaces_the_last_cube_takes_its_cash() {
    let troop = (Government, Troops, Ordinary);
    let start = board(
        &[14, 5],
        &[
            ("santiago", 0, &[(M26, Guerrilla, Underground, 2)]),
            ("sierra-maestra", 0, &[(Government, Troops, Ordinary, 1)]),
        ],
    );
    let start = holding(start, "sierra-maestra", &[(troop, 1)]);
    let mut played = playing(start);
    // It is offered in a March too, before the first group moves.
    played.play(&["march", "infiltrate"]);
    let mut replaced = played.clone();
    replaced.play(&["infiltrate:sierra-maestra:replace"]);
    assert_eq!(asks(&replaced), None);
    assert_eq!(
        held_in(&replaced, "sierra-maestra"),
        [(M26, Guerrilla, Underground, 1)]
    );
    assert_cash_clean(replaced.now());

    played.play(&["infiltrate:sierra-maestra:remove"]);
    assert_eq!(asks(&played), None);
    assert_eq!(held_in(&played, "sierra-maestra"), []);
    assert_eq!(played.now().cash_available, 4);
    assert_eq!(count(&played, "sierra-maestra", troop), 0);
}

/// R 4.4.3 "Commandeer": "Place any Cash removed (4.5.2) with a Directorio Guerrilla in the
/// space." The owner is asked marker by marker, as in every other action (#804).
#[test]
fn assassinate_commandeers_what_the_owner_lets_go() {
    let hidden = (M26, Guerrilla, Underground);
    let start = board(
        &[26, 5],
        &[(
            "las-villas",
            0,
            &[
                (Government, Troops, Ordinary, 1),
                (M26, Guerrilla, Underground, 2),
                (Directorio, Guerrilla, Underground, 1),
                (Directorio, Guerrilla, Active, 1),
            ],
        )],
    );
    let start = holding(start, "las-villas", &[(hidden, 2)]);
    let mut played = playing(start);
    played.play(&[
        "directorio:terror",
        "directorio:assassinate",
        "directorio:assassinate:space:las-villas",
    ]);
    let target = "directorio:assassinate:target:26july:underground";
    let holder = format!("{target}:holder:1");
    assert_eq!(offered(&played, target).pick.as_deref(), Some("no Cash"));
    assert_eq!(
        offered(&played, &holder).pick.as_deref(),
        Some("holding 2 Cash")
    );
    let mut without = played.clone();
    without.play(&[target]);
    assert_eq!(asks(&without), None);
    assert_eq!(
        held_in(&without, "las-villas"),
        [(M26, Guerrilla, Underground, 2)]
    );

    let assassinate = CashQuestionAction::Assassinate;
    played.play(&[&holder]);
    assert_eq!(
        asks(&played),
        Some((assassinate, CashQuestionPhase::Owner, M26))
    );
    assert_eq!(count(&played, "las-villas", hidden), 2);
    let give = "directorio:assassinate:cash:transfer:";

    // 26July keeps one with its other Guerrilla and gives one to the Troop.
    let mut saved = played.clone();
    saved.play(&[
        &format!("{give}26july:underground"),
        &format!("{give}government:troops"),
    ]);
    assert_eq!(asks(&saved), None);
    assert_eq!(count(&saved, "las-villas", hidden), 1);
    assert_eq!(
        held_in(&saved, "las-villas"),
        [
            (Government, Troops, Ordinary, 1),
            (M26, Guerrilla, Underground, 1)
        ]
    );
    assert_cash_clean(saved.now());

    // It keeps one and lets the other go, and Directorio chooses which Guerrilla takes that one.
    let mut taken = played;
    taken.play(&[
        &format!("{give}26july:underground"),
        "directorio:assassinate:cash:remove",
    ]);
    assert_eq!(
        asks(&taken),
        Some((assassinate, CashQuestionPhase::Take, Directorio))
    );
    let mut to: Vec<_> = answers(&taken, "directorio:assassinate:take:");
    to.sort_unstable();
    assert_eq!(to, ["directorio:active", "directorio:underground"]);
    taken.play(&["directorio:assassinate:take:directorio:underground"]);
    assert_eq!(count(&taken, "las-villas", hidden), 1);
    assert_eq!(
        held_in(&taken, "las-villas"),
        [
            (M26, Guerrilla, Underground, 1),
            (Directorio, Guerrilla, Underground, 1)
        ]
    );
    assert_cash_clean(taken.now());
    assert_eq!(
        told(&taken, "Assassinate in Las Villas")[1..],
        [
            "26July transferred 1 Cash under 26July's Guerrilla, 26July owns it.",
            "Commandeer: Directorio placed 1 Cash under Directorio's Guerrilla."
        ]
    );
    // Its Terror in the space comes next (R 4.1).
    assert_eq!(taken.now().owner, Directorio);
    assert!(!open(&taken, "terror:finish"));
}

/// R 4.5.4: "The Syndicate player may transfer any Cash removed (4.5.2) by Bribe to any Guerrilla
/// or cube in the space." Each owner is asked about its own Cash first (R 4.5.2).
#[test]
fn bribe_hands_what_the_owners_let_go_to_any_guerrilla_or_cube() {
    // Anastasia (45) prints Syndicate first. 26July and Directorio have no other Guerrilla there,
    // so Bribe may take one of each (R 3.1; #845).
    let (hidden, active) = (
        (M26, Guerrilla, Underground),
        (Directorio, Guerrilla, Active),
    );
    let start = board(
        &[45, 5],
        &[(
            "las-villas",
            0,
            &[
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Underground, 1),
                (Directorio, Guerrilla, Active, 1),
                (Syndicate, Guerrilla, Underground, 1),
            ],
        )],
    );
    let start = holding(start, "las-villas", &[(hidden, 1), (active, 1)]);
    let mut played = playing(start);
    let resources = played.now().resources[Syndicate.index()];
    played.play(&["syndicate:rally", "bribe"]);
    let pick = offered(&played, "bribe:remove:las-villas:26july-underground:cash:1");
    assert!(pick.supported, "{pick:?}");
    assert_eq!(pick.pick.as_deref(), Some("holding 1 Cash"));
    played.play(&[
        "bribe:remove:las-villas:26july-underground:cash:1",
        "bribe:remove:las-villas:directorio-active:cash:1",
    ]);
    // The commit says who is asked first, in its explanation and on its briefing.
    let commit = offered(&played, "bribe:commit");
    let first = "Before removal, 26July and Directorio may transfer each Cash to another piece in Las Villas, ";
    assert!(commit.explanation.contains(first), "{commit:?}");
    assert!(commit.rule_notes[0].starts_with(first), "{commit:?}");
    played.play(&["bribe:commit"]);

    // Bribe is paid for, and both Guerrillas stand there until the last answer.
    let bribe = CashQuestionAction::Bribe;
    assert_eq!(played.now().resources[Syndicate.index()], resources - 3);
    assert_eq!(asks(&played), Some((bribe, CashQuestionPhase::Owner, M26)));
    assert_eq!(count(&played, "las-villas", hidden), 1);
    // Neither of the two that leave can take the other's Cash.
    let mut to = answers(&played, "bribe:cash:transfer:");
    to.sort_unstable();
    assert_eq!(to, ["government:police", "syndicate:underground"]);

    // 26July saves its marker with the Police, and Directorio lets its own go.
    played.play(&["bribe:cash:transfer:government:police"]);
    assert_eq!(
        asks(&played),
        Some((bribe, CashQuestionPhase::Owner, Directorio))
    );
    played.play(&["bribe:cash:remove"]);
    assert_eq!(
        asks(&played),
        Some((bribe, CashQuestionPhase::Take, Syndicate))
    );
    let mut to = answers(&played, "bribe:take:");
    to.sort_unstable();
    // "May": it can also leave the Cash in Available.
    assert_eq!(
        to,
        ["available", "government:police:1", "syndicate:underground"]
    );
    let mut own = played.clone();
    own.play(&["bribe:take:syndicate:underground"]);
    assert_eq!(count(&own, "las-villas", hidden), 0);
    assert_eq!(count(&own, "las-villas", active), 0);
    assert_eq!(
        held_in(&own, "las-villas"),
        [
            (Government, Police, Ordinary, 1),
            (Syndicate, Guerrilla, Underground, 1)
        ]
    );
    assert_cash_clean(own.now());
    assert_eq!(
        told(&own, "Bribe in Las Villas"),
        [
            format!(
                "Syndicate pays 3 Resources, {resources} → {}.",
                resources - 3
            ),
            "26July: 1 Underground Guerrilla returns to Available Forces.".into(),
            "Directorio: 1 Active Guerrilla returns to Available Forces.".into(),
            "26July transferred 1 Cash under Government's Police, Government owns it.".into(),
            "Contraband: Syndicate placed 1 Cash under Syndicate's Guerrilla.".into(),
        ]
    );
    // The Rally that it accompanies goes on, with Bribe used.
    assert_eq!(own.now().owner, Syndicate);
    assert!(!open(&own, "bribe") && own.now().bribe.as_ref().unwrap().committed);

    // An enemy's cube may take it too.
    let mut cube = played.clone();
    cube.play(&["bribe:take:government:police:1"]);
    assert_eq!(
        held_in(&cube, "las-villas"),
        [(Government, Police, Ordinary, 2)]
    );
    played.play(&["bribe:take:available"]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(Government, Police, Ordinary, 1)]
    );
    assert_eq!(played.now().cash_available, 3);
}

/// Syndicate may bribe its own Guerrilla (R 4.5.4, 3.1). It owns the Cash that this Guerrilla holds,
/// and "may transfer any Cash removed (4.5.2) by Bribe to any Guerrilla or cube in the space", so
/// it is asked once and not first as the owner.
#[test]
fn syndicate_places_the_cash_of_its_own_bribed_guerrilla_in_one_step() {
    let own = (Syndicate, Guerrilla, Underground);
    let theirs = (Directorio, Guerrilla, Active);
    let pieces = &[
        (Government, Police, Ordinary, 1),
        (Directorio, Guerrilla, Active, 1),
        (Syndicate, Guerrilla, Underground, 1),
    ];
    let start = board(&[45, 5], &[("las-villas", 0, pieces)]);
    let mut played = playing(holding(start, "las-villas", &[(own, 1), (theirs, 1)]));
    played.play(&[
        "syndicate:rally",
        "bribe",
        "bribe:remove:las-villas:syndicate-underground:cash:1",
    ]);
    // With Directorio's holder beside its own, only Directorio is asked as an owner.
    let mut both = played.clone();
    both.play(&["bribe:remove:las-villas:directorio-active:cash:1"]);
    let commit = offered(&both, "bribe:commit");
    let first =
        "Before removal, Directorio may transfer each Cash to another piece in Las Villas, ";
    assert!(commit.rule_notes[0].starts_with(first), "{commit:?}");
    both.play(&["bribe:commit"]);
    assert_eq!(
        asks(&both),
        Some((
            CashQuestionAction::Bribe,
            CashQuestionPhase::Owner,
            Directorio
        ))
    );

    played.play(&["bribe:commit"]);
    assert_eq!(
        asks(&played),
        Some((
            CashQuestionAction::Bribe,
            CashQuestionPhase::Take,
            Syndicate
        ))
    );
    let mut to = answers(&played, "bribe:take:");
    to.sort_unstable();
    assert_eq!(
        to,
        ["available", "directorio:active:1", "government:police"]
    );

    let mut kept = played.clone();
    kept.play(&["bribe:take:government:police"]);
    assert_eq!(count(&kept, "las-villas", own), 0);
    assert_eq!(
        held_in(&kept, "las-villas"),
        [
            (Government, Police, Ordinary, 1),
            (Directorio, Guerrilla, Active, 1)
        ]
    );
    assert_cash_clean(kept.now());
    played.play(&["bribe:take:available"]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(Directorio, Guerrilla, Active, 1)]
    );
    assert_eq!(played.now().cash_available, 3);
}

/// A Bribe that only turns a Guerrilla leaves its Cash with it: nothing is removed (R 4.5.2,
/// 4.5.4). Beside a removal, the Guerrilla that turned may take the other's Cash.
#[test]
fn a_guerrilla_that_bribe_turns_keeps_its_cash() {
    let hidden = (M26, Guerrilla, Underground);
    let start = board(
        &[45, 5],
        &[("las-villas", 0, &[(M26, Guerrilla, Underground, 2)])],
    );
    let start = holding(start, "las-villas", &[(hidden, 2), (hidden, 1)]);
    let mut played = playing(start);
    played.play(&[
        "syndicate:rally",
        "bribe",
        "bribe:flip:las-villas:26july-underground:cash:2",
    ]);
    let mut turned = played.clone();
    turned.play(&["bribe:commit"]);
    assert_eq!(asks(&turned), None);
    assert_eq!(
        held_in(&turned, "las-villas"),
        [
            (M26, Guerrilla, Underground, 1),
            (M26, Guerrilla, Active, 2)
        ]
    );

    played.play(&[
        "bribe:remove:las-villas:26july-underground:cash:1",
        "bribe:commit",
    ]);
    assert_eq!(
        answers(&played, "bribe:cash:transfer:"),
        ["26july:active:1"]
    );
    let mut saved = played.clone();
    saved.play(&["bribe:cash:transfer:26july:active:1"]);
    assert_eq!(held_in(&saved, "las-villas"), [(M26, Guerrilla, Active, 3)]);
    assert_cash_clean(saved.now());
    // Let go, it is Syndicate's to hand out, here to the same Guerrilla or to nobody.
    played.play(&["bribe:cash:remove"]);
    let mut to = answers(&played, "bribe:take:");
    to.sort_unstable();
    assert_eq!(to, ["26july:active:1", "available"]);
    played.play(&["bribe:take:available"]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(M26, Guerrilla, Active, 2)]
    );
    assert_eq!(played.now().cash_available, 2);
}

/// R 4.3.3 "Cash ransom": "If the targeted Faction has Cash (4.5.2) in the space, transfer 1 Cash
/// marker to a 26July Guerrilla there instead of rolling for Resources. Then close 1 open Casino in
/// the selected space (regardless of Faction targeted)." The Government can be that target, and its
/// owner has no choice (Ruhnke, threads 1599638 and 1043410).
#[test]
fn kidnap_takes_a_marker_from_government_and_rolls_nothing() {
    let (police, troop) = (
        (Government, Police, Ordinary),
        (Government, Troops, Ordinary),
    );
    let start = board(
        &[14, 5],
        &[(
            "havana",
            0,
            &[
                (Government, Troops, Ordinary, 1),
                (Government, Police, Ordinary, 1),
                (M26, Guerrilla, Underground, 2),
                (M26, Guerrilla, Active, 1),
                (Syndicate, Casino, Open, 2),
            ],
        )],
    );
    let random = start.random;
    let start = holding(start, "havana", &[(police, 2), (troop, 1)]);
    let mut played = playing(start);
    played.play(&["terror"]);
    let open_it = offered(&played, "kidnap:havana:government");
    assert!(open_it.supported, "{open_it:?}");
    assert!(open_it.explanation.contains("1 Cash marker"), "{open_it:?}");
    // Syndicate holds no Cash there, so a Kidnap from it rolls.
    let stakes = |choice: &cuba_libre_unfolded::Choice| {
        let preview = choice.preview.as_ref().unwrap();
        preview.kidnap.clone().unwrap()
    };
    assert_eq!(stakes(open_it).cash, 3);
    assert_eq!(stakes(open_it).proceeds, [0u8; 0]);
    let other = offered(&played, "kidnap:havana:syndicate");
    assert_eq!(stakes(other).cash, 0);

    played.play(&["kidnap:havana:government"]);
    assert!(!open(&played, "kidnap:roll"), "nothing is rolled");
    assert_eq!(played.now().owner, M26, "Government is not asked");
    // 26July chooses the piece that loses the marker and the Guerrilla that takes it.
    let mut ways = answers(&played, "kidnap:ransom:");
    ways.sort_unstable();
    assert_eq!(
        ways,
        [
            "government:police:1:to:26july:active",
            "government:police:1:to:26july:underground",
            "government:troops:1:to:26july:active",
            "government:troops:1:to:26july:underground",
        ]
    );
    let resources = played.now().resources;
    played.play(&["kidnap:ransom:government:police:1:to:26july:active"]);
    assert_eq!(
        held_in(&played, "havana"),
        [
            (Government, Troops, Ordinary, 1),
            (Government, Police, Ordinary, 1),
            (M26, Guerrilla, Active, 1)
        ]
    );
    assert_cash_clean(played.now());
    assert_eq!(
        told(&played, "Kidnap in Havana"),
        [
            "Nothing is rolled (R 4.3.3).",
            "Havana: 1 Cash goes from Government's Police to 26July's Guerrilla (Active), 26July owns it.",
            "1 open Casino closes."
        ]
    );
    // No die, no Resources and no randomness, and one open Casino closes.
    assert_eq!(played.now().kidnap, None);
    assert_eq!(played.now().resources, resources);
    assert_eq!(played.now.random_state(), random);
    assert_eq!(count(&played, "havana", (Syndicate, Casino, Open)), 1);
    assert_eq!(count(&played, "havana", (Syndicate, Casino, Closed)), 1);
    // It is Kidnap all the same: used once, and its space's Terror is owed (R 4.1.1).
    assert_eq!(played.now().owed_terror.as_deref(), Some("havana"));
    assert!(answers(&played, "kidnap").is_empty());
    assert!(!open(&played, "terror:finish"));
}

/// The same from Syndicate, in a Province with an open Casino. Without a guaranteed Terror there is
/// no ransom either: it brings no Resource that could pay for one (R 4.1.1).
#[test]
fn kidnap_takes_a_marker_from_syndicate_where_terror_can_be_paid() {
    let boss = (Syndicate, Guerrilla, Active);
    let prepared = |resources: u8| {
        let mut start = board(
            &[14, 5],
            &[(
                "las-villas",
                1,
                &[
                    (M26, Guerrilla, Underground, 1),
                    (Syndicate, Guerrilla, Active, 1),
                    (Syndicate, Casino, Open, 1),
                ],
            )],
        );
        start.resources[M26.index()] = resources;
        playing(holding(start, "las-villas", &[(boss, 1)]))
    };
    let mut played = prepared(1);
    let taking = "kidnap:ransom:syndicate:active:1:to:26july:underground";
    played.play(&["terror", "kidnap:las-villas:syndicate", taking]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(M26, Guerrilla, Underground, 1)]
    );
    assert_eq!(count(&played, "las-villas", (Syndicate, Casino, Open)), 0);
    assert_cash_clean(played.now());
    // The Guerrilla keeps its Cash as Terror Activates it (R 4.5.2).
    played.play(&["terror:las-villas"]);
    assert_eq!(
        held_in(&played, "las-villas"),
        [(M26, Guerrilla, Active, 1)]
    );

    let mut poor = prepared(0);
    poor.play(&["terror"]);
    let refused = offered(&poor, "kidnap:las-villas:syndicate");
    assert!(!refused.supported, "{refused:?}");
    assert_eq!(refused.remedies, ["Request a Resource transfer"]);
}

/// A match saved while an owner is asked about its Cash reopens at that question. One that the
/// build before #805 wrote is refused, and both of its files stay as they were.
#[test]
fn a_save_reopens_at_the_question_and_one_of_format_66_is_refused_intact() {
    let mut start = holding(
        board(
            &[14, 5],
            &[(
                "camaguey-city",
                1,
                &[
                    (Government, Police, Ordinary, 2),
                    (M26, Guerrilla, Underground, 3),
                ],
            )],
        ),
        "camaguey-city",
        &[((Government, Police, Ordinary), 1)],
    );
    start.random = ROLLS_2;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("question.json");
    let mut session = Session::create_from(&path, start).unwrap();
    for action in [
        "attack",
        "attack:camaguey-city",
        "attack:roll",
        "attack:remove:government:police:holder:1",
    ] {
        act(&mut session, action);
    }
    let asked = session.observe();
    let question = asked.cash_question.as_ref().unwrap();
    assert_eq!(
        (question.action, asked.owner),
        (CashQuestionAction::Attack, Government)
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), asked);
    act(&mut session, "attack:cash:remove");
    let taken = session.observe();
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), taken);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut saved = record(&path);
    saved["identity"]["format"] = serde_json::json!("66");
    std::fs::write(&path, reseal(&saved)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 66; this build reads format 70"),
        "{error}"
    );
    assert_eq!(files(), before);
}
