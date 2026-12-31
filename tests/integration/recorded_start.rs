//! A save records where its game starts, deck included, and opens by replaying its
//! decisions from there (ADR 0003, amendment of 2026-12-26; #787). Each start here is
//! described on its own terms, and what it breaks is read from the rules: the Available
//! Forces chart (p. 20, R 1.4.1), stacking (R 1.4.2) and Cash (R 4.5.2).
use super::{card_17_seats::Seats, persistence::reseal, random_play::Match, session::act};
use crate::routes::CARDS_17_TO_22;
use cuba_libre_unfolded::{
    CashHolder, Choice, Faction, Group, HeldCash, Kind, Refusal, SequenceBox, Space, Start, State,
    UsAlliance, save::Session, title,
};
use serde_json::{Value, json};
use std::fs;
use unfolded_record_replacement::previous_path;

fn group(faction: Faction, kind: Kind, state: State, count: u8) -> Group {
    Group {
        faction,
        kind,
        state,
        count,
    }
}

/// A start that no played game of this build reaches: 26July is strong in the east and holds
/// Cash in Santiago, Directorio has a Base in the Escambray and is Ineligible, and the cards
/// have come in an order of their own.
fn rare() -> Start {
    use Faction::*;
    let mut start = Start::prepared(5);
    start.played = vec![44, 2, 50, 31];
    start.draw_deck = vec![18, 19, 20, 21, 22, 23, 9, 52, 27, 1];
    start.eligible = [true, true, false, true];
    start.resources = [11, 9, 0, 22];
    start.alliance = UsAlliance::Reluctant;
    for space in &mut start.spaces {
        match space.id.as_str() {
            "santiago" => {
                space.support = -1;
                space.pieces = vec![
                    group(Government, Kind::Police, State::Ordinary, 1),
                    group(M26, Kind::Guerrilla, State::Underground, 5),
                ];
                space.cash = vec![CashHolder {
                    faction: M26,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    cash: 2,
                }];
            }
            "las-villas" => {
                space.terror = 1;
                space.pieces = vec![
                    group(Directorio, Kind::Base, State::Ordinary, 1),
                    group(Directorio, Kind::Guerrilla, State::Active, 3),
                ];
            }
            _ => {}
        }
    }
    start
}

#[test]
fn a_game_plays_on_from_its_recorded_start_and_reopens_where_it_stood() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rare.json");
    let mut session = Session::create_from(&path, rare()).unwrap();
    let opened = session.observe();
    assert_eq!(opened.revision, 0);
    assert_eq!(opened.resources, [11, 9, 0, 22]);
    assert_eq!(opened.alliance, UsAlliance::Reluctant);
    assert_eq!(opened.eligible, [true, true, false, true]);
    assert_eq!(opened.owner, Faction::M26);
    assert_eq!(opened.played_cards, [44, 2, 50, 31]);
    assert_eq!((opened.current_card, opened.preview_card), (17, Some(18)));
    assert_eq!(opened.draw_count, 10);
    let available = |faction, kind| {
        opened
            .available
            .iter()
            .find(|g| (g.faction, g.kind) == (faction, kind))
            .unwrap()
            .count
    };
    // The chart gives 15 Guerrillas and 4 Bases to each, less those described on the map:
    // 26July's 5 in Santiago and 1 in Oriente, and Directorio's 2 in Havana, 1 in Camagüey
    // Province and 3 beside its Base in Las Villas.
    assert_eq!(available(Faction::M26, Kind::Guerrilla), 9);
    assert_eq!(available(Faction::Directorio, Kind::Guerrilla), 9);
    assert_eq!(available(Faction::Directorio, Kind::Base), 3);

    // Seed 5's die is a 3 (`kidnap.rs`), so 26July takes 3 from Government's 11.
    for action in ["terror", "kidnap", "kidnap:roll"] {
        act(&mut session, action);
    }
    let played = session.observe();
    assert_eq!(played.kidnap.as_ref().unwrap().die, 3);
    assert_eq!(played.resources, [8, 12, 0, 22]);
    let position = session.game().clone();
    drop(session);

    let mut resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), played);
    assert_eq!(resumed.game(), &position, "the same deck and random state");
    assert_eq!(
        HeldCash::on(&resumed.observe().spaces),
        [HeldCash {
            space: "santiago".into(),
            owner: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Underground,
            holder: 1,
            cash: 2,
        }]
    );
    act(&mut resumed, "terror:santiago:opposition");
}

/// The same start through the faction seats: 26July's seat is woken at the described position,
/// chooses, and finds that choice standing when the table opens again. The view shows the
/// played pile and the preview, and neither the rest of the deck nor the random state.
#[test]
fn a_faction_seat_plays_on_from_a_recorded_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rare.json");
    let woken = |session: Session| {
        let mut seats = Seats::at(session);
        let asked = seats.wait(Faction::M26);
        let answer = seats.woke(asked, Faction::M26);
        (seats, answer["view"].clone())
    };

    let (mut seats, view) = woken(Session::create_from(&path, rare()).unwrap());
    let numbers = |cards: &Value| -> Vec<u64> {
        let cards = cards.as_array().unwrap().iter();
        cards.map(|card| card["number"].as_u64().unwrap()).collect()
    };
    // Newest first, the current card on top.
    assert_eq!(numbers(&view["state"]["played"]), [17, 31, 50, 2, 44]);
    let shown = view.to_string();
    assert!(!shown.contains("draw_deck") && !shown.contains("random"));
    // Cards 9, 27 and 1 lie face down.
    for hidden in [9, 27, 1] {
        assert!(!shown.contains(title(hidden)), "{hidden}: {shown}");
    }
    seats.choose(Faction::M26, "terror");
    seats.choose(Faction::M26, "terror:santiago:opposition");
    let stood = seats.room.0.observe();
    assert_eq!(stood.resources, [11, 8, 0, 22]);
    drop(seats);

    let (mut seats, _) = woken(Session::open(&path, None).unwrap());
    assert_eq!(seats.room.0.observe(), stood);
    seats.choose(Faction::M26, "terror:finish");
}

/// The save at `path` with its recorded start changed by `edit`, sealed again so that only
/// the start can be refused.
fn restarted(path: &std::path::Path, edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut record: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    edit(&mut record["payload"]["start"]);
    reseal(&record)
}

/// The map's rows, in the map's order.
const HAVANA: usize = 0;
const SANTIAGO: usize = 2;
const LAS_VILLAS: usize = 6;
const SUGAR: usize = 11;

fn pieces(faction: &str, kind: &str, state: &str, count: u8) -> Value {
    json!({"faction": faction, "kind": kind, "state": state, "count": count})
}

fn holder(faction: &str, kind: &str, state: &str, cash: u8) -> Value {
    json!({"faction": faction, "kind": kind, "state": state, "cash": cash})
}

/// What a start that this build cannot play to its end is refused with.
const UNPLAYED: &str =
    "This build does not play Propaganda cards yet, and this start still has one to play.";

/// Each start breaks a rule on the pieces, stacking, Cash, the tracks, the markers or the
/// cards, or is one this build cannot play. The refusal comes before replay, says what is wrong and where, and leaves the save and its `.previous` alone.
#[test]
fn a_start_that_breaks_a_rule_is_refused_with_its_reason_and_the_files_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rare.json");
    let mut session = Session::create_from(&path, rare()).unwrap();
    act(&mut session, "terror");
    drop(session);
    let valid = fs::read(&path).unwrap();
    let previous = fs::read(previous_path(&path)).unwrap();

    type Edit = fn(&mut Value);
    let cases: [(&str, Edit); 31] = [
        // R 1.4.1 and the chart: 15 Troops. Havana's 6, Camagüey City's 1 and 11 here.
        (
            "18 Government Troops are on the map, and the game has 15 (R 1.4.1).",
            |start| {
                start["spaces"][LAS_VILLAS]["pieces"] =
                    json!([pieces("Government", "Troops", "Ordinary", 11)]);
            },
        ),
        // The same piece counts once whichever way up it is: 10 and 6 Guerrillas.
        (
            "19 Directorio Guerrillas are on the map, and the game has 15 (R 1.4.1).",
            |start| {
                start["spaces"][LAS_VILLAS]["pieces"] = json!([
                    pieces("Directorio", "Guerrilla", "Active", 10),
                    pieces("Directorio", "Guerrilla", "Underground", 6),
                ]);
            },
        ),
        // The Syndicate's Bases are its Casinos.
        (
            "1 Syndicate Base is on the map, and the game has none (R 1.4.1).",
            |start| {
                start["spaces"][SANTIAGO]["pieces"][0] = pieces("Syndicate", "Base", "Ordinary", 1);
            },
        ),
        // R 1.4.2 counts the Bases of the three factions together.
        (
            "Las Villas holds 3 Bases, and a City or Province holds at most 2 of each (R 1.4.2).",
            |start| {
                start["spaces"][LAS_VILLAS]["pieces"] = json!([
                    pieces("Government", "Base", "Ordinary", 1),
                    pieces("M26", "Base", "Ordinary", 1),
                    pieces("Directorio", "Base", "Ordinary", 1),
                ]);
            },
        ),
        // And Casinos whether open or closed.
        (
            "Las Villas holds 3 Casinos, and a City or Province holds at most 2 of each (R 1.4.2).",
            |start| {
                start["spaces"][LAS_VILLAS]["pieces"] = json!([
                    pieces("Syndicate", "Casino", "Open", 2),
                    pieces("Syndicate", "Casino", "Closed", 1),
                ]);
            },
        ),
        // The Sinatra Event is the one exception, for a third Casino in Havana.
        (
            "Havana holds 3 Casinos, which only the Sinatra Event allows (R 1.4.2), and this build does not play from there yet.",
            |start| {
                start["spaces"][HAVANA]["pieces"] =
                    json!([pieces("Syndicate", "Casino", "Open", 3)]);
            },
        ),
        (
            "Las Villas–Camagüey EC holds a Base or Casino, and an economic center holds none (R 1.4.2).",
            |start| {
                start["spaces"][SUGAR]["pieces"] = json!([pieces("M26", "Base", "Ordinary", 1)]);
            },
        ),
        (
            "Las Villas–Camagüey EC holds a Base or Casino, and an economic center holds none (R 1.4.2).",
            |start| {
                start["spaces"][SUGAR]["pieces"] =
                    json!([pieces("Syndicate", "Casino", "Open", 1)]);
            },
        ),
        // R 4.5.2: 4 markers in all, here 2 in Santiago and 3 in Havana.
        (
            "5 Cash markers are on the map, and the game has 4 (R 4.5.2).",
            |start| {
                start["spaces"][HAVANA]["cash"] =
                    json!([holder("Government", "Troops", "Ordinary", 3)]);
            },
        ),
        // Cash lies beneath a Guerrilla or cube that is there.
        (
            "Las Villas has Cash with 1 Underground Syndicate Guerrilla, and none is there (R 4.5.2).",
            |start| {
                start["spaces"][LAS_VILLAS]["cash"] =
                    json!([holder("Syndicate", "Guerrilla", "Underground", 1)]);
            },
        ),
        (
            "Santiago de Cuba has Cash with 2 Government Police cubes, and 1 is there (R 4.5.2).",
            |start| {
                start["spaces"][SANTIAGO]["cash"] = json!([
                    holder("Government", "Police", "Ordinary", 1),
                    holder("Government", "Police", "Ordinary", 1),
                ]);
            },
        ),
        (
            "Las Villas has Cash with 1 Directorio Base, and only a Guerrilla or cube holds Cash (R 4.5.2).",
            |start| {
                start["spaces"][LAS_VILLAS]["cash"] =
                    json!([holder("Directorio", "Base", "Ordinary", 1)]);
            },
        ),
        (
            "Santiago de Cuba lists a holder with no Cash (R 4.5.2).",
            |start| {
                start["spaces"][SANTIAGO]["cash"][0]["cash"] = 0.into();
            },
        ),
        // R 1.8: a faction has 0 to 49 Resources.
        (
            "Syndicate has 50 Resources, and a faction has at most 49 (R 1.8).",
            |start| start["resources"][3] = 50.into(),
        ),
        // R 1.6.1: five levels, from Active Opposition to Active Support, and none in an
        // economic center.
        (
            "Las Villas records Support at -3, and the levels run from -2, Active Opposition, to 2, Active Support (R 1.6.1).",
            |start| start["spaces"][LAS_VILLAS]["support"] = (-3).into(),
        ),
        (
            "Las Villas–Camagüey EC records Support at 1, and an economic center has none (R 1.6.1).",
            |start| start["spaces"][SUGAR]["support"] = 1.into(),
        ),
        // R 3.3.4: Terror lies in a City or Province, Sabotage in an economic center, and the
        // two share 20 markers. Las Villas has 1 Terror already.
        (
            "Las Villas–Camagüey EC has a Terror marker, and Terror lies only in a City or Province (R 3.3.4).",
            |start| start["spaces"][SUGAR]["terror"] = 1.into(),
        ),
        (
            "Las Villas has a Sabotage marker, and Sabotage lies only in an economic center (R 3.3.4).",
            |start| start["spaces"][LAS_VILLAS]["sabotage"] = true.into(),
        ),
        (
            "21 Terror and Sabotage markers are on the map, and the game has 20 (R 3.3.4).",
            |start| {
                start["spaces"][HAVANA]["terror"] = 19.into();
                start["spaces"][SUGAR]["sabotage"] = true.into();
            },
        ),
        // A group is one kind of piece, one way up, in one space.
        ("Las Villas lists a group of no 26July Bases.", |start| {
            start["spaces"][LAS_VILLAS]["pieces"] = json!([pieces("M26", "Base", "Ordinary", 0)]);
        }),
        (
            "Las Villas lists its Active Directorio Guerrillas twice.",
            |start| {
                start["spaces"][LAS_VILLAS]["pieces"] = json!([
                    pieces("Directorio", "Guerrilla", "Active", 1),
                    pieces("Directorio", "Guerrilla", "Active", 1),
                ]);
            },
        ),
        // R 1.4.3 and 1.4.4: Guerrillas are Underground or Active, Casinos open or closed.
        (
            "Las Villas records Directorio Guerrillas as Open, which they cannot be (R 1.4.3, 1.4.4).",
            |start| start["spaces"][LAS_VILLAS]["pieces"][1]["state"] = "Open".into(),
        ),
        // The game has 52 cards, one of each.
        (
            "Card 2 is listed twice, and the game has one of each card.",
            |start| start["draw_deck"][9] = 2.into(),
        ),
        ("Card 53 is not one of the game's 52 cards.", |start| {
            start["played"][0] = 53.into()
        }),
        (
            "No faction is Eligible, so nobody can act on the card (R 2.3.2).",
            |start| start["eligible"] = json!([false, false, false, false]),
        ),
        // The map is printed. Las Villas has Population 2.
        (
            "Space 7 of the recorded map is not Las Villas as the map prints it.",
            |start| start["spaces"][LAS_VILLAS]["population"] = 1.into(),
        ),
        (
            "The recorded map has 12 spaces, and the map has 13.",
            |start| {
                start["spaces"].as_array_mut().unwrap().pop();
            },
        ),
        // What this build cannot play yet, said as such.
        // Nothing here tells which of the cards that lie face down it is.
        (UNPLAYED, |start| start["draw_deck"][5] = 24.into()),
        (UNPLAYED, |start| start["draw_deck"] = json!([3, 52])),
        (UNPLAYED, |start| {
            start["current_card"] = 52.into();
            start["draw_deck"] = json!([3]);
        }),
        // Every fault is named at once, so that one correction can mend them all.
        (
            "Havana holds 4 Casinos, and a City or Province holds at most 2 of each (R 1.4.2). \
             5 Cash markers are on the map, and the game has 4 (R 4.5.2).",
            |start| {
                start["spaces"][HAVANA]["pieces"] = json!([
                    pieces("Government", "Troops", "Ordinary", 1),
                    pieces("Syndicate", "Casino", "Open", 4),
                ]);
                start["spaces"][HAVANA]["cash"] =
                    json!([holder("Government", "Troops", "Ordinary", 3)]);
            },
        ),
    ];
    for (reason, edit) in cases {
        fs::write(&path, &valid).unwrap();
        let bytes = restarted(&path, edit);
        fs::write(&path, &bytes).unwrap();
        let refusal = format!("{:#}", Session::open(&path, None).err().expect(reason));
        assert_eq!(
            refusal,
            format!(
                "This save's starting position cannot be played. {reason} Every file was left \
                 unchanged. Write a new save from a corrected start, or start a match under an \
                 unused save name."
            )
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(fs::read(previous_path(&path)).unwrap(), previous);
    }
}

/// A forbidden start makes no save: nothing is written at its path.
#[test]
fn no_save_is_written_for_a_start_that_breaks_a_rule() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("never.json");
    let mut start = rare();
    start.spaces[SANTIAGO].cash[0].cash = 5;
    let refusal = Session::create_from(&path, start).err().unwrap();
    assert_eq!(
        refusal.to_string(),
        "5 Cash markers are on the map, and the game has 4 (R 4.5.2)."
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// The game at `start`, taken through `actions`.
fn played(start: &Start, actions: &[&str]) -> Match {
    let mut played = Match::at(start.game().unwrap());
    played.play(actions);
    played
}

/// A card can open with a single Eligible faction. Nobody follows it as 2nd Eligible, so its
/// Operation closes the card's Event to everyone and ends the card (R 2.3.2–2.3.4, 2.3.7).
#[test]
fn a_faction_alone_eligible_plays_the_card_out() {
    let mut start = Start::prepared(5);
    start.eligible = [false, true, false, false];
    start.resources[1] = 1;
    let mut alone = played(&start, &["terror"]);
    assert_eq!(
        alone.now().cards.current.words.status,
        "Event not open this card: no Eligible faction follows 26July"
    );
    alone.play(&["terror:oriente:opposition", "terror:finish"]);
    // 26July acted and is Ineligible on the next card; the three that sat out are Eligible.
    assert_eq!(alone.now().eligible, [true, false, true, true]);
}

/// With every piece of a kind on the map none is Available (R 1.4.1). Infiltrate leaves that
/// count at 0, and a piece removed afterwards raises it again.
#[test]
fn a_kind_with_none_available_takes_pieces_back_after_infiltrate() {
    let mut start = Start::prepared(5);
    start.resources[1] = 1;
    start.spaces[SANTIAGO].pieces = vec![
        group(Faction::Government, Kind::Police, State::Ordinary, 1),
        group(Faction::M26, Kind::Guerrilla, State::Underground, 14),
    ];
    let available = |played: &Match| {
        let guerrillas = played.now().available.iter();
        guerrillas
            .filter(|g| (g.faction, g.kind) == (Faction::M26, Kind::Guerrilla))
            .map(|g| g.count)
            .collect::<Vec<_>>()
    };
    let mut rally = played(&start, &["rally", "infiltrate"]);
    assert_eq!(available(&rally), [0]);
    rally.play(&["infiltrate:santiago:remove"]);
    assert_eq!(available(&rally), [0]);
    rally.play(&["remove", "remove:santiago:underground:2"]);
    assert_eq!(available(&rally), [2]);
}

/// Attack needs a space with a 26July Guerrilla and an enemy piece (R 3.3.3). Where there is
/// none, the menu refuses it with that reason, and Ambush with it.
#[test]
fn an_attack_without_a_space_is_refused_with_its_ambush() {
    let mut start = Start::prepared(5);
    start.spaces[SANTIAGO].pieces.pop();
    let menu = played(&start, &[]);
    for action in ["attack", "attack:ambush"] {
        let row = offered(&menu, action);
        assert_eq!(row.refusal, Some(Refusal::NoSpace), "{row:?}");
    }
    let said = &offered(&menu, "attack").explanation;
    assert!(said.contains("No space has both"), "{said}");
}

/// Terror Activates one Underground Guerrilla (R 3.3.4). It joins the Active Guerrillas
/// already in the space, and its Cash stays with it (R 4.5.2).
#[test]
fn terror_joins_the_active_guerrillas_already_there() {
    let held = |state| CashHolder {
        faction: Faction::M26,
        kind: Kind::Guerrilla,
        state,
        cash: 1,
    };
    let mut start = Start::prepared(5);
    start.resources[1] = 1;
    start.spaces[SANTIAGO].pieces = vec![
        group(Faction::Government, Kind::Police, State::Ordinary, 1),
        group(Faction::M26, Kind::Guerrilla, State::Underground, 1),
        group(Faction::M26, Kind::Guerrilla, State::Active, 2),
    ];
    start.spaces[SANTIAGO].cash = vec![held(State::Underground)];
    let terror = played(&start, &["terror", "terror:santiago:opposition"]);
    let santiago = &terror.now().spaces[SANTIAGO];
    let guerrillas: Vec<_> = santiago
        .pieces
        .iter()
        .filter(|g| g.faction == Faction::M26)
        .cloned()
        .collect();
    assert_eq!(
        guerrillas,
        [group(Faction::M26, Kind::Guerrilla, State::Active, 3)]
    );
    assert_eq!(santiago.cash, [held(State::Active)]);
}

/// The cards turn in the deck's order, and each joins the played pile behind those that the
/// start recorded, whatever their numbers.
#[test]
fn the_cards_turn_in_the_recorded_order() {
    let mut start = Start::prepared(CARDS_17_TO_22.seed);
    start.played = vec![44, 2, 50, 31];
    start.draw_deck = vec![18, 19, 20, 21, 22, 23, 9, 52];
    let mut turning = Match::at(start.game().unwrap());
    turning.play(CARDS_17_TO_22.decisions);
    let now = turning.now();
    assert_eq!(now.played_cards, [44, 2, 50, 31, 17, 18, 19, 20, 21]);
    assert_eq!((now.current_card, now.preview_card), (22, Some(23)));
    assert_eq!(now.draw_count, 3);
}

/// What 26July is told about who follows it names the faction that does: Government where
/// Directorio is Ineligible, and nobody where 26July is Eligible alone (R 2.3.2–2.3.4).
#[test]
fn texts_name_the_faction_that_follows_26july_from_this_start() {
    let words = |eligible: [bool; 4]| {
        let mut start = rare();
        start.eligible = eligible;
        let mut terror = played(&start, &[]);
        let choice = |played: &Match, action: &str| {
            let mut choices = played.now().choices.iter();
            choices.find(|c| c.action() == action).unwrap().clone()
        };
        let notes = |choice: &Choice| {
            let notes = &choice.preview.as_ref().unwrap().notes;
            let texts: Vec<_> = notes.iter().map(|note| note.text.as_str()).collect();
            texts.join(" ")
        };
        let pass = choice(&terror, "pass").explanation;
        terror.play(&["terror", "terror:santiago:opposition"]);
        let plain_end = choice(&terror, "terror:finish").explanation;
        terror.play(&["kidnap"]);
        let roll = notes(&choice(&terror, "kidnap:roll"));
        terror.play(&["kidnap:roll"]);
        let end = choice(&terror, "terror:finish").explanation;
        [pass, plain_end, roll, end]
    };

    let [pass, plain_end, roll, end] = words([true, true, false, true]);
    assert!(pass.contains("Government becomes 1st Eligible"), "{pass}");
    let limited = "give Government Pass or Limited Operation as 2nd Eligible";
    assert!(plain_end.contains(limited), "{plain_end}");
    assert!(
        roll.contains("Government may execute card 17's Event"),
        "{roll}"
    );
    let event = "give Government Pass or Limited Operation or Event as 2nd Eligible";
    assert!(end.contains(event), "{end}");

    let [pass, plain_end, roll, end] = words([false, true, false, false]);
    assert!(pass.contains("Card 17 ends without an Event"), "{pass}");
    assert!(
        roll.contains("No Event: no Eligible faction follows 26July (R 2.3.4)."),
        "{roll}"
    );
    for text in [plain_end, end] {
        assert!(text.contains("the card then settles"), "{text}");
    }
}

/// The choice `action` as `played` offers it now.
fn offered<'a>(played: &'a Match, action: &str) -> &'a Choice {
    let mut choices = played.now().choices.iter();
    let found = choices.find(|choice| choice.action() == action);
    found.unwrap_or_else(|| panic!("{action} is not listed"))
}

/// 26July's Guerrillas in Santiago beside one Police cube, each group's Cash markers held by
/// one Guerrilla of it.
fn santiago_holding(groups: &[(State, u8, u8)]) -> Start {
    let mut start = Start::prepared(5);
    start.resources[1] = 3;
    let santiago = &mut start.spaces[SANTIAGO];
    santiago.pieces.clear();
    let police = group(Faction::Government, Kind::Police, State::Ordinary, 1);
    santiago.pieces.push(police);
    for &(state, count, cash) in groups {
        let guerrillas = group(Faction::M26, Kind::Guerrilla, state, count);
        santiago.pieces.push(guerrillas);
        if cash > 0 {
            santiago.cash.push(CashHolder {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state,
                cash,
            });
        }
    }
    start
}

/// A Terror marker says nothing about this Operation: a space that has one from an earlier card
/// can be selected and takes another (R 3.1, 3.3.4), and Kidnap still owes the Terror of the
/// space it takes place in (R 4.3.3).
#[test]
fn terror_counts_the_spaces_of_this_operation_and_not_the_markers_on_the_map() {
    let mut start = santiago_holding(&[(State::Underground, 2, 0)]);
    let oriente = start.spaces.iter().position(|s| s.id == "oriente").unwrap();
    start.spaces[SANTIAGO].terror = 1;
    start.spaces[oriente].terror = 1;
    let mut terror = played(&start, &["terror", "kidnap", "kidnap:roll"]);
    assert!(!offered(&terror, "terror:finish").supported);
    terror.play(&["terror:santiago:opposition", "terror:oriente:opposition"]);
    let markers = |at: usize| terror.now().spaces[at].terror;
    assert_eq!((markers(SANTIAGO), markers(oriente)), (2, 2));
    assert!(!offered(&terror, "terror:santiago").supported);
    terror.play(&["terror:finish"]);
}

/// Nor does a marker pay for Kidnap: without an Underground Guerrilla in Santiago its Terror
/// cannot follow (R 3.3.4, 4.3.3).
#[test]
fn a_marker_from_an_earlier_card_does_not_open_kidnap() {
    let mut start = santiago_holding(&[(State::Active, 2, 0)]);
    start.spaces[SANTIAGO].terror = 1;
    let terror = played(&start, &["terror"]);
    assert!(!offered(&terror, "kidnap").supported);
}

/// "Do not place a Terror/Sabotage marker if all are already on the map" (R 3.3.4): the
/// Guerrilla still turns and Santiago still shifts one level, and nothing says that a marker
/// was placed.
#[test]
fn terror_places_the_last_marker_and_then_none() {
    let mut start = santiago_holding(&[(State::Underground, 2, 0)]);
    let oriente = start.spaces.iter().position(|s| s.id == "oriente").unwrap();
    start.spaces[HAVANA].terror = 19;
    let mut terror = played(&start, &["terror"]);
    assert!(
        offered(&terror, "terror:oriente:opposition")
            .explanation
            .contains("place a Terror marker")
    );
    terror.play(&["terror:oriente:opposition"]);
    let without = offered(&terror, "terror:santiago:opposition")
        .explanation
        .clone();
    assert!(!without.contains("place a Terror marker"), "{without}");
    terror.play(&["terror:santiago:opposition"]);
    let now = terror.now();
    let (santiago, oriente) = (&now.spaces[SANTIAGO], &now.spaces[oriente]);
    assert_eq!((oriente.terror, santiago.terror), (1, 0));
    // Santiago opens Neutral.
    assert_eq!(santiago.support, -1);
    assert_eq!(now.marker_supply.available, 0);
    let resolved = &now.terror.as_ref().unwrap().resolved;
    let placed: Vec<_> = resolved.iter().map(|r| r.marker).collect();
    assert_eq!(placed, [true, false]);
}

/// Attack Activates all of 26July's Guerrillas there (R 3.3.3), and Ambush one of them
/// (R 4.3.2). Cash stays with its Guerrilla (R 4.5.2), and one without Cash turns first.
#[test]
fn guerrillas_that_attack_keep_their_cash() {
    let start = santiago_holding(&[(State::Underground, 3, 1)]);
    let held = |played: &Match| {
        let cash = played.now().spaces[SANTIAGO].cash.iter();
        cash.map(|held| (held.state, held.cash)).collect::<Vec<_>>()
    };
    let attack = played(&start, &["attack", "attack:santiago", "attack:roll"]);
    assert_eq!(held(&attack), [(State::Active, 1)]);
    let ambush = played(&start, &["attack", "attack:santiago", "attack:ambush"]);
    assert_eq!(held(&ambush), [(State::Underground, 1)]);
}

/// What this build cannot yet do with Cash is refused where it is offered, with that reason,
/// and leaves the faction another way on (#785, story 54). Where handing the marker to another
/// piece opens it (R 4.5.2), that is the remedy. Infiltrate (#805) and Kidnap (R 4.3.3, Cash
/// Ransom) still wait for Cash transfers, while Assault (#804) asks the owner and March (#802)
/// carries Cash with its Guerrilla.
#[test]
fn an_action_that_cash_blocks_is_refused_with_that_reason() {
    let refused = |played: &Match, action: &str| {
        let choice = offered(played, action);
        assert!(!choice.supported, "{action}");
        assert!(
            choice.explanation.contains("Cash") && choice.explanation.contains("4.5.2"),
            "{action}: {}",
            choice.explanation
        );
    };

    // Assault handles Cash holders (#804); with only 1 Police cube in Santiago, AC 6
    // auto-seizes the single marker onto Police without asking a one-outcome question.
    let mut start = santiago_holding(&[(State::Active, 1, 1)]);
    start.eligible = [true, false, false, true];
    let mut assault = played(&start, &["government:assault"]);
    assert!(offered(&assault, "assault:santiago:26july").supported);
    assault.play(&["assault:santiago:26july", "end-assault"]);
    assert_eq!(assault.now().spaces[SANTIAGO].cash.len(), 1);

    // Infiltrate is still blocked when Santiago's Police holds Cash (#805), naming the Cash
    // transfer remedy and tagging the space "Cash blocks it".
    let mut infiltrate_start = santiago_holding(&[(State::Underground, 1, 0)]);
    infiltrate_start.spaces[SANTIAGO].support = 0;
    infiltrate_start.spaces[SANTIAGO].cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    });
    let infiltrate_blocked = played(&infiltrate_start, &["march"]);
    let remedies = |played: &Match, action: &str| offered(played, action).remedies.clone();
    assert!(!offered(&infiltrate_blocked, "infiltrate").supported);
    assert!(
        offered(&infiltrate_blocked, "infiltrate")
            .explanation
            .contains("Cash")
    );
    assert_eq!(
        remedies(&infiltrate_blocked, "infiltrate"),
        ["Government transfers its Cash there"]
    );
    // Keep a bare Police in Sierra Maestra so Infiltrate opens and tags Santiago "Cash blocks it".
    infiltrate_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "sierra-maestra")
        .unwrap()
        .pieces
        .push(group(Faction::Government, Kind::Police, State::Ordinary, 1));
    let mut infiltrate = played(&infiltrate_start, &["march", "infiltrate"]);
    let tag = |played: &Match| {
        let reasons = &played.now().space_reasons;
        let santiago = reasons.iter().find(|r| r.space == "santiago");
        santiago.unwrap().reason.clone()
    };
    assert_eq!(tag(&infiltrate), "Cash blocks it");
    let handed_over = "cash-transfer:santiago:government:police:1:to:26july:underground";
    infiltrate.play(&[handed_over, "infiltrate:santiago:remove"]);
    assert_eq!(infiltrate.now().spaces[SANTIAGO].cash.len(), 1);

    let start = santiago_holding(&[(State::Underground, 1, 1)]);
    let to_the_sierra = [
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:1:0",
    ];
    let mut march = played(&start, &to_the_sierra);
    assert!(offered(&march, "march:finish").supported);
    march.play(&["march:finish"]);
    let sierra = march
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "sierra-maestra")
        .unwrap();
    assert_eq!(sierra.cash.len(), 1);
    assert_eq!(sierra.cash[0].cash, 1);

    let mut start = santiago_holding(&[(State::Underground, 2, 0)]);
    start.spaces[SANTIAGO].cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    });
    let mut kidnap = played(&start, &[]);
    let menu = offered(&kidnap, "terror:kidnap");
    assert!(menu.explanation.contains("Cash"));
    assert_eq!(
        menu.remedies,
        ["Choose Terror and transfer the target's Cash"]
    );
    kidnap.play(&["terror"]);
    refused(&kidnap, "kidnap");
    assert_eq!(
        remedies(&kidnap, "kidnap"),
        ["Government transfers its Cash there to another faction"]
    );
    let handed_over = "cash-transfer:santiago:government:police:1:to:26july:underground";
    kidnap.play(&[
        handed_over,
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
    ]);
}

/// A Guerrilla holding Cash may be removed at any time in its faction's Operation (R 1.4.1),
/// March included, and its Cash goes where the removal says (R 4.5.2).
#[test]
fn a_cash_holder_can_be_removed_during_march() {
    let start = santiago_holding(&[(State::Underground, 2, 1)]);
    let mut march = played(&start, &["march", "remove"]);
    march.play(&["remove:santiago:underground:1:holder:1:cash:26july:underground"]);
    let santiago = &march.now().spaces[SANTIAGO];
    let left = group(Faction::M26, Kind::Guerrilla, State::Underground, 1);
    assert!(santiago.pieces.contains(&left), "{:?}", santiago.pieces);
    assert_eq!(santiago.cash.len(), 1);
}

/// Aid is part of the position (R 1.8).
#[test]
fn aid_starts_where_the_start_records_it() {
    let mut start = rare();
    start.aid = 31;
    assert_eq!(played(&start, &[]).now().aid, 31);
    start.aid = 50;
    assert_eq!(
        start.game().err().unwrap(),
        "Aid is at 50, and it is at most 49 (R 1.8)."
    );
}

/// A deck need not hold every card: the short game sets 8 Events aside (R 2.1). What the deck
/// tag says of Propaganda is then counted from the deck, and how soon the next one comes is not
/// worked out from the piles of a whole deck.
#[test]
fn an_incomplete_deck_makes_no_claim_from_a_whole_one() {
    // One Propaganda card, 50, is played, and one, 52, is among the deck's ten.
    let start = played(&rare(), &[]);
    let deck = &start.now().deck;
    assert_eq!(deck.propaganda_left, 1);
    assert_eq!(deck.words.propaganda_left, "1 of 4");
    assert_eq!(deck.next_propaganda, None);
    assert_eq!(deck.words.next_propaganda, "not known");
}

/// Where the only piece there holds Cash, which this build cannot capture yet, its removal is
/// refused. A success may take nothing (local policy, #850), so 26July does not depend on the
/// Cash's owner to go on.
#[test]
fn an_attack_finishes_where_only_a_cash_holder_is_left() {
    let mut start = santiago_holding(&[(State::Underground, 5, 0)]);
    start.spaces[SANTIAGO].cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    });
    // Seed 5 rolls a 3, and 5 Guerrillas attack.
    let mut attack = played(&start, &["attack", "attack:santiago", "attack:roll"]);
    let police = offered(&attack, "attack:remove:government:police");
    assert!(!police.supported);
    assert!(
        police.explanation.contains("holds Cash"),
        "{}",
        police.explanation
    );
    assert_eq!(police.remedies, ["Government transfers its Cash there"]);
    attack.play(&["attack:remove-no-more", "attack:finish"]);
    assert_eq!(attack.now().spaces[SANTIAGO].cash.len(), 1);
    assert_eq!(attack.now().owner, Faction::Directorio);
}

/// A removal commits March, which then has to move a Guerrilla (local policy). Because a
/// Cash-holding Guerrilla can March with its Cash (#802), removing Oriente's Guerrilla is
/// allowed while Santiago's Cash holder remains, and removing that last holder is refused.
#[test]
fn a_removal_never_leaves_march_without_a_move() {
    let mut start = santiago_holding(&[(State::Underground, 1, 1)]);
    start.spaces[SANTIAGO].pieces.remove(0);
    let mut march = played(&start, &["march", "remove"]);
    // Removing Oriente's Guerrilla still leaves Santiago's Cash-holding Guerrilla to March.
    march.play(&["remove:oriente:underground:1"]);
    let last = offered(
        &march,
        "remove:santiago:underground:1:holder:1:cash:available",
    );
    assert!(!last.supported);
    march.play(&[
        "done-removal",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    let sierra = march
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "sierra-maestra")
        .unwrap();
    assert_eq!(sierra.cash.len(), 1);
}

/// Terror needs an Underground Guerrilla (R 3.3.4), so without one 26July is refused it at the
/// menu, and cannot remove its way into a Terror that has no space.
#[test]
fn a_terror_without_an_underground_guerrilla_is_not_offered() {
    let mut start = santiago_holding(&[(State::Active, 2, 0)]);
    let oriente = start.spaces.iter().position(|s| s.id == "oriente").unwrap();
    start.spaces[oriente].pieces.clear();
    let mut menu = played(&start, &[]);
    let terror = offered(&menu, "terror");
    assert!(!terror.supported);
    assert!(
        terror
            .explanation
            .contains("No space has an Underground 26July Guerrilla."),
        "{}",
        terror.explanation
    );
    menu.play(&["pass"]);
}

/// Assassinate asks the owner of a removed piece's Cash where it goes (R 4.4.3, 4.5.2). The
/// owner answers there, and not by a transfer beside the question that would leave it without
/// its Cash.
#[test]
fn assassinate_s_question_is_the_only_way_to_move_the_cash_it_asks_about() {
    let mut start = Start::prepared(5);
    start.eligible = [false, false, true, true];
    start.resources[2] = 3;
    let las_villas = &mut start.spaces[LAS_VILLAS];
    las_villas.pieces = vec![
        group(Faction::Directorio, Kind::Guerrilla, State::Underground, 3),
        group(Faction::Syndicate, Kind::Guerrilla, State::Active, 1),
    ];
    las_villas.cash = vec![CashHolder {
        faction: Faction::Syndicate,
        kind: Kind::Guerrilla,
        state: State::Active,
        cash: 1,
    }];
    let beside = "cash-transfer:las-villas:syndicate:active:1:to:directorio:underground";
    let mut terror = played(
        &start,
        &[
            "directorio:terror",
            "directorio:assassinate",
            "directorio:assassinate:space:las-villas",
        ],
    );
    assert!(offered(&terror, beside).supported);
    terror.play(&["directorio:assassinate:target:syndicate:active:1"]);
    assert_eq!(terror.now().owner, Faction::Syndicate);
    let choices = &terror.now().choices;
    assert!(choices.iter().all(|choice| choice.action() != beside));
    assert!(choices.iter().any(|choice| choice.supported));
}

/// Infiltrate takes Police before Troops (R 4.3.1). Where that cube holds Cash, which this build
/// does not commandeer yet, the space says so, and with no other cube in reach the offer does.
#[test]
fn infiltrate_says_when_cash_is_what_blocks_it() {
    let mut start = santiago_holding(&[(State::Underground, 2, 0)]);
    start.spaces[SANTIAGO].cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 1,
    });
    // Sierra Maestra, beside Santiago, has another cube to take.
    let sierra = start.spaces.iter().position(|s| s.id == "sierra-maestra");
    let troops = group(Faction::Government, Kind::Troops, State::Ordinary, 1);
    start.spaces[sierra.unwrap()].pieces.push(troops);
    let march = played(&start, &["march", "infiltrate"]);
    let reasons = &march.now().space_reasons;
    let santiago = reasons.iter().find(|r| r.space == "santiago").unwrap();
    assert!(santiago.reason.contains("Cash"), "{}", santiago.reason);
    assert!(offered(&march, "infiltrate:sierra-maestra:remove").supported);

    for space in &mut start.spaces {
        if space.id != "santiago" {
            space.pieces.retain(|p| p.faction != Faction::Government);
            space.pieces.retain(|p| p.faction != Faction::M26);
        }
    }
    let march = played(&start, &["march"]);
    let infiltrate = offered(&march, "infiltrate");
    assert!(!infiltrate.supported);
    // In the hands of a Guerrilla there, the Cash leaves the Police to be taken.
    assert_eq!(infiltrate.refusal, Some(Refusal::EarlierStep));
    assert_eq!(infiltrate.remedies, ["Government transfers its Cash there"]);
    assert!(
        infiltrate.explanation.contains("holds Cash"),
        "{}",
        infiltrate.explanation
    );
}

/// A March into an economic center costs nothing (R 3.3.2), even when the Guerrilla carries
/// Cash (#802). Without Resources, 26July can still Infiltrate in Matanzas and then March its
/// Cash-holding Guerrilla from La Habana into the adjacent economic center for 0.
#[test]
fn infiltrate_is_supported_when_the_free_march_carries_cash() {
    let mut start = Start::prepared(5);
    start.resources = [0, 0, 5, 10];
    for space in &mut start.spaces {
        space.pieces = match space.id.as_str() {
            "la-habana" => vec![group(Faction::M26, Kind::Guerrilla, State::Underground, 1)],
            "matanzas" => vec![group(Faction::Government, Kind::Troops, State::Ordinary, 1)],
            _ => vec![],
        };
    }
    let habana = start.spaces.iter_mut().find(|s| s.id == "la-habana");
    habana.unwrap().cash.push(CashHolder {
        faction: Faction::M26,
        kind: Kind::Guerrilla,
        state: State::Underground,
        cash: 1,
    });
    let mut held = played(&start, &["march"]);
    assert!(offered(&held, "infiltrate").supported);
    held.play(&[
        "infiltrate",
        "infiltrate:matanzas:remove",
        "march:origin:la-habana",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    let ec = held
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "ec-pinar-la-habana")
        .unwrap();
    assert_eq!(ec.cash.len(), 1);
}

/// The same where the cube holds the Cash. 26July's one Guerrilla is in Santiago, from where a
/// March costs 1, and it has nothing. In place of Sierra Maestra's Troop, Infiltrate would put one
/// that Marches into the economic center beside it for nothing (R 3.3.2, 4.3.1).
#[test]
fn infiltrate_says_when_the_free_march_needs_a_troop_that_holds_cash() {
    let mut start = Start::prepared(5);
    start.resources = [0; 4];
    let troop = CashHolder {
        faction: Faction::Government,
        kind: Kind::Troops,
        state: State::Ordinary,
        cash: 1,
    };
    for space in &mut start.spaces {
        space.support = 0;
        space.pieces = match space.id.as_str() {
            "santiago" => vec![
                group(Faction::Government, Kind::Police, State::Ordinary, 1),
                group(Faction::M26, Kind::Guerrilla, State::Underground, 1),
            ],
            "sierra-maestra" => vec![group(troop.faction, troop.kind, troop.state, 1)],
            _ => vec![],
        };
    }
    assert!(offered(&played(&start, &["march"]), "infiltrate").supported);

    let sierra = start.spaces.iter_mut().find(|s| s.id == "sierra-maestra");
    sierra.unwrap().cash.push(troop);
    let held = played(&start, &["march"]);
    let infiltrate = offered(&held, "infiltrate");
    assert!(!infiltrate.supported && infiltrate.explanation.contains("holds Cash"));
    assert_eq!(infiltrate.refusal, Some(Refusal::CashBlocked));
    assert!(infiltrate.remedies.is_empty(), "nobody there could take it");

    // With a Guerrilla there to take the Cash, and Resources that Syndicate could give for
    // another March, both ways out are named.
    let sierra = start.spaces.iter_mut().find(|s| s.id == "sierra-maestra");
    let taker = group(Faction::Directorio, Kind::Guerrilla, State::Underground, 1);
    sierra.unwrap().pieces.push(taker);
    start.resources = [0, 0, 0, 5];
    let march = played(&start, &["march"]);
    let infiltrate = offered(&march, "infiltrate");
    assert_eq!(infiltrate.refusal, Some(Refusal::NeedsTransfer));
    let [resources, cash] = &infiltrate.remedies[..] else {
        panic!("{:?}", infiltrate.remedies);
    };
    assert!(resources.contains("transfer") && cash == "Government transfers its Cash there");
}

/// The same for one space of the open Infiltrate: La Habana's Cash-holding Guerrilla can
/// March into the economic center it shares with Pinar del Río for 0 (#802), so Matanzas's
/// Infiltrate remove is supported even at 0 Resources.
#[test]
fn a_space_of_infiltrate_is_supported_when_the_free_march_carries_cash() {
    let mut start = Start::prepared(5);
    start.resources = [0; 4];
    let guerrilla = CashHolder {
        faction: Faction::M26,
        kind: Kind::Guerrilla,
        state: State::Underground,
        cash: 1,
    };
    for space in &mut start.spaces {
        space.support = 0;
        space.pieces = match space.id.as_str() {
            "la-habana" | "santiago" => {
                vec![group(guerrilla.faction, guerrilla.kind, guerrilla.state, 1)]
            }
            "pinar-del-rio" | "matanzas" => {
                vec![group(Faction::Government, Kind::Troops, State::Ordinary, 1)]
            }
            _ => vec![],
        };
    }
    let habana = start.spaces.iter_mut().find(|s| s.id == "la-habana");
    habana.unwrap().cash.push(guerrilla);
    let held = played(&start, &["march", "infiltrate"]);
    assert!(offered(&held, "infiltrate:pinar-del-rio:replace").supported);
    assert!(offered(&held, "infiltrate:matanzas:remove").supported);
}

/// Transport moves Cash-holding Troops (#803) and Air Strike removes a Cash-holding Active
/// Guerrilla after asking its owner where the Cash goes (R 4.2.1, 4.2.2, 4.5.2; #804).
#[test]
fn transport_and_air_strike_both_work_with_cash_holders() {
    let assault = ["pass", "directorio:pass", "government:assault"];
    let mut start = Start::prepared(5);
    for space in &mut start.spaces {
        match space.id.as_str() {
            "havana" => {}
            "matanzas" => {
                space.pieces = vec![
                    group(Faction::Directorio, Kind::Guerrilla, State::Active, 1),
                    group(Faction::M26, Kind::Guerrilla, State::Underground, 1),
                ];
            }
            _ => space.pieces.clear(),
        }
    }
    let free = played(&start, &assault);
    assert!(offered(&free, "transport").supported && offered(&free, "air-strike").supported);

    for (id, faction, kind, state) in [
        ("havana", Faction::Government, Kind::Troops, State::Ordinary),
        (
            "matanzas",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
        ),
    ] {
        let space = start.spaces.iter_mut().find(|s| s.id == id).unwrap();
        space.cash.push(CashHolder {
            faction,
            kind,
            state,
            cash: 1,
        });
    }
    let mut held = played(&start, &assault);
    // Transport stays supported even when Havana's Troops hold Cash (#803).
    assert!(offered(&held, "transport").supported);
    // Air Strike no longer refuses a holder (#804); striking asks Directorio before removal.
    assert!(offered(&held, "air-strike").supported);
    held.play(&[
        "air-strike",
        "air-strike:strike:matanzas:directorio:guerrilla",
    ]);
    assert_eq!(held.now().owner, Faction::Directorio);
    held.play(&["air-strike:cash:remove"]);
    assert_eq!(held.now().owner, Faction::Government);
    assert_eq!(held.now().cash_available, 3);
}

/// Where 26July's only Guerrilla holds Cash, Infiltrate remove is still supported because
/// that Cash-holding Guerrilla can March with its Cash (#802).
#[test]
fn infiltrate_remove_is_supported_when_the_only_guerrilla_holds_cash() {
    let mut start = santiago_holding(&[(State::Underground, 1, 1)]);
    start.spaces[SANTIAGO].pieces.remove(0);
    for space in &mut start.spaces {
        if space.id != "santiago" {
            space.pieces.retain(|p| p.faction != Faction::M26);
        }
    }
    let sierra = start.spaces.iter().position(|s| s.id == "sierra-maestra");
    let police = group(Faction::Government, Kind::Police, State::Ordinary, 1);
    start.spaces[sierra.unwrap()].pieces.push(police);
    let mut march = played(&start, &["march", "infiltrate"]);
    assert!(offered(&march, "infiltrate:sierra-maestra:remove").supported);
    march.play(&[
        "infiltrate:sierra-maestra:remove",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    let sierra = march
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "sierra-maestra")
        .unwrap();
    assert_eq!(sierra.cash.len(), 1);
}

/// Directorio's Subvert is supported when its only Guerrilla holds Cash because that Guerrilla
/// can March with its Cash (#802).
#[test]
fn subvert_is_supported_when_directorio_s_only_guerrilla_holds_cash() {
    let mut start = Start::prepared(5);
    for space in &mut start.spaces {
        space.pieces.retain(|p| p.faction != Faction::Directorio);
    }
    let mut spaces = start.spaces.iter_mut();
    let camaguey = spaces.find(|s| s.id == "camaguey-province").unwrap();
    let alone = group(Faction::Directorio, Kind::Guerrilla, State::Underground, 1);
    camaguey.pieces = vec![alone];
    camaguey.cash = vec![CashHolder {
        faction: Faction::Directorio,
        kind: Kind::Guerrilla,
        state: State::Underground,
        cash: 1,
    }];
    let mut march = played(&start, &["pass", "directorio:march"]);
    assert!(offered(&march, "subvert").supported);
    march.play(&[
        "subvert",
        "subvert:camaguey-province",
        "march:origin:camaguey-province",
        "march:destination:ec-las-villas-camaguey",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    let ec = march
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "ec-las-villas-camaguey")
        .unwrap();
    assert_eq!(ec.cash.len(), 1);
}

/// Muscle takes Troops from another space to an economic center (R 4.5.3), including Troops
/// holding Cash (#803); it refuses only when no other space holds Government Troops.
#[test]
fn muscle_moves_cash_holding_troops_and_refuses_when_none_exist() {
    let troops = |space: &Space| -> u8 {
        let troops = space.pieces.iter().filter(|g| g.kind == Kind::Troops);
        troops.map(|g| g.count).sum()
    };
    let to = "muscle:to:ec-pinar-la-habana";
    let rally = [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:rally",
        "paid-rally:havana:place:1",
        "muscle",
    ];
    let mut start = Start::prepared(5);
    for space in &mut start.spaces {
        if space.id != "havana" {
            space.pieces.retain(|g| g.kind != Kind::Troops);
        }
    }
    assert!(troops(&start.spaces[HAVANA]) > 1);
    assert!(offered(&played(&start, &rally), to).supported);

    start.spaces[HAVANA].cash.push(CashHolder {
        faction: Faction::Government,
        kind: Kind::Troops,
        state: State::Ordinary,
        cash: 1,
    });
    let mut held = played(&start, &rally);
    assert!(offered(&held, to).supported);
    held.play(&[to, "muscle:take:havana:1:cash:1", "muscle:commit"]);
    let ec = held
        .now()
        .spaces
        .iter()
        .find(|s| s.id == "ec-pinar-la-habana")
        .unwrap();
    assert_eq!(
        ec.cash,
        vec![CashHolder {
            faction: Faction::Government,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1,
        }]
    );

    start.spaces[HAVANA].cash.clear();
    start.spaces[HAVANA]
        .pieces
        .retain(|g| g.kind != Kind::Troops);
    let none = played(&start, &rally);
    let refused = offered(&none, to);
    let reason = "No other space has Government Troops";
    assert!(!refused.supported && refused.explanation.starts_with(reason));
}

/// Las Villas holds one Active Guerrilla of each Insurgent faction, each with Cash.
fn three_cash_owners() -> Start {
    let mut start = Start::prepared(5);
    start.resources[2] = 3;
    let las_villas = &mut start.spaces[LAS_VILLAS];
    let owners = [Faction::M26, Faction::Directorio, Faction::Syndicate];
    las_villas.pieces = owners
        .map(|owner| group(owner, Kind::Guerrilla, State::Active, 1))
        .to_vec();
    las_villas.cash = owners
        .map(|faction| CashHolder {
            faction,
            kind: Kind::Guerrilla,
            state: State::Active,
            cash: 1,
        })
        .to_vec();
    start
}

/// #801: Finish records the Operation directly with no separate Cash question; every Cash
/// owner could already transfer at every decision before it (R 4.5.2).
#[test]
fn a_finish_records_without_asking_other_cash_owners() {
    let mut start = three_cash_owners();
    start.eligible = [false, false, true, true];
    let rally = played(
        &start,
        &[
            "directorio:rally",
            "paid-rally:las-villas:place:1",
            "paid-rally:finish",
            "paid-rally:decline-launder",
        ],
    );
    let recorded = rally.now();
    assert!(recorded.executing.is_none());
    assert!(
        recorded
            .eligibility
            .card_actions
            .iter()
            .any(|action| action.faction == Faction::Directorio)
    );
    assert!(
        recorded
            .choices
            .iter()
            .all(|choice| choice.action() != "keep-cash")
    );
}

/// The note on why Syndicate's Operation after an Event takes its box is Syndicate's alone:
/// Directorio's Rally after 26July's Event does not give it (#788).
#[test]
fn directorio_s_rally_after_the_event_does_not_give_syndicate_s_box_note() {
    let mut start = three_cash_owners();
    start.eligible = [false, true, true, false];
    let rally = played(
        &start,
        &[
            "event:shaded",
            "resolve-shaded",
            "directorio:rally",
            "subvert",
            "subvert:camaguey-province",
            "paid-rally:las-villas:place:1",
        ],
    );
    // Finish directly records Directorio's Operation (#801: no separate Cash question).
    let finish = offered(&rally, "paid-rally:finish");
    let preview = finish.preview.as_ref().unwrap();
    assert_eq!(finish.owner, Faction::Directorio);
    assert_eq!(preview.records, Some(SequenceBox::OperationAfterEvent));
    assert!(
        finish
            .rule_notes
            .iter()
            .all(|note| !note.contains("Syndicate's Rally")),
        "{:?}",
        finish.rule_notes
    );
}

/// The map's space reasons speak of the Operation in progress, not of one finished before it
/// on the card (#788). Government assaults Havana, and Syndicate then has 26July Rally free
/// from its two Bases (R 3.3.1, 5.5).
#[test]
fn a_free_rally_after_an_assault_gives_rally_s_reasons() {
    let mut start = Start::prepared(5);
    start.eligible = [true, false, false, true];
    let oriente = start.spaces.iter_mut().find(|space| space.id == "oriente");
    let pieces = &mut oriente.unwrap().pieces;
    pieces.push(group(Faction::M26, Kind::Base, State::Ordinary, 1));
    let rally = played(
        &start,
        &[
            "government:assault",
            "transport",
            "transport:origin:havana",
            "transport:move:sierra-maestra:2",
            "assault:havana:syndicate",
            "end-assault",
            "event:unshaded",
            "rally:beneficiary:26july",
        ],
    );
    let view = rally.now();
    assert_eq!(view.executing, Some(Faction::M26));
    for tag in &view.space_reasons {
        let expected = match tag.space.as_str() {
            "sierra-maestra" | "oriente" => "Free Rally · 0 Resources",
            space if space.starts_with("ec-") => "EC · no Bases (R 1.4.2)",
            _ => "No 26July Base here",
        };
        assert_eq!(tag.reason, expected, "{}", tag.space);
    }
    assert_eq!(view.space_reasons.len(), 13);
}
