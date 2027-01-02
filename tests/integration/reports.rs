//! Seam 1 of #197: the action reports (#207). Each expected report is worked by hand from
//! the March 2019 Living Rules and the tactical handoff's prepared position, with the rule
//! beside each number, and never from the app's own output.
//!
//! The prepared position: Resources Government 6, 26July 0, Directorio 5, Syndicate 15.
//! R 1.6.3 and 7.3 count Total Support 16 (Havana 6 × 2, Camagüey City 1, Pinar del Río
//! 1 × 2, La Habana 1), margin 16 − 18 = −2; Opposition + Bases 7 (Matanzas 1, Camagüey
//! Province 1, Oriente 2 × 1, Sierra Maestra 1 × 2, and 1 Base), margin 7 − 15 = −8;
//! Controlled Population + Bases 1 (Camagüey Province, where Directorio's Guerrilla is
//! alone, R 1.7), margin 1 − 9 = −8; 3 open Casinos, the Syndicate's margin being the lower
//! of 3 − 7 = −4 and 15 − 30 = −15. Available (R 1.4.1 and the chart, p. 20): Troops 15 − 12
//! = 3, Police 15 − 7 = 8, 26July Guerrillas 15 − 3 = 12, Directorio Guerrillas 15 − 3 = 12.
//! Seed 5's Kidnap die is a 3.
//!
//! The `reader` at the end reads a report's every sentence back, replays it from the
//! position before and compares the result with the position after, so it finds a number
//! or place that is not the committed result's.

use super::session::act;
use crate::{
    SEED,
    explore::{
        Picks, SHUFFLED_DECISIONS, SHUFFLED_GAMES, drained, parallel, pick_any, shuffled_start,
    },
    longest::{self, CARD_18, HANDOFF},
    random_play::{Match, play_on, walk},
    seated,
};
use cuba_libre_unfolded::{
    CashHolder, Choice, CloseTarget, EventStatus, Faction, Game, Kind, LaunderPhase, Observation,
    Space, Start, State, Terrain, Transfer, TransferChoice, UsAlliance,
    faction_seats::{Host, Player, SeatState, View},
    reports::{Action, Article, FromTo, Report, Reports},
    save::Session,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};

fn at_card_18() -> Match {
    let mut played = Match::played(5, &HANDOFF);
    played.play(&CARD_18);
    played
}

/// Everything a report says, as text.
fn text(report: &Report) -> String {
    let mut lines = vec![
        format!(
            "[{:?} {:?}, card {} {}, {}, recorded {}, {}{}]",
            report.faction,
            report.action,
            report.card,
            report.card_title,
            report.role,
            report.recorded.unwrap_or("nothing"),
            if report.continues { "continues, " } else { "" },
            if report.complete {
                "complete"
            } else {
                "partway"
            },
        ),
        format!("[{}]", report.spaces.join("; ")),
        report.headline.clone(),
    ];
    lines.extend(report.summary.clone());
    let articles = |of: &[Article]| -> Vec<String> {
        of.iter()
            .map(|article| {
                let die = article.die.map_or(String::new(), |die| format!(" [{die}]"));
                format!("{}{die}: {}", article.title, article.lines.join(" "))
            })
            .collect()
    };
    lines.extend(articles(&report.articles));
    let change = |of: FromTo| {
        if of.from == of.to {
            of.to.to_string()
        } else {
            format!("{} → {}", of.from, of.to)
        }
    };
    lines.extend(report.standings.iter().map(|row| {
        format!(
            "| {:?} | {} | {} | {} |",
            row.faction,
            change(row.resources),
            change(row.score),
            change(row.margin)
        )
    }));
    lines.extend(articles(&report.notes));
    lines.join("\n")
}

/// `report` says exactly `expected`, worked by hand, and the reader agrees.
pub(super) fn assert_report(played: &Match, report: &Report, expected: &str) {
    let expected: Vec<&str> = expected.trim().lines().map(str::trim).collect();
    assert_eq!(text(report), expected.join("\n"));
    reader::check(played, report).unwrap();
}

// --- A fixture of each kind --------------------------------------------------------

/// R 2.3.3: +1 Resource, 26July remains Eligible for the next card, and the next leftmost
/// Eligible faction, Directorio on card 17, is the new 1st Eligible.
#[test]
fn a_pass_of_26july() {
    let played = Match::played(5, &["pass"]);
    assert_report(
        &played,
        &played.last(),
        "[M26 Pass, card 17 Alberto Bayo, 1st Eligible, recorded Pass, complete]
        []
        26July Passes
        26July receives 1 Resource, 0 → 1.
        | Government | 6 | 16 | -2 |
        | M26 | 0 → 1 | 7 | -8 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Eligibility: 26July is in the Pass box. 26July is Eligible for the next card. Next: Directorio, 1st Eligible.",
    );
}

/// Government's Pass takes 3 (R 2.3.3). After the handoff Government has 6 − 3 = 3 (R 4.3.3)
/// and 26July 3 − 1 = 2 (R 3.3.4); Santiago's shift to Passive Opposition adds Population 1
/// to 26July's 7. Card 18 prints the same order, and 26July and Directorio are Ineligible
/// (R 2.3.7), so Government is 1st Eligible and Syndicate follows it.
#[test]
fn a_pass_of_government() {
    let mut played = at_card_18();
    played.play(&["government:pass"]);
    assert_report(
        &played,
        &played.last(),
        "[Government Pass, card 18 Pact of Caracas, 1st Eligible, recorded Pass, complete]
        []
        Government Passes
        Government receives 3 Resources, 3 → 6.
        | Government | 3 → 6 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Eligibility: Government is in the Pass box. Government is Eligible for the next card. Next: Syndicate, 1st Eligible.",
    );
}

/// Terror without Kidnap, paid by a Resource transfer. 26July asks for 3 and Syndicate, the
/// giver, moves 2 (R 1.5.1): 15 − 2 = 13, so its margin is 13 − 30 = −17. Each space pays 1,
/// flips 1 Underground Guerrilla and takes 1 marker of 20 (R 3.3.4). Oriente shifts −1 → −2
/// (Population 2: +2) and Santiago 0 → −1 (Population 1: +1), so 7 + 3 = 10 and the margin
/// is −5. Active Guerrillas still count for Control (R 1.7). Without a Special Activity it
/// is Operation Only (R 2.3.4), and 26July is Ineligible after the card (R 2.3.7).
#[test]
fn terror_without_kidnap() {
    let played = Match::played(
        5,
        &[
            "terror",
            "transfer",
            "ask:3:3",
            "authorize:2",
            "terror:oriente:opposition",
            "terror:santiago:opposition",
            "terror:finish",
        ],
    );
    assert_report(
        &played,
        &played.last(),
        "[M26 Terror, card 17 Alberto Bayo, 1st Eligible, recorded Operation Only, complete]
        [Oriente; Santiago de Cuba]
        26July executes Terror in Oriente and Santiago de Cuba
        Syndicate gives 26July 2 Resources: 26July asked for 3 Resources. Syndicate 15 → 13, 26July 0 → 2.
        Terror in Oriente: 26July pays 1 Resource, 2 → 1. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Passive Opposition → Active Opposition.
        Terror in Santiago de Cuba: 26July pays 1 Resource, 1 → 0. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Neutral → Passive Opposition.
        | Government | 6 | 16 | -2 |
        | M26 | 0 | 7 → 10 | -8 → -5 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 → 13 | 3 | -15 → -17 |
        Markers: Terror and Sabotage markers available: 20 → 18 of 20.
        Victory totals: 26July Total Opposition + Bases: 7 → 10.
        Eligibility: 26July is in the Operation Only box. 26July is Ineligible for the next card. Next: Directorio, 2nd Eligible.",
    );
}

/// Terror with Kidnap, a Resource transfer and a voluntary removal. The die is 3, and 3 of
/// Government's 6 move (R 4.3.3); Terror pays 3 → 2 → 1; 26July gives its last Resource
/// (R 1.5.1). The Active Guerrilla of Oriente returns, 12 + 1 = 13 Available (R 1.4.1), and
/// Oriente, which it alone controlled, is uncontrolled (R 1.7). With a Special Activity the
/// 2nd Eligible may execute the Event (R 2.3.4).
#[test]
fn terror_with_kidnap_a_transfer_and_a_removal() {
    let played = Match::played(
        5,
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:oriente:opposition",
            "terror:santiago:opposition",
            "transfer",
            "give:2:1",
            "remove",
            "remove:oriente:active:1",
            "done-removal",
            "terror:finish",
        ],
    );
    let report = played.last();
    assert_report(
        &played,
        &report,
        "[M26 Terror, card 17 Alberto Bayo, 1st Eligible, recorded Operation + Special Activity, complete]
        [Santiago de Cuba; Oriente]
        26July executes Terror in Oriente and Santiago de Cuba
        Kidnap in Santiago de Cuba: the die shows 3, and 26July takes 3 Resources from Government.
        Kidnap in Santiago de Cuba [3]: The die shows 3. 26July takes 3 Resources from Government: Government 6 → 3, 26July 0 → 3.
        Terror in Oriente: 26July pays 1 Resource, 3 → 2. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Passive Opposition → Active Opposition.
        Terror in Santiago de Cuba: 26July pays 1 Resource, 2 → 1. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Neutral → Passive Opposition.
        26July gives Directorio 1 Resource: 26July 1 → 0, Directorio 5 → 6.
        26July removes its own pieces: Oriente: 1 Active Guerrilla.
        | Government | 6 → 3 | 16 | -2 |
        | M26 | 0 | 7 → 10 | -8 → -5 |
        | Directorio | 5 → 6 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Control: Oriente: 26July → none.
        Available Forces: 26July Guerrillas: 12 → 13.
        Markers: Terror and Sabotage markers available: 20 → 18 of 20.
        Victory totals: 26July Total Opposition + Bases: 7 → 10.
        Eligibility: 26July is in the Operation + Special Activity box. 26July is Ineligible for the next card. Next: Directorio, 2nd Eligible.",
    );
}

/// A Kidnap that finds Government with nothing takes nothing (R 4.3.3). Government gave
/// 26July its 6 and 26July gave Directorio 6, then Syndicate gives 1 so that Santiago's
/// Terror can be paid: 1 − 1 = 0.
#[test]
fn a_kidnap_that_takes_nothing() {
    let mut played = Match::at(drained());
    played.play(&[
        "transfer",
        "ask:3:1",
        "authorize:1",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
    ]);
    let report = played.reports.all().remove(0);
    let die = played.now().kidnap.as_ref().unwrap().die;
    assert_eq!(
        report.summary.as_deref(),
        Some(
            format!(
                "Kidnap in Santiago de Cuba: the die shows {die}, and Government has no Resources to take."
            )
            .as_str()
        )
    );
    let kidnap = &report.articles[1];
    assert_eq!(kidnap.title, "Kidnap in Santiago de Cuba");
    assert_eq!(kidnap.die, Some(die));
    assert_eq!(
        kidnap.lines,
        [
            format!("The die shows {die}."),
            "Government has no Resources to take.".to_owned()
        ]
    );
    let resources: Vec<_> = report.standings.iter().map(|r| r.resources).collect();
    assert_eq!(
        resources.iter().map(|r| (r.from, r.to)).collect::<Vec<_>>(),
        [(0, 0), (0, 0), (11, 11), (15, 14)]
    );
}

/// Once a targeted faction runs out, no more is transferred (R 4.3.3): Government, which
/// gave 26July 5 of its 6, has 1 for a die of 3, so 1 moves and not 3.
#[test]
fn a_kidnap_that_takes_less_than_the_die() {
    let played = Match::played(
        5,
        &[
            "terror",
            "transfer",
            "ask:0:5",
            "authorize:5",
            "kidnap",
            "kidnap:roll",
        ],
    );
    assert_report(
        &played,
        &played.last(),
        "[M26 Terror, card 17 Alberto Bayo, 1st Eligible, recorded nothing, partway]
        [Santiago de Cuba]
        26July executes Terror
        Kidnap in Santiago de Cuba: the die shows 3, and 26July takes 1 Resource from Government.
        Government gives 26July 5 Resources: 26July asked for 5 Resources. Government 6 → 1, 26July 0 → 5.
        Kidnap in Santiago de Cuba [3]: The die shows 3. 26July takes 1 Resource from Government: Government 1 → 0, 26July 5 → 6.
        | Government | 6 → 0 | 16 | -2 |
        | M26 | 0 → 6 | 7 | -8 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |",
    );
}

/// The smallest complete Terror (R 3.3.4): an Operation needs an executed space (R 2.3.4,
/// 3.1, 4.1; developer clarification, #563), so Syndicate funds Oriente's.
#[test]
fn terror_in_one_space_funded_by_syndicate() {
    // The fewest decisions that end Terror: one resolved space (#563), paid with the
    // Resource Syndicate gives.
    let played = Match::played(
        5,
        &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
        ],
    );
    assert_report(
        &played,
        &played.last(),
        "[M26 Terror, card 17 Alberto Bayo, 1st Eligible, recorded Operation Only, complete]
        [Oriente]
        26July executes Terror in Oriente
        Syndicate gives 26July 1 Resource: 26July asked for 1 Resource. Syndicate 15 → 14, 26July 0 → 1.
        Terror in Oriente: 26July pays 1 Resource, 1 → 0. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Passive Opposition → Active Opposition.
        | Government | 6 | 16 | -2 |
        | M26 | 0 | 7 → 9 | -8 → -6 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 → 14 | 3 | -15 → -16 |
        Markers: Terror and Sabotage markers available: 20 → 19 of 20.
        Victory totals: 26July Total Opposition + Bases: 7 → 9.
        Eligibility: 26July is in the Operation Only box. 26July is Ineligible for the next card. Next: Directorio, 2nd Eligible.",
    );
}

/// The shaded text: all 26July Guerrillas Active. After the handoff one of Santiago's two
/// and Oriente's one are Underground. Directorio first removes its Guerrilla of Camagüey
/// Province, 12 + 1 = 13 Available (R 1.4.1), so it controls nothing: 1 → 0, margin −9
/// (R 1.7, 7.3). 26July executed an Operation and Directorio the Event, so both are
/// Ineligible on card 18 and the others Eligible (R 2.3.7); the text keeps 26July so.
#[test]
fn the_shaded_event_with_a_removal() {
    let mut played = Match::played(5, &HANDOFF);
    played.play(&[
        "event:shaded",
        "remove",
        "remove:camaguey-province:underground:1",
        "done-removal",
        "resolve-shaded",
    ]);
    let expected = "[Directorio EventShaded, card 17 Alberto Bayo, 2nd Eligible, recorded Limited Operation or Event, complete]
        [Camagüey Province; Santiago de Cuba; Oriente]
        Directorio executes the Event, shaded text
        Directorio removes its own pieces: Camagüey Province: 1 Underground Guerrilla.
        26July's Guerrillas: 1 Guerrilla turns Underground → Active in Santiago de Cuba. 1 Guerrilla turns Underground → Active in Oriente.
        | Government | 3 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 → 0 | -8 → -9 |
        | Syndicate | 15 | 3 | -15 |
        Control: Camagüey Province: Directorio → none.
        Available Forces: Directorio Guerrillas: 12 → 13.
        Victory totals: Directorio Controlled Population + Bases: 1 → 0.
        Eligibility: Directorio is in the Limited Operation or Event box. Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible. The Event keeps 26July Ineligible through card 18.";
    assert_report(&played, &played.last(), expected);
    // Turning the card is in no action.
    played.play(&["advance-card"]);
    assert_report(&played, &played.last(), expected);
    assert_eq!(played.reports.since(played.revision()), []);
}

/// #503 review fix: a 1st Eligible card 17 shaded Event records `Event` and reports the
/// executor's own card-18 Ineligibility alongside 26July's shaded restriction.
#[test]
fn card_17_first_eligible_shaded_records_event_and_executor_ineligibility() {
    let eligibility = |report: &cuba_libre_unfolded::reports::Report| -> Vec<String> {
        report
            .notes
            .iter()
            .find(|a| a.title == "Eligibility")
            .expect("Eligibility note")
            .lines
            .clone()
    };

    let gov = Match::played(
        5,
        &["pass", "directorio:pass", "event:shaded", "resolve-shaded"],
    );
    let gov_report = gov.last();
    assert_eq!(gov_report.faction, Faction::Government);
    assert_eq!(gov_report.role, "1st Eligible");
    assert_eq!(gov_report.recorded, Some("Event"));
    assert_eq!(
        eligibility(&gov_report),
        [
            "Government recorded the Event.",
            "Government is Ineligible for the next card.",
            "The Event keeps 26July Ineligible through card 18.",
            "Next: Syndicate, 2nd Eligible.",
        ]
    );
    reader::check(&gov, &gov_report).unwrap();

    let dir = Match::played(5, &["pass", "event:shaded", "resolve-shaded"]);
    let dir_report = dir.last();
    assert_eq!(dir_report.faction, Faction::Directorio);
    assert_eq!(dir_report.role, "1st Eligible");
    assert_eq!(dir_report.recorded, Some("Event"));
    assert_eq!(
        eligibility(&dir_report),
        [
            "Directorio recorded the Event.",
            "Directorio is Ineligible for the next card.",
            "The Event keeps 26July Ineligible through card 18.",
            "Next: Government, 2nd Eligible.",
        ]
    );
    reader::check(&dir, &dir_report).unwrap();

    let m26 = Match::played(5, &["event:shaded", "resolve-shaded"]);
    let m26_report = m26.last();
    assert_eq!(m26_report.faction, Faction::M26);
    assert_eq!(m26_report.role, "1st Eligible");
    assert_eq!(m26_report.recorded, Some("Event"));
    assert_eq!(
        eligibility(&m26_report),
        [
            "26July recorded the Event.",
            "26July is Ineligible for the next card.",
            "The Event keeps 26July Ineligible through card 18.",
            "Next: Directorio, 2nd Eligible.",
        ]
    );
    reader::check(&m26, &m26_report).unwrap();
}

/// The unshaded text: 26July Rallies in each space where it has a Base, Sierra Maestra.
/// It places up to 2 × 1 Base + 2 × Population 1 = 4 (R 3.3.1), at no cost (R 5.5), and
/// 26July's own removal inside the Event is the Event's: 12 + 1 − 4 = 9 Available. Santiago
/// stays Government's, 3 cubes to 1 (R 1.7). Opposition is as it was.
#[test]
fn the_unshaded_event_with_26julys_rally() {
    let mut played = Match::played(5, &HANDOFF);
    played.play(&[
        "event:unshaded",
        "rally:beneficiary:26july",
        "remove",
        "remove:santiago:active:1",
        "done-removal",
        "rally:sierra-maestra:place:4",
    ]);
    assert_report(
        &played,
        &played.last(),
        "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded Limited Operation or Event, complete]
        [Santiago de Cuba; Sierra Maestra]
        Directorio executes the Event, unshaded text
        Directorio grants the free Rally to 26July.
        26July removes its own pieces: Santiago de Cuba: 1 Active Guerrilla.
        26July Rallies in Sierra Maestra: 4 Underground Guerrillas are placed from Available Forces.
        | Government | 3 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Available Forces: 26July Guerrillas: 12 → 9.
        Eligibility: Directorio is in the Limited Operation or Event box. Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible.",
    );
}

/// The unshaded text for Directorio, which has no Base: the part that cannot be carried out
/// is not (R 5.1.3). And a Rally that places 0 of up to 4.
#[test]
fn the_unshaded_event_with_no_rally_and_with_none_placed() {
    let standings = "| Government | 3 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |
        Eligibility: Directorio is in the Limited Operation or Event box. Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible.";
    let mut played = Match::played(5, &HANDOFF);
    played.play(&["event:unshaded", "rally:beneficiary:directorio"]);
    assert_report(
        &played,
        &played.last(),
        &format!(
            "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded Limited Operation or Event, complete]
            []
            Directorio executes the Event, unshaded text
            Directorio grants the free Rally to Directorio.
            The free Rally: Directorio Rallies in no space.
            {standings}"
        ),
    );
    let mut played = Match::played(5, &HANDOFF);
    played.play(&[
        "event:unshaded",
        "rally:beneficiary:26july",
        "rally:sierra-maestra:place:0",
    ]);
    assert_report(
        &played,
        &played.last(),
        &format!(
            "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded Limited Operation or Event, complete]
            [Sierra Maestra]
            Directorio executes the Event, unshaded text
            Directorio grants the free Rally to 26July.
            26July Rallies in Sierra Maestra: No piece moves.
            {standings}"
        ),
    );
}

/// Assault, Operation Only, in several spaces, with a transfer and a removal. Firm costs 2
/// per space (R 6.3.1): Government 3 + 3 = 6 pays three. Havana is a City, where Troops and
/// Police count (R 3.2.4): Syndicate has no Guerrilla there, so its Casino closes instead of
/// being removed (R 1.4.5), and 3 → 2 are open. The Syndicate's margin is the lower of −5
/// and 12 − 30 = −18. Santiago's 2 Troops + 1 Police remove both Active 26July Guerrillas,
/// 12 + 2 = 14 Available, and Government still controls it. Las Villas has no enemy piece.
/// Camagüey City's Troop and 2 Police return: 3 + 1 and 8 + 2 Available, and nobody controls
/// it (R 1.7).
#[test]
fn an_assault_in_several_spaces_with_a_transfer_and_a_removal() {
    let mut played = at_card_18();
    played.play(&[
        "government:assault",
        "transfer",
        "ask:3:4",
        "authorize:3",
        "assault:havana:syndicate",
        "assault:las-villas:none",
        "assault:santiago:26july",
        "remove",
        "remove:camaguey-city:police:2",
        "remove:camaguey-city:troops:1",
        "done-removal",
        "end-assault",
    ]);
    assert_report(
        &played,
        &played.last(),
        "[Government Assault, card 18 Pact of Caracas, 1st Eligible, recorded Operation Only, complete]
        [Havana; Las Villas; Santiago de Cuba; Camagüey City]
        Government executes Assault in Havana, Las Villas and Santiago de Cuba
        Syndicate gives Government 3 Resources: Government asked for 4 Resources. Syndicate 15 → 12, Government 3 → 6.
        Assault in Havana: Government pays 2 Resources, 6 → 4. Syndicate: 1 Casino closes in place.
        Assault in Santiago de Cuba: Government pays 2 Resources, 2 → 0. 26July: 2 Active Guerrillas return to Available Forces.
        Government removes its own pieces: Camagüey City: 2 Police cubes and 1 Troop.
        Assault in Las Villas: Government pays 2 Resources, 4 → 2. No piece is removed or closed.
        | Government | 3 → 0 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 → 12 | 3 → 2 | -15 → -18 |
        Control: Camagüey City: Government → none.
        Available Forces: Government Troops: 3 → 4. Government Police cubes: 8 → 10. 26July Guerrillas: 12 → 14.
        Victory totals: Syndicate open Casinos: 3 → 2.
        Eligibility: Government is in the Operation Only box. Government is Ineligible for the next card. Next: Syndicate, 2nd Eligible.",
    );
}

/// Spaces where no piece changes are told together (one cost each, R 6.3.1). An Assault
/// in no space is never reported: its Finish is refused until a space is paid (#563).
#[test]
fn an_assault_in_spaces_without_enemies() {
    let mut played = at_card_18();
    // 3 + 5 = 8 pays four spaces.
    played.play(&[
        "government:assault",
        "transfer",
        "ask:3:5",
        "authorize:5",
        "assault:matanzas:none",
        "assault:las-villas:none",
        "assault:ec-oriente-sierra:none",
        "assault:camaguey-city:none",
        "end-assault",
    ]);
    assert_report(
        &played,
        &played.last(),
        "[Government Assault, card 18 Pact of Caracas, 1st Eligible, recorded Operation Only, complete]
        [Matanzas; Las Villas; Oriente–Sierra Maestra EC; Camagüey City]
        Government executes Assault in 4 spaces
        Syndicate gives Government 5 Resources: Government asked for 5 Resources. Syndicate 15 → 10, Government 3 → 8.
        Assault in 4 spaces: No piece is removed or closed. Government pays 2 Resources in each of Matanzas, Las Villas, Oriente–Sierra Maestra EC and Camagüey City.
        | Government | 3 → 0 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 → 10 | 3 | -15 → -20 |
        Eligibility: Government is in the Operation Only box. Government is Ineligible for the next card. Next: Syndicate, 2nd Eligible.",
    );
}

// --- Partway ------------------------------------------------------------------------

/// Government Assaults Havana (3 − 2 = 1) and asks 26July for 2. The first report ends there
/// and the second starts there: it repeats neither Havana nor what was asked. 26July, which
/// has 2, gives 1 (R 1.5.1), so Government can pay for Santiago: 1 + 1 − 2 = 0.
#[test]
fn a_report_starts_where_the_previous_one_ended() {
    let mut played = at_card_18();
    let began = played.revision();
    played.play(&["government:assault", "assault:havana:syndicate"]);
    played.play(&["transfer", "ask:1:2"]);
    let partway = played.last_since(began);
    assert_report(
        &played,
        &partway,
        "[Government Assault, card 18 Pact of Caracas, 1st Eligible, recorded nothing, partway]
        [Havana]
        Government executes Assault: Havana so far
        Government asks 26July for 2 Resources. 26July decides.
        Assault in Havana: Government pays 2 Resources, 3 → 1. Syndicate: 1 Casino closes in place.
        | Government | 3 → 1 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 → 2 | -15 |
        Victory totals: Syndicate open Casinos: 3 → 2.",
    );
    assert_eq!(partway.from_revision, began);
    assert_eq!(partway.to_revision, played.revision());
    // Setting the decision aside and opening it again does nothing to report.
    played.play(&["wait", "reopen"]);
    assert_eq!(played.reports.since(partway.to_revision), []);
    played.play(&["authorize:1", "assault:santiago:26july", "end-assault"]);
    let rest = played.last_since(partway.to_revision);
    assert_eq!(rest.from_revision, partway.to_revision);
    assert_report(
        &played,
        &rest,
        "[Government Assault, card 18 Pact of Caracas, 1st Eligible, recorded Operation Only, continues, complete]
        [Santiago de Cuba]
        Government ends Assault: Santiago de Cuba
        26July gives Government 1 Resource: 26July 2 → 1, Government 1 → 2.
        Assault in Santiago de Cuba: Government pays 2 Resources, 2 → 0. 26July: 2 Active Guerrillas return to Available Forces.
        | Government | 1 → 0 | 16 | -2 |
        | M26 | 2 → 1 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 2 | -15 |
        Available Forces: 26July Guerrillas: 12 → 14.
        Eligibility: Government is in the Operation Only box. Government is Ineligible for the next card. Next: Syndicate, 2nd Eligible.",
    );
    // Nothing is left to report after it.
    assert_eq!(played.reports.since(rest.to_revision), []);
}

/// 26July's Terror, reported when it asks Government and again when it ends: Government
/// answers with nothing, and Syndicate's own report of nothing is none.
#[test]
fn a_partway_terror_continues_and_ends() {
    let mut played = Match::played(5, &["terror", "transfer", "ask:0:2"]);
    let asked = played.last_since(0);
    assert_eq!(asked.headline, "26July executes Terror");
    assert_eq!(
        asked.summary.as_deref(),
        Some("26July asks Government for 2 Resources. Government decides.")
    );
    played.play(&[
        "decline",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "transfer",
        "ask:3:1",
    ]);
    let second = played.last_since(asked.to_revision);
    assert_eq!(second.headline, "26July continues Terror: Santiago de Cuba");
    assert_eq!(second.articles[0].title, "Government gives 26July nothing");
    assert_eq!(
        second.articles[0].lines,
        ["Government answers 1 request with nothing."]
    );
    reader::check(&played, &second).unwrap();
    played.play(&["withdraw-request", "terror:finish"]);
    let last = played.last_since(second.to_revision);
    assert_eq!(last.headline, "26July ends Terror");
    assert_eq!(
        last.articles[0].title,
        "26July asks Syndicate for Resources"
    );
    assert_eq!(last.articles[0].lines, ["26July withdraws 1 request."]);
    assert_eq!(last.recorded, Some("Operation + Special Activity"));
    reader::check(&played, &last).unwrap();
}

/// Directorio's Event contains a decision of 26July's, the Rally's beneficiary (R 5.1): the
/// action is Directorio's throughout, reported partway when 26July must decide.
#[test]
fn the_event_is_directorios_while_26july_decides_inside_it() {
    let mut played = Match::played(5, &HANDOFF);
    let handoff = played.revision();
    played.play(&["event:unshaded", "rally:beneficiary:26july"]);
    let granted = played.last_since(handoff);
    assert_report(
        &played,
        &granted,
        "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded nothing, partway]
        []
        Directorio executes the Event, unshaded text
        Directorio grants the free Rally to 26July.
        | Government | 3 | 16 | -2 |
        | M26 | 2 | 8 | -7 |
        | Directorio | 5 | 1 | -8 |
        | Syndicate | 15 | 3 | -15 |",
    );
    played.play(&["rally:sierra-maestra:place:4"]);
    let rest = played.last_since(granted.to_revision);
    assert_eq!(rest.faction, Faction::Directorio);
    assert_eq!(rest.headline, "Directorio ends the Event, unshaded text");
    assert_eq!(rest.summary, None, "the grant is not repeated");
    assert_eq!(rest.articles[0].title, "26July Rallies in Sierra Maestra");
    reader::check(&played, &rest).unwrap();
    // Two actions: 26July's Terror and Directorio's Event.
    let factions: Vec<_> = played.reports.all().iter().map(|r| r.faction).collect();
    assert_eq!(factions, [Faction::M26, Faction::Directorio]);
}

/// 26July goes back to its action choice (local policy, #61). A report told its Terror, so
/// the next one tells the way back; where none did, nothing is told of it.
#[test]
fn going_back_to_the_action_choice() {
    let mut played = Match::played(5, &["terror", "transfer", "ask:0:2"]);
    let asked = played.last_since(0);
    played.play(&["back-to-choice"]);
    assert_eq!(played.reports.all(), []);
    let back = played.last_since(asked.to_revision);
    assert_eq!(back.headline, "26July goes back to its action choice");
    assert_eq!(
        back.articles[0].lines,
        ["26July withdraws its request to Government."]
    );
    assert!(!back.complete);
    reader::check(&played, &back).unwrap();
    played.play(&["pass"]);
    let passed = played.last_since(asked.to_revision);
    assert_eq!(passed.headline, "26July Passes");
    assert_eq!(
        passed.articles[0].lines,
        ["26July withdraws its request to Government."]
    );
    reader::check(&played, &passed).unwrap();
    assert_eq!(
        text(&played.last()),
        text(&Match::played(5, &["pass"]).last()),
        "the whole action is a Pass"
    );
}

/// Directorio or Syndicate going back on card 17 keeps the decision in the same role, and the
/// report of the return says so (R 2.3.2–2.3.4; #753). Each request is answered first: going
/// back from March or Directorio's Terror with one pending is not offered.
#[test]
fn going_back_on_card_17_says_who_decides_next() {
    let after_terror = &HANDOFF[..];
    let after_passes = &["pass", "directorio:pass", "government:pass"][..];
    let after_two_passes = &[&HANDOFF[..], &["directorio:pass", "government:pass"]].concat()[..];
    for (before, open, ask, next) in [
        (
            &["pass"][..],
            "directorio:terror",
            "ask:3:1",
            "Next: Directorio, 1st Eligible.",
        ),
        (
            &["pass"],
            "directorio:attack",
            "ask:3:1",
            "Next: Directorio, 1st Eligible.",
        ),
        (
            &["pass"],
            "directorio:march",
            "ask:3:1",
            "Next: Directorio, 1st Eligible.",
        ),
        (
            &["pass"],
            "directorio:rally",
            "ask:3:1",
            "Next: Directorio, 1st Eligible.",
        ),
        (
            after_terror,
            "directorio:terror",
            "ask:3:1",
            "Next: Directorio, 2nd Eligible.",
        ),
        (
            after_terror,
            "directorio:attack",
            "ask:3:1",
            "Next: Directorio, 2nd Eligible.",
        ),
        (
            after_terror,
            "directorio:march",
            "ask:3:1",
            "Next: Directorio, 2nd Eligible.",
        ),
        (
            after_terror,
            "directorio:limited-operation",
            "ask:3:1",
            "Next: Directorio, 2nd Eligible.",
        ),
        (
            after_passes,
            "syndicate:rally",
            "ask:0:1",
            "Next: Syndicate, 1st Eligible.",
        ),
        (
            after_two_passes,
            "syndicate:limited-rally",
            "ask:0:1",
            "Next: Syndicate, 2nd Eligible.",
        ),
    ] {
        let mut played = Match::played(5, before);
        played.play(&[open, "transfer", ask, "authorize:1"]);
        let given = played.revision();
        played.play(&["back-to-choice"]);
        let back = played.last_since(given);
        assert!(
            text(&back).contains(next),
            "{open}, {next}\n{}",
            text(&back)
        );
        reader::check(&played, &back).unwrap_or_else(|error| panic!("{open}: {error}"));
    }
}

/// Transfers between two factions are told together, whatever their number: 26July asks
/// Syndicate three times and gets 2, nothing and 1, and gives Government 1 twice.
#[test]
fn repeated_transfers_are_told_together() {
    let mut played = Match::played(5, &["terror", "transfer", "ask:3:2", "authorize:2"]);
    played.play(&["transfer", "ask:3:4", "decline"]);
    played.play(&["transfer", "give:0:1", "transfer", "give:0:1"]);
    // Finish Terror follows a resolved space (#563).
    played.play(&[
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente:opposition",
        "terror:finish",
    ]);
    let report = played.last();
    let told: Vec<String> = report
        .articles
        .iter()
        .map(|a| format!("{}: {}", a.title, a.lines.join(" ")))
        .collect();
    assert_eq!(
        told,
        [
            "Syndicate gives 26July 3 Resources: 26July asked 3 times. They move in 2 transfers. Syndicate answers 1 request with nothing.",
            "26July gives Government 2 Resources: They move in 2 transfers.",
            "Terror in Oriente: 26July pays 1 Resource, 1 → 0. 1 Guerrilla turns Underground → Active. 1 Terror marker is placed. Passive Opposition → Active Opposition.",
        ]
    );
    reader::check(&played, &report).unwrap();
}

#[test]
fn fangio_unshaded_shifts_a_city_and_records_the_event() {
    let played = Match::played(
        Session::KIDNAP_ROLLS_1,
        crate::routes::CARDS_17_TO_22.through("fangio:shift:havana"),
    );
    let report = played.last();
    assert_eq!(report.card, 21);
    assert_eq!(report.card_title, "Fangio");
    assert_eq!(report.faction, Faction::Government);
    assert_eq!(report.action, Action::EventUnshaded);
    assert_eq!(report.recorded, Some("Event"));
    assert_eq!(report.spaces, ["Havana"]);
    assert_eq!(report.articles[0].title, "Fangio in Havana");
    assert_eq!(
        report.articles[0].lines,
        ["Active Support → Passive Support (no 26July piece; 1 level)."]
    );
    reader::check(&played, &report).unwrap();

    // Santiago (Pop 1, Passive Opposition with 26July Guerrilla) stops at Active Opposition.
    let santiago = Match::played(
        Session::KIDNAP_ROLLS_1,
        &[
            crate::routes::CARDS_17_TO_22.before("fangio:shift:havana"),
            &["fangio:shift:santiago"][..],
        ]
        .concat(),
    );
    let report = santiago.last();
    assert_eq!(report.articles[0].title, "Fangio in Santiago de Cuba");
    assert_eq!(
        report.articles[0].lines,
        [
            "Passive Opposition → Active Opposition (26July piece present; stops at Active Opposition)."
        ]
    );
    reader::check(&santiago, &report).unwrap();
}

// --- Every reachable report ---------------------------------------------------------

#[test]
fn government_assault_begins_at_the_directorio_attack_handoff() {
    let mut played = Match::played(
        19,
        &[
            "pass",
            "directorio:attack",
            "attack:havana",
            "attack:roll",
            "attack:remove:government:troops",
            "attack:remove:government:police",
            "attack:finish",
        ],
    );
    let handoff = played.revision();
    played.play(&["government:assault"]);
    let after_choice = played.revision();
    played.play(&["assault:havana:directorio", "end-assault"]);

    for (from, continues) in [(handoff, false), (after_choice, true)] {
        let reports = played.reports.since(from);
        let [report] = reports.as_slice() else {
            panic!("expected one Government report since revision {from}: {reports:?}");
        };
        assert_eq!(report.faction, Faction::Government);
        assert_eq!(report.action, Action::Assault);
        assert_eq!(report.role, "2nd Eligible");
        assert_eq!(report.from_revision, from);
        assert_eq!(report.to_revision, played.revision());
        assert_eq!(report.continues, continues);
        assert_eq!(report.recorded, Some("Limited Operation"));
        assert!(report.complete);
        reader::check(&played, report).unwrap();
    }
}

/// #548: the random matches may reach Subvert, but none of their counts requires it, so
/// these played routes give the reader its Subvert cases: before Rally, and between
/// March's moves.
#[test]
fn directorio_subvert_reports_its_gain_and_neutral_province() {
    for (actions, space, lines) in [
        (
            &[
                "pass",
                "directorio:rally",
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
                "paid-rally:finish",
            ][..],
            "Camagüey Province",
            [
                "Directorio gained 1 Resource (5 → 6).",
                "Passive Opposition → Neutral.",
            ],
        ),
        (
            &[
                "pass",
                "directorio:march",
                "march:origin:havana",
                "march:destination:la-habana",
                "march:group:2:0",
                "march:resolve-plan",
                "subvert",
                "subvert:la-habana",
                "march:origin:camaguey-province",
                "march:destination:las-villas",
                "march:group:1:0",
                "march:finish",
            ][..],
            "La Habana",
            [
                "Directorio gained 1 Resource (4 → 5).",
                "Passive Support → Neutral.",
            ],
        ),
    ] {
        let played = Match::played(5, actions);
        let reports = played.reports.since(0);
        let directorio = reports
            .iter()
            .find(|report| report.faction == Faction::Directorio)
            .expect("Directorio's report");
        let article = directorio
            .articles
            .iter()
            .find(|article| article.title == format!("Subvert in {space}"))
            .unwrap_or_else(|| panic!("no Subvert article: {:?}", directorio.articles));
        assert_eq!(article.lines, lines);
        for report in &reports {
            reader::check(&played, report).unwrap();
        }
    }
}

fn articles_with_prefix<'a>(reports: &'a [Report], prefix: &str) -> Vec<(Faction, &'a Article)> {
    reports
        .iter()
        .flat_map(|report| {
            report
                .articles
                .iter()
                .filter(|article| article.title.starts_with(prefix))
                .map(move |article| (report.faction, article))
        })
        .collect()
}

struct ActivityRoute<'a> {
    file: &'a str,
    start: Start,
    actions: &'a [&'a str],
    commit_action: &'a str,
    title_prefix: &'a str,
    expected_title: &'a str,
    expected_lines: &'a [&'a str],
}

/// Verifies a route that commits one Infiltrate or Subvert Special Activity across
/// `Reports::record`, `Reports::record_decision`, live `Session`, exact-replay reopening,
/// and the independent `reader`.
fn assert_committed_activity_route(route: ActivityRoute<'_>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(route.file);
    let mut session = Session::create_from(&path, route.start.clone()).unwrap();
    let mut by_record = Reports::new(&session.observe());
    let mut by_decision = Reports::new(&session.observe());
    let mut played = Match::at(route.start.game().unwrap());
    let mut commit_rev = None;

    for action in route.actions {
        act(&mut session, action);
        let seen = session.observe();
        by_record.record(&seen);
        by_decision.record_decision(&seen, action);
        played.play(&[action]);

        let rev = seen.revision;
        assert_eq!(
            by_record.all(),
            session.reports(),
            "{} rev {rev} all",
            route.file
        );
        assert_eq!(
            by_decision.all(),
            session.reports(),
            "{} rev {rev} decision all",
            route.file
        );
        assert_eq!(
            by_record.since(rev - 1),
            session.reports_since(rev - 1),
            "{} rev {rev} since",
            route.file
        );

        if *action == route.commit_action {
            commit_rev = Some(rev);
            let json = serde_json::to_value(&seen).unwrap();
            assert!(
                json.get("committed_steps").is_none(),
                "committed_steps must stay skipped in public Observation JSON"
            );
            let reopened = Session::open(&path, None).unwrap();
            assert_eq!(
                reopened.reports_since(rev - 1),
                session.reports_since(rev - 1),
                "{} reopened at commit",
                route.file
            );
            let delta = by_record.since(rev - 1);
            let articles = articles_with_prefix(&delta, route.title_prefix);
            assert_eq!(
                articles.len(),
                1,
                "{} commit articles: {articles:?}",
                route.file
            );
            assert_eq!(articles[0].1.title, route.expected_title);
            assert_eq!(articles[0].1.lines, route.expected_lines);
            assert_eq!(articles[0].1.die, None);
        } else if let Some(committed) = commit_rev {
            assert!(
                articles_with_prefix(&by_record.since(committed), route.title_prefix).is_empty(),
                "{} rev {rev} repeated in record.since({committed})",
                route.file
            );
            assert!(
                articles_with_prefix(&session.reports_since(committed), route.title_prefix)
                    .is_empty(),
                "{} rev {rev} repeated in session.reports_since({committed})",
                route.file
            );
            assert_eq!(
                articles_with_prefix(&by_record.all(), route.title_prefix).len(),
                1,
                "{} rev {rev} duplicate in record.all()",
                route.file
            );
        } else {
            assert!(
                articles_with_prefix(&by_record.all(), route.title_prefix).is_empty(),
                "{} rev {rev} emitted before commit",
                route.file
            );
        }
    }

    let committed = commit_rev.expect("route commits activity");
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(
        reopened.reports(),
        by_record.all(),
        "{} reopened all",
        route.file
    );
    assert_eq!(
        reopened.reports_since(committed),
        by_record.since(committed),
        "{} reopened since commit",
        route.file
    );
    assert!(
        articles_with_prefix(&reopened.reports_since(committed), route.title_prefix).is_empty()
    );
    assert_eq!(
        articles_with_prefix(&reopened.reports(), route.title_prefix).len(),
        1
    );
    for report in &played.reports.all() {
        reader::check(&played, report).unwrap();
    }
}

/// #842: `Reports::record`, `Reports::record_decision`, live `Session`, and exact-replay
/// `Session::open` all derive Subvert from `CommittedStep::Subvert` and agree at every
/// revision: once at commit, never on open/cancel, and never repeated after later steps,
/// Finish, or reopening.
#[test]
fn subvert_reports_agree_across_recorders_live_session_and_exact_replay() {
    let mut neutral_at_cap = Start::prepared(5);
    neutral_at_cap.resources[Faction::Directorio.index()] = 49;
    neutral_at_cap
        .spaces
        .iter_mut()
        .find(|space| space.id == "camaguey-province")
        .unwrap()
        .support = 0;

    let routes = [
        ActivityRoute {
            file: "subvert-before-rally.json",
            start: Start::prepared(5),
            actions: &[
                "pass",
                "directorio:rally",
                "subvert",
                "subvert:cancel",
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
                "paid-rally:finish",
            ],
            commit_action: "subvert:camaguey-province",
            title_prefix: "Subvert in ",
            expected_title: "Subvert in Camagüey Province",
            expected_lines: &[
                "Directorio gained 1 Resource (5 → 6).",
                "Passive Opposition → Neutral.",
            ],
        },
        ActivityRoute {
            file: "subvert-between-march-moves.json",
            start: Start::prepared(5),
            actions: &[
                "pass",
                "directorio:march",
                "march:origin:havana",
                "march:destination:la-habana",
                "march:group:2:0",
                "march:resolve-plan",
                "subvert",
                "subvert:la-habana",
                "march:origin:camaguey-province",
                "march:destination:las-villas",
                "march:group:1:0",
                "march:finish",
            ],
            commit_action: "subvert:la-habana",
            title_prefix: "Subvert in ",
            expected_title: "Subvert in La Habana",
            expected_lines: &[
                "Directorio gained 1 Resource (4 → 5).",
                "Passive Support → Neutral.",
            ],
        },
        ActivityRoute {
            file: "subvert-neutral-at-cap.json",
            start: neutral_at_cap,
            actions: &[
                "pass",
                "directorio:rally",
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
                "paid-rally:finish",
            ],
            commit_action: "subvert:camaguey-province",
            title_prefix: "Subvert in ",
            expected_title: "Subvert in Camagüey Province",
            expected_lines: &[
                "Directorio gained 0 Resources (49 → 49).",
                "The Province was Neutral already.",
            ],
        },
    ];

    for route in routes {
        assert_committed_activity_route(route);
    }
}

/// #842: Infiltrate reads target space, removed cube (`Police` or `Troops`), and removal
/// vs. replacement from `CommittedStep::Infiltrate` across both recorders, live `Session`,
/// and exact-replay reopening — including opening/cancelling and marching the newly placed
/// Guerrilla onward without repeating the article.
#[test]
fn infiltrate_reports_agree_across_recorders_live_session_and_exact_replay() {
    let routes = [
        ActivityRoute {
            file: "infiltrate-remove-police.json",
            start: Start::prepared(5),
            actions: &[
                "march",
                "infiltrate",
                "infiltrate:cancel",
                "infiltrate",
                "infiltrate:santiago:remove",
                "march:origin:oriente",
                "march:destination:ec-oriente-sierra",
                "march:group:1:0",
                "march:finish",
            ],
            commit_action: "infiltrate:santiago:remove",
            title_prefix: "Infiltrate in ",
            expected_title: "Infiltrate in Santiago de Cuba",
            expected_lines: &["26July returned one Government Police cube to Available Forces."],
        },
        ActivityRoute {
            file: "infiltrate-remove-troop.json",
            start: Start::prepared(5),
            actions: &[
                "rally",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "infiltrate",
                "infiltrate:cancel",
                "paid-rally:camaguey-province:place:1",
                "infiltrate",
                "infiltrate:las-villas:remove",
                "paid-rally:finish",
            ],
            commit_action: "infiltrate:las-villas:remove",
            title_prefix: "Infiltrate in ",
            expected_title: "Infiltrate in Las Villas",
            expected_lines: &["26July returned one Government Troop to Available Forces."],
        },
        ActivityRoute {
            file: "infiltrate-replace-police.json",
            start: Start::prepared(5),
            actions: &[
                "rally",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "infiltrate",
                "infiltrate:santiago:replace",
                "paid-rally:oriente:place:1",
                "paid-rally:finish",
            ],
            commit_action: "infiltrate:santiago:replace",
            title_prefix: "Infiltrate in ",
            expected_title: "Infiltrate in Santiago de Cuba",
            expected_lines: &[
                "26July returned one Government Police cube to Available Forces and placed one Available Underground Guerrilla.",
            ],
        },
        ActivityRoute {
            file: "infiltrate-replace-troop-and-march-onward.json",
            start: Start::prepared(5),
            actions: &[
                "march",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "remove",
                "remove:santiago:underground:2",
                "done-removal",
                "march:origin:oriente",
                "march:destination:camaguey-province",
                "march:group:1:0",
                "march:resolve-plan",
                "infiltrate",
                "infiltrate:las-villas:replace",
                "march:origin:las-villas",
                "march:destination:ec-las-villas-camaguey",
                "march:group:1:0",
                "march:finish",
            ],
            commit_action: "infiltrate:las-villas:replace",
            title_prefix: "Infiltrate in ",
            expected_title: "Infiltrate in Las Villas",
            expected_lines: &[
                "26July returned one Government Troop to Available Forces and placed one Available Underground Guerrilla.",
            ],
        },
    ];

    for route in routes {
        assert_committed_activity_route(route);
    }
}

/// #842: after 1st Eligible commits Infiltrate or Subvert and finishes, `committed_steps`
/// falls back to 1st Eligible's finished Operation if 2nd Eligible opens a Limited
/// Operation and chooses `back-to-choice`, leaving `executing` and `special_activity`
/// `None`. Neither `Reports::record` nor `Reports::record_decision` may emit a phantom
/// Infiltrate or Subvert article in 2nd Eligible's report.
#[test]
fn second_eligible_back_to_choice_never_repeats_first_eligible_infiltrate_or_subvert() {
    struct BackToChoiceCase<'a> {
        file: &'a str,
        first_actions: &'a [&'a str],
        second_open: &'a str,
        second_follow_up: &'a str,
        first_faction: Faction,
        second_faction: Faction,
        prefix: &'a str,
    }

    let cases = [
        BackToChoiceCase {
            file: "back-to-choice-after-infiltrate.json",
            first_actions: &[
                "march",
                "infiltrate",
                "infiltrate:santiago:remove",
                "march:origin:oriente",
                "march:destination:ec-oriente-sierra",
                "march:group:1:0",
                "march:finish",
            ],
            second_open: "directorio:limited-operation",
            second_follow_up: "directorio:pass",
            first_faction: Faction::M26,
            second_faction: Faction::Directorio,
            prefix: "Infiltrate in ",
        },
        BackToChoiceCase {
            file: "back-to-choice-after-subvert.json",
            first_actions: &[
                "pass",
                "directorio:rally",
                "subvert",
                "subvert:camaguey-province",
                "paid-rally:matanzas:place:1",
                "paid-rally:finish",
            ],
            second_open: "government:assault",
            second_follow_up: "government:pass",
            first_faction: Faction::Directorio,
            second_faction: Faction::Government,
            prefix: "Subvert in ",
        },
    ];

    fn step(
        session: &mut Session,
        by_record: &mut Reports,
        by_decision: &mut Reports,
        played: &mut Match,
        action: &str,
    ) -> Observation {
        act(session, action);
        let seen = session.observe();
        by_record.record(&seen);
        by_decision.record_decision(&seen, action);
        played.play(&[action]);
        seen
    }

    for case in cases {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(case.file);
        let mut session = Session::create_seeded(&path, 5).unwrap();
        let mut by_record = Reports::new(&session.observe());
        let mut by_decision = Reports::new(&session.observe());
        let mut played = Match::opening(5);

        for action in case.first_actions {
            step(
                &mut session,
                &mut by_record,
                &mut by_decision,
                &mut played,
                action,
            );
        }
        let finished = session.observe();
        let finish_rev = finished.revision;
        assert_eq!(finished.executing, None);
        assert_eq!(finished.special_activity, None);
        assert_eq!(
            articles_with_prefix(&by_record.all(), case.prefix).len(),
            1,
            "{}: 1st Eligible should emit once",
            case.file
        );

        let opened = step(
            &mut session,
            &mut by_record,
            &mut by_decision,
            &mut played,
            case.second_open,
        );
        let open_rev = opened.revision;
        assert_eq!(opened.executing, Some(case.second_faction));
        assert_eq!(opened.special_activity, None);

        let backed = step(
            &mut session,
            &mut by_record,
            &mut by_decision,
            &mut played,
            "back-to-choice",
        );
        assert_eq!(backed.executing, None);
        assert_eq!(backed.special_activity, None);

        for (label, reports) in [
            ("record.since(finish)", by_record.since(finish_rev)),
            ("record.since(open)", by_record.since(open_rev)),
            ("decision.since(finish)", by_decision.since(finish_rev)),
            ("decision.since(open)", by_decision.since(open_rev)),
            ("session.since(finish)", session.reports_since(finish_rev)),
            ("session.since(open)", session.reports_since(open_rev)),
        ] {
            assert!(
                articles_with_prefix(&reports, case.prefix).is_empty(),
                "{} {label} emitted phantom article: {reports:?}",
                case.file
            );
        }
        // `Reports::record_decision` keeps `went_back` intact for continued reports.
        assert!(
            by_decision
                .since(open_rev)
                .iter()
                .flat_map(|r| &r.articles)
                .any(|a| a.title == "Back to the action choice"),
            "{}: record_decision must preserve went_back",
            case.file
        );
        for (label, reports) in [
            ("record.all", by_record.all()),
            ("decision.all", by_decision.all()),
            ("session.all", session.reports()),
        ] {
            let found = articles_with_prefix(&reports, case.prefix);
            assert_eq!(found.len(), 1, "{} {label}: {found:?}", case.file);
            assert_eq!(
                found[0].0, case.first_faction,
                "{} {label}: {found:?}",
                case.file
            );
        }

        step(
            &mut session,
            &mut by_record,
            &mut by_decision,
            &mut played,
            case.second_follow_up,
        );
        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(
            by_record.all(),
            session.reports(),
            "{} final record",
            case.file
        );
        assert_eq!(
            by_decision.all(),
            session.reports(),
            "{} final decision",
            case.file
        );
        assert_eq!(
            reopened.reports(),
            session.reports(),
            "{} reopened",
            case.file
        );
        let second_report = by_record
            .all()
            .into_iter()
            .find(|r| r.faction == case.second_faction)
            .expect("2nd Eligible report");
        assert!(
            articles_with_prefix(&[second_report], case.prefix).is_empty(),
            "{}: 2nd Eligible report must not include 1st Eligible's activity",
            case.file
        );
        for report in &played.reports.all() {
            reader::check(&played, report).unwrap();
        }
    }
}

/// #842: subsequent Rally Base-exchange Cash-ask steps, Resource-transfer withdrawals,
/// Finish, and exact-replay reopening never repeat an Infiltrate or Subvert article in
/// `Reports::since` or `Reports::all`.
#[test]
fn cash_ask_steps_after_infiltrate_or_subvert_never_repeat_article() {
    fn start_with_cash_guerrilla(space_id: &str, faction: Faction) -> Start {
        let mut start = Start::prepared(5);
        let space = start
            .spaces
            .iter_mut()
            .find(|space| space.id == space_id)
            .unwrap();
        space
            .pieces
            .iter_mut()
            .find(|g| g.faction == faction && g.kind == Kind::Guerrilla)
            .unwrap()
            .count += 1;
        space.cash.push(CashHolder {
            faction,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        start
    }

    struct CashAskCase<'a> {
        file: &'a str,
        start: Start,
        actions: &'a [&'a str],
        commit_action: &'a str,
        prefix: &'a str,
    }

    let mut infiltrate_start = start_with_cash_guerrilla("oriente", Faction::M26);
    infiltrate_start.resources[Faction::M26.index()] = 2;

    let cases = [
        CashAskCase {
            file: "subvert-then-cash-ask.json",
            start: start_with_cash_guerrilla("camaguey-province", Faction::Directorio),
            actions: &[
                "pass",
                "directorio:rally",
                "subvert",
                "subvert:camaguey-province",
                "transfer",
                "ask:3:1",
                "withdraw-request",
                "paid-rally:camaguey-province:base:2:holders:underground:1",
                "paid-rally:exchange:cash:1:available",
                "paid-rally:exchange:commit",
                "paid-rally:finish",
            ],
            commit_action: "subvert:camaguey-province",
            prefix: "Subvert in ",
        },
        CashAskCase {
            file: "infiltrate-then-cash-ask.json",
            start: infiltrate_start,
            actions: &[
                "rally",
                "infiltrate",
                "infiltrate:santiago:remove",
                "paid-rally:oriente:base:2:holders:underground:1",
                "paid-rally:exchange:cash:1:available",
                "paid-rally:exchange:commit",
                "paid-rally:finish",
            ],
            commit_action: "infiltrate:santiago:remove",
            prefix: "Infiltrate in ",
        },
    ];

    for case in cases {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(case.file);
        let mut session = Session::create_from(&path, case.start).unwrap();
        let mut by_record = Reports::new(&session.observe());
        let mut by_decision = Reports::new(&session.observe());
        let mut commit_rev = None;

        for action in case.actions {
            act(&mut session, action);
            let seen = session.observe();
            by_record.record(&seen);
            by_decision.record_decision(&seen, action);
            if *action == case.commit_action {
                commit_rev = Some(seen.revision);
                assert_eq!(
                    articles_with_prefix(&by_record.since(seen.revision - 1), case.prefix).len(),
                    1
                );
                assert_eq!(
                    articles_with_prefix(&by_decision.since(seen.revision - 1), case.prefix).len(),
                    1
                );
                assert_eq!(
                    by_record.since(seen.revision - 1),
                    session.reports_since(seen.revision - 1),
                    "{} commit parity",
                    case.file
                );
            } else if let Some(committed) = commit_rev {
                assert!(
                    articles_with_prefix(&by_record.since(committed), case.prefix).is_empty(),
                    "{} action {action} repeated in record.since({committed})",
                    case.file
                );
                assert!(
                    articles_with_prefix(&by_decision.since(committed), case.prefix).is_empty(),
                    "{} action {action} repeated in decision.since({committed})",
                    case.file
                );
                assert!(
                    articles_with_prefix(&session.reports_since(committed), case.prefix).is_empty(),
                    "{} action {action} repeated in session.reports_since({committed})",
                    case.file
                );
                assert_eq!(articles_with_prefix(&by_record.all(), case.prefix).len(), 1);
                assert_eq!(
                    articles_with_prefix(&by_decision.all(), case.prefix).len(),
                    1
                );
            }
        }

        let committed = commit_rev.expect("route commits activity");
        let reopened = Session::open(&path, None).unwrap();
        assert!(articles_with_prefix(&reopened.reports_since(committed), case.prefix).is_empty());
        assert_eq!(
            articles_with_prefix(&reopened.reports(), case.prefix).len(),
            1
        );
        assert_eq!(by_decision.all(), session.reports());
        assert_eq!(reopened.reports(), session.reports());
        if case.actions.contains(&"withdraw-request") {
            assert!(
                by_decision.all().iter().flat_map(|r| &r.articles).any(|a| a
                    .lines
                    .iter()
                    .any(|l| l == "Directorio withdraws 1 request.")),
                "{}: record_decision must preserve withdrawn_request",
                case.file
            );
        } else {
            assert_eq!(by_record.all(), session.reports());
        }
    }
}

#[test]
fn garrison_moves_activation_and_assault_reports_pass_reader_check() {
    let limited = Match::played(
        5,
        &[
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:origin:santiago",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:police:add",
            "garrison:plan-move",
            "garrison:commit-moves",
            "garrison:activate:ec-oriente-sierra:m26=1",
            "garrison:assault:ec-oriente-sierra:m26=1",
            "garrison:finish",
        ],
    );
    let limited_reports = limited.reports.since(0);
    let gov = limited_reports
        .iter()
        .find(|r| r.faction == Faction::Government)
        .expect("Government Garrison report");
    assert_eq!(
        gov.headline,
        "Government executes Garrison in Oriente–Sierra Maestra EC"
    );
    for report in &limited_reports {
        reader::check(&limited, report).unwrap();
    }

    let interleaved = Match::played(
        5,
        &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-las-villas-camaguey",
            "garrison:quantity:troops:add",
            "garrison:quantity:police:add",
            "garrison:plan-move",
            "garrison:origin:las-villas",
            "garrison:destination:camaguey-city",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:origin:santiago",
            "garrison:destination:ec-las-villas-camaguey",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:commit-moves",
            "garrison:finish",
        ],
    );
    let interleaved_reports = interleaved.reports.since(0);
    let gov_full = interleaved_reports
        .iter()
        .find(|r| r.faction == Faction::Government)
        .expect("Government ordinary Garrison report");
    assert_eq!(
        gov_full.headline,
        "Government executes Garrison in Las Villas–Camagüey EC and Camagüey City"
    );
    for report in &interleaved_reports {
        reader::check(&interleaved, report).unwrap();
    }
}

#[test]
fn sweep_moves_and_activation_reports_pass_reader_check() {
    let limited = Match::played(
        5,
        &[
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:camaguey-province",
            "sweep:move:camaguey-province",
            "sweep:origin:camaguey-city",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:move:camaguey-province",
            "sweep:origin:las-villas",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
            "sweep:activate:camaguey-province:directorio=1",
            "sweep:finish",
        ],
    );
    let limited_reports = limited.reports.since(0);
    let gov = limited_reports
        .iter()
        .find(|r| r.faction == Faction::Government)
        .expect("Government Limited Sweep report");
    assert_eq!(
        gov.headline,
        "Government executes Sweep in Camagüey Province"
    );
    for report in &limited_reports {
        reader::check(&limited, report).unwrap();
    }

    let full = Match::played(
        5,
        &[
            "pass",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:santiago",
            "sweep:dest:add:sierra-maestra",
            "sweep:move:sierra-maestra",
            "sweep:origin:santiago",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
            "sweep:activate:santiago:m26=1",
            "sweep:finish",
        ],
    );
    let full_reports = full.reports.since(0);
    let gov_full = full_reports
        .iter()
        .find(|r| r.faction == Faction::Government)
        .expect("Government ordinary Sweep report");
    assert_eq!(
        gov_full.headline,
        "Government executes Sweep in Santiago de Cuba and Sierra Maestra"
    );
    for report in &full_reports {
        reader::check(&full, report).unwrap();
    }

    let in_place = Match::played(
        5,
        &[
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:havana",
            "sweep:commit",
            "sweep:activate:havana:directorio=2",
            "sweep:finish",
        ],
    );
    let in_place_reports = in_place.reports.since(0);
    let gov_in_place = in_place_reports
        .iter()
        .find(|r| r.faction == Faction::Government)
        .expect("Government in-place Sweep report");
    assert_eq!(gov_in_place.headline, "Government executes Sweep in Havana");
    for report in &in_place_reports {
        reader::check(&in_place, report).unwrap();
    }
}

/// Going back from a Launder keeps what was paid (local policy, #806), so an Assault can have paid
/// for some of its spaces, or for all of them, before it resolved them.
#[test]
fn an_assault_says_which_spaces_it_had_paid_for_before() {
    use super::{cash_removal::holding, m26_march};
    let troops = (Faction::Government, Kind::Troops, State::Ordinary);
    let pieces = [(Faction::Government, Kind::Troops, State::Ordinary, 1)];
    let told = |second: &[&str]| -> Vec<String> {
        let spaces: [m26_march::Prepared; 2] = [("havana", 0, &pieces), ("santiago", 0, &pieces)];
        let start = holding(m26_march::board(&[1, 5], &spaces), "havana", &[(troops, 1)]);
        let mut played = m26_march::playing(start);
        played.play(&[
            "government:assault",
            "launder:assault:havana",
            "launder:back",
            "assault:havana:none",
        ]);
        played.play(second);
        played.play(&["assault:santiago:none", "end-assault"]);
        let reports = played.reports.since(0);
        for report in &reports {
            reader::check(&played, report).unwrap();
        }
        let mut articles = reports.iter().flat_map(|report| &report.articles);
        let found = articles.find(|article| article.title == "Assault in 2 spaces");
        found.unwrap().lines.clone()
    };
    assert_eq!(
        told(&[]),
        [
            "No piece is removed or closed.",
            "Government pays 2 Resources in Santiago de Cuba.",
            "It had paid 2 Resources for Havana before.",
        ]
    );
    assert_eq!(
        told(&["launder:assault:santiago", "launder:back"]),
        [
            "No piece is removed or closed.",
            "Government had paid 2 Resources for each of Havana and Santiago de Cuba before.",
        ]
    );
}

/// Deterministic multi-step March routes (two origins into one destination, and two-wave
/// March through `march:resolve-plan`) verified by `reader::check`, complementing the
/// random walks (#551 retro).
#[test]
fn march_multi_origin_and_two_wave_reports_pass_reader_check() {
    for actions in [
        &[
            "march",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:quantity:0:1",
            "march:group:1:0",
            "march:origin:oriente",
            "march:destination:sierra-maestra",
            "march:group:1:0",
            "march:finish",
        ][..],
        &[
            "march",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:quantity:0:1",
            "march:group:1:0",
            "march:resolve-plan",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
        ][..],
    ] {
        let played = Match::played(5, actions);
        let reports = played.reports.since(0);
        let m26 = reports
            .iter()
            .find(|r| r.faction == Faction::M26)
            .expect("26July March report");
        assert_eq!(m26.action, Action::March);
        for report in &reports {
            reader::check(&played, report).unwrap();
        }
    }
}

/// Every report of many matches played at random, whole and from any revision, at any
/// moment, says what was committed and nothing else, and each starts where the last ended.
#[test]
fn every_report_of_random_matches_says_what_was_committed() {
    let seeds: Vec<u64> = (0..400).collect();
    let told: Vec<BTreeMap<String, usize>> = parallel(&seeds, |_, &seed| {
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        walk(seed, 50, |played, picks| {
            let cut = picks.below(played.revision() as usize) as u64;
            for from in [0, cut] {
                let mut at = from;
                for report in played.reports.since(from) {
                    let failure = |why: &str| {
                        format!(
                            "seed {seed}: {why}\n\
                             queried since revision {from} at revision {}, report {}..{}\n\
                             committed decisions (faction, action): {:?}\n{}",
                            played.revision(),
                            report.from_revision,
                            report.to_revision,
                            played.decisions,
                            text(&report)
                        )
                    };
                    assert!(
                        report.from_revision >= at && report.to_revision > at,
                        "{}",
                        failure("report overlaps an earlier report or fails to advance")
                    );
                    // What no report covers: turning the card.
                    for left in at..report.from_revision {
                        assert_eq!(
                            played.decisions[left as usize].1,
                            "advance-card",
                            "{}",
                            failure("reported actions leave a gap before this report")
                        );
                    }
                    at = report.to_revision;
                    reader::check(played, &report)
                        .unwrap_or_else(|why| panic!("{}", failure(&why)));
                    let (words, articles, _) = length(&report);
                    // The longest of these 400 matches, where a faction may remove or transfer all
                    // through its action, and for the rest the bound set before them (#207).
                    let (most_words, most_articles) = match report.action {
                        Action::Construct => (1835, 14),
                        Action::PaidRally => (2950, 24),
                        Action::March => (2221, 18),
                        Action::Attack => (2502, 21),
                        Action::Manifesto => (2471, 20),
                        _ => (1835, 13),
                    };
                    assert!(
                        words <= most_words && articles <= most_articles,
                        "{}",
                        failure("report exceeds its word or article limit")
                    );
                    *kinds.entry(format!("{:?}", report.action)).or_default() += 1;
                }
            }
        });
        kinds
    });
    let mut all: BTreeMap<String, usize> = BTreeMap::new();
    for (kind, count) in told.into_iter().flatten() {
        *all.entry(kind).or_default() += count;
    }
    for (kind, least) in [
        ("Undecided", 10),
        ("Pass", 100),
        ("Terror", 1000),
        ("EventShaded", 1000),
        ("EventUnshaded", 1000),
        ("Assault", 1000),
        ("Construct", 100),
        ("Manifesto", 10),
    ] {
        assert!(
            all.get(kind).is_some_and(|count| *count >= least),
            "{all:?}"
        );
    }
}

/// The same of random games from the standard set-up, where each faction acts in each role on
/// cards that nobody prepared (#790).
#[test]
fn every_report_of_shuffled_games_says_what_was_committed() {
    let seeds: Vec<u64> = (0..SHUFFLED_GAMES).collect();
    let told: Vec<BTreeSet<(&'static str, String, &'static str)>> = parallel(&seeds, |_, &seed| {
        let mut told = BTreeSet::new();
        play_on(
            &mut Match::at(shuffled_start(seed).game().unwrap()),
            &mut Picks(seed),
            SHUFFLED_DECISIONS,
            |played, picks| pick_any(played.now(), picks),
            |played, _| {
                let Some(report) = played.reports.all().pop() else {
                    return;
                };
                reader::check(played, &report).unwrap_or_else(|why| {
                    panic!(
                        "seed {seed}: {why}\n{:?}\n{}",
                        played.decisions,
                        text(&report)
                    )
                });
                let kind = format!("{:?}", report.action);
                told.insert((report.faction.name(), kind, report.role));
            },
        );
        told
    });
    let told: BTreeSet<_> = told.into_iter().flatten().collect();
    for (faction, operations) in [
        (
            Faction::Government,
            &["Train", "Garrison", "Sweep", "Assault"][..],
        ),
        (Faction::M26, &["PaidRally", "March"]),
        (Faction::Directorio, &["PaidRally", "March", "Terror"]),
        (
            Faction::Syndicate,
            &["PaidRally", "March", "Terror", "Construct"],
        ),
    ] {
        for role in ["1st Eligible", "2nd Eligible"] {
            for action in operations.iter().chain([&"Pass"]) {
                let expected = (faction.name(), (*action).to_owned(), role);
                assert!(told.contains(&expected), "{expected:?} is not in {told:#?}");
            }
        }
    }
}

/// Cross-card settlement invariant (#477 retrospective): whenever a card settles
/// (`eligibility.next_card.is_some()`), its Event is never still `EventStatus::Open`, and
/// when no choice (such as `advance-card`) remains offered, no handed-over seat reports
/// `SeatState::BuildEnds` and `View::of(...).decision.faction` is `None`.
#[test]
fn settled_cards_never_leave_event_open_or_build_ends_seat_state() {
    let now = Instant::now();
    let check_game = |label: &str, game: &Game, cards_seen: &mut std::collections::BTreeSet<u8>| {
        let obs = game.observe();
        if obs.eligibility.next_card.is_none() {
            return;
        }
        cards_seen.insert(obs.current_card);
        assert!(
            !matches!(obs.cards.current.status, EventStatus::Open { .. }),
            "{label}: settled card {} still reports EventStatus::Open ({:?})",
            obs.current_card,
            obs.cards.current.status
        );
        if obs.choices.is_empty() {
            for faction in Faction::ALL {
                let mut host: Host<usize> = Host::new();
                host.launch(faction, &seated::key(faction));
                let seat_state = host.state(faction, game, now);
                assert_ne!(
                    seat_state,
                    SeatState::BuildEnds,
                    "{label}: settled card {} left {faction:?} in SeatState::BuildEnds",
                    obs.current_card
                );
                let view = View::of(&obs, vec![], &[], faction, [Player::Human; 4]);
                assert_eq!(
                    view.decision.faction, None,
                    "{label}: settled card {} left decision.faction for {faction:?}",
                    obs.current_card
                );
            }
        }
    };

    let mut cards_seen = std::collections::BTreeSet::new();
    // Deterministic played chain reaching settled states across cards 18, 19, 20, 21 and 22.
    let mut played = Match::opening(6_976_242_631_109_477_033);
    for action in crate::routes::HAVANA_TIE_DECISIONS {
        played.play(&[action]);
        check_game(
            &format!("havana-tie:{action}"),
            &played.now,
            &mut cards_seen,
        );
    }
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        // Finish needs a paid space (#563): Camagüey Province, placing nothing.
        "paid-rally:camaguey-province:place:0",
        "paid-rally:finish",
        "advance-card",
        "rally",
        "paid-rally:sierra-maestra:place:2",
        "paid-rally:finish",
    ] {
        played.play(&[action]);
        check_game(&format!("card20-22:{action}"), &played.now, &mut cards_seen);
    }
    let mut settled_pass = Match::at(played.now.clone());
    settled_pass.play(&["syndicate:pass"]);
    check_game("card22:syndicate:pass", &settled_pass.now, &mut cards_seen);

    let mut settled_construct = Match::at(played.now);
    for action in [
        "syndicate:limited-operation",
        "construct:las-villas:open",
        "end-construct",
    ] {
        settled_construct.play(&[action]);
        check_game(
            &format!("card22-construct:{action}"),
            &settled_construct.now,
            &mut cards_seen,
        );
    }

    for card in [18u8, 19, 20, 21, 22] {
        assert!(
            cards_seen.contains(&card),
            "expected settled states on card {card}; saw {cards_seen:?}"
        );
    }
}

/// How long a report is: the characters of its words, and its articles and notes.
fn length(report: &Report) -> (usize, usize, usize) {
    let words: usize = [&report.headline]
        .into_iter()
        .chain(&report.summary)
        .chain(
            report
                .articles
                .iter()
                .chain(&report.notes)
                .flat_map(|article| std::iter::once(&article.title).chain(&article.lines)),
        )
        .map(|text| text.chars().count())
        .sum();
    (words, report.articles.len(), report.notes.len())
}

/// The longest report this build was found to make of each action but the Pass.
fn longest() -> Vec<Match> {
    longest::longest()
        .iter()
        .map(|decisions| {
            let decisions: Vec<&str> = decisions.iter().map(String::as_str).collect();
            Match::played(SEED, &decisions)
        })
        .collect()
}

/// What #208 lays out: how long the longest and the shortest reports are. The counts of
/// articles are the most there can be; the characters can grow a little with the digits of
/// the Resources and of the counts.
#[test]
fn the_longest_and_the_shortest_reports() {
    let found: Vec<_> = longest()
        .into_iter()
        .map(|played| {
            let report = played.last();
            reader::check(&played, &report).unwrap();
            assert!(report.complete);
            (report.action, length(&report))
        })
        .collect();
    assert_eq!(
        found,
        [
            (Action::Terror, (1679, 10, 5)),
            (Action::EventShaded, (1241, 8, 4)),
            (Action::EventUnshaded, (1887, 13, 4)),
            (Action::Assault, (1768, 10, 4)),
        ]
    );
    let mut passed = at_card_18();
    passed.play(&["government:pass"]);
    assert_eq!(length(&passed.last()), (168, 0, 1));
    // The shortest Assault pays for one space where nothing changes; an empty one
    // cannot finish (#563).
    let mut quiet = at_card_18();
    quiet.play(&["government:assault", "assault:matanzas:none", "end-assault"]);
    assert_eq!(length(&quiet.last()), (247, 1, 1));
}

/// A match's reports are in no save and follow from its decisions: a reopened one has the
/// same. What follows the position it reopened at starts there.
#[test]
fn a_reopened_match_has_the_same_reports() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("match.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    for action in HANDOFF
        .iter()
        .chain(&["event:unshaded", "rally:beneficiary:26july"])
    {
        act(&mut session, action);
    }
    let reports = session.reports();
    assert_eq!(reports.len(), 2);
    assert!(reports[0].complete && !reports[1].complete);
    // A refused decision is none.
    assert!(session.submit(Faction::M26, 7, "7:pass").is_err());
    assert_eq!(session.reports(), reports);
    drop(session);
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.reports(), reports);
    let at = reopened.observe().revision;
    assert_eq!(reopened.reports_since(at), []);
    act(&mut reopened, "rally:sierra-maestra:place:4");
    let rest = reopened.reports_since(at);
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].from_revision, at);
    assert_eq!(rest[0].headline, "Directorio ends the Event, unshaded text");
}

/// The reports the planted errors are planted in: each kind, whole and partway.
fn samples() -> Vec<(Match, Report)> {
    let mut samples = vec![];
    for actions in [
        &["pass"][..],
        &[
            "terror",
            "transfer",
            "ask:3:3",
            "authorize:2",
            "terror:oriente:opposition",
            "terror:santiago:opposition",
            "terror:finish",
        ],
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:oriente:opposition",
            "terror:santiago:opposition",
            "transfer",
            "give:2:1",
            "remove",
            "remove:oriente:active:1",
            "done-removal",
            "terror:finish",
        ],
        &["terror", "transfer", "ask:0:2"],
        &[
            "terror",
            "transfer",
            "ask:3:2",
            "authorize:2",
            "transfer",
            "ask:3:4",
            "decline",
            "transfer",
            "ask:3:1",
            "authorize:1",
        ],
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
        ],
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
            "remove",
            "remove:santiago:active:1",
            "done-removal",
            "rally:sierra-maestra:place:4",
        ],
    ] {
        let played = Match::played(5, actions);
        let report = played.last();
        samples.push((played, report));
    }
    for actions in [
        &["government:pass"][..],
        &[
            "government:assault",
            "transfer",
            "ask:3:8",
            "authorize:7",
            "assault:havana:syndicate",
            "assault:las-villas:none",
            "assault:matanzas:none",
            "assault:oriente:none",
            "assault:santiago:26july",
            "remove",
            "remove:camaguey-city:police:2",
            "done-removal",
            "end-assault",
        ],
        &[
            "government:assault",
            "assault:havana:syndicate",
            "transfer",
            "ask:1:2",
        ],
    ] {
        let mut played = at_card_18();
        played.play(actions);
        let report = played.last();
        samples.push((played, report));
    }
    samples
}

/// `text` with each of its numbers in turn replaced by another.
fn wrong_numbers(text: &str) -> Vec<String> {
    let mut found = vec![];
    let digits = |c: char| c.is_ascii_digit();
    let mut from = 0;
    while let Some(start) = text[from..].find(digits).map(|at| at + from) {
        let end = text[start..]
            .find(|c| !digits(c))
            .map_or(text.len(), |at| at + start);
        // "26July" is a name.
        if !text[end..].starts_with("July") {
            let number: u32 = text[start..end].parse().unwrap();
            found.push(format!("{}{}{}", &text[..start], number + 1, &text[end..]));
        }
        from = end;
    }
    found
}

/// `text` with each place and faction it names in turn replaced by another.
fn wrong_names(text: &str, names: &[String]) -> Vec<String> {
    names
        .iter()
        .enumerate()
        .filter(|(_, name)| text.contains(name.as_str()))
        .map(|(nth, name)| text.replacen(name.as_str(), &names[(nth + 1) % names.len()], 1))
        .collect()
}

/// Every copy of `report` with one wrong number or name planted in it.
fn planted(report: &Report, names: &[String]) -> Vec<Report> {
    let mut found = vec![];
    let wrong = |text: &str| {
        let mut all = wrong_numbers(text);
        all.extend(wrong_names(text, names));
        all
    };
    let mut put = |with: &dyn Fn(&mut Report)| {
        let mut copy = report.clone();
        with(&mut copy);
        assert_ne!(copy, *report);
        found.push(copy);
    };
    for text in wrong(&report.headline) {
        put(&|r| r.headline = text.clone());
    }
    for text in report.summary.iter().flat_map(|text| wrong(text)) {
        put(&|r| r.summary = Some(text.clone()));
    }
    for (nth, name) in report.spaces.iter().enumerate() {
        for text in wrong_names(name, names) {
            put(&|r| r.spaces[nth] = text.clone());
        }
        put(&|r| drop(r.spaces.remove(nth)));
    }
    for (in_notes, articles) in [(false, &report.articles), (true, &report.notes)] {
        for (nth, article) in articles.iter().enumerate() {
            for text in wrong(&article.title) {
                put(&|r| {
                    let list = if in_notes {
                        &mut r.notes
                    } else {
                        &mut r.articles
                    };
                    list[nth].title = text.clone();
                });
            }
            for (line, text) in article.lines.iter().enumerate() {
                for text in wrong(text) {
                    put(&|r| {
                        let list = if in_notes {
                            &mut r.notes
                        } else {
                            &mut r.articles
                        };
                        list[nth].lines[line] = text.clone();
                    });
                }
                put(&|r| {
                    let list = if in_notes {
                        &mut r.notes
                    } else {
                        &mut r.articles
                    };
                    list[nth].lines.remove(line);
                });
            }
            if let Some(die) = article.die {
                put(&|r| {
                    let list = if in_notes {
                        &mut r.notes
                    } else {
                        &mut r.articles
                    };
                    list[nth].die = Some(die % 6 + 1);
                });
            }
        }
    }
    for nth in 0..report.standings.len() {
        put(&|r| r.standings[nth].resources.from += 1);
        put(&|r| r.standings[nth].resources.to += 1);
        put(&|r| r.standings[nth].score.from += 1);
        put(&|r| r.standings[nth].score.to += 1);
        put(&|r| r.standings[nth].margin.from += 1);
        put(&|r| r.standings[nth].margin.to += 1);
    }
    put(&|r| r.card += 1);
    put(&|r| r.complete = !r.complete);
    put(&|r| r.continues = !r.continues);
    put(&|r| r.recorded = Some("Event"));
    found
}

/// The reader bites: a wrong number, a wrong place or faction, or a sentence left out,
/// planted anywhere in a report of each kind, is found.
#[test]
fn a_planted_wrong_number_or_place_is_found() {
    let mut names: Vec<String> = Game::opening()
        .observe()
        .spaces
        .into_iter()
        .map(|space| space.name)
        .collect();
    names.extend(Faction::ALL.map(|faction| faction.name().to_owned()));
    let mut count = 0;
    for (played, report) in samples() {
        reader::check(&played, &report).unwrap();
        for wrong in planted(&report, &names) {
            assert!(
                reader::check(&played, &wrong).is_err(),
                "not found:\n{}\nin place of:\n{}",
                text(&wrong),
                text(&report)
            );
            count += 1;
        }
    }
    assert!(count > 500, "{count} planted");
}

/// Reads a report back. It takes what was done from the decisions and the positions, never
/// from the report's own code, and replays each sentence that moves something from the
/// position before, which must give the position after.
mod reader {
    use super::*;

    type Check = Result<(), String>;

    fn same<T: PartialEq + std::fmt::Debug>(what: &str, found: &T, expected: &T) -> Check {
        (found == expected)
            .then_some(())
            .ok_or_else(|| format!("{what}: {found:?}, not {expected:?}"))
    }

    fn resources(n: i32) -> String {
        format!("{n} Resource{}", if n == 1 { "" } else { "s" })
    }

    fn several(n: i32, one: &str, many: &str) -> String {
        format!("{n} {}", if n == 1 { one } else { many })
    }

    fn listing(parts: &[String]) -> String {
        match parts {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        }
    }

    /// What the `{}`s of `pattern` hold in `text`.
    fn scan<'a>(text: &'a str, pattern: &str) -> Option<Vec<&'a str>> {
        let mut literals = pattern.split("{}");
        let mut rest = text.strip_prefix(literals.next()?)?;
        let literals: Vec<&str> = literals.collect();
        let mut held = vec![];
        for (nth, literal) in literals.iter().enumerate() {
            let at = if nth + 1 == literals.len() {
                rest.len().checked_sub(literal.len())?
            } else {
                rest.find(literal)?
            };
            held.push(&rest[..at]);
            rest = rest[at..].strip_prefix(literal)?;
        }
        rest.is_empty().then_some(held)
    }

    fn number(text: &str) -> Result<i32, String> {
        text.parse().map_err(|_| format!("not a number: {text}"))
    }

    fn faction(name: &str) -> Result<Faction, String> {
        Faction::named(name).ok_or_else(|| format!("no faction {name}"))
    }

    type Pieces = BTreeMap<(String, usize, String, String), i32>;

    /// A relocated Guerrilla's destination name, faction, face and the Cash it carries.
    type Relocated = (String, Faction, State, u8);
    /// A committed Reprisal: its space name, any relocation, and whether a Terror or
    /// Sabotage marker was left to place before it (R 3.3.4).
    type ReprisalDone = (String, Option<Relocated>, bool);

    /// Directorio's Assassinate (R 4.4.3): its space, the piece it took, and the sentence that
    /// says who owns that piece's Cash now, if it held some that stayed on the map.
    type Assassinated = (String, (Faction, Kind, State), Option<String>);

    /// The piece that a Cash choice's id names, `government:police` or, for its group's n-th
    /// Cash holder, `government:police:<n>`.
    struct CashPiece {
        faction: Faction,
        kind: Kind,
        state: State,
        holder: Option<usize>,
    }

    impl CashPiece {
        fn named(parts: &[&str]) -> Self {
            let (kind, state) = cuba_libre_unfolded::removal_piece(parts[1]).unwrap();
            Self {
                faction: (Faction::ALL.into_iter().find(|f| f.slug() == parts[0])).unwrap(),
                kind,
                state,
                holder: parts.get(2).map(|n| n.parse().unwrap()),
            }
        }

        /// The Cash it holds in `space`.
        fn cash(&self, space: &Space) -> u8 {
            let group = (self.faction, self.kind, self.state);
            let mut held = (space.cash.iter()).filter(|c| (c.faction, c.kind, c.state) == group);
            held.nth(self.holder.unwrap() - 1).unwrap().cash
        }

        fn noun(&self) -> &'static str {
            match self.kind {
                Kind::Troops => "Troops",
                Kind::Police => "Police",
                _ => "Guerrilla",
            }
        }

        /// Where Cash given to it goes: "under Government's 2nd Troops holding Cash".
        fn under(&self) -> String {
            let nth = match self.holder {
                None | Some(1) => "",
                Some(2) => "2nd ",
                Some(3) => "3rd ",
                Some(n) => panic!("the {n}th holder of 4 Cash"),
            };
            let held = self.holder.map_or("", |_| " holding Cash");
            format!("under {}'s {nth}{}{held}", self.faction.name(), self.noun())
        }

        fn whose(&self) -> String {
            let face = match (self.kind, self.state) {
                (Kind::Guerrilla, State::Active) => " (Active)",
                (Kind::Guerrilla, _) => " (Underground)",
                _ => "",
            };
            format!("{}'s {}{face}", self.faction.name(), self.noun())
        }
    }

    /// A position: what a report's sentences move.
    #[derive(Debug, PartialEq)]
    struct Position {
        resources: [i32; 4],
        pieces: Pieces,
        support: BTreeMap<String, i32>,
        terror: BTreeMap<String, i32>,
        /// The economic centers with a Sabotage marker (R 3.3.4).
        sabotaged: std::collections::BTreeSet<String>,
        /// How many of an Attack's articles of each title were read, in the order taken.
        taken: BTreeMap<String, usize>,
    }

    impl Position {
        fn of(seen: &Observation) -> Self {
            let mut pieces = Pieces::new();
            for space in &seen.spaces {
                for p in &space.pieces {
                    *pieces
                        .entry(piece(&space.name, p.faction, p.kind, p.state))
                        .or_default() += i32::from(p.count);
                }
            }
            Self {
                taken: BTreeMap::new(),
                resources: seen.resources.map(i32::from),
                pieces,
                support: seen
                    .spaces
                    .iter()
                    .map(|s| (s.name.clone(), i32::from(s.support)))
                    .collect(),
                terror: seen
                    .spaces
                    .iter()
                    .map(|s| (s.name.clone(), i32::from(s.terror)))
                    .collect(),
                sabotaged: (seen.spaces.iter())
                    .filter(|s| s.sabotage)
                    .map(|s| s.name.clone())
                    .collect(),
            }
        }
        fn add(&mut self, space: &str, faction: Faction, kind: Kind, state: State, n: i32) {
            *self
                .pieces
                .entry(piece(space, faction, kind, state))
                .or_default() += n;
        }
        fn turn(&mut self, space: &str, owner: Faction, from: State, to: State, n: i32) {
            self.add(space, owner, Kind::Guerrilla, from, -n);
            self.add(space, owner, Kind::Guerrilla, to, n);
        }
        fn pay(&mut self, faction: Faction, n: i32) {
            self.resources[faction.index()] -= n;
        }
    }

    fn piece(
        space: &str,
        faction: Faction,
        kind: Kind,
        state: State,
    ) -> (String, usize, String, String) {
        (
            space.to_owned(),
            faction.index(),
            format!("{kind:?}"),
            format!("{state:?}"),
        )
    }

    /// "2 Active Guerrillas", "1 Police cube": how many of what, spelled right.
    fn group(text: &str) -> Result<(i32, Kind, State), String> {
        let (n, rest) = text.split_once(' ').ok_or("no group")?;
        let n = number(n)?;
        for (one, many, kind, state) in [
            ("Troop", "Troops", Kind::Troops, State::Ordinary),
            ("Police cube", "Police cubes", Kind::Police, State::Ordinary),
            ("Base", "Bases", Kind::Base, State::Ordinary),
            (
                "Active Guerrilla",
                "Active Guerrillas",
                Kind::Guerrilla,
                State::Active,
            ),
            (
                "Underground Guerrilla",
                "Underground Guerrillas",
                Kind::Guerrilla,
                State::Underground,
            ),
        ] {
            if rest == if n == 1 { one } else { many } {
                return Ok((n, kind, state));
            }
        }
        Err(format!("no group: {text}"))
    }

    const LEVELS: [&str; 5] = [
        "Active Opposition",
        "Passive Opposition",
        "Neutral",
        "Passive Support",
        "Active Support",
    ];

    fn level(name: &str) -> Result<i32, String> {
        LEVELS
            .iter()
            .position(|level| *level == name)
            .map(|at| at as i32 - 2)
            .ok_or_else(|| format!("no level {name}"))
    }

    /// What was asked and given from one faction to another, read from the decisions.
    #[derive(Default, Clone)]
    struct Between {
        asks: Vec<i32>,
        /// Each move, with the giver's and the recipient's balances around it.
        moves: Vec<[i32; 4]>,
        unmet: i32,
        withdrawn: i32,
        pending: Option<i32>,
    }

    struct CasinoAction {
        space: String,
        state: State,
        count: i32,
        closes: bool,
        effects: Vec<String>,
    }

    struct ConstructPayment {
        space: String,
        plan: String,
        effects: Vec<String>,
    }

    struct MarchMove {
        origin: String,
        destination: String,
        underground: i32,
        active: i32,
        activates: bool,
    }

    impl MarchMove {
        fn arrival(&self) -> (i32, i32) {
            if self.activates {
                (0, self.underground + self.active)
            } else {
                (self.underground, self.active)
            }
        }

        fn line(&self) -> String {
            let counts = match self.arrival() {
                (0, active) => format!("{active} Active"),
                (underground, 0) => format!("{underground} Underground"),
                (underground, active) => format!("{underground} Underground, {active} Active"),
            };
            format!("{} → {} · {counts}", self.origin, self.destination)
        }
    }

    type GarrisonMoves = (i32, Vec<(String, String, u8, u8)>);
    type SweepMoves = (i32, Vec<String>, Vec<(String, String, u8)>);

    /// Muscle (#558): the kind, the destination with its cubes before, and each origin
    /// with the cubes it gave and those it had before.
    type CubesMoved = (Kind, String, i32, Vec<(String, i32, i32)>);

    /// Bribe (#559): its space, Syndicate's Resources before, and each group it affected
    /// with whether it was removed.
    type Bribed = (String, i32, Vec<(Faction, Kind, State, i32, bool)>);

    /// What the decisions of a span did, in order.
    /// What the decisions did in one Attack space.
    #[derive(Default)]
    struct Attacked {
        city: String,
        paid: bool,
        /// The face, or None for Ambush, with the attackers there and how many turned Active.
        resolution: Option<(Option<u8>, i32, i32)>,
        targets: Vec<(Faction, Kind, State)>,
        /// Whether a 1 or an Ambush placed a Guerrilla, once that is settled.
        goods: Option<bool>,
    }

    #[derive(Default)]
    struct Done {
        transfers: Vec<((Faction, Faction), Between)>,
        spaces: Vec<String>,
        /// The spaces the Operation was executed in, with the payer's balance before.
        executed: Vec<(String, i32)>,
        /// Train (#550): paid spaces `(space, balance_before, troops, police)`, optional
        /// Base exchange `(space, troops, police)`, and Civic Action steps
        /// `(space, balance_before, removed_terror, support_from, support_to)`.
        train_places: Vec<(String, i32, u8, u8)>,
        train_base: Option<(String, u8, u8)>,
        train_civic: Vec<(String, i32, bool, i8, i8)>,
        /// Garrison (#551): committed movement `(balance_before, moves)` with each
        /// `(origin_name, destination_name, troops, police)`, EC Activations
        /// `(space, activated)`, and optional free Assault `(space, removed)`.
        garrison_moves: Option<GarrisonMoves>,
        garrison_activations: Vec<(String, Vec<(Faction, u8)>)>,
        garrison_assault: Option<(String, Vec<(Faction, u8)>)>,
        /// Sweep (#552): committed `(balance_before, destinations, moves)` and Activations.
        sweep_moves: Option<SweepMoves>,
        sweep_activations: Vec<(String, Vec<(Faction, u8)>)>,
        /// The Casino effects of this Construct's payments, keyed by space.
        constructed: Vec<ConstructPayment>,
        casino_management: Vec<CasinoAction>,
        /// Those of an Assault in which no piece changed.
        unchanged: Vec<String>,
        removers: Vec<Faction>,
        rallies: Vec<(Faction, String, Option<i32>)>,
        manifesto_decisions: Vec<(Faction, Option<String>)>,
        /// The Twelve's shaded Event: the space and the mix its id names.
        /// The Event's return: its space and group ids, or no space and none when no
        /// Guerrilla was on the map (R 5.1.3).
        twelve: Option<(Option<String>, Vec<String>)>,
        /// Unshaded Fangio (card 21): the City shifted, from/to support and 26July presence.
        fangio_shift: Option<(String, i8, i8, bool)>,
        kidnapped: Option<(String, Faction)>,
        march: Vec<(Vec<MarchMove>, u8)>,
        infiltrate: Option<(String, Kind, bool)>,
        /// Subvert (R 4.4.1): the Province, its level and Population, and Directorio's
        /// Resources before it.
        subvert: Option<(String, i8, u8, u8)>,
        /// Transport (R 4.2.1): origin space name, destination space name, and Troop count.
        transport: Option<(String, String, u8)>,
        /// Air Strike (R 4.2.2): space name, struck faction and target slug.
        air_strike: Option<(String, Faction, String)>,
        /// Reprisal (R 4.2.3): space name and any relocated Guerrilla's destination
        /// name, faction and face.
        reprisal: Option<ReprisalDone>,
        /// The piece that Assassinate has chosen, then what it did.
        assassinate_target: Option<CashPiece>,
        assassinated: Option<Assassinated>,
        /// Each voluntary Cash transfer (R 4.5.2), in words.
        cash_moved: Vec<String>,
        /// Where the Cash of each holder that its own faction removed went, in words.
        cash_returned: Vec<String>,
        attacks: Vec<Attacked>,
        shaded: bool,
        granted: Option<Faction>,
        /// The beneficiary of a Rally that ended in no space.
        no_rally: Option<Faction>,
        /// 26July went back, withdrawing its request to this giver if it had one.
        back: Option<Option<Faction>>,
        /// Government went back from card 17's Limited Assault (#524), not 26July.
        /// Syndicate went back from card 17's Construct (#525), not 26July.
        passed: Option<[i32; 2]>,
        /// Profit's commit (R 4.5.1): the sentences its selection, seen before the
        /// commit, calls for; the space of each Casino it closes; Syndicate's gain.
        profit: Option<(Vec<String>, Vec<String>, i32)>,
        muscle: Option<CubesMoved>,
        bribe: Option<Bribed>,
        /// Shaded Fangio's commit (Card 21): the sentences its selection calls for, and
        /// the space of each closed Casino it opens.
        fangio_shaded: Option<(Vec<String>, Vec<String>)>,
        /// Any faction's Launder (#806, #807): the space, the sentences of the marker that left,
        /// and what its free Operation did.
        launder: Option<(String, Vec<String>)>,
        free: Option<Box<Done>>,
        /// Whom it asked for Cash to launder, and the sentence of each answer (R 2.3.6, #808).
        cash_requests: Vec<(Faction, Option<String>)>,
        /// What a faction paid for before a Launder: what it is, the balance before, and who paid.
        ahead: Vec<(String, i32, Faction)>,
        /// The article of each that it resolved afterwards, and its cost.
        early: Vec<(String, u8)>,
    }

    /// Where any Launder stands while one is open.
    fn open_launder(seen: &Observation) -> Option<LaunderPhase> {
        let phase = seen.launder.as_ref()?.phase;
        (phase != LaunderPhase::Done).then_some(phase)
    }

    /// Whether the decision at `seen` belongs to the free Operation of a Launder.
    fn laundering(seen: &Observation) -> bool {
        open_launder(seen) == Some(LaunderPhase::Playing)
    }

    /// What a space or Operation that `seen` has paid for and not resolved is, as the report
    /// names its payment and then its article, its cost, and who paid.
    fn paid_ahead(seen: &Observation) -> Option<(String, String, u8, Faction)> {
        // R 6.3.1.
        let cost = match seen.alliance {
            UsAlliance::Firm => 2,
            UsAlliance::Reluctant => 3,
            UsAlliance::Embargoed => 4,
        };
        let name = |id: &String| {
            let space = seen.spaces.iter().find(|space| space.id == *id);
            space.unwrap().name.clone()
        };
        if let Some(space) = &seen.assault_ahead {
            return Some((
                name(space),
                format!("Assault in {}", name(space)),
                cost,
                Faction::Government,
            ));
        }
        if let Some(space) = &seen.construct_ahead {
            return Some((
                name(space),
                format!("Construct in {}", name(space)),
                5,
                Faction::Syndicate,
            ));
        }
        if let Some(rally) = &seen.paid_rally
            && let Some(space) = &rally.ahead
        {
            return Some((
                name(space),
                format!("{} Rallies in {}", rally.faction.name(), name(space)),
                1,
                rally.faction,
            ));
        }
        if let Some(terror) = &seen.terror
            && let Some(space) = &terror.ahead
        {
            return Some((
                name(space),
                format!("Terror in {}", name(space)),
                1,
                terror.faction,
            ));
        }
        if let Some(march) = &seen.march {
            let plan = serde_json::to_value(march).unwrap();
            let paid_dests: Vec<String> = plan["paid_destinations"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            if !paid_dests.is_empty() {
                let spaces: Vec<String> = paid_dests.iter().map(name).collect();
                return Some((
                    spaces.join(", "),
                    "March".into(),
                    paid_dests.len() as u8,
                    march.faction(),
                ));
            }
        }
        let placing = seen.train.as_ref().and_then(|train| train.placing.as_ref());
        if let Some(placing) = placing.filter(|placing| placing.paid) {
            let space = name(&placing.space);
            return Some((
                space.clone(),
                format!("Train in {space}"),
                cost,
                Faction::Government,
            ));
        }
        if let Some(garrison) = &seen.garrison
            && !garrison.moved
            && garrison.paid.is_some()
        {
            return Some((
                "Garrison".into(),
                "Garrison movement".into(),
                cost,
                Faction::Government,
            ));
        }
        let sweep = seen.sweep.as_ref().filter(|sweep| !sweep.moved);
        let sweep = sweep.filter(|sweep| sweep.paid.is_some())?;
        let spaces: Vec<String> = sweep.destinations.iter().map(name).collect();
        let cost = cost * spaces.len() as u8;
        Some((
            spaces.join(", "),
            "Sweep movement".into(),
            cost,
            Faction::Government,
        ))
    }

    fn request(seen: &Observation) -> Option<(Faction, Faction)> {
        match seen.transfer {
            Some(Transfer::Authorizing {
                giver, recipient, ..
            }) => Some((giver, recipient)),
            _ => None,
        }
    }

    impl Done {
        fn between(&mut self, pair: (Faction, Faction), reuse: bool) -> &mut Between {
            if reuse && let Some(at) = self.transfers.iter().rposition(|(known, _)| *known == pair)
            {
                return &mut self.transfers[at].1;
            }
            self.transfers.push((pair, Between::default()));
            &mut self.transfers.last_mut().unwrap().1
        }
        fn at(&mut self, space: &str) {
            if !self.spaces.iter().any(|known| known == space) {
                self.spaces.push(space.to_owned());
            }
        }
        fn of(seen: &[Observation], decisions: &[(Faction, String)], continues: bool) -> Self {
            let mut done = Self::default();
            for (nth, (owner, action)) in decisions.iter().enumerate() {
                let (seen, next) = (&seen[nth], &seen[nth + 1]);
                let parts: Vec<&str> = action.split(':').collect();
                if !laundering(seen) && !laundering(next) {
                    match (paid_ahead(seen), paid_ahead(next)) {
                        (None, Some((what, _, _, payer))) => {
                            let balance = seen.resources[payer.index()];
                            done.ahead.push((what, balance.into(), payer));
                        }
                        (Some((_, title, cost, _)), None) => done.early.push((title, cost)),
                        _ => {}
                    }
                }
                let spent = |seen: &Observation| {
                    let launder = seen.launder.as_ref().filter(|launder| launder.spent);
                    launder.and_then(|launder| launder.cash.clone())
                };
                if let (None, Some(cash)) = (spent(seen), spent(next)) {
                    let space = seen.spaces.iter().find(|s| s.id == cash.from.space);
                    let space = space.unwrap().name.clone();
                    let piece = match cash.from.kind {
                        Kind::Troops => "Troops",
                        Kind::Police => "Police",
                        _ => "Guerrilla",
                    };
                    done.at(&space);
                    let sentences = vec![
                        format!(
                            "1 Cash leaves {}'s {piece} to pay for a free Limited Operation.",
                            cash.from.faction.name()
                        ),
                        format!(
                            "Cash Available {} → {}.",
                            seen.cash_available, next.cash_available
                        ),
                    ];
                    done.launder = Some((space, sentences));
                }
                let asked = seen.launder.as_ref().and_then(|launder| launder.asked);
                match (asked, parts.as_slice()) {
                    (_, ["launder", "ask", slug]) => {
                        let named = |faction: &Faction| faction.slug() == *slug;
                        let of = Faction::ALL.into_iter().find(named).unwrap();
                        done.cash_requests.push((of, None));
                    }
                    (Some(asked), ["launder", ..] | ["withdraw-request"]) => {
                        let (owner, asker) = (owner.name(), seen.executing.unwrap().name());
                        let answer = match &parts[..] {
                            ["launder", "cash", ..] => format!("{owner} agrees to spend 1 Cash."),
                            ["launder", "decline"] => format!("{owner} declines to spend Cash."),
                            _ => format!("{asker} withdraws its request."),
                        };
                        done.cash_requests.retain(|(_, answer)| answer.is_some());
                        done.cash_requests.push((asked, Some(answer)));
                        continue;
                    }
                    _ => {}
                }
                let steps = [
                    "train",
                    "garrison",
                    "sweep",
                    "assault",
                    "paid-rally",
                    "march",
                    "attack",
                    "terror",
                ];
                let free = laundering(seen) && steps.contains(&parts[0]);
                let done = if free {
                    &mut **done.free.get_or_insert_default()
                } else {
                    &mut done
                };
                let name = |id: &str| -> String {
                    seen.spaces
                        .iter()
                        .find(|s| s.id == id)
                        .unwrap_or_else(|| panic!("no space {id}"))
                        .name
                        .clone()
                };
                let held = |f: Faction| i32::from(seen.resources[f.index()]);
                let holds = |f: Faction| i32::from(next.resources[f.index()]);
                let moving = |(g, r): (Faction, Faction)| [held(g), holds(g), held(r), holds(r)];
                let transfer = seen
                    .choices
                    .iter()
                    .find(|c| c.action() == action)
                    .and_then(Choice::transfer);
                let group_transfers = seen.executing != Some(Faction::Syndicate);
                match (parts[0], transfer) {
                    (_, Some(TransferChoice::Ask { giver, amount })) => {
                        let told = done.between((giver, seen.executing.unwrap()), group_transfers);
                        told.asks.push(amount.into());
                        told.pending = Some(amount.into());
                    }
                    (_, Some(TransferChoice::Give { recipient, amount })) if amount > 0 => {
                        let pair = (seen.executing.unwrap(), recipient);
                        done.between(pair, group_transfers).moves.push(moving(pair));
                    }
                    ("decline", _) | (_, Some(TransferChoice::Authorize { .. })) => {
                        let pair = request(seen).unwrap();
                        let told = done.between(pair, true);
                        told.pending = None;
                        if matches!(transfer, Some(TransferChoice::Authorize { amount }) if amount > 0)
                        {
                            told.moves.push(moving(pair));
                        } else {
                            told.unmet += 1;
                        }
                    }
                    ("march", _)
                        if matches!(action.as_str(), "march:finish" | "march:resolve-plan") =>
                    {
                        let plan = serde_json::to_value(seen.march.as_ref().unwrap()).unwrap();
                        let already_paid: std::collections::BTreeSet<&str> = plan["resolved"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|group| group["moved"]["destination"].as_str().unwrap())
                            .chain(
                                plan["paid_destinations"]
                                    .as_array()
                                    .into_iter()
                                    .flatten()
                                    .filter_map(|v| v.as_str()),
                            )
                            .collect();
                        let mut paid_destinations = std::collections::BTreeSet::new();
                        let groups: Vec<MarchMove> = plan["groups"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|group| {
                                let origin = group["origin"].as_str().unwrap();
                                let destination = group["destination"].as_str().unwrap();
                                let space = seen
                                    .spaces
                                    .iter()
                                    .find(|space| space.id == destination)
                                    .unwrap();
                                let underground = group["count"][0].as_i64().unwrap() as i32;
                                let active = group["count"][1].as_i64().unwrap() as i32;
                                let cubes: i32 = space
                                    .pieces
                                    .iter()
                                    .filter(|piece| {
                                        matches!(piece.kind, Kind::Troops | Kind::Police)
                                    })
                                    .map(|piece| i32::from(piece.count))
                                    .sum();
                                let ec =
                                    space.terrain == cuba_libre_unfolded::Terrain::EconomicCenter;
                                if !free && !ec && !already_paid.contains(destination) {
                                    paid_destinations.insert(destination);
                                }
                                MarchMove {
                                    origin: name(origin),
                                    destination: name(destination),
                                    underground,
                                    active,
                                    activates: (ec || space.support > 0)
                                        && underground + active + cubes > 3,
                                }
                            })
                            .collect();
                        for group in &groups {
                            done.at(&group.destination);
                        }
                        if !groups.is_empty() {
                            done.march.push((groups, paid_destinations.len() as u8));
                        }
                    }
                    ("infiltrate", _) if let ["infiltrate", id, procedure] = parts.as_slice() => {
                        let target = seen.spaces.iter().find(|space| space.id == *id).unwrap();
                        let cube = if target.pieces.iter().any(|piece| {
                            piece.faction == Faction::Government && piece.kind == Kind::Police
                        }) {
                            Kind::Police
                        } else {
                            Kind::Troops
                        };
                        done.at(&target.name);
                        done.infiltrate =
                            Some((target.name.clone(), cube, *procedure == "replace"));
                    }
                    ("subvert", _)
                        if let ["subvert", id] = parts.as_slice()
                            && *id != "cancel" =>
                    {
                        let target = seen.spaces.iter().find(|space| space.id == *id).unwrap();
                        done.at(&target.name);
                        done.subvert = Some((
                            target.name.clone(),
                            target.support,
                            target.population,
                            seen.resources[Faction::Directorio.index()],
                        ));
                    }
                    ("directorio", _)
                        if let ["directorio", "assassinate", step, rest @ ..] =
                            parts.as_slice() =>
                    {
                        if *step == "target" {
                            done.assassinate_target = Some(CashPiece::named(rest));
                        }
                        // A piece that holds Cash leaves once its Cash has a place (R 4.5.2):
                        // under another piece here, or, if its owner removes it, under one of
                        // Directorio's Guerrillas (R 4.4.3).
                        let receiver = matches!((*step, rest), ("cash" | "commandeer", [_, _, ..]))
                            .then(|| CashPiece::named(rest));
                        if let Some(target) = &done.assassinate_target
                            && (receiver.is_some()
                                || (*step == "target" && target.holder.is_none()))
                        {
                            // A report may begin after the space was chosen: it is where the
                            // piece leaves.
                            let mut left = seen.spaces.iter().zip(&next.spaces);
                            let left = left.find(|(was, is)| was.pieces != is.pieces);
                            let (space, _) = left.expect("the target leaves");
                            let cash = receiver.map(|to| {
                                format!(
                                    "{} owns {} Cash. It goes {}.",
                                    to.faction.name(),
                                    target.cash(space),
                                    to.under(),
                                )
                            });
                            let piece = (target.faction, target.kind, target.state);
                            done.assassinated = Some((space.name.clone(), piece, cash));
                            done.at(&space.name);
                        }
                    }
                    ("cash-transfer", _)
                        if let ["cash-transfer", id, pieces @ ..] = parts.as_slice() =>
                    {
                        let to = pieces.iter().position(|part| *part == "to").unwrap();
                        let space = seen.spaces.iter().find(|s| s.id == *id).unwrap();
                        let from = CashPiece::named(&pieces[..to]);
                        let rest = &pieces[to + 1..];
                        let (to_parts, amount) =
                            match rest.iter().position(|part| *part == "amount") {
                                Some(at) => (&rest[..at], rest[at + 1].parse::<u8>().unwrap()),
                                None => (rest, from.cash(space)),
                            };
                        let to = CashPiece::named(to_parts);
                        let still = if from.faction == to.faction {
                            "still "
                        } else {
                            ""
                        };
                        done.at(&space.name);
                        done.cash_moved.push(format!(
                            "{}: {} Cash goes from {} to {}, {} {still}owns it.",
                            space.name,
                            amount,
                            from.whose(),
                            to.whose(),
                            to.faction.name(),
                        ));
                    }
                    ("transport", _)
                        if let ["transport", "move", dest_id, n] = parts.as_slice() =>
                    {
                        let origin_id = seen
                            .transport
                            .as_ref()
                            .and_then(|t| t.origin.as_deref())
                            .unwrap();
                        let origin = seen.spaces.iter().find(|s| s.id == origin_id).unwrap();
                        let dest = seen.spaces.iter().find(|s| s.id == *dest_id).unwrap();
                        let troops: u8 = n.parse().unwrap();
                        done.at(&origin.name);
                        done.at(&dest.name);
                        done.transport = Some((origin.name.clone(), dest.name.clone(), troops));
                    }
                    ("air-strike", _)
                        if let ["air-strike", "strike", space_id, faction, target] =
                            parts.as_slice() =>
                    {
                        let space = seen.spaces.iter().find(|s| s.id == *space_id).unwrap();
                        let faction = [Faction::M26, Faction::Directorio, Faction::Syndicate]
                            .into_iter()
                            .find(|f| f.slug() == *faction)
                            .unwrap();
                        done.at(&space.name);
                        done.air_strike = Some((space.name.clone(), faction, (*target).to_owned()));
                    }
                    ("reprisal", _) if let ["reprisal", "here", space_id] = parts.as_slice() => {
                        let space = seen.spaces.iter().find(|s| s.id == *space_id).unwrap();
                        done.at(&space.name);
                        done.reprisal =
                            Some((space.name.clone(), None, seen.marker_supply.available > 0));
                    }
                    ("reprisal", _)
                        if let ["reprisal", "move", dest_id, faction, face, held @ ..] =
                            parts.as_slice() =>
                    {
                        // A holder of n Cash is chosen as `…:cash:<n>` (R 4.5.2).
                        let cash: u8 = match held {
                            [] => 0,
                            ["cash", n] => n.parse().unwrap(),
                            other => panic!("unknown Reprisal relocation tail {other:?}"),
                        };
                        let space_id = seen
                            .reprisal
                            .as_ref()
                            .and_then(|r| r.space.as_deref())
                            .unwrap();
                        let space = seen.spaces.iter().find(|s| s.id == space_id).unwrap();
                        let dest = seen.spaces.iter().find(|s| s.id == *dest_id).unwrap();
                        let faction = [Faction::M26, Faction::Directorio, Faction::Syndicate]
                            .into_iter()
                            .find(|f| f.slug() == *faction)
                            .unwrap();
                        let state = match *face {
                            "active" => State::Active,
                            _ => State::Underground,
                        };
                        done.at(&space.name);
                        done.at(&dest.name);
                        done.reprisal = Some((
                            space.name.clone(),
                            Some((dest.name.clone(), faction, state, cash)),
                            seen.marker_supply.available > 0,
                        ));
                    }
                    // Back to the Launder withdraws a request and undoes nothing else.
                    ("back-to-choice", _) if laundering(seen) => {
                        if let Some(asked) = request(seen) {
                            let told = done.between(asked, true);
                            told.pending = None;
                            told.withdrawn += 1;
                        }
                    }
                    ("back-to-choice", _) => {
                        // Back is offered only before the first Operation effect. A
                        // transfer is not one in a Limited Operation, and what moved
                        // stays told: a Resource transfer is never erased (R 1.5.1; #530).
                        let giver = request(seen).map(|(giver, _)| giver);
                        let mut moved: Vec<_> = std::mem::take(&mut done.transfers)
                            .into_iter()
                            .filter(|(_, told)| !told.moves.is_empty())
                            .collect();
                        for (_, told) in &mut moved {
                            told.pending = None;
                        }
                        *done = Self::default();
                        done.transfers = moved;
                        done.back = continues.then_some(giver);
                    }
                    ("withdraw-request", _) => {
                        let told = done.between(request(seen).unwrap(), true);
                        told.pending = None;
                        told.withdrawn += 1;
                    }
                    ("pass", _) => done.passed = Some([held(Faction::M26), holds(Faction::M26)]),
                    ("government", _) if parts[1] == "pass" => {
                        let g = Faction::Government;
                        done.passed = Some([held(g), holds(g)]);
                    }
                    ("syndicate", _) if parts[1] == "pass" => {
                        let s = Faction::Syndicate;
                        done.passed = Some([held(s), holds(s)]);
                    }
                    ("directorio", _) if parts[1] == "pass" => {
                        let d = Faction::Directorio;
                        done.passed = Some([held(d), holds(d)]);
                    }
                    ("kidnap", _) if parts.get(1) == Some(&"roll") => {
                        let stakes = seen.kidnap_stakes.as_ref().unwrap();
                        let place = name(&stakes.space);
                        done.at(&place);
                        done.kidnapped = Some((place, stakes.target));
                    }
                    ("attack", _) if parts.len() > 1 && parts[1] != "finish" => {
                        let attack = next.attack.as_ref().expect("an open Attack");
                        let attacked = attack.spaces().last().expect("a paid space");
                        let city = name(&attacked.space);
                        done.at(&city);
                        if done.attacks.last().is_none_or(|told| told.city != city) {
                            done.attacks.push(Attacked {
                                city: city.clone(),
                                ..Attacked::default()
                            });
                        }
                        let told = done.attacks.last_mut().unwrap();
                        let hidden = |view: &Observation| {
                            let space = view.spaces.iter().find(|s| s.id == attacked.space);
                            let own = (*owner, Kind::Guerrilla, State::Underground);
                            let own = space.unwrap().pieces.iter().filter(|g| g.piece() == own);
                            own.map(|g| i32::from(g.count)).sum::<i32>()
                        };
                        match parts.as_slice() {
                            ["attack", how @ ("roll" | "ambush")] => {
                                let face = attacked.result.as_ref().unwrap().face;
                                let space = seen.spaces.iter().find(|s| s.id == attacked.space);
                                let own = space.unwrap().pieces.iter();
                                let own = own
                                    .filter(|g| (g.faction, g.kind) == (*owner, Kind::Guerrilla));
                                let n = own.map(|g| i32::from(g.count)).sum();
                                let turned = if *how == "roll" { hidden(seen) } else { 1 };
                                told.resolution = Some((face, n, turned));
                            }
                            ["attack", "remove", faction, piece] => {
                                let faction =
                                    Faction::ALL.into_iter().find(|f| f.slug() == *faction);
                                let (kind, state) = match *piece {
                                    "troops" => (Kind::Troops, State::Ordinary),
                                    "police" => (Kind::Police, State::Ordinary),
                                    "base" => (Kind::Base, State::Ordinary),
                                    "underground" => (Kind::Guerrilla, State::Underground),
                                    "active" => (Kind::Guerrilla, State::Active),
                                    "open-casino" => (Kind::Casino, State::Open),
                                    other => panic!("unexpected Attack target {other}"),
                                };
                                told.targets.push((faction.unwrap(), kind, state));
                            }
                            ["attack", "place-none"] => told.goods = Some(false),
                            ["attack", "remove-no-more" | "place"] => {}
                            ["attack", id] if attacked.space == *id => {
                                told.paid = true;
                                done.executed.push((city, held(*owner)));
                            }
                            _ => panic!("unexpected Attack step {parts:?}"),
                        }
                        let supply = |view: &Observation| {
                            view.available
                                .iter()
                                .filter(|g| g.faction == *owner && g.kind == Kind::Guerrilla)
                                .map(|g| g.count)
                                .sum::<u8>()
                        };
                        if supply(next) < supply(seen) {
                            told.goods = Some(true);
                        }
                    }
                    ("terror", _) if parts.len() > 1 && parts[1] != "finish" => {
                        done.at(&name(parts[1]));
                        done.executed.push((name(parts[1]), held(*owner)));
                    }
                    ("assault", _) => {
                        let here = name(parts[1]);
                        done.at(&here);
                        done.executed
                            .push((here.clone(), held(Faction::Government)));
                        if parts[2] == "none" {
                            done.unchanged.push(here);
                        }
                    }
                    ("garrison", _) => match parts.as_slice() {
                        ["garrison", "commit-moves"] => {
                            if let Some(after_g) = &next.garrison
                                && after_g.paid.is_some()
                            {
                                let moves: Vec<(String, String, u8, u8)> = after_g
                                    .moves
                                    .iter()
                                    .map(|m| {
                                        let dest = name(&m.destination);
                                        done.at(&dest);
                                        (name(&m.origin), dest, m.troops, m.police)
                                    })
                                    .collect();
                                done.garrison_moves = Some((held(Faction::Government), moves));
                            }
                        }
                        ["garrison", "activate", _, _] => {
                            if let Some(after_g) = &next.garrison
                                && let Some(act) = after_g.activations.last()
                            {
                                let here = name(&act.space);
                                done.at(&here);
                                done.garrison_activations
                                    .push((here, act.activated.clone()));
                            }
                        }
                        ["garrison", "assault", _, _] => {
                            if let Some(outcome) = next
                                .garrison
                                .as_ref()
                                .and_then(|g| g.assault_outcome.as_ref())
                            {
                                let here = name(&outcome.space);
                                done.at(&here);
                                done.garrison_assault = Some((here, outcome.removed.clone()));
                            }
                        }
                        _ => {}
                    },
                    ("sweep", _) => match parts.as_slice() {
                        ["sweep", "commit"] => {
                            if let Some(after_s) = &next.sweep
                                && after_s.paid.is_some()
                            {
                                let destinations: Vec<String> = after_s
                                    .destinations
                                    .iter()
                                    .map(|id| {
                                        let d = name(id);
                                        done.at(&d);
                                        d
                                    })
                                    .collect();
                                let moves: Vec<(String, String, u8)> = after_s
                                    .moves
                                    .iter()
                                    .map(|m| (name(&m.origin), name(&m.destination), m.troops))
                                    .collect();
                                done.sweep_moves =
                                    Some((held(Faction::Government), destinations, moves));
                            }
                        }
                        ["sweep", "activate", _, _] => {
                            if let Some(after_s) = &next.sweep
                                && let Some(act) = after_s.activations.last()
                            {
                                let here = name(&act.space);
                                done.at(&here);
                                done.sweep_activations.push((here, act.activated.clone()));
                            }
                        }
                        _ => {}
                    },
                    ("train", _) => match parts.as_slice() {
                        ["train", "select", space] => {
                            let before_len = seen.train.as_ref().map_or(0, |t| t.paid.len());
                            if next
                                .train
                                .as_ref()
                                .is_some_and(|t| t.paid.len() > before_len)
                            {
                                let here = name(space);
                                done.at(&here);
                                done.train_places
                                    .push((here, held(Faction::Government), 0, 0));
                            }
                        }
                        ["train", "place", "confirm"] => {
                            if let Some(placing) =
                                seen.train.as_ref().and_then(|t| t.placing.as_ref())
                            {
                                let here = name(&placing.space);
                                done.at(&here);
                                done.train_places.push((
                                    here,
                                    held(Faction::Government),
                                    placing.troops,
                                    placing.police,
                                ));
                            }
                        }
                        ["train", "base", "mix", ..] | ["train", "base", "commit"] => {
                            if seen
                                .train
                                .as_ref()
                                .and_then(|t| t.base_outcome.as_ref())
                                .is_none()
                                && let Some(outcome) =
                                    next.train.as_ref().and_then(|t| t.base_outcome.as_ref())
                            {
                                let here = name(&outcome.space);
                                done.at(&here);
                                done.train_base = Some((here, outcome.troops, outcome.police));
                            }
                        }
                        ["train", "civic", "space", _] | ["train", "civic", "step"] => {
                            if let Some(civic) =
                                next.train.as_ref().and_then(|t| t.civic_action.as_ref())
                                && let Some(step) = civic.steps.last()
                            {
                                let here = name(&civic.space);
                                done.at(&here);
                                done.train_civic.push((
                                    here,
                                    held(Faction::Government),
                                    step.removed_terror,
                                    step.support_from,
                                    step.support_to,
                                ));
                            }
                        }
                        _ => {}
                    },
                    ("profit", _) if parts.get(1) == Some(&"commit") => {
                        let profit = seen.profit.as_ref().unwrap();
                        let mut lines = vec![];
                        for placement in &profit.placements {
                            let here = name(&placement.space);
                            done.at(&here);
                            // R 4.5.2: the holder's faction owns the Cash.
                            let kind = match placement.kind {
                                Kind::Troops => "Troops",
                                Kind::Police => "Police",
                                _ => "Guerrilla",
                            };
                            let holder = placement
                                .holder
                                .map_or(String::new(), |_| " holding Cash".to_owned());
                            let nth = match placement.holder {
                                Some(n @ 2..) => format!(
                                    "{n}{} ",
                                    if n == 2 {
                                        "nd"
                                    } else if n == 3 {
                                        "rd"
                                    } else {
                                        "th"
                                    }
                                ),
                                _ => String::new(),
                            };
                            let owner = placement.faction.name();
                            lines.push(format!(
                                "{here}: 1 Cash under {owner}'s {nth}{kind}{holder}, {owner} owns it."
                            ));
                        }
                        // R 4.5.1: each Casino closed and Syndicate Cash removed is +3,
                        // to at most 49.
                        let mut closed = vec![];
                        for item in &profit.closings {
                            let here = name(&item.space);
                            done.at(&here);
                            lines.push(match item.target {
                                CloseTarget::Casino => {
                                    closed.push(here.clone());
                                    format!("{here}: 1 open Casino closed.")
                                }
                                CloseTarget::Cash { state, holder } => {
                                    let face = if state == State::Active { "Active" } else { "Underground" };
                                    let nth = match holder {
                                        1 => String::new(),
                                        2 => "2nd ".into(),
                                        3 => "3rd ".into(),
                                        n => format!("{n}th "),
                                    };
                                    let holding = if holder == 1 { "" } else { " holding Cash" };
                                    format!(
                                        "{here}: 1 Syndicate Cash removed from its {nth}{face} Guerrilla{holding}, to Available."
                                    )
                                }
                            });
                        }
                        let syndicate = i32::from(seen.resources[Faction::Syndicate.index()]);
                        let gain = (3 * profit.closings.len() as i32).min(49 - syndicate);
                        if gain > 0 {
                            lines.push(format!(
                                "Syndicate gains {}, {syndicate} → {}.",
                                resources(gain),
                                syndicate + gain
                            ));
                        }
                        let cash = profit.placements.len() as i32
                            - profit
                                .closings
                                .iter()
                                .filter(|i| i.target != CloseTarget::Casino)
                                .count() as i32;
                        if cash != 0 {
                            lines.push(format!(
                                "Cash Available {} → {}.",
                                seen.cash_available,
                                i32::from(seen.cash_available) - cash
                            ));
                        }
                        assert_eq!(
                            i32::from(seen.cash_available) - i32::from(next.cash_available),
                            cash
                        );
                        done.profit = Some((lines, closed, gain));
                    }
                    ("muscle", _) if parts.get(1) == Some(&"commit") => {
                        let muscle = seen.muscle.as_ref().unwrap();
                        let to = muscle.destination.as_deref().unwrap();
                        // R 4.5.3: Police to a City, Troops to a Province or an economic center.
                        let city = seen
                            .spaces
                            .iter()
                            .any(|s| s.id == to && s.terrain == Terrain::City);
                        let kind = if city { Kind::Police } else { Kind::Troops };
                        let had = |id: &str| -> i32 {
                            seen.spaces
                                .iter()
                                .filter(|s| s.id == id)
                                .flat_map(|s| &s.pieces)
                                .filter(|p| p.faction == Faction::Government && p.kind == kind)
                                .map(|p| i32::from(p.count))
                                .sum()
                        };
                        let from: Vec<_> = muscle
                            .from
                            .iter()
                            .map(|f| (name(&f.space), i32::from(f.count), had(&f.space)))
                            .collect();
                        for (here, ..) in &from {
                            done.at(here);
                        }
                        done.at(&name(to));
                        done.muscle = Some((kind, name(to), had(to), from));
                    }
                    ("bribe", _) if parts.get(1) == Some(&"commit") => {
                        let bribe = seen.bribe.as_ref().unwrap();
                        let here = name(bribe.space.as_deref().unwrap());
                        done.at(&here);
                        let bribed = bribe
                            .pieces
                            .iter()
                            .map(|p| {
                                let removed = p.effect == cuba_libre_unfolded::BribeEffect::Remove;
                                (p.faction, p.kind, p.state, i32::from(p.count), removed)
                            })
                            .collect();
                        done.bribe = Some((here, i32::from(seen.resources[3]), bribed));
                    }
                    ("fangio", _)
                        if parts.get(1) == Some(&"shaded") && parts.get(2) == Some(&"commit") =>
                    {
                        let fangio = seen
                            .fangio_shaded
                            .as_ref()
                            .expect("shaded Fangio is open before commit");
                        let mut lines = vec![];
                        let mut opened = vec![];
                        let mut cash = 0i32;
                        for effect in &fangio.selections {
                            let here = name(effect.space());
                            done.at(&here);
                            match effect {
                                cuba_libre_unfolded::ShadedEffect::OpenCasino { .. } => {
                                    opened.push(here.clone());
                                    lines.push(format!("{here}: 1 closed Casino opened."));
                                }
                                cuba_libre_unfolded::ShadedEffect::PlaceCash(p) => {
                                    cash += 1;
                                    lines.push(format!("{}.", p.sentence(&here)));
                                }
                            }
                        }
                        if lines.is_empty() {
                            lines.push(
                                "No Casino space could open a closed Casino or place Available Cash (R 5.1.3)."
                                    .into(),
                            );
                        } else if cash > 0 {
                            lines.push(format!(
                                "Cash Available {} → {}.",
                                seen.cash_available,
                                i32::from(seen.cash_available) - cash
                            ));
                        }
                        assert_eq!(
                            i32::from(seen.cash_available) - i32::from(next.cash_available),
                            cash
                        );
                        done.fangio_shaded = Some((lines, opened));
                    }
                    ("construct", _) => {
                        let here = name(parts[1]);
                        done.at(&here);
                        done.executed.push((here.clone(), held(Faction::Syndicate)));
                        done.constructed.push(ConstructPayment {
                            space: here,
                            plan: parts[2].to_owned(),
                            effects: casino_words(seen, next, parts[1]),
                        });
                    }
                    ("close-casino" | "remove", _)
                        if parts.len() == 4
                            && matches!(parts[2], "open-casino" | "closed-casino") =>
                    {
                        let space = name(parts[1]);
                        done.at(&space);
                        done.casino_management.push(CasinoAction {
                            space,
                            state: if parts[2] == "open-casino" {
                                State::Open
                            } else {
                                State::Closed
                            },
                            count: parts[3].parse().unwrap(),
                            closes: parts[0] == "close-casino",
                            effects: casino_words(seen, next, parts[1]),
                        });
                    }
                    ("remove", _) if parts.len() >= 4 => {
                        done.at(&name(parts[1]));
                        let remover = seen.executing.unwrap();
                        // `remove:<space>:<group>:<n>:holder:<k>:cash:<destination>` returns the
                        // group's k-th Cash holder, whose Cash goes there at once (R 4.5.2).
                        if let ["holder", k, "cash", to @ ..] = &parts[4..] {
                            let space = seen.spaces.iter().find(|s| s.id == parts[1]).unwrap();
                            let from = CashPiece::named(&[remover.slug(), parts[2], *k]);
                            let goes = match to {
                                ["available"] => "back to Available".to_owned(),
                                _ => {
                                    let to = CashPiece::named(to);
                                    format!("{}, {} owns it", to.under(), to.faction.name())
                                }
                            };
                            // One piece returns, named as the reports name one piece.
                            let noun = match from.kind {
                                Kind::Police => "Police cube",
                                Kind::Troops => "Troop",
                                _ => from.noun(),
                            };
                            let cash = from.cash(space);
                            done.cash_returned.push(format!(
                                "{}: the {cash} Cash returned with {}'s {noun} goes {goes}.",
                                space.name,
                                remover.name(),
                            ));
                            if *to == ["available"] {
                                done.cash_returned.push(format!(
                                    "Cash Available {} → {}.",
                                    seen.cash_available,
                                    seen.cash_available + cash
                                ));
                            }
                        }
                        if !done.removers.contains(&remover) {
                            done.removers.push(remover);
                        }
                    }
                    ("rally", _) if action == "rally" => {}
                    ("rally", _) if parts[1] == "beneficiary" => {
                        done.granted = Faction::named(parts[2]);
                    }
                    ("rally", _) => {
                        done.at(&name(parts[1]));
                        done.rallies
                            .push((seen.executing.unwrap(), name(parts[1]), None));
                    }
                    ("paid-rally", _) if parts[1] == "finish" => {}
                    // A Base exchange that returns Cash holders pays at its commit, once their
                    // Cash has somewhere to go.
                    ("paid-rally", _)
                        if parts.contains(&"holders")
                            || parts[1] == "exchange" && parts[2] != "commit" => {}
                    ("paid-rally", _) => {
                        // The open Rally's faction: 26July's or Directorio's on card
                        // 17 (#523) or Syndicate's there (#556), 26July's on card 22,
                        // Directorio's on 19 and 21.
                        let rally = seen
                            .paid_rally
                            .as_ref()
                            .expect("a paid Rally step has its Rally open");
                        let pending = rally.pending_exchange.as_ref();
                        let space = name(pending.map_or(parts[1], |exchange| &exchange.space));
                        let faction = rally.faction;
                        done.at(&space);
                        done.rallies
                            .push((faction, space, (!free).then(|| held(faction))));
                    }
                    ("manifesto", _) if action == "manifesto:decline" => {
                        done.manifesto_decisions.push((*owner, None));
                    }
                    ("manifesto", _) if parts[1] == "place" => {
                        let space = name(parts[2]);
                        done.at(&space);
                        done.manifesto_decisions.push((*owner, Some(space)));
                    }
                    ("the-twelve", _) if action == "the-twelve:remove-none" => {
                        // Offered only with no Guerrilla on the map.
                        assert!(
                            seen.spaces
                                .iter()
                                .flat_map(|s| &s.pieces)
                                .all(|p| p.kind != Kind::Guerrilla),
                            "remove-none with a Guerrilla on the map"
                        );
                        done.twelve = Some((None, vec![]));
                    }
                    ("the-twelve", _) => {
                        // `the-twelve:remove:<space>:<faction>-<face>-<n>,...`
                        let space = name(parts[2]);
                        done.at(&space);
                        let groups = parts[3].split(',').map(str::to_owned).collect();
                        done.twelve = Some((Some(space), groups));
                    }
                    ("fangio", _) if parts.get(1) == Some(&"shift") => {
                        let space_id = parts[2];
                        let before_space = seen.spaces.iter().find(|s| s.id == space_id).unwrap();
                        let after_space = next.spaces.iter().find(|s| s.id == space_id).unwrap();
                        let has_m26 = before_space
                            .pieces
                            .iter()
                            .any(|p| p.faction == Faction::M26 && p.count > 0);
                        done.at(&before_space.name);
                        done.fangio_shift = Some((
                            before_space.name.clone(),
                            before_space.support,
                            after_space.support,
                            has_m26,
                        ));
                    }
                    ("resolve-shaded", _) => {
                        done.shaded = true;
                        for space in &seen.spaces {
                            if space.pieces.iter().any(|p| {
                                p.faction == Faction::M26
                                    && p.kind == Kind::Guerrilla
                                    && p.state == State::Underground
                            }) {
                                done.at(&space.name);
                            }
                        }
                    }
                    // It opens, chooses, cancels or waits, or a later action is what is told.
                    _ => {}
                }
            }
            done
        }
    }

    /// The Finish of each Operation.
    const FINISHES: [&str; 9] = [
        "terror:finish",
        "attack:finish",
        "march:finish",
        "end-assault",
        "train:finish",
        "garrison:finish",
        "sweep:finish",
        "paid-rally:finish",
        "end-construct",
    ];

    /// The Pass of each faction.
    const PASSES: [&str; 4] = [
        "pass",
        "government:pass",
        "directorio:pass",
        "syndicate:pass",
    ];

    /// Whether `action` is one faction's answer to the *Manifesto* (card 19).
    fn placement_decision(action: &str) -> bool {
        action == "manifesto:decline" || action.starts_with("manifesto:place:")
    }

    /// Whether `action` resolves the Event of *The Twelve* (card 20) or *Fangio* (card 21).
    fn resolves_event(action: &str) -> bool {
        action == "fangio:shaded:commit"
            || ["the-twelve:remove", "fangio:shift:"]
                .iter()
                .any(|resolves| action.starts_with(resolves))
    }

    /// Whether decision `i` ended the action it belongs to: a Pass, an Event resolved, or a
    /// Finish with nothing left to Launder. The *Manifesto* is resolved when all four factions
    /// have answered it.
    fn ends_action(played: &Match, i: usize) -> bool {
        let (before, after) = (&played.seen[i], &played.seen[i + 1]);
        let resolved = |seen: &Observation| {
            (seen.event.as_ref()).is_some_and(|event| event.outcome().is_some())
        };
        let action = played.decisions[i].1.as_str();
        // The Operation that a Launder interrupts goes on.
        if laundering(before) {
            return false;
        }
        let finished = [&FINISHES[..], &PASSES].concat().contains(&action);
        let on_card = played.decisions[..=i].iter().rev();
        let placed = on_card
            .take_while(|(_, a)| a != "advance-card")
            .filter(|(_, a)| placement_decision(a))
            .count();
        if resolves_event(action) || (placement_decision(action) && placed == 4) {
            return true;
        }
        finished || (resolved(after) && !resolved(before))
    }

    /// Whether `report` says what `played` committed between its revisions, all of it and
    /// nothing else.
    pub fn check(played: &Match, report: &Report) -> Check {
        let opening = played.seen[0].revision;
        let (from, to) = (
            (report.from_revision - opening) as usize,
            (report.to_revision - opening) as usize,
        );
        let seen = &played.seen[from..=to];
        let (before, after) = (&played.seen[from], &played.seen[to]);
        let decisions = &played.decisions[from..to];
        let card = before.current_card;
        let card_start = played.decisions[..from]
            .iter()
            .rposition(|(_, a)| a == "advance-card")
            .map_or(0, |index| index + 1);
        // The Eligible factions act in the printed order, each once: a Pass and an executed
        // Operation or Event alike leave the next one to decide (R 2.3.2 to 2.3.4). Each entry is
        // the index after the decision that ended an action.
        let ends: Vec<usize> = (card_start..to)
            .filter(|&i| ends_action(played, i))
            .map(|i| i + 1)
            .collect();
        let acted_before = ends.iter().filter(|end| **end <= from).count();
        let actors: Vec<Faction> = super::super::shuffled_deck::order(card)
            .into_iter()
            .filter(|faction| played.seen[card_start].eligible[faction.index()])
            .collect();
        let executor = *actors.get(acted_before).ok_or("nobody is left to act")?;
        // The faction that acts executes card 19's Event, which its own choice began.
        let own_start =
            (ends.iter().rev().find(|end| **end <= from).copied()).unwrap_or(card_start);
        let manifesto = card == 19
            && played.decisions[own_start..to]
                .iter()
                .any(|(_, a)| a == "event");
        let all = || played.decisions[..to].iter().map(|(_, a)| a.as_str());
        let chosen = |upto: usize| -> Option<&str> {
            // The latest choice of its own, unless it went back from it (#524, #563).
            // What a Launder opens is not the card's Operation.
            let steps = played.seen[own_start..upto].iter();
            steps
                .zip(&played.decisions[own_start..upto])
                .filter(|(seen, _)| open_launder(seen).is_none())
                .rev()
                .find_map(|(_, (_, a))| match a.as_str() {
                    "pass" | "government:pass" | "directorio:pass" | "syndicate:pass" => {
                        Some(Some("Pass"))
                    }
                    "event:shaded" => Some(Some("the Event, shaded text")),
                    "event:unshaded" => Some(Some("the Event, unshaded text")),
                    "event" => Some(Some("Sierra Maestra Manifesto")),
                    "government:assault" => Some(Some("Assault")),
                    "government:train" => Some(Some("Train")),
                    "government:garrison" => Some(Some("Garrison")),
                    "government:sweep" => Some(Some("Sweep")),
                    "rally"
                    | "directorio:rally"
                    | "directorio:limited-operation"
                    | "syndicate:rally"
                    | "syndicate:limited-rally" => Some(Some("Rally")),
                    "attack" | "directorio:attack" => Some(Some("Attack")),
                    "march" | "directorio:march" | "syndicate:march" => Some(Some("March")),
                    "terror" | "directorio:terror" | "syndicate:terror" => Some(Some("Terror")),
                    "syndicate:limited-operation" => Some(Some("Limited Construct")),
                    "syndicate:construct" => Some(Some("Construct")),
                    "back-to-choice" => Some(None),
                    _ => None,
                })
                .flatten()
        };
        let continues = from > own_start;
        let ended = |seen: &Observation| seen.event.as_ref().is_some_and(|e| e.outcome().is_some());
        let mut done = Done::of(seen, decisions, continues);
        let rallied = |a: &str| a.starts_with("rally:") && !a.contains("beneficiary");
        if card == 17
            && after.event_executor == Some(executor)
            && ended(after)
            && !all().any(rallied)
        {
            done.no_rally = all()
                .find_map(|a| a.strip_prefix("rally:beneficiary:"))
                .and_then(Faction::named);
        }
        let last = decisions.last().map_or("", |(_, a)| a.as_str());
        let complete = ends.contains(&to);
        // The printed board's box for a recorded action (R 2.3.4), from this card's decisions:
        // the 1st Eligible's own, or what its Operation, with or without a Special Activity, or
        // its Event left the 2nd Eligible.
        let finishes = |a: &str| FINISHES.contains(&a);
        let special = |a: &str| {
            let resolved = [
                "kidnap:roll",
                "attack:ambush",
                "profit:commit",
                "muscle:commit",
                "bribe:commit",
            ];
            let commits = [
                "infiltrate:",
                "subvert:",
                "directorio:assassinate:target:",
                "transport:move:",
                "air-strike:strike:",
                "reprisal:here:",
                "reprisal:move:",
            ];
            let cancels = ["infiltrate:cancel", "subvert:cancel"];
            resolved.contains(&a)
                || (commits.iter().any(|commit| a.starts_with(commit)) && !cancels.contains(&a))
        };
        let within = |range: std::ops::Range<usize>, what: &dyn Fn(&str) -> bool| {
            played.decisions[range].iter().any(|(_, a)| what(a))
        };
        let begins = own_start.max(card_start);
        let with_activity = within(begins..to, &special);
        let after_operation = within(card_start..begins, &finishes);
        let after_event = match card {
            17 => {
                before.event_executor.is_some()
                    && before.event_executor != Some(executor)
                    && before.event.as_ref().is_some_and(|e| e.outcome().is_some())
            }
            19 => within(card_start..begins, &|a| a == "event"),
            _ => within(card_start..begins, &resolves_event),
        };
        let passed = matches!(
            last,
            "pass" | "government:pass" | "syndicate:pass" | "directorio:pass"
        );
        let executes_event = (card == 17 && after.event_executor == Some(executor))
            || manifesto
            || within(begins..to, &resolves_event);
        let recorded = if !complete {
            None
        } else if passed {
            Some("Pass")
        } else if after_operation && within(card_start..begins, &special) {
            Some("Limited Operation or Event")
        } else if after_operation {
            Some("Limited Operation")
        } else if after_event {
            Some("Operation after the Event")
        } else if executes_event {
            Some("Event")
        } else if with_activity {
            Some("Operation + Special Activity")
        } else {
            Some("Operation Only")
        };
        same("faction", &report.faction, &executor)?;
        same("card", &report.card, &card)?;
        let title = super::super::shuffled_deck::TITLES[usize::from(card) - 1];
        same("card title", &report.card_title, &title)?;
        let role = if after_event || after_operation {
            "2nd Eligible"
        } else {
            "1st Eligible"
        };
        same("role", &report.role, &role)?;
        same("continues", &report.continues, &continues)?;
        same("complete", &report.complete, &complete)?;
        same("recorded", &report.recorded, &recorded)?;
        let mut told = report.spaces.clone();
        let mut expected = done.spaces.clone();
        let free = done.free.iter().flat_map(|free| &free.spaces);
        expected.extend(free.cloned());
        told.sort();
        expected.sort();
        expected.dedup();
        same("spaces", &told, &expected)?;
        let action = chosen(to);
        let again = continues && chosen(from) == action;
        let headline = headline(executor, action, again, complete, &done);
        same("headline", &report.headline, &headline)?;
        same("summary", &report.summary, &summary(executor, &done, after))?;

        // The titles the decisions call for, and the sentences, replayed.
        let short_refusal =
            manifesto || matches!(action, Some("Construct" | "Limited Construct" | "Rally"));
        let mut due: Vec<String> = titles(executor, &done, short_refusal);
        let mut transfers = done.transfers.iter().collect::<Vec<_>>();
        let mut position = Position::of(before);
        let mut casinos = done.casino_management.iter();
        let mut cash_moved = done.cash_moved.iter();
        let mut placements = done.manifesto_decisions.iter();
        for article in &report.articles {
            let at = due
                .iter()
                .position(|title| *title == article.title)
                .ok_or_else(|| format!("not due: {}", article.title))?;
            due.remove(at);
            let result = if matches!(
                article.title.as_str(),
                "Placement declined" | "Pieces placed"
            ) {
                let (faction, space) = placements.next().ok_or("extra Manifesto decision")?;
                read_manifesto_decision(article, *faction, space.as_deref(), &mut position)
            } else if article.title.starts_with("Casino management in ") {
                read_casino_action(
                    article,
                    casinos.next().ok_or("extra Casino action")?,
                    &mut position,
                )
            } else if article.title == "Cash transfer" {
                // Cash moves no piece, and `Position` counts none.
                let told = cash_moved.next().ok_or("extra Cash transfer")?;
                same("die", &article.die, &None)
                    .and_then(|()| same("transfer", &article.lines, &vec![told.clone()]))
            } else {
                read(
                    article,
                    executor,
                    &done,
                    after,
                    &mut position,
                    &mut transfers,
                    short_refusal,
                )
            };
            result.map_err(|why| format!("{}: {why}", article.title))?;
        }
        same("articles left out", &due, &vec![])?;
        if let Some([from, to]) = done.passed {
            position.pay(executor, from - to);
        }
        position.pieces.retain(|_, n| *n != 0);
        position.taken.clear();
        same("replayed", &position, &Position::of(after))?;

        same("rows", &report.standings.len(), &4)?;
        for (row, faction) in report.standings.iter().zip(Faction::ALL) {
            same("row", &row.faction, &faction)?;
            for (seen, resources, score, margin) in [
                (before, row.resources.from, row.score.from, row.margin.from),
                (after, row.resources.to, row.score.to, row.margin.to),
            ] {
                let held = i16::from(seen.resources[faction.index()]);
                let (total, short) = standing(seen, faction);
                same("Resources", &resources, &held)?;
                same("score", &score, &total)?;
                same("margin", &margin, &short)?;
            }
        }
        let mut notes = notes(before, after, executor, recorded, complete);
        if complete {
            // R 2.3.7: who executed is Ineligible for the next card, and *Alberto Bayo*'s shaded
            // text keeps 26July so too. The *Manifesto*'s "Executing Faction stays Eligible".
            // After the last card there is none.
            let done: Vec<usize> = ends.iter().copied().filter(|end| *end <= to).collect();
            let mut eligible = [true; 4];
            for (faction, end) in actors.iter().zip(&done) {
                let last = &played.decisions[end - 1].1;
                eligible[faction.index()] = last.ends_with("pass") || placement_decision(last);
            }
            let shaded = card == 17 && within(card_start..to, &|a| a == "resolve-shaded");
            eligible[Faction::M26.index()] &= !shaded;
            let executed = (done.iter())
                .filter(|end| !played.decisions[**end - 1].1.ends_with("pass"))
                .count();
            let settled = done.len() == actors.len() || executed == 2;
            let next_card = after.cards.preview.as_ref().map(|card| card.number);
            let mut lines = vec![];
            if let Some(next_card) = next_card {
                if settled {
                    let those = |want: bool| {
                        let names: Vec<String> = Faction::ALL
                            .into_iter()
                            .filter(|f| eligible[f.index()] == want)
                            .map(|f| f.name().to_owned())
                            .collect();
                        listing(&names)
                    };
                    lines.push(if eligible == [true; 4] {
                        format!("All four factions are Eligible for card {next_card}.")
                    } else {
                        format!(
                            "Card {next_card}: {} Eligible, {} Ineligible.",
                            those(true),
                            those(false)
                        )
                    });
                } else {
                    lines.push(format!(
                        "{} is {} for the next card.",
                        executor.name(),
                        if passed || manifesto {
                            "Eligible"
                        } else {
                            "Ineligible"
                        }
                    ));
                }
                if last == "resolve-shaded" {
                    lines.push(format!(
                        "The Event keeps 26July Ineligible through card {next_card}."
                    ));
                }
            }
            if !settled {
                lines.push(format!(
                    "Next: {}, {} Eligible.",
                    actors[done.len()].name(),
                    if executed == 0 { "1st" } else { "2nd" }
                ));
            }
            let note = notes.iter_mut().find(|(title, _)| title == "Eligibility");
            note.ok_or("no Eligibility note")?.1.extend(lines);
        }
        let found: Vec<_> = report
            .notes
            .iter()
            .map(|note| (note.title.clone(), note.lines.clone()))
            .collect();
        same("notes", &found, &notes)
    }

    fn headline(
        executor: Faction,
        action: Option<&str>,
        again: bool,
        complete: bool,
        done: &Done,
    ) -> String {
        let name = executor.name();
        let Some(action) = action else {
            return format!("{name} goes back to its action choice");
        };
        if action == "Pass" {
            return format!("{name} Passes");
        }
        let mut names: Vec<String> = done
            .executed
            .iter()
            .map(|(space, _)| space)
            .chain(done.train_places.iter().map(|(space, ..)| space))
            .chain(
                done.rallies
                    .iter()
                    .filter_map(|(_, space, paid)| paid.map(|_| space)),
            )
            .cloned()
            .collect();
        for group in done.march.iter().flat_map(|(groups, _)| groups) {
            if !names.contains(&group.destination) {
                names.push(group.destination.clone());
            }
        }
        if let Some((_, moves)) = &done.garrison_moves {
            for (_, dest, ..) in moves {
                if !names.contains(dest) {
                    names.push(dest.clone());
                }
            }
        }
        for (space, _) in &done.garrison_activations {
            if !names.contains(space) {
                names.push(space.clone());
            }
        }
        if let Some((space, _)) = &done.garrison_assault
            && !names.contains(space)
        {
            names.push(space.clone());
        }
        if let Some((_, destinations, _)) = &done.sweep_moves {
            for dest in destinations {
                if !names.contains(dest) {
                    names.push(dest.clone());
                }
            }
        }
        for (space, _) in &done.sweep_activations {
            if !names.contains(space) {
                names.push(space.clone());
            }
        }
        let named = match names.len() {
            0 => String::new(),
            1..=3 => listing(&names),
            n => format!("{n} spaces"),
        };
        match (again, complete, named.is_empty()) {
            (false, true, false) => format!("{name} executes {action} in {named}"),
            (false, true, true)
                if !action.contains("Event") && action != "Sierra Maestra Manifesto" =>
            {
                format!("{name} executes {action} in no space")
            }
            (false, _, true) => format!("{name} executes {action}"),
            (false, false, false) => format!("{name} executes {action}: {named} so far"),
            (true, _, empty) => {
                let verb = if complete { "ends" } else { "continues" };
                let named = if empty { named } else { format!(": {named}") };
                format!("{name} {verb} {action}{named}")
            }
        }
    }

    fn summary(executor: Faction, done: &Done, after: &Observation) -> Option<String> {
        for ((giver, recipient), told) in &done.transfers {
            if let Some(request) = pending(*giver, *recipient, told) {
                return Some(request);
            }
        }
        if let Some((owner, None)) = done.cash_requests.last() {
            let (asker, owner) = (executor.name(), owner.name());
            return Some(format!(
                "{asker} asks {owner} to spend 1 Cash for its Launder. {owner} decides."
            ));
        }
        if let Some([from, to]) = done.passed {
            let gained = resources(to - from);
            return Some(format!(
                "{} receives {gained}, {from} → {to}.",
                executor.name()
            ));
        }
        if let Some((space, payer)) = &done.kidnapped {
            let name = payer.name();
            let kidnap = after.kidnap.as_ref().unwrap();
            let taken = kidnap.die.min(kidnap.target_before);
            let taken = if taken == 0 {
                format!("{name} has no Resources to take")
            } else {
                format!("26July takes {} from {name}", resources(taken.into()))
            };
            return Some(format!(
                "Kidnap in {space}: the die shows {}, and {taken}.",
                kidnap.die
            ));
        }
        done.granted
            .map(|f| format!("{} grants the free Rally to {}.", executor.name(), f.name()))
    }

    fn cash_request_title(asker: Faction, owner: Faction) -> String {
        format!("{} asks {} for Cash to Launder", asker.name(), owner.name())
    }

    fn pending(giver: Faction, recipient: Faction, told: &Between) -> Option<String> {
        let (giver, recipient) = (giver.name(), recipient.name());
        told.pending.map(|n| {
            format!(
                "{recipient} asks {giver} for {}. {giver} decides.",
                resources(n)
            )
        })
    }

    fn title_of(
        (giver, recipient): (Faction, Faction),
        told: &Between,
        short_refusal: bool,
    ) -> String {
        let given: i32 = told.moves.iter().map(|m| m[0] - m[1]).sum();
        let (g, r) = (giver.name(), recipient.name());
        match given {
            0 if short_refusal && told.unmet > 0 => "No Resources moved".into(),
            0 if told.unmet > 0 => format!("{g} gives {r} nothing"),
            0 => format!("{r} asks {g} for Resources"),
            n => format!("{g} gives {r} {}", resources(n)),
        }
    }

    fn titles(executor: Faction, done: &Done, short_refusal: bool) -> Vec<String> {
        let mut due = vec![];
        if done.back.is_some() {
            due.push("Back to the action choice".into());
        }
        due.extend(done.march.iter().map(|_| "March".to_owned()));
        if let Some((space, _, _)) = &done.infiltrate {
            due.push(format!("Infiltrate in {space}"));
        }
        if let Some((space, ..)) = &done.subvert {
            due.push(format!("Subvert in {space}"));
        }
        if let Some((space, ..)) = &done.assassinated {
            due.push(format!("Assassinate in {space}"));
        }
        due.extend(done.cash_moved.iter().map(|_| "Cash transfer".to_owned()));
        if done.transport.is_some() {
            due.push("Transport".into());
        }
        if done.air_strike.is_some() {
            due.push("Air Strike".into());
        }
        if done.reprisal.is_some() {
            due.push("Reprisal".into());
        }
        for told in &done.attacks {
            let city = &told.city;
            if let Some((face, ..)) = told.resolution {
                let procedure = if face.is_some() { "Attack" } else { "Ambush" };
                due.push(format!("{procedure} in {city}"));
            }
            due.extend(told.targets.iter().map(|(_, kind, _)| match kind {
                Kind::Casino => format!("Casino closed in {city}"),
                _ => format!("Target removed in {city}"),
            }));
            if told.goods.is_some() {
                due.push(format!("Captured goods in {city}"));
            }
        }
        for (pair, told) in &done.transfers {
            if told.moves.len() as i32 + told.unmet + told.withdrawn > 0 {
                due.push(title_of(*pair, told, short_refusal));
            }
        }
        for remover in &done.removers {
            due.push(format!("{} removes its own pieces", remover.name()));
        }
        for action in &done.casino_management {
            due.push(format!("Casino management in {}", action.space));
        }
        if let Some((space, _)) = &done.kidnapped {
            due.push(format!("Kidnap in {space}"));
        }
        let operation = match executor {
            _ if done.attacks.iter().any(|told| told.paid) => "Attack",
            Faction::M26 | Faction::Directorio => "Terror",
            Faction::Syndicate if !done.constructed.is_empty() => "Construct",
            Faction::Syndicate => "Terror",
            _ => "Assault",
        };
        for (space, ..) in &done.train_places {
            due.push(format!("Train in {space}"));
        }
        if let Some((space, ..)) = &done.train_base {
            due.push(format!("Government Base in {space}"));
        }
        for (space, ..) in &done.train_civic {
            due.push(format!("Civic Action in {space}"));
        }
        if done.garrison_moves.is_some() {
            due.push("Garrison movement".into());
        }
        for (space, _) in &done.garrison_activations {
            due.push(format!("Activation in {space}"));
        }
        if let Some((space, _)) = &done.garrison_assault {
            due.push(format!("Free Assault in {space}"));
        }
        if done.sweep_moves.is_some() {
            due.push("Sweep movement".into());
        }
        for (space, _) in &done.sweep_activations {
            due.push(format!("Activation in {space}"));
        }
        for (space, _) in &done.executed {
            if !done.unchanged.contains(space) {
                due.push(format!("{operation} in {space}"));
            }
        }
        match &done.unchanged[..] {
            [] => {}
            [one] => due.push(format!("Assault in {one}")),
            many => due.push(format!("Assault in {} spaces", many.len())),
        }
        for (faction, space, _) in &done.rallies {
            due.push(format!("{} Rallies in {space}", faction.name()));
        }
        due.extend(done.manifesto_decisions.iter().map(|(_, space)| {
            if space.is_some() {
                "Pieces placed".into()
            } else {
                "Placement declined".into()
            }
        }));
        if done.shaded {
            due.push("26July's Guerrillas".into());
        }
        match &done.twelve {
            Some((Some(space), _)) => due.push(format!("The Twelve in {space}")),
            Some((None, _)) => due.push("The Twelve".into()),
            None => {}
        }
        if let Some((space, ..)) = &done.fangio_shift {
            due.push(format!("Fangio in {space}"));
        }
        if done.no_rally.is_some() {
            due.push("The free Rally".into());
        }
        if done.profit.is_some() {
            due.push("Profit".into());
        }
        if done.muscle.is_some() {
            due.push("Muscle".into());
        }
        if let Some((space, ..)) = &done.bribe {
            due.push(format!("Bribe in {space}"));
        }
        if done.fangio_shaded.is_some() {
            due.push("Fangio".into());
        }
        if let Some((space, _)) = &done.launder {
            due.push(format!("Launder in {space}"));
        }
        for (owner, answer) in &done.cash_requests {
            if answer.is_some() {
                due.push(cash_request_title(executor, *owner));
            }
        }
        if let Some(free) = &done.free {
            let titles = titles(executor, free, short_refusal).into_iter();
            due.extend(titles.map(|title| format!("Launder · {title}")));
        }
        due.extend(
            done.ahead
                .iter()
                .map(|(what, _, _)| format!("Payment for {what}")),
        );
        due
    }

    /// What `payer` paid for the article `title`: nothing in a Launder's `free` Operation
    /// (R 3.1.2), or before the Launder, or now.
    fn settles(
        line: &str,
        payer: Faction,
        title: &str,
        (done, free): (&Done, bool),
        balance: i32,
        position: &mut Position,
    ) -> Check {
        if free {
            return same("payment", &line, &"Free (R 3.1.2).");
        }
        if let Some((_, cost)) = done.early.iter().find(|(early, _)| early == title) {
            let paid = resources(i32::from(*cost));
            let before = format!("{} had paid {paid} before.", payer.name());
            return same("payment", &line, &before.as_str());
        }
        pays(line, payer, balance, position)
    }

    /// "26July pays 1 Resource, 3 → 2.", the balance being that of the decision.
    fn pays(line: &str, payer: Faction, balance: i32, position: &mut Position) -> Check {
        let held = scan(line, "{} pays {}, {} → {}.").ok_or("no payment")?;
        let (from, to) = (number(held[2])?, number(held[3])?);
        same("payer", &faction(held[0])?, &payer)?;
        same("payment", &held[1].to_owned(), &resources(from - to))?;
        same("balance", &from, &balance)?;
        position.pay(payer, from - to);
        Ok(())
    }

    fn turns(text: &str, space: &str, owner: Faction, position: &mut Position) -> Check {
        let held = scan(text, "{} turn{} {} → {}").ok_or_else(|| format!("no turn: {text}"))?;
        let (n, _) = held[0].split_once(' ').ok_or("no count")?;
        let n = number(n)?;
        let guerrillas = several(n, "Guerrilla turns", "Guerrillas turn");
        same("turn", &format!("{} turn{}", held[0], held[1]), &guerrillas)?;
        match (held[2], held[3]) {
            ("Underground", "Active") => {
                position.turn(space, owner, State::Underground, State::Active, n);
            }
            ("Active", "Underground") => {
                position.turn(space, owner, State::Active, State::Underground, n);
            }
            other => return Err(format!("{other:?}")),
        }
        Ok(())
    }

    fn read_manifesto_decision(
        article: &Article,
        owner: Faction,
        space: Option<&str>,
        position: &mut Position,
    ) -> Check {
        same("die", &article.die, &None)?;
        let Some(space) = space else {
            same("title", &article.title.as_str(), &"Placement declined")?;
            return same(
                "decline",
                &article.lines,
                &vec![format!("{} declined placement.", owner.name())],
            );
        };
        same("title", &article.title.as_str(), &"Pieces placed")?;
        let [line] = article.lines.as_slice() else {
            return Err("expected one sentence for a Manifesto placement".into());
        };
        let held = scan(line, "{} placed {} in {}.").ok_or("no placement")?;
        same("placed by", &faction(held[0])?, &owner)?;
        same("placement space", &held[2], &space)?;
        for group_words in held[1].split(" + ") {
            let (count, kind, state) = group(group_words)?;
            position.add(space, owner, kind, state, count);
        }
        Ok(())
    }

    fn read_casino_action(
        article: &Article,
        action: &CasinoAction,
        position: &mut Position,
    ) -> Check {
        same(
            "Casino space",
            &article.title,
            &format!("Casino management in {}", action.space),
        )?;
        same("die", &article.die, &None)?;
        let state = if action.state == State::Open {
            "open"
        } else {
            "closed"
        };
        let casinos = several(
            action.count,
            &format!("{state} Casino"),
            &format!("{state} Casinos"),
        );
        let expected = if action.closes {
            format!("Syndicate closes {casinos} in place.")
        } else {
            format!("Syndicate returns {casinos} to Available Forces.")
        };
        let mut sentences = vec![expected, "0 Resources · no Profit.".into()];
        sentences.extend(action.effects.iter().cloned());
        same("sentences", &article.lines, &sentences)?;
        let faction = Faction::Syndicate;
        position.add(
            &action.space,
            faction,
            Kind::Casino,
            action.state,
            -action.count,
        );
        if action.closes {
            position.add(
                &action.space,
                faction,
                Kind::Casino,
                State::Closed,
                action.count,
            );
        }
        Ok(())
    }

    fn transfer_lines(
        pair: (Faction, Faction),
        told: &Between,
        short_refusal: bool,
    ) -> Vec<String> {
        let (giver, recipient) = (pair.0.name(), pair.1.name());
        let mut expected = vec![];
        let asks = &told.asks[..told.asks.len() - usize::from(told.pending.is_some())];
        match asks {
            [] => {}
            [one] => expected.push(format!("{recipient} asked for {}.", resources(*one))),
            _ => expected.push(format!("{recipient} asked {} times.", asks.len())),
        }
        match told.moves[..] {
            [] => {}
            [[a, b, c, d]] => {
                expected.push(format!("{giver} {a} → {b}, {recipient} {c} → {d}."));
            }
            _ => expected.push(format!("They move in {} transfers.", told.moves.len())),
        }
        let requests = |n| several(n, "request", "requests");
        if short_refusal && told.moves.is_empty() && told.unmet > 0 {
            expected.push(format!("{giver} answered {}.", requests(told.unmet)));
        } else if told.unmet > 0 {
            expected.push(format!(
                "{giver} answers {} with nothing.",
                requests(told.unmet)
            ));
        }
        if told.withdrawn > 0 {
            expected.push(format!(
                "{recipient} withdraws {}.",
                requests(told.withdrawn)
            ));
        }
        expected
    }

    fn read(
        article: &Article,
        reporter: Faction,
        done: &Done,
        after: &Observation,
        position: &mut Position,
        transfers: &mut Vec<&((Faction, Faction), Between)>,
        short_refusal: bool,
    ) -> Check {
        let lines: Vec<&str> = article.lines.iter().map(String::as_str).collect();
        let title = article.title.as_str();
        // `titles` checks who asked whom.
        if let Some(asks) = title.strip_suffix(" for Cash to Launder") {
            let answers = done.cash_requests.iter();
            let answers = answers.filter(|(owner, _)| asks.ends_with(owner.name()));
            let told: Vec<_> = answers.filter_map(|(_, answer)| answer.clone()).collect();
            return match told.contains(&lines.join(" ")) {
                true => Ok(()),
                false => Err(format!("{lines:?} is none of {told:?}")),
            };
        }
        if title.starts_with("Launder in ") {
            let (_, sentences) = done.launder.as_ref().ok_or("no Launder")?;
            return same("Launder", &article.lines, sentences);
        }
        if let Some(what) = title.strip_prefix("Payment for ") {
            let (_, balance, payer) = (done.ahead.iter())
                .find(|(paid, _, _)| paid == what)
                .ok_or("no such early payment")?;
            let [payment] = lines[..] else {
                return Err("one sentence for a payment".into());
            };
            return pays(payment, *payer, *balance, position);
        }
        let of_free = title.strip_prefix("Launder · ");
        let (title, free) = (of_free.unwrap_or(title), of_free.is_some());
        let done = match free {
            true => done.free.as_ref().ok_or("no free Operation")?,
            false => done,
        };
        let balance = |space: &str| {
            done.executed
                .iter()
                .find(|(known, _)| known == space)
                .map(|(_, balance)| *balance)
                .ok_or("no such space")
        };
        if title == "March" {
            let (groups, paid) = done
                .march
                .iter()
                .find(|(groups, _)| {
                    article
                        .lines
                        .first()
                        .is_some_and(|first| first == &groups[0].line())
                })
                .ok_or("no committed March batch")?;
            same("die", &article.die, &None)?;
            let mut expected = Vec::new();
            for group in groups {
                let (underground, active) = group.arrival();
                expected.push(group.line());
                for (location, underground, active) in [
                    (&group.origin, -group.underground, -group.active),
                    (&group.destination, underground, active),
                ] {
                    position.add(
                        location,
                        reporter,
                        Kind::Guerrilla,
                        State::Underground,
                        underground,
                    );
                    position.add(location, reporter, Kind::Guerrilla, State::Active, active);
                }
            }
            expected.push(format!(
                "{} paid {}.",
                reporter.name(),
                cuba_libre_unfolded::resources(*paid)
            ));
            position.pay(reporter, i32::from(*paid));
            return same("March lines", &article.lines, &expected);
        }
        if let Some(space) = title.strip_prefix("Infiltrate in ") {
            let (target, cube, replaced) =
                done.infiltrate.as_ref().ok_or("no committed Infiltrate")?;
            same("Infiltrate space", &space, &target.as_str())?;
            same("die", &article.die, &None)?;
            let piece = if *cube == Kind::Police {
                "Police cube"
            } else {
                "Troop"
            };
            let effect = if *replaced {
                position.add(space, Faction::M26, Kind::Guerrilla, State::Underground, 1);
                format!(
                    "26July returned one Government {piece} to Available Forces and placed one Available Underground Guerrilla."
                )
            } else {
                format!("26July returned one Government {piece} to Available Forces.")
            };
            position.add(space, Faction::Government, *cube, State::Ordinary, -1);
            return same("Infiltrate lines", &article.lines, &vec![effect]);
        }
        if let Some(space) = title.strip_prefix("Subvert in ") {
            let (target, level, population, before) =
                done.subvert.as_ref().ok_or("no committed Subvert")?;
            same("Subvert space", &space, &target.as_str())?;
            same("die", &article.die, &None)?;
            // R 1.8: Resources stop at 49.
            let gain = (i32::from(*before) + i32::from(*population)).min(49) - i32::from(*before);
            let level = match level {
                2 => "Active Support",
                1 => "Passive Support",
                0 => "Neutral",
                -1 => "Passive Opposition",
                _ => "Active Opposition",
            };
            position.pay(Faction::Directorio, -gain);
            position.support.insert(space.to_owned(), 0);
            return same(
                "Subvert lines",
                &article.lines,
                &vec![
                    format!(
                        "Directorio gained {} ({before} → {}).",
                        resources(gain),
                        i32::from(*before) + gain
                    ),
                    if level == "Neutral" {
                        "The Province was Neutral already.".into()
                    } else {
                        format!("{level} → Neutral.")
                    },
                ],
            );
        }
        if let Some(space) = title.strip_prefix("Assassinate in ") {
            let (target, (faction, kind, state), cash) = done
                .assassinated
                .as_ref()
                .ok_or("no committed Assassinate")?;
            same("Assassinate space", &space, &target.as_str())?;
            same("die", &article.die, &None)?;
            position.add(space, *faction, *kind, *state, -1);
            let whose = faction.name();
            let effect = match (kind, state) {
                // R 1.4.5: an open Casino closes in place.
                (Kind::Casino, _) => {
                    position.add(space, *faction, Kind::Casino, State::Closed, 1);
                    format!("The {whose} open Casino closes in place.")
                }
                (Kind::Guerrilla, State::Active) => {
                    format!("The {whose} Active Guerrilla returns to Available Forces.")
                }
                (Kind::Guerrilla, _) => {
                    format!("The {whose} Underground Guerrilla returns to Available Forces.")
                }
                (Kind::Troops, _) => format!("The {whose} Troop returns to Available Forces."),
                (Kind::Police, _) => format!("The {whose} Police returns to Available Forces."),
                (Kind::Base, _) => format!("The {whose} Base returns to Available Forces."),
            };
            let expected: Vec<String> = [effect].into_iter().chain(cash.clone()).collect();
            return same("Assassinate lines", &article.lines, &expected);
        }
        if title == "Air Strike" {
            let (space, faction, target) =
                done.air_strike.as_ref().ok_or("no committed Air Strike")?;
            same("die", &article.die, &None)?;
            let name = faction.name();
            let line = match target.as_str() {
                "guerrilla" => {
                    position.add(space, *faction, Kind::Guerrilla, State::Active, -1);
                    format!("Government's Air Strike removed 1 Active {name} Guerrilla in {space}.")
                }
                "base" => {
                    position.add(space, *faction, Kind::Base, State::Ordinary, -1);
                    format!("Government's Air Strike removed 1 {name} Base in {space}.")
                }
                "casino" => {
                    position.add(space, *faction, Kind::Casino, State::Open, -1);
                    position.add(space, *faction, Kind::Casino, State::Closed, 1);
                    format!("Government's Air Strike closed 1 Syndicate Casino in {space}.")
                }
                other => return Err(format!("unknown Air Strike target {other}")),
            };
            return same("Air Strike lines", &article.lines, &vec![line]);
        }
        if title == "Reprisal" {
            let (space, moved, marker) = done.reprisal.as_ref().ok_or("no committed Reprisal")?;
            same("die", &article.die, &None)?;
            // R 3.3.4: 20 Terror and Sabotage markers; without one left Reprisal still acts
            // (developer ruling, #555).
            let mut clauses = vec![if *marker {
                *position.terror.get_mut(space).unwrap() += 1;
                "placed a Terror marker".to_owned()
            } else {
                "found no Terror marker left to place".to_owned()
            }];
            let now = position.support.get_mut(space).unwrap();
            if *now < 0 {
                clauses.push(format!(
                    "shifted the space from {} to {}",
                    LEVELS[(*now + 2) as usize],
                    LEVELS[(*now + 3) as usize]
                ));
                *now += 1;
            }
            if let Some((dest, faction, state, cash)) = moved {
                position.add(space, *faction, Kind::Guerrilla, *state, -1);
                position.add(dest, *faction, Kind::Guerrilla, *state, 1);
                let face = if *state == State::Active {
                    "Active"
                } else {
                    "Underground"
                };
                let carried = match cash {
                    0 => String::new(),
                    n => format!(" with its {n} Cash"),
                };
                clauses.push(format!(
                    "moved 1 {face} {} Guerrilla{carried} to {dest}",
                    faction.name()
                ));
            }
            let last = clauses.pop().unwrap();
            let joined = if clauses.is_empty() {
                last
            } else {
                format!("{} and {last}", clauses.join(", "))
            };
            let line = format!("Government's Reprisal in {space} {joined}.");
            return same("Reprisal lines", &article.lines, &vec![line]);
        }
        if title == "Transport" {
            let (origin, dest, troops) = done.transport.as_ref().ok_or("no committed Transport")?;
            same("die", &article.die, &None)?;
            let noun = if *troops == 1 { "Troop" } else { "Troops" };
            position.add(
                origin,
                Faction::Government,
                Kind::Troops,
                State::Ordinary,
                -i32::from(*troops),
            );
            position.add(
                dest,
                Faction::Government,
                Kind::Troops,
                State::Ordinary,
                i32::from(*troops),
            );
            return same(
                "Transport lines",
                &article.lines,
                &vec![format!(
                    "Government moved {troops} {noun} from {origin} to {dest}."
                )],
            );
        }
        for told in &done.attacks {
            let city = told.city.as_str();
            let attack = format!("Attack in {city}");
            if title == attack && free && lines == ["Free (R 3.1.2)."] {
                same("die", &article.die, &None)?;
                return Ok(());
            }
            if title == attack && lines == [format!("{} paid 1 Resource.", reporter.name())] {
                same("die", &article.die, &None)?;
                position.pay(reporter, 1);
                return Ok(());
            }
            if title == attack || title == format!("Ambush in {city}") {
                let (face, strength, n) = told.resolution.ok_or("no resolution")?;
                same("face", &article.die, &face)?;
                let mut sentences = vec![];
                if n > 0 {
                    let guerrillas = if n == 1 { "Guerrilla" } else { "Guerrillas" };
                    sentences.push(format!("Activated {n} {guerrillas}."));
                }
                position.turn(city, reporter, State::Underground, State::Active, n);
                sentences.push(match face {
                    Some(die) => format!(
                        "Rolled {die} against {strength}: {}.",
                        if i32::from(die) <= strength {
                            "success"
                        } else {
                            "failure"
                        }
                    ),
                    None => "Succeeded without rolling.".into(),
                });
                return same("sentences", &article.lines, &sentences);
            }
            if title == format!("Captured goods in {city}") {
                same("die", &article.die, &None)?;
                let placed = told.goods.ok_or("no captured goods")?;
                let name = reporter.name();
                let said = if placed {
                    position.add(city, reporter, Kind::Guerrilla, State::Underground, 1);
                    format!("{name} placed one Available Guerrilla Underground.")
                } else {
                    format!("{name} placed no Guerrilla: none was Available.")
                };
                return same("placement", &article.lines, &vec![said]);
            }
            let closes = title == format!("Casino closed in {city}");
            if closes || title == format!("Target removed in {city}") {
                same("die", &article.die, &None)?;
                let at = position.taken.entry(title.into()).or_default();
                *at += 1;
                let of_kind =
                    |(_, kind, _): &&(Faction, Kind, State)| (*kind == Kind::Casino) == closes;
                let taken = told.targets.iter().filter(of_kind).nth(*at - 1);
                let &(faction, kind, state) = taken.ok_or("a target too many")?;
                let name = match kind {
                    Kind::Troops => "Troop",
                    Kind::Police => "Police cube",
                    Kind::Guerrilla => "Guerrilla",
                    Kind::Base => "Base",
                    Kind::Casino => "Casino",
                };
                let said = if closes {
                    position.add(city, faction, kind, State::Open, -1);
                    position.add(city, faction, kind, State::Closed, 1);
                    "One Syndicate Casino closed in place.".into()
                } else {
                    position.add(city, faction, kind, state, -1);
                    format!(
                        "One {name} returned to {} Available Forces.",
                        faction.name()
                    )
                };
                return same("target", &article.lines, &vec![said]);
            }
        }
        if !title.starts_with("Kidnap") {
            same("die", &article.die, &None)?;
        }
        if let Some(at) = transfers.iter().position(|(pair, told)| {
            title == title_of(*pair, told, short_refusal)
                && article.lines == transfer_lines(*pair, told, short_refusal)
        }) {
            let (pair, told) = transfers.remove(at);
            for m in &told.moves {
                position.pay(pair.0, m[0] - m[1]);
                position.pay(pair.1, m[2] - m[3]);
            }
            return Ok(());
        }
        if title == "Back to the action choice" {
            let expected = done.back.flatten().map_or_else(
                || format!("{} goes back to its action choice.", reporter.name()),
                |giver| {
                    format!(
                        "{} withdraws its request to {}.",
                        reporter.name(),
                        giver.name()
                    )
                },
            );
            return same("sentences", &article.lines, &vec![expected]);
        }
        if title == "The free Rally" {
            let rallies = format!("{} Rallies in no space.", done.no_rally.unwrap().name());
            return same("sentences", &lines, &vec![rallies.as_str()]);
        }
        if title == "26July's Guerrillas" {
            if done.spaces.is_empty() {
                let none = "No Guerrilla turns Underground → Active.";
                return same("sentences", &lines, &vec![none]);
            }
            for line in lines {
                if line == "No Guerrilla turns Underground → Active." {
                    continue;
                }
                let held = scan(line, "{} in {}.").ok_or("no turn")?;
                turns(held[0], held[1], Faction::M26, position)?;
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Kidnap in {}") {
            let (space, payer) = done.kidnapped.as_ref().ok_or("no committed Kidnap")?;
            same("space", &held[0], &space.as_str())?;
            let kidnap = after.kidnap.as_ref().unwrap();
            same("payer", &kidnap.target, payer)?;
            let name = payer.name();
            let taken = i32::from(kidnap.die.min(kidnap.target_before));
            let (balance, m) = (
                i32::from(kidnap.target_before),
                i32::from(kidnap.m26_before),
            );
            let kept = taken.min(49 - m);
            position.pay(*payer, taken);
            position.pay(Faction::M26, -kept);
            let took = if taken == 0 {
                format!("{name} has no Resources to take.")
            } else {
                format!(
                    "26July takes {} from {name}: {name} {balance} → {}, 26July {m} → {}.",
                    resources(taken),
                    balance - taken,
                    m + kept
                )
            };
            same("die", &article.die, &Some(kidnap.die))?;
            let die = format!("The die shows {}.", kidnap.die);
            let mut sentences = vec![die, took];
            if taken > kept {
                sentences.push(format!("Lost above 49: {}.", resources(taken - kept)));
            }
            let casino = piece(space, Faction::Syndicate, Kind::Casino, State::Open);
            if position.pieces.get(&casino).is_some_and(|&n| n > 0) {
                position.add(space, Faction::Syndicate, Kind::Casino, State::Open, -1);
                position.add(space, Faction::Syndicate, Kind::Casino, State::Closed, 1);
                sentences.push("1 open Casino closes.".into());
            }
            return same("sentences", &article.lines, &sentences);
        }
        if let Some(held) = scan(title, "Terror in {}") {
            let space = held[0];
            let [payment, turn, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            if let Some((_, cost)) = done.early.iter().find(|(early, _)| early == title) {
                let before = format!(
                    "{} had paid {} before.",
                    reporter.name(),
                    resources(i32::from(*cost))
                );
                same("payment", payment, &before.as_str())?;
            } else {
                pays(payment, reporter, balance(space)?, position)?;
            }
            if *turn != "No Underground Guerrilla remained there." {
                let turn = turn.strip_suffix('.').ok_or("no stop")?;
                turns(turn, space, reporter, position)?;
            }
            for line in rest {
                if let Some(held) = scan(line, "{} → {}.") {
                    let now = position.support.get_mut(space).unwrap();
                    same("level", &level(held[0])?, now)?;
                    *now = level(held[1])?;
                } else if *line == "A Sabotage marker is placed." {
                    let placed = position.sabotaged.insert(space.to_owned());
                    same("a first Sabotage marker", &placed, &true)?;
                } else {
                    let held = scan(line, "{} placed.").ok_or("not a sentence")?;
                    let n = number(held[0].split(' ').next().unwrap())?;
                    let markers = several(n, "Terror marker is", "Terror markers are");
                    same("markers", &held[0].to_owned(), &markers)?;
                    *position.terror.get_mut(space).unwrap() += n;
                }
            }
            return Ok(());
        }
        if title == "Profit" {
            let (lines, closed, gain) = done.profit.as_ref().ok_or("no committed Profit")?;
            for space in closed {
                let of = (Faction::Syndicate, Kind::Casino);
                position.add(space, of.0, of.1, State::Open, -1);
                position.add(space, of.0, of.1, State::Closed, 1);
            }
            position.pay(Faction::Syndicate, -gain);
            return same("sentences", &article.lines, lines);
        }
        if title == "Muscle" {
            let (kind, to, there, from) = done.muscle.as_ref().ok_or("no committed Muscle")?;
            let words = |n: i32| match (kind, n) {
                (Kind::Police, n) => format!("{n} Police"),
                (_, 1) => "1 Troop".to_owned(),
                (_, n) => format!("{n} Troops"),
            };
            let mut lines = vec![];
            let mut moved = 0;
            for (space, n, had) in from {
                lines.push(format!(
                    "Syndicate moved {} from {space} to {to}: {space} {had} → {}.",
                    words(*n),
                    had - n
                ));
                moved += n;
                position.add(space, Faction::Government, *kind, State::Ordinary, -n);
            }
            position.add(to, Faction::Government, *kind, State::Ordinary, moved);
            let cubes = if *kind == Kind::Police {
                "Police"
            } else {
                "Troops"
            };
            lines.push(format!(
                "{to}: Government {cubes} {there} → {}.",
                there + moved
            ));
            return same("Muscle lines", &article.lines, &lines);
        }
        if let Some(held) = scan(title, "Bribe in {}") {
            let (space, had, bribed) = done.bribe.as_ref().ok_or("no committed Bribe")?;
            same("space", &held[0].to_owned(), space)?;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            pays(payment, Faction::Syndicate, *had, position)?;
            same("lines", &rest.len(), &bribed.len())?;
            // R 4.5.4: each group returns to Available Forces, or its Guerrillas turn over.
            for (line, &(owner, kind, state, n, removed)) in rest.iter().zip(bribed) {
                let line = line
                    .strip_prefix(&format!("{}: ", owner.name()))
                    .ok_or("another faction's piece")?;
                if removed {
                    let face = match state {
                        State::Underground => "Underground ",
                        State::Active => "Active ",
                        _ => "",
                    };
                    let what = match kind {
                        Kind::Troops => several(n, "Troop returns", "Troops return"),
                        Kind::Police => several(n, "Police cube returns", "Police cubes return"),
                        Kind::Guerrilla => several(n, "Guerrilla returns", "Guerrillas return"),
                        Kind::Base => several(n, "Base returns", "Bases return"),
                        Kind::Casino => return Err("Bribe removes no Casino".into()),
                    };
                    let what = what.split_once(' ').unwrap().1.to_owned();
                    let told = format!("{n} {face}{what} to Available Forces.");
                    same("returned", &line.to_owned(), &told)?;
                    position.add(space, owner, kind, state, -n);
                } else {
                    turns(
                        line.strip_suffix('.').ok_or("no stop")?,
                        space,
                        owner,
                        position,
                    )?;
                }
            }
            return Ok(());
        }
        if title == "Fangio" {
            let (lines, opened) = done
                .fangio_shaded
                .as_ref()
                .ok_or("no committed shaded Fangio")?;
            for space in opened {
                let of = (Faction::Syndicate, Kind::Casino);
                position.add(space, of.0, of.1, State::Closed, -1);
                position.add(space, of.0, of.1, State::Open, 1);
            }
            return same("sentences", &article.lines, lines);
        }
        if let Some(held) = scan(title, "Construct in {}") {
            let space = held[0];
            let constructed = done
                .constructed
                .iter()
                .find(|payment| payment.space == space)
                .ok_or("no Construct payment in this space")?;
            let payer = Faction::Syndicate;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            settles(
                payment,
                payer,
                title,
                (done, free),
                balance(space)?,
                position,
            )?;
            let outcome = match constructed.plan.as_str() {
                "open" => {
                    position.add(space, payer, Kind::Casino, State::Closed, -1);
                    position.add(space, payer, Kind::Casino, State::Open, 1);
                    "Syndicate opened 1 closed Casino."
                }
                "place" => {
                    position.add(space, payer, Kind::Casino, State::Closed, 1);
                    "Syndicate placed 1 closed Casino."
                }
                _ => "Syndicate placed or opened no Casino.",
            };
            let mut expected = vec![outcome.to_owned()];
            expected.extend(constructed.effects.iter().cloned());
            let expected_refs: Vec<&str> = expected.iter().map(String::as_str).collect();
            return same("sentences", &rest.to_vec(), &expected_refs);
        }
        const NOTHING: &str = "No piece is removed or closed.";
        if scan(title, "Assault in {} spaces").is_some() {
            // R 6.3.1: Firm costs 2 in each.
            let (early, now): (Vec<String>, Vec<String>) =
                done.unchanged.iter().cloned().partition(|space| {
                    let here = format!("Assault in {space}");
                    done.early.iter().any(|(early, _)| *early == here)
                });
            position.pay(Faction::Government, 2 * now.len() as i32);
            let each = if now.len() == 1 { "" } else { "each of " };
            let mut expected = vec![NOTHING.to_owned()];
            if !now.is_empty() {
                expected.push(format!(
                    "Government pays 2 Resources in {each}{}.",
                    listing(&now)
                ));
            }
            if !early.is_empty() {
                let who = if now.is_empty() { "Government" } else { "It" };
                let each = if early.len() == 1 { "" } else { "each of " };
                expected.push(format!(
                    "{who} had paid 2 Resources for {each}{} before.",
                    listing(&early)
                ));
            }
            return same("sentences", &article.lines, &expected);
        }
        if title == "Garrison movement" {
            let (bal, moves) = done.garrison_moves.as_ref().ok_or("no Garrison movement")?;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            settles(
                payment,
                Faction::Government,
                title,
                (done, free),
                *bal,
                position,
            )?;
            if moves.is_empty() {
                same("Garrison 0 moves", &rest.to_vec(), &vec!["No cubes moved."])?;
            } else {
                let expected: Vec<String> = moves
                    .iter()
                    .map(|(origin, dest, troops, police)| {
                        let mix = match (*troops, *police) {
                            (t, 0) => several(t.into(), "Troop", "Troops"),
                            (0, p) => several(p.into(), "Police cube", "Police cubes"),
                            (t, p) => format!(
                                "{} and {}",
                                several(t.into(), "Troop", "Troops"),
                                several(p.into(), "Police cube", "Police cubes")
                            ),
                        };
                        format!("{origin} → {dest} · {mix}.")
                    })
                    .collect();
                let expected_refs: Vec<&str> = expected.iter().map(String::as_str).collect();
                same("Garrison move lines", &rest.to_vec(), &expected_refs)?;
                for (origin, dest, troops, police) in moves {
                    position.add(
                        origin,
                        Faction::Government,
                        Kind::Troops,
                        State::Ordinary,
                        -i32::from(*troops),
                    );
                    position.add(
                        origin,
                        Faction::Government,
                        Kind::Police,
                        State::Ordinary,
                        -i32::from(*police),
                    );
                    position.add(
                        dest,
                        Faction::Government,
                        Kind::Troops,
                        State::Ordinary,
                        i32::from(*troops),
                    );
                    position.add(
                        dest,
                        Faction::Government,
                        Kind::Police,
                        State::Ordinary,
                        i32::from(*police),
                    );
                }
            }
            return Ok(());
        }
        if title == "Sweep movement" {
            let (bal, destinations, moves) =
                done.sweep_moves.as_ref().ok_or("no Sweep movement")?;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            settles(
                payment,
                Faction::Government,
                title,
                (done, free),
                *bal,
                position,
            )?;
            let mut expected: Vec<String> = vec![];
            if !destinations.is_empty() {
                expected.push(format!("Swept {}.", destinations.join(", ")));
            }
            if moves.is_empty() {
                expected.push("No Troops moved.".into());
            } else {
                for (origin, dest, troops) in moves {
                    let count = several((*troops).into(), "Troop", "Troops");
                    expected.push(format!("{origin} → {dest} · {count}."));
                }
            }
            let expected_refs: Vec<&str> = expected.iter().map(String::as_str).collect();
            same("Sweep move lines", &rest.to_vec(), &expected_refs)?;
            for (origin, dest, troops) in moves {
                position.add(
                    origin,
                    Faction::Government,
                    Kind::Troops,
                    State::Ordinary,
                    -i32::from(*troops),
                );
                position.add(
                    dest,
                    Faction::Government,
                    Kind::Troops,
                    State::Ordinary,
                    i32::from(*troops),
                );
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Activation in {}") {
            let space = held[0];
            let (_, activated) = done
                .garrison_activations
                .iter()
                .chain(done.sweep_activations.iter())
                .find(|(s, _)| s == space)
                .ok_or("no Activation in this space")?;
            for (faction, count) in activated {
                position.add(
                    space,
                    *faction,
                    Kind::Guerrilla,
                    State::Underground,
                    -i32::from(*count),
                );
                position.add(
                    space,
                    *faction,
                    Kind::Guerrilla,
                    State::Active,
                    i32::from(*count),
                );
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Free Assault in {}") {
            let space = held[0];
            let (known, removed) = done
                .garrison_assault
                .as_ref()
                .ok_or("no Garrison free Assault")?;
            same("Free Assault space", &space, &known.as_str())?;
            for (faction, count) in removed {
                position.add(
                    space,
                    *faction,
                    Kind::Guerrilla,
                    State::Active,
                    -i32::from(*count),
                );
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Train in {}") {
            let space = held[0];
            let (_, bal, troops, police) = done
                .train_places
                .iter()
                .find(|(s, ..)| s == space)
                .ok_or("no Train placement in this space")?;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            settles(
                payment,
                Faction::Government,
                title,
                (done, free),
                *bal,
                position,
            )?;
            let expected = if *troops + *police == 0 {
                "No cubes placed.".to_owned()
            } else {
                let mix = match (*troops, *police) {
                    (t, 0) => several(t.into(), "Troop", "Troops"),
                    (0, p) => several(p.into(), "Police cube", "Police cubes"),
                    (t, p) => format!(
                        "{} and {}",
                        several(t.into(), "Troop", "Troops"),
                        several(p.into(), "Police cube", "Police cubes")
                    ),
                };
                format!("Government places {mix}.")
            };
            same("Train placement", &rest.to_vec(), &vec![expected.as_str()])?;
            position.add(
                space,
                Faction::Government,
                Kind::Troops,
                State::Ordinary,
                i32::from(*troops),
            );
            position.add(
                space,
                Faction::Government,
                Kind::Police,
                State::Ordinary,
                i32::from(*police),
            );
            return Ok(());
        }
        if let Some(held) = scan(title, "Government Base in {}") {
            let space = held[0];
            let (known, troops, police) =
                done.train_base.as_ref().ok_or("no Train Base exchange")?;
            same("Base space", &space, &known.as_str())?;
            let mix = match (*troops, *police) {
                (t, 0) => several(t.into(), "Troop", "Troops"),
                (0, p) => several(p.into(), "Police cube", "Police cubes"),
                (t, p) => format!(
                    "{} and {}",
                    several(t.into(), "Troop", "Troops"),
                    several(p.into(), "Police cube", "Police cubes")
                ),
            };
            same(
                "Base line",
                &lines[0],
                &format!("Government replaces {mix} with 1 Government Base.").as_str(),
            )?;
            position.add(
                space,
                Faction::Government,
                Kind::Troops,
                State::Ordinary,
                -i32::from(*troops),
            );
            position.add(
                space,
                Faction::Government,
                Kind::Police,
                State::Ordinary,
                -i32::from(*police),
            );
            position.add(space, Faction::Government, Kind::Base, State::Ordinary, 1);
            return Ok(());
        }
        if let Some(held) = scan(title, "Civic Action in {}") {
            let space = held[0];
            let [payment, effect] = &lines[..] else {
                return Err("expected two Civic Action lines".into());
            };
            let (_, bal, removed_terror, from, to) = done
                .train_civic
                .iter()
                .find(|(s, bal, ..)| {
                    s == space && position.resources[Faction::Government.index()] == *bal
                })
                .ok_or("no matching Civic Action step")?;
            pays(payment, Faction::Government, *bal, position)?;
            if *removed_terror {
                same("Civic Action line", effect, &"1 Terror marker removed.")?;
                *position.terror.get_mut(space).unwrap() -= 1;
            } else {
                let expected = format!(
                    "{} → {}.",
                    cuba_libre_unfolded::support_level(*from),
                    cuba_libre_unfolded::support_level(*to)
                );
                same("Civic Action line", effect, &expected.as_str())?;
                *position.support.get_mut(space).unwrap() = i32::from(*to);
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Assault in {}") {
            let space = held[0];
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            settles(
                payment,
                Faction::Government,
                title,
                (done, free),
                balance(space)?,
                position,
            )?;
            if done.unchanged.iter().any(|known| known == space) {
                return same("sentences", &rest.to_vec(), &vec![NOTHING]);
            }
            for line in rest {
                if let Some(held) = scan(line, "Syndicate: {} in place.") {
                    let n = number(held[0].split(' ').next().unwrap())?;
                    let closes = several(n, "Casino closes", "Casinos close");
                    same("Casinos", &held[0].to_owned(), &closes)?;
                    let of = (Faction::Syndicate, Kind::Casino);
                    position.add(space, of.0, of.1, State::Open, -n);
                    position.add(space, of.0, of.1, State::Closed, n);
                } else {
                    let held = scan(line, "{}: {} return{} to Available Forces.")
                        .ok_or("not a sentence")?;
                    let (n, kind, state) = group(held[1])?;
                    same("return", &held[2], &if n == 1 { "s" } else { "" })?;
                    position.add(space, faction(held[0])?, kind, state, -n);
                }
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "Fangio in {}") {
            let space = held[0];
            let (known, from, to, has_m26) = done.fangio_shift.as_ref().ok_or("no Fangio shift")?;
            same("Event space", &space, &known.as_str())?;
            same("lines", &lines.len(), &1)?;
            let expected = if from == to {
                format!(
                    "{space} is already at {} and does not shift.",
                    cuba_libre_unfolded::support_level(*from)
                )
            } else {
                let levels = from - to;
                let reason = if *has_m26 && levels == 1 {
                    "26July piece present; stops at Active Opposition"
                } else if *has_m26 {
                    "26July piece present; 2 levels"
                } else {
                    "no 26July piece; 1 level"
                };
                format!(
                    "{} → {} ({reason}).",
                    cuba_libre_unfolded::support_level(*from),
                    cuba_libre_unfolded::support_level(*to)
                )
            };
            same("Fangio shift line", &lines[0], &expected.as_str())?;
            *position.support.get_mut(space).unwrap() = i32::from(*to);
            return Ok(());
        }
        if title == "The Twelve" {
            let (known, mix) = done.twelve.as_ref().ok_or("no Event return")?;
            same("Event space", &known.as_deref(), &None)?;
            same("returned groups", &mix.len(), &0)?;
            same(
                "zero result",
                &lines,
                &vec![
                    "No Guerrilla was on the map, so none returned (local policy, #301; R 5.1.3).",
                ],
            )?;
            return Ok(());
        }
        if let Some(held) = scan(title, "The Twelve in {}") {
            let space = held[0];
            let (known, mix) = done.twelve.as_ref().ok_or("no Event return")?;
            same("Event space", &Some(space), &known.as_deref())?;
            same("returned groups", &lines.len(), &mix.len())?;
            for (line, group_id) in lines.iter().zip(mix) {
                let held =
                    scan(line, "{}: {} return{} to Available Forces.").ok_or("not a sentence")?;
                let (n, kind, state) = group(held[1])?;
                same("return", &held[2], &if n == 1 { "s" } else { "" })?;
                let owner = faction(held[0])?;
                // The id names the same faction, face and count.
                let slug = match owner {
                    Faction::M26 => "26july",
                    Faction::Directorio => "directorio",
                    Faction::Syndicate => "syndicate",
                    Faction::Government => "government",
                };
                let face = if state == State::Active {
                    "active"
                } else {
                    "underground"
                };
                same(
                    "group",
                    &group_id.as_str(),
                    &format!("{slug}-{face}-{n}").as_str(),
                )?;
                same("kind", &kind, &Kind::Guerrilla)?;
                position.add(space, owner, kind, state, -n);
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "{} removes its own pieces") {
            let owner = faction(held[0])?;
            let (cash, lines): (Vec<&str>, Vec<&str>) = (lines.iter()).partition(|line| {
                line.contains(" Cash returned with ") || line.starts_with("Cash Available ")
            });
            same(
                "returned Cash",
                &cash,
                &done.cash_returned.iter().map(String::as_str).collect(),
            )?;
            for line in lines {
                let held = scan(line, "{}: {}.").ok_or("not a sentence")?;
                for one in held[1].split(", ").flat_map(|part| part.split(" and ")) {
                    let (n, kind, state) = group(one)?;
                    position.add(held[0], owner, kind, state, -n);
                }
            }
            return Ok(());
        }
        if let Some(held) = scan(title, "{} Rallies in {}") {
            let (owner, space) = (faction(held[0])?, held[1]);
            let paid = done
                .rallies
                .iter()
                .find(|(faction, name, _)| *faction == owner && name == space)
                .ok_or("no Rally here")?
                .2;
            let line = match (paid, lines.as_slice()) {
                (None, [effect]) => *effect,
                (Some(balance), [effect, payment]) => {
                    if let Some((_, cost)) = done.early.iter().find(|(early, _)| early == title) {
                        let before = format!(
                            "{} had paid {} before.",
                            owner.name(),
                            resources(i32::from(*cost))
                        );
                        same("Rally cost", payment, &before.as_str())?;
                    } else {
                        same(
                            "Rally cost",
                            payment,
                            &format!(
                                "{} pays 1 Resource, {balance} → {}.",
                                owner.name(),
                                balance - 1
                            )
                            .as_str(),
                        )?;
                        position.pay(owner, 1);
                    }
                    *effect
                }
                _ => return Err("the Rally's effect and any payment are due".into()),
            };
            if let Some(held) = scan(line, "{} placed from Available Forces.") {
                let n = number(held[0].split(' ').next().unwrap())?;
                let placed = several(n, "Underground Guerrilla is", "Underground Guerrillas are");
                same("placed", &held[0].to_owned(), &placed)?;
                position.add(space, owner, Kind::Guerrilla, State::Underground, n);
                return Ok(());
            }
            if let Some(mix) = scan(
                line,
                "{} Underground and {} Active Guerrillas are replaced with 1 Base.",
            ) {
                let (underground, active) = (number(mix[0])?, number(mix[1])?);
                same("exchanged Guerrillas", &(underground + active), &2)?;
                position.add(
                    space,
                    owner,
                    Kind::Guerrilla,
                    State::Underground,
                    -underground,
                );
                position.add(space, owner, Kind::Guerrilla, State::Active, -active);
                position.add(space, owner, Kind::Base, State::Ordinary, 1);
            } else if line != "No piece moves." {
                turns(
                    line.strip_suffix('.').ok_or("no stop")?,
                    space,
                    owner,
                    position,
                )?;
            }
            return Ok(());
        }
        Err("not a title".into())
    }

    /// R 1.7: the faction whose pieces, closed Casinos apart, exceed all others' in a City
    /// or Province.
    fn controls(space: &Space) -> Option<Faction> {
        let count = |faction: Faction| -> i32 {
            space
                .pieces
                .iter()
                .filter(|p| p.faction == faction && p.state != State::Closed)
                .map(|p| i32::from(p.count))
                .sum()
        };
        let all: i32 = Faction::ALL.into_iter().map(count).sum();
        Faction::ALL
            .into_iter()
            .filter(|_| space.terrain != Terrain::EconomicCenter)
            .find(|f| count(*f) > all - count(*f))
    }

    /// R 1.6.3, 7.2 and 7.3: what `faction`'s victory counts, and its margin.
    fn standing(seen: &Observation, faction: Faction) -> (i16, i16) {
        let mut score = 0;
        for space in &seen.spaces {
            let (population, support) = (i16::from(space.population), i16::from(space.support));
            score += match faction {
                Faction::Government => population * support.max(0),
                Faction::M26 => population * (-support).max(0),
                Faction::Directorio if controls(space) == Some(faction) => population,
                _ => 0,
            };
            for p in space.pieces.iter().filter(|p| p.faction == faction) {
                let counts = match faction {
                    Faction::Government => false,
                    Faction::Syndicate => p.kind == Kind::Casino && p.state == State::Open,
                    _ => p.kind == Kind::Base,
                };
                score += if counts { i16::from(p.count) } else { 0 };
            }
        }
        let margin = match faction {
            Faction::Government => score - 18,
            Faction::M26 => score - 15,
            Faction::Directorio => score - 9,
            Faction::Syndicate => {
                (score - 7).min(i16::from(seen.resources[Faction::Syndicate.index()]) - 30)
            }
        };
        (score, margin)
    }

    /// Compute the consequences of this decision from the observed pieces and R 1.7/7.2.
    fn casino_words(before: &Observation, after: &Observation, id: &str) -> Vec<String> {
        let (earlier, _) = standing(before, Faction::Syndicate);
        let (later, _) = standing(after, Faction::Syndicate);
        let mut expected = vec![];
        if earlier != later {
            expected.push(format!("Syndicate open Casinos: {earlier} → {later}."));
        }
        let space = after.spaces.iter().find(|s| s.id == id).unwrap();
        let before = before.spaces.iter().find(|s| s.id == id).unwrap();
        let named = |f: Option<Faction>| f.map_or("none", Faction::name);
        let (from, to) = (controls(before), controls(space));
        if from != to {
            expected.push(format!(
                "{} Control: {} → {}.",
                space.name,
                named(from),
                named(to)
            ));
        }
        expected
    }

    fn notes(
        before: &Observation,
        after: &Observation,
        executor: Faction,
        recorded: Option<&str>,
        complete: bool,
    ) -> Vec<(String, Vec<String>)> {
        let name = |f: Option<Faction>| f.map_or("none", Faction::name);
        let control: Vec<String> = before
            .spaces
            .iter()
            .zip(&after.spaces)
            .map(|(was, is)| (controls(was), controls(is), &is.name))
            .filter(|(was, is, _)| was != is)
            .map(|(was, is, space)| format!("{space}: {} → {}.", name(was), name(is)))
            .collect();
        // R 1.4.1: what is not on the map is Available, out of the chart on p. 20.
        let chart = [
            (Faction::Government, Kind::Troops, "Troops", 15),
            (Faction::Government, Kind::Police, "Police cubes", 15),
            (Faction::Government, Kind::Base, "Bases", 2),
            (Faction::M26, Kind::Guerrilla, "Guerrillas", 15),
            (Faction::M26, Kind::Base, "Bases", 4),
            (Faction::Directorio, Kind::Guerrilla, "Guerrillas", 15),
            (Faction::Directorio, Kind::Base, "Bases", 4),
            (Faction::Syndicate, Kind::Guerrilla, "Guerrillas", 6),
            (Faction::Syndicate, Kind::Casino, "Casinos", 10),
        ];
        let left = |seen: &Observation, f, k, all: i32| -> i32 {
            let placed: i32 = seen
                .spaces
                .iter()
                .flat_map(|s| &s.pieces)
                .filter(|p| (p.faction, p.kind) == (f, k))
                .map(|p| i32::from(p.count))
                .sum();
            all - placed
        };
        let available: Vec<String> = chart
            .into_iter()
            .map(|(f, k, words, all)| (f, words, left(before, f, k, all), left(after, f, k, all)))
            .filter(|(_, _, was, is)| was != is)
            .map(|(f, words, was, is)| format!("{} {words}: {was} → {is}.", f.name()))
            .collect();
        // R 3.3.4: there are 20, for Terror and Sabotage together.
        let supply = |seen: &Observation| -> i32 {
            let placed = |s: &Space| i32::from(s.terror) + i32::from(s.sabotage);
            20 - seen.spaces.iter().map(placed).sum::<i32>()
        };
        let (was, is) = (supply(before), supply(after));
        let markers = if was == is {
            vec![]
        } else {
            vec![format!(
                "Terror and Sabotage markers available: {was} → {is} of 20."
            )]
        };
        let totals: Vec<String> = [
            (Faction::Government, "Government Total Support"),
            (Faction::M26, "26July Total Opposition + Bases"),
            (
                Faction::Directorio,
                "Directorio Controlled Population + Bases",
            ),
            (Faction::Syndicate, "Syndicate open Casinos"),
        ]
        .into_iter()
        .map(|(f, words)| (words, standing(before, f).0, standing(after, f).0))
        .filter(|(_, was, is)| was != is)
        .map(|(words, was, is)| format!("{words}: {was} → {is}."))
        .collect();
        // R 2.3.3, 2.3.4 and 2.3.7, and the shaded text of card 17.
        let mut eligibility: Vec<String> = vec![];
        if recorded == Some("Event") {
            eligibility.push(format!("{} recorded the Event.", executor.name()));
        } else if let Some(recorded) = recorded {
            eligibility.push(if recorded == "Limited Operation" {
                // The report words this box so (R 2.3.4–5).
                format!("{} recorded Limited Operation.", executor.name())
            } else {
                format!("{} is in the {recorded} box.", executor.name())
            });
        }
        // Back returns the executor to the role it chose its action in: 1st Eligible when
        // it is the card's 1st Eligible faction, 2nd Eligible otherwise (R 2.3.2–2.3.4).
        // A report names that decision only where the next decision it states changed.
        let back_next = |faction: Faction| {
            let role = if after.eligibility.first == faction {
                "1st Eligible"
            } else {
                "2nd Eligible"
            };
            (before.next != after.next).then(|| format!("Next: {}, {role}.", faction.name()))
        };
        // Back from an open Operation to the faction's own choice (#524, #563, #753). `check`
        // states what follows a finished action from the decisions.
        if !complete
            && before.executing == Some(executor)
            && after.executing.is_none()
            && let Some(line) = back_next(executor)
        {
            eligibility.push(line);
        }
        [
            ("Control", control),
            ("Available Forces", available),
            ("Markers", markers),
            ("Victory totals", totals),
            ("Eligibility", eligibility),
        ]
        .into_iter()
        .filter(|(_, lines)| !lines.is_empty())
        .map(|(title, lines)| (title.to_owned(), lines))
        .collect()
    }
}
