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
    explore::{drained, parallel},
    longest::{self, CARD_18, HANDOFF},
};
use cuba_libre_unfolded::{
    Choice, CloseTarget, EventStatus, Faction, Game, Kind, Observation, Space, State, Terrain,
    Transfer, TransferChoice,
    faction_seats::{Host, Player, SeatState, View},
    reports::{Action, Article, FromTo, Report, Reports},
    save::Session,
};
use std::{collections::BTreeMap, time::Instant};

/// A match played decision by decision. Its revisions are its decisions' count.
#[derive(Clone)]
struct Match {
    now: Game,
    /// What was seen before each decision, and now.
    seen: Vec<Observation>,
    /// Each decision: the faction that made it and its action.
    decisions: Vec<(Faction, String)>,
    reports: Reports,
}

impl Match {
    fn opening(seed: u64) -> Self {
        Self::at(Game::opening_with_seed(seed))
    }
    fn at(game: Game) -> Self {
        Self {
            reports: Reports::new(&game.observe()),
            seen: vec![game.observe()],
            now: game,
            decisions: vec![],
        }
    }
    fn played(seed: u64, actions: &[&str]) -> Self {
        let mut played = Self::opening(seed);
        played.play(actions);
        played
    }
    fn now(&self) -> &Observation {
        self.seen.last().unwrap()
    }
    fn revision(&self) -> u64 {
        self.now().revision
    }
    fn play(&mut self, actions: &[&str]) {
        for action in actions {
            let owner = self
                .now()
                .choices
                .iter()
                .find(|c| c.action() == *action)
                .unwrap_or_else(|| panic!("{action} is offered"))
                .owner;
            let revision = self.now().revision;
            self.now
                .submit(owner, revision, &format!("{revision}:{action}"))
                .unwrap_or_else(|error| panic!("{action}: {error}"));
            let seen = self.now.observe();
            self.reports.record_decision(&seen, action);
            self.seen.push(seen);
            self.decisions.push((owner, (*action).to_owned()));
        }
    }
    /// The last report of what followed `revision`.
    fn last_since(&self, revision: u64) -> Report {
        self.reports.since(revision).pop().expect("A report")
    }
    /// The report of the last action, whole.
    fn last(&self) -> Report {
        self.reports.all().pop().expect("A report")
    }
}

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
fn assert_report(played: &Match, report: &Report, expected: &str) {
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
        Eligibility: Government is in the Pass box. Next: Syndicate, 1st Eligible.",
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
            "terror:oriente",
            "terror:santiago",
            "end-terror",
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
            "terror:oriente",
            "terror:santiago",
            "transfer",
            "give:2:1",
            "remove",
            "remove:oriente:active:1",
            "done-removal",
            "end-terror",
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
        "terror:santiago",
        "end-terror",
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
            "terror:oriente",
            "end-terror",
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
    let expected = "[Directorio EventShaded, card 17 Alberto Bayo, 2nd Eligible, recorded nothing, complete]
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
        Eligibility: Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible. The Event keeps 26July Ineligible through card 18.";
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
            "26July is Ineligible for the next card.",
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
            "26July is Ineligible for the next card.",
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
        "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded nothing, complete]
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
        Eligibility: Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible.",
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
        Eligibility: Card 18: Government and Syndicate Eligible, 26July and Directorio Ineligible.";
    let mut played = Match::played(5, &HANDOFF);
    played.play(&["event:unshaded", "rally:beneficiary:directorio"]);
    assert_report(
        &played,
        &played.last(),
        &format!(
            "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded nothing, complete]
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
            "[Directorio EventUnshaded, card 17 Alberto Bayo, 2nd Eligible, recorded nothing, complete]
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
        Eligibility: Government is in the Operation Only box. Next: Syndicate, 2nd Eligible.",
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
        Eligibility: Government is in the Operation Only box. Next: Syndicate, 2nd Eligible.",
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
        Eligibility: Government is in the Operation Only box. Next: Syndicate, 2nd Eligible.",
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
        "terror:santiago",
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
    played.play(&["end-terror"]);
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

/// Transfers between two factions are told together, whatever their number: 26July asks
/// Syndicate three times and gets 2, nothing and 1, and gives Government 1 twice.
#[test]
fn repeated_transfers_are_told_together() {
    let mut played = Match::played(5, &["terror", "transfer", "ask:3:2", "authorize:2"]);
    played.play(&["transfer", "ask:3:4", "decline"]);
    played.play(&["transfer", "give:0:1", "transfer", "give:0:1"]);
    // End Terror follows a resolved space (#563).
    played.play(&[
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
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

/// A deterministic source of picks.
struct Picks(u64);

impl Picks {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

/// A choice among what the rules offer: first the kind of decision, so that the many
/// amounts of a transfer do not crowd out the rest, and an ending more rarely.
fn next_action(played: &Match, picks: &mut Picks) -> Option<String> {
    let mut kinds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for choice in &played.now().choices {
        if choice.supported {
            let action = choice.action().to_owned();
            let kind = action.split(':').next().unwrap().to_owned();
            kinds.entry(kind).or_default().push(action);
        }
    }
    for ending in ["pass", "end-terror", "end-assault", "done-removal"] {
        if kinds.len() > 1 && picks.below(4) > 0 {
            kinds.remove(ending);
        }
    }
    if kinds.is_empty() {
        return None;
    }
    let of = picks.below(kinds.len());
    let actions = kinds.into_values().nth(of).unwrap();
    Some(actions[picks.below(actions.len())].clone())
}

/// A match played by picks to an end of the build, or for `most` decisions.
/// `at` sees the match after each decision.
fn walk(seed: u64, most: usize, mut at: impl FnMut(&Match, &mut Picks)) {
    let mut picks = Picks(seed);
    let mut played = Match::opening(5 + seed % 12);
    // Most walks start where the later actions are, which a free walk seldom reaches.
    if seed % 4 >= 1 {
        played.play(&HANDOFF);
    }
    if seed % 4 == 3 {
        played.play(&CARD_18);
    }
    for _ in 0..most {
        let Some(action) = next_action(&played, &mut picks) else {
            break;
        };
        played.play(&[&action]);
        at(&played, &mut picks);
    }
}

#[test]
fn government_assault_begins_at_the_directorio_attack_handoff() {
    let mut played = Match::played(
        19,
        &[
            "pass",
            "directorio:attack",
            "attack:havana",
            "attack:roll",
            "attack:troop",
            "attack:police",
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
                    // The bounds `longest` measured. A Construct may reach 16 articles:
                    // walks that cannot end an empty Construct (#563) pay and manage
                    // Casinos further, each legal before #563 too (follow-up on the
                    // #563 pull request to measure it in `longest`).
                    let most = if report.action == cuba_libre_unfolded::reports::Action::Construct {
                        16
                    } else {
                        13
                    };
                    assert!(
                        words <= 1835 && articles <= most,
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
                host.hand_over(faction);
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

    // Random match sweep across seeds 0..100.
    let seeds: Vec<u64> = (0..100).collect();
    let random_cards: Vec<std::collections::BTreeSet<u8>> = parallel(&seeds, |_, &seed| {
        let mut seen = std::collections::BTreeSet::new();
        walk(seed, 50, |played, _| {
            check_game(&format!("seed-{seed}"), &played.now, &mut seen);
        });
        seen
    });
    for set in random_cards {
        cards_seen.extend(set);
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
            (Action::EventShaded, (1189, 8, 4)),
            (Action::EventUnshaded, (1835, 13, 4)),
            (Action::Assault, (1725, 10, 4)),
        ]
    );
    let mut passed = at_card_18();
    passed.play(&["government:pass"]);
    assert_eq!(length(&passed.last()), (127, 0, 1));
    // The shortest Assault pays for one space where nothing changes; an empty one
    // cannot finish (#563).
    let mut quiet = at_card_18();
    quiet.play(&["government:assault", "assault:matanzas:none", "end-assault"]);
    assert_eq!(length(&quiet.last()), (204, 1, 1));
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
            "terror:oriente",
            "terror:santiago",
            "end-terror",
        ],
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:oriente",
            "terror:santiago",
            "transfer",
            "give:2:1",
            "remove",
            "remove:oriente:active:1",
            "done-removal",
            "end-terror",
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
            "terror:santiago",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
        ],
        &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "end-terror",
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

    /// A position: what a report's sentences move.
    #[derive(Debug, PartialEq)]
    struct Position {
        resources: [i32; 4],
        pieces: Pieces,
        support: BTreeMap<String, i32>,
        terror: BTreeMap<String, i32>,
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
        opens: bool,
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
        kidnapped: bool,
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
        attack_paid: bool,
        attack_city: Option<String>,
        attack_resolution: Option<(Option<u8>, i32)>,
        attack_goods: bool,
        attack_targets: Vec<Kind>,
        shaded: bool,
        granted: Option<Faction>,
        /// The beneficiary of a Rally that ended in no space.
        no_rally: Option<Faction>,
        /// 26July went back, withdrawing its request to this giver if it had one.
        back: Option<Option<Faction>>,
        /// Government went back from card 17's Limited Assault (#524), not 26July.
        government_back: bool,
        /// Syndicate went back from card 17's Construct (#525), not 26July.
        syndicate_back: bool,
        passed: Option<[i32; 2]>,
        /// Profit's commit (R 4.5.1): the sentences its selection, seen before the
        /// commit, calls for; the space of each Casino it closes; Syndicate's gain.
        profit: Option<(Vec<String>, Vec<String>, i32)>,
        muscle: Option<CubesMoved>,
        bribe: Option<Bribed>,
        /// Shaded Fangio's commit (Card 21): the sentences its selection calls for, and
        /// the space of each closed Casino it opens.
        fangio_shaded: Option<(Vec<String>, Vec<String>)>,
    }

    fn request(seen: &Observation) -> Option<(Faction, Faction)> {
        match seen.transfer {
            Some(Transfer::Authorizing {
                giver, recipient, ..
            }) => Some((giver, recipient)),
            _ => None,
        }
    }

    /// Actions the reader deliberately tells nothing about, by their first two words
    /// (`""` for a one-word action, `"*"` for any second word): they open, choose,
    /// cancel or wait, or a later action is what the report tells. An action that
    /// reaches the last arm fails the reader unless listed here, so a new action, or
    /// a shape a guarded arm rejects (#555's `reprisal:move:…:cash:<n>`), is classified
    /// when first reached. Arms without a guard, such as Garrison's, Sweep's and
    /// Train's, still accept any shape of their action, and a listed pair accepts
    /// any later words.
    const UNTOLD: &[(&str, &str)] = &[
        ("air-strike", ""),
        ("attack", ""),
        ("attack", "finish"),
        ("back", ""),
        ("bribe", ""),
        ("bribe", "clear"),
        ("bribe", "drop"),
        ("bribe", "flip"),
        ("bribe", "leave"),
        ("bribe", "remove"),
        ("directorio", "attack"),
        ("directorio", "limited-operation"),
        ("directorio", "march"),
        ("directorio", "rally"),
        ("directorio", "terror"),
        ("done-removal", ""),
        ("end-assault", ""),
        ("end-construct", ""),
        ("event", "shaded"),
        ("event", "unshaded"),
        ("give", "*"),
        ("government", "assault"),
        ("government", "garrison"),
        ("government", "sweep"),
        ("government", "train"),
        ("infiltrate", ""),
        ("infiltrate", "cancel"),
        ("kidnap", ""),
        ("kidnap", "cancel"),
        ("m26", "event"),
        ("march", ""),
        ("march", "cancel-selection"),
        ("march", "destination"),
        ("march", "group"),
        ("march", "origin"),
        ("march", "quantity"),
        ("march", "undo"),
        ("muscle", ""),
        ("muscle", "change-destination"),
        ("muscle", "drop"),
        ("muscle", "leave"),
        ("muscle", "take"),
        ("muscle", "to"),
        ("profit", ""),
        ("profit", "close"),
        ("profit", "leave"),
        ("profit", "place"),
        ("profit", "side"),
        ("profit", "unselect"),
        ("remove", ""),
        ("reopen", ""),
        ("reprisal", ""),
        ("reprisal", "cancel"),
        ("reprisal", "space"),
        ("subvert", ""),
        ("subvert", "cancel"),
        ("syndicate", "construct"),
        ("syndicate", "construct-profit"),
        ("syndicate", "limited-operation"),
        ("syndicate", "limited-rally"),
        ("syndicate", "rally"),
        ("terror", ""),
        ("transfer", ""),
        ("transport", ""),
        ("transport", "cancel"),
        ("transport", "origin"),
        ("wait", ""),
    ];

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
                                if !ec && !already_paid.contains(destination) {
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
                    ("back-to-choice", _) => {
                        // Back is offered only before the first Operation effect. A
                        // transfer is not one in a Limited Operation, and what moved
                        // stays told: a Resource transfer is never erased (R 1.5.1; #530).
                        let giver = request(seen).map(|(giver, _)| giver);
                        let government = seen.executing == Some(Faction::Government);
                        let syndicate = seen.executing == Some(Faction::Syndicate);
                        let mut moved: Vec<_> = std::mem::take(&mut done.transfers)
                            .into_iter()
                            .filter(|(_, told)| !told.moves.is_empty())
                            .collect();
                        for (_, told) in &mut moved {
                            told.pending = None;
                        }
                        done = Self::default();
                        done.transfers = moved;
                        done.back = continues.then_some(giver);
                        done.government_back = government;
                        done.syndicate_back = syndicate;
                    }
                    ("end-terror", _) => {
                        if let Some(pair) = request(seen) {
                            let told = done.between(pair, true);
                            told.pending = None;
                            told.withdrawn += 1;
                        }
                    }
                    ("paid-rally", _) if parts[1] == "withdraw" => {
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
                        done.kidnapped = true;
                        done.at("Santiago de Cuba");
                    }
                    ("attack", _) if parts.len() == 2 && parts[1] != "finish" => {
                        let space_id = match parts[1] {
                            payment @ ("santiago" | "havana" | "camaguey-province") => payment,
                            _ => seen
                                .attack
                                .and_then(cuba_libre_unfolded::Attack::site)
                                .expect("Attack step has a paid space")
                                .id(),
                        };
                        let city = name(space_id);
                        done.at(&city);
                        done.attack_city = Some(city.clone());
                        match parts[1] {
                            "santiago" | "havana" | "camaguey-province" => {
                                done.attack_paid = true;
                                done.executed.push((city, held(*owner)));
                            }
                            "roll" | "ambush" => {
                                let face = match next.attack {
                                    Some(cuba_libre_unfolded::Attack::Resolved {
                                        face, ..
                                    }) => face,
                                    _ => panic!("missing committed Attack result"),
                                };
                                let n = seen
                                    .spaces
                                    .iter()
                                    .find(|space| space.id == space_id)
                                    .unwrap()
                                    .pieces
                                    .iter()
                                    .filter(|g| g.faction == *owner && g.kind == Kind::Guerrilla)
                                    .map(|g| i32::from(g.count))
                                    .sum();
                                done.attack_resolution = Some((face, n));
                            }
                            "troop" => done.attack_targets.push(Kind::Troops),
                            "police" => done.attack_targets.push(Kind::Police),
                            "guerrilla" => done.attack_targets.push(Kind::Guerrilla),
                            step => panic!("unexpected Attack step {step}"),
                        }
                        let supply = |view: &Observation| {
                            view.available
                                .iter()
                                .filter(|g| g.faction == *owner && g.kind == Kind::Guerrilla)
                                .map(|g| g.count)
                                .sum::<u8>()
                        };
                        done.attack_goods |= supply(next) < supply(seen);
                    }
                    ("terror", _) if parts.len() == 2 => {
                        done.at(&name(parts[1]));
                        done.executed.push((name(parts[1]), held(Faction::M26)));
                    }
                    ("directorio", _)
                        if parts.len() == 3 && parts[1] == "terror" && parts[2] != "finish" =>
                    {
                        done.at(&name(parts[2]));
                        done.executed
                            .push((name(parts[2]), held(Faction::Directorio)));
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
                            opens: parts[2] == "open",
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
                    ("remove", _) if parts.len() == 4 => {
                        done.at(&name(parts[1]));
                        let remover = seen.executing.unwrap();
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
                    ("paid-rally", _) => {
                        // The open Rally's faction: 26July's or Directorio's on card
                        // 17 (#523) or Syndicate's there (#556), 26July's on card 22,
                        // Directorio's on 19 and 21.
                        let faction = seen
                            .paid_rally
                            .as_ref()
                            .expect("a paid Rally step has its Rally open")
                            .faction;
                        let space = name(parts[1]);
                        done.at(&space);
                        done.rallies.push((faction, space, Some(held(faction))));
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
                    (head, _) => {
                        let second = parts.get(1).copied().unwrap_or("");
                        assert!(
                            UNTOLD
                                .iter()
                                .any(|&(h, s)| h == head && (s == "*" || s == second)),
                            "the reports reader has no arm for `{action}`: tell what it \
                             commits, or add ({head:?}, {second:?}) to UNTOLD"
                        );
                    }
                }
            }
            done
        }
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
        // Card 20: Syndicate is 2nd Eligible once 26July's Event has returned its mix.
        let twelve_resolved = (card == 20)
            .then(|| {
                played.decisions[..from]
                    .iter()
                    .position(|(_, a)| a.starts_with("the-twelve:remove"))
            })
            .flatten();
        // Card 22: Syndicate is 2nd Eligible once 26July finishes Rally (Operation Only).
        let raul_syndicate = (card == 22 && before.finished)
            .then(|| {
                played.decisions[..from].iter().rposition(|(_, a)| {
                    matches!(
                        a.as_str(),
                        "paid-rally:finish" | "paid-rally:decline-launder"
                    )
                })
            })
            .flatten();
        let card_start = played.decisions[..from]
            .iter()
            .rposition(|(_, a)| a == "advance-card")
            .map_or(0, |index| index + 1);
        let syndicate_handoff = raul_syndicate.or(twelve_resolved).or_else(|| {
            (card == 18)
                .then(|| {
                    played.decisions[card_start..from]
                        .iter()
                        .position(|(_, a)| matches!(a.as_str(), "government:pass" | "end-assault"))
                        .map(|offset| card_start + offset)
                })
                .flatten()
        });
        let placement_decision =
            |action: &str| action == "manifesto:decline" || action.starts_with("manifesto:place:");
        let manifesto_end = played
            .decisions
            .iter()
            .enumerate()
            .filter(|(_, (_, a))| placement_decision(a))
            .nth(3)
            .map(|(index, _)| index + 1);
        let paid_rally = card == 19 && manifesto_end.is_some_and(|end| from >= end);
        let manifesto = card == 19 && !paid_rally;
        // Card 20: 26July is 1st Eligible and only its shaded Event is played.
        let twelve = card == 20 && twelve_resolved.is_none();
        // Card 21: Directorio is 2nd Eligible once Government's Fangio Event has committed.
        let fangio_resolved = (card == 21)
            .then(|| {
                played.decisions[..from].iter().position(|(_, a)| {
                    a == "fangio:shaded:commit" || a.starts_with("fangio:shift:")
                })
            })
            .flatten();
        let fangio = card == 21 && fangio_resolved.is_none();
        let fangio_directorio = fangio_resolved.is_some();
        // After 26July's Operation on card 17: its ended Terror or finished Rally.
        let card_17_after_terror = card == 17
            && played.decisions[..from].iter().any(|(_, a)| {
                matches!(
                    a.as_str(),
                    "end-terror"
                        | "march:finish"
                        | "attack:finish"
                        | "paid-rally:finish"
                        | "directorio:terror:finish"
                )
            });
        // #524, #550, #551, #552: Government's finished 1st Eligible Assault, Train, Garrison
        // or Sweep hands Syndicate the card as its Pass does.
        let card_17_gov_passed = card == 17
            && played.decisions[..from].iter().any(|(_, a)| {
                matches!(
                    a.as_str(),
                    "government:pass"
                        | "end-assault"
                        | "train:finish"
                        | "garrison:finish"
                        | "sweep:finish"
                )
            });
        let card_17_dir_passed = card == 17
            && played.decisions[..from]
                .iter()
                .any(|(_, a)| a == "directorio:pass");
        // A first-Eligible Directorio Attack ends at Finish. The next revision
        // belongs to Government and is the start of its report.
        let directorio_attack_handoff = (card == 17
            && played.decisions[card_start..from].contains(&(Faction::M26, "pass".into())))
        .then(|| {
            played.decisions[card_start..from]
                .iter()
                .position(|(faction, action)| {
                    *faction == Faction::Directorio && action == "attack:finish"
                })
                .map(|offset| card_start + offset + 1)
        })
        .flatten();
        let executor = if fangio {
            Faction::Government
        } else if fangio_directorio {
            Faction::Directorio
        } else if raul_syndicate.is_some() || twelve_resolved.is_some() {
            Faction::Syndicate
        } else if twelve {
            Faction::M26
        } else if paid_rally {
            Faction::Directorio
        } else if manifesto {
            Faction::M26
        } else if card == 18 {
            if syndicate_handoff.is_some() {
                Faction::Syndicate
            } else {
                Faction::Government
            }
        } else if card == 17
            && (card_17_gov_passed
                || (before.event_executor == Some(Faction::Government)
                    && before.event.as_ref().is_some_and(|e| e.outcome().is_some())))
        {
            Faction::Syndicate
        } else if card == 17
            && (card_17_dir_passed
                || directorio_attack_handoff.is_some()
                || (before.event_executor == Some(Faction::Directorio)
                    && before.event.as_ref().is_some_and(|e| e.outcome().is_some())))
        {
            Faction::Government
        } else if card == 17
            && before.finished
            && played.decisions[card_start..from].contains(&(Faction::M26, "pass".into()))
            && played.decisions[card_start..from]
                .contains(&(Faction::Directorio, "paid-rally:finish".into()))
        {
            // Directorio's Rally as 1st Eligible after 26July Passed (#523).
            Faction::Government
        } else if before.finished {
            Faction::Directorio
        } else {
            Faction::M26
        };
        let all = || played.decisions[..to].iter().map(|(_, a)| a.as_str());
        let chosen = |upto: usize| -> Option<&str> {
            let seen = &played.seen[upto];
            // Scope per-card so decisions on earlier cards never bleed into later cards.
            let since = played.decisions[..upto]
                .iter()
                .rposition(|(_, a)| a == "advance-card")
                .map_or(0, |index| index + 1);
            let made = |action: &str| {
                played.decisions[since..upto]
                    .iter()
                    .any(|(_, a)| a == action)
            };
            if card == 17 && seen.event_executor == Some(executor) {
                if made("event:shaded") {
                    return Some("the Event, shaded text");
                }
                if made("event:unshaded") {
                    return Some("the Event, unshaded text");
                }
            }
            match executor {
                Faction::M26 if twelve => {
                    let card_20 = 1 + played.decisions[..upto]
                        .iter()
                        .rposition(|(_, a)| a == "advance-card")
                        .unwrap();
                    played.decisions[card_20..upto]
                        .iter()
                        .any(|(_, a)| a == "event:shaded")
                        .then_some("the Event, shaded text")
                }
                Faction::M26 if manifesto => {
                    made("m26:event").then_some("Sierra Maestra Manifesto")
                }
                Faction::M26 if made("pass") => Some("Pass"),
                // 26July's paid Rally on card 17 or 22: its latest action choice,
                // unless it went back from it.
                Faction::M26 => played.decisions[since..upto]
                    .iter()
                    .rev()
                    .find_map(|(_, action)| match action.as_str() {
                        "rally" => Some(Some("Rally")),
                        "attack" => Some(Some("Attack")),
                        "march" => Some(Some("March")),
                        "terror" => Some(Some("Terror")),
                        "back-to-choice" => Some(None),
                        _ => None,
                    })
                    .flatten(),
                Faction::Directorio
                    if (card == 17 || fangio_directorio) && made("directorio:pass") =>
                {
                    Some("Pass")
                }
                Faction::Directorio if paid_rally || fangio_directorio => played.decisions
                    [since..upto]
                    .iter()
                    .rev()
                    .find(|(_, a)| matches!(a.as_str(), "directorio:rally" | "back-to-choice"))
                    .and_then(|(_, a)| (a == "directorio:rally").then_some("Rally")),
                // Directorio can reconsider and open a different Operation before its first effect.
                Faction::Directorio if card == 17 => played.decisions[since..upto]
                    .iter()
                    .rev()
                    .find_map(|(actor, action)| {
                        if *actor != Faction::Directorio {
                            return None;
                        }
                        match action.as_str() {
                            "directorio:rally" | "directorio:limited-operation" => {
                                Some(Some("Rally"))
                            }
                            "directorio:attack" => Some(Some("Attack")),
                            "directorio:march" => Some(Some("March")),
                            "directorio:terror" => Some(Some("Terror")),
                            "event:shaded" => Some(Some("the Event, shaded text")),
                            "event:unshaded" => Some(Some("the Event, unshaded text")),
                            "back-to-choice" => Some(None),
                            _ => None,
                        }
                    })
                    .flatten(),
                Faction::Directorio => None,
                Faction::Government if fangio && made("event:shaded") => {
                    Some("the Event, shaded text")
                }
                Faction::Government if fangio => {
                    made("event:unshaded").then_some("the Event, unshaded text")
                }
                Faction::Government if made("government:pass") => Some("Pass"),
                // #524, #550, #551: an Assault, Train, or Garrison that went back chose nothing.
                Faction::Government => played.decisions[since..upto]
                    .iter()
                    .rev()
                    .find_map(|(_, a)| match a.as_str() {
                        "government:assault" => Some("Assault"),
                        "government:train" => Some("Train"),
                        "government:garrison" => Some("Garrison"),
                        "government:sweep" => Some("Sweep"),
                        "back-to-choice" => Some(""),
                        _ => None,
                    })
                    .filter(|a| !a.is_empty()),
                Faction::Syndicate if made("syndicate:pass") => Some("Pass"),
                // #525, #556: card 17's Construct or Rally is Limited when opened from its
                // Limited Operation option, after the 1st Eligible's Operation.
                Faction::Syndicate if card == 17 => played.decisions[since..upto]
                    .iter()
                    .rev()
                    .find_map(|(_, a)| match a.as_str() {
                        "syndicate:limited-operation" => Some("Limited Construct"),
                        "syndicate:limited-rally" => Some("Limited Rally"),
                        "syndicate:rally" => Some("Rally"),
                        "syndicate:construct" | "syndicate:construct-profit" => Some("Construct"),
                        "back-to-choice" => Some(""),
                        _ => None,
                    })
                    .filter(|a| !a.is_empty()),
                Faction::Syndicate
                    if seen.executing == Some(Faction::Syndicate)
                        || seen.construct_launder_pending
                        || made("end-construct")
                        || made("construct:decline-launder") =>
                {
                    Some(if card == 20 || made("government:pass") {
                        "Construct"
                    } else {
                        "Limited Construct"
                    })
                }
                Faction::Syndicate => None,
            }
        };
        // Where the action began: at the opening, or after the decision that ended the last.
        let ended_by = |prev: Faction, actions: &[&str]| {
            1 + played.decisions[..from]
                .iter()
                .enumerate()
                .rposition(|(i, (_, a))| {
                    let resolved = |seen: &Observation| {
                        seen.event_executor == Some(prev)
                            && seen.event.as_ref().is_some_and(|e| e.outcome().is_some())
                    };
                    // The decision that resolved the Event, not every later one (#524:
                    // Government's Assault follows an Event with several decisions).
                    actions.contains(&a.as_str())
                        || (resolved(&played.seen[i + 1]) && !resolved(&played.seen[i]))
                })
                .unwrap_or(0)
        };
        let began = match executor {
            Faction::M26 if manifesto || twelve || card == 22 => {
                1 + all().rposition(|a| a == "advance-card").unwrap()
            }
            Faction::M26 => 0,
            Faction::Directorio if fangio_directorio => 1 + fangio_resolved.unwrap(),
            Faction::Directorio if paid_rally => manifesto_end.unwrap(),
            Faction::Directorio => ended_by(
                Faction::M26,
                &[
                    "pass",
                    "end-terror",
                    "attack:finish",
                    "march:finish",
                    "paid-rally:finish",
                    "resolve-shaded",
                ],
            ),
            Faction::Government if card == 17 => directorio_attack_handoff.unwrap_or_else(|| {
                ended_by(
                    Faction::Directorio,
                    &[
                        "directorio:pass",
                        "directorio:terror:finish",
                        "resolve-shaded",
                        "paid-rally:finish",
                        "march:finish",
                    ],
                )
            }),
            Faction::Government if fangio => 1 + all().rposition(|a| a == "advance-card").unwrap(),
            Faction::Government => 1 + all().position(|a| a == "advance-card").unwrap_or(0),
            Faction::Syndicate if card == 17 => ended_by(
                Faction::Government,
                &[
                    "government:pass",
                    "end-assault",
                    "train:finish",
                    "garrison:finish",
                    "sweep:finish",
                    "resolve-shaded",
                ],
            ),
            Faction::Syndicate => 1 + syndicate_handoff.unwrap(),
        };
        let continues = from > began;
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
        let manifesto_complete = manifesto
            && placement_decision(last)
            && all().filter(|a| placement_decision(a)).count() == 4;
        let complete = matches!(
            last,
            "pass"
                | "end-terror"
                | "directorio:terror:finish"
                | "attack:finish"
                | "march:finish"
                | "government:pass"
                | "end-assault"
                | "train:finish"
                | "garrison:finish"
                | "sweep:finish"
                | "syndicate:pass"
                | "directorio:pass"
                | "construct:decline-launder"
                | "paid-rally:decline-launder"
        ) || (last == "end-construct" && !after.construct_launder_pending)
            || (last == "paid-rally:finish"
                && after.paid_rally.as_ref().is_none_or(|r| !r.launder_pending))
            || (card == 17 && after.event_executor == Some(executor) && ended(after))
            || manifesto_complete
            || (twelve && last.starts_with("the-twelve:remove"))
            || (fangio && (last == "fangio:shaded:commit" || last.starts_with("fangio:shift:")));
        let kidnapped = all().any(|a| a == "kidnap:roll");
        let infiltrated = executor == Faction::M26
            && all().any(|a| a.starts_with("infiltrate:") && a != "infiltrate:cancel");
        let subverted = executor == Faction::Directorio
            && all().any(|a| a.starts_with("subvert:") && a != "subvert:cancel");
        let with_activity = executor == Faction::Government
            && all().any(|a| {
                a.starts_with("transport:move:")
                    || a.starts_with("air-strike:strike:")
                    || a.starts_with("reprisal:here:")
                    || a.starts_with("reprisal:move:")
            });
        // R 2.3.4: the box of a recorded action. A 1st Eligible Event records `Event`
        // (cards 17, 19, 20, 21); a 2nd Eligible Event settles card 17 without a box.
        let card_17_first_event = card == 17
            && complete
            && !card_17_after_terror
            && after.event_executor == Some(executor);
        let card_17_after_first = card_17_after_terror
            || (card == 17
                && before.event_executor.is_some()
                && before.event_executor != Some(executor)
                && before.event.as_ref().is_some_and(|e| e.outcome().is_some()));
        let recorded = match last {
            "pass" | "government:pass" | "syndicate:pass" | "directorio:pass" => Some("Pass"),
            // After another faction's Event the rules name no box, Subvert or not.
            "march:finish" | "paid-rally:finish"
                if infiltrated || (subverted && !card_17_after_first) =>
            {
                Some("Operation + Special Activity")
            }
            "march:finish" | "attack:finish" if card_17_after_terror => Some("Limited Operation"),
            "march:finish" | "attack:finish" if card_17_after_first => {
                Some("Operation + Special Activity (local policy)")
            }
            "attack:finish" if all().any(|a| a == "attack:ambush") => {
                Some("Operation + Special Activity")
            }
            "march:finish" | "attack:finish" => Some("Operation Only"),
            "end-terror" if kidnapped => Some("Operation + Special Activity"),
            // R 2.3.4–5: card 17's Assault, Train, Garrison and Sweep after 26July's Operation are
            // Limited Operations; after another faction's Event they take the
            // Operation + Special Activity box (local policy, #521).
            "end-assault" | "train:finish" | "garrison:finish" | "sweep:finish"
                if card_17_after_terror =>
            {
                Some("Limited Operation")
            }
            "end-assault" | "train:finish" | "garrison:finish" | "sweep:finish"
                if card_17_after_first =>
            {
                Some("Operation + Special Activity (local policy)")
            }
            "end-assault" | "train:finish" | "garrison:finish" | "sweep:finish"
                if with_activity =>
            {
                Some("Operation + Special Activity")
            }
            "directorio:terror:finish" if card_17_after_terror => Some("Limited Operation"),
            "directorio:terror:finish" if card_17_after_first => {
                Some("Operation + Special Activity (local policy)")
            }
            "end-terror"
            | "end-assault"
            | "train:finish"
            | "garrison:finish"
            | "sweep:finish"
            | "directorio:terror:finish" => Some("Operation Only"),
            // Directorio's Rally on card 17 (#523): after 26July's Event, the box policy;
            // after its Operation, a Limited Operation; as 1st Eligible, Operation Only.
            "paid-rally:finish"
                if card == 17
                    && complete
                    && after.event_executor.is_some_and(|e| e != executor) =>
            {
                Some("Operation + Special Activity (local policy)")
            }
            "paid-rally:finish" if card == 17 && complete && card_17_after_terror => {
                Some("Limited Operation")
            }
            "paid-rally:finish" if matches!(card, 17 | 22) && complete => Some("Operation Only"),
            "paid-rally:decline-launder" if card == 22 => Some("Operation Only"),
            // R 2.3.4: the 2nd Eligible after 26July's Event executes an Operation,
            // with a Special Activity if desired.
            "end-construct" if !complete => None,
            // #525: card 17's Construct after the 1st Eligible's Operation is Limited;
            // after its Event, it takes the Operation + Special Activity box (local
            // policy); as 1st Eligible, its own box, with Profit once committed.
            "end-construct"
                if card == 17
                    && all().any(|a| {
                        matches!(
                            a,
                            "end-terror"
                                | "march:finish"
                                | "attack:finish"
                                | "paid-rally:finish"
                                | "end-assault"
                                | "train:finish"
                                | "garrison:finish"
                                | "sweep:finish"
                        )
                    }) =>
            {
                Some("Limited Operation")
            }
            "end-construct" if card_17_after_first => {
                Some("Operation + Special Activity (local policy)")
            }
            "end-construct"
                if card == 17
                    && all().any(|a| {
                        matches!(a, "profit:commit" | "muscle:commit" | "bribe:commit")
                    }) =>
            {
                Some("Operation + Special Activity")
            }
            "end-construct" if card == 17 => Some("Operation Only"),
            "end-construct" if card == 20 => Some("Operation + Special Activity (local policy)"),
            "end-construct" if all().any(|a| a == "government:pass") => Some("Operation Only"),
            "end-construct" | "construct:decline-launder" => Some("Limited Operation"),
            _ if card_17_first_event => Some("Event"),
            _ if manifesto_complete => Some("Event"),
            _ if twelve && complete => Some("Event"),
            _ if fangio && complete => Some("Event"),
            _ => None,
        };
        same("faction", &report.faction, &executor)?;
        same("card", &report.card, &card)?;
        let title = match card {
            17 => "Alberto Bayo",
            18 => "Pact of Caracas",
            19 => "Sierra Maestra Manifesto",
            20 => "The Twelve",
            21 => "Fangio",
            22 => "Raúl",
            _ => return Err(format!("unexpected card {card}")),
        };
        same("card title", &report.card_title, &title)?;
        let role = if card == 17 {
            // #524, #550, #551: Syndicate after Government's finished 1st Eligible Operation.
            let after_gov_op = played.decisions[..from].iter().any(|(_, a)| {
                matches!(
                    a.as_str(),
                    "end-assault" | "train:finish" | "garrison:finish" | "sweep:finish"
                )
            });
            if card_17_after_first || after_gov_op {
                "2nd Eligible"
            } else {
                "1st Eligible"
            }
        } else if fangio || (card == 22 && executor == Faction::M26) {
            "1st Eligible"
        } else if (card == 22 && executor == Faction::Syndicate)
            || (!manifesto
                && !twelve
                && (executor == Faction::Directorio
                    || syndicate_handoff.is_some_and(|index| {
                        played.decisions[index].1 == "end-assault"
                            || played.decisions[index].1.starts_with("the-twelve:remove")
                    })))
        {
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
        told.sort();
        expected.sort();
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
        let notes = notes(before, after, executor, recorded, complete);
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
        if let Some([from, to]) = done.passed {
            let gained = resources(to - from);
            return Some(format!(
                "{} receives {gained}, {from} → {to}.",
                executor.name()
            ));
        }
        if done.kidnapped {
            let kidnap = after.kidnap.as_ref().unwrap();
            let taken = kidnap.die.min(kidnap.government_before);
            let taken = if taken == 0 {
                "Government has no Resources to take".to_owned()
            } else {
                format!("26July takes {} from Government", resources(taken.into()))
            };
            return Some(format!(
                "Kidnap in Santiago de Cuba: the die shows {}, and {taken}.",
                kidnap.die
            ));
        }
        done.granted
            .map(|f| format!("{} grants the free Rally to {}.", executor.name(), f.name()))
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
        let attack_city = done.attack_city.as_deref().unwrap_or("Santiago de Cuba");
        due.extend(done.march.iter().map(|_| "March".to_owned()));
        if let Some((space, _, _)) = &done.infiltrate {
            due.push(format!("Infiltrate in {space}"));
        }
        if let Some((space, ..)) = &done.subvert {
            due.push(format!("Subvert in {space}"));
        }
        if done.transport.is_some() {
            due.push("Transport".into());
        }
        if done.air_strike.is_some() {
            due.push("Air Strike".into());
        }
        if done.reprisal.is_some() {
            due.push("Reprisal".into());
        }
        if let Some((face, _)) = done.attack_resolution {
            let procedure = if face.is_some() { "Attack" } else { "Ambush" };
            due.push(format!("{procedure} in {attack_city}"));
        }
        due.extend(
            done.attack_targets
                .iter()
                .map(|_| "Target removed".to_owned()),
        );
        if done.attack_goods {
            due.push(format!("Captured goods in {attack_city}"));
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
        if done.kidnapped {
            due.push("Kidnap in Santiago de Cuba".into());
        }
        let operation = match executor {
            _ if done.attack_paid => "Attack",
            Faction::M26 | Faction::Directorio => "Terror",
            Faction::Syndicate => "Construct",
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
        due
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
                    format!("{level} → Neutral."),
                ],
            );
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
        let city = done.attack_city.as_deref().unwrap_or("Santiago de Cuba");
        let attack = format!("Attack in {city}");
        if title == attack && lines == [format!("{} paid 1 Resource.", reporter.name())] {
            same("die", &article.die, &None)?;
            position.pay(reporter, 1);
            return Ok(());
        }
        if title == attack || title == format!("Ambush in {city}") {
            let (face, strength) = done.attack_resolution.ok_or("no resolution")?;
            same("face", &article.die, &face)?;
            let n = if face.is_some() { strength } else { 1 };
            let mut sentences = vec![format!(
                "Activated {n} {}.",
                if n == 1 { "Guerrilla" } else { "Guerrillas" }
            )];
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
            same(
                "placement",
                &lines,
                &vec![
                    format!(
                        "{} placed one Available Guerrilla Underground.",
                        reporter.name()
                    )
                    .as_str(),
                ],
            )?;
            position.add(city, reporter, Kind::Guerrilla, State::Underground, 1);
            return Ok(());
        }
        if title == "Target removed" {
            let kind = match lines.as_slice() {
                ["One Troop returned to Government Available Forces."] => Kind::Troops,
                ["One Police cube returned to Government Available Forces."] => Kind::Police,
                ["One Guerrilla returned to 26July Available Forces."] => Kind::Guerrilla,
                _ => return Err("unrecognized Attack target".into()),
            };
            same("die", &article.die, &None)?;
            let (faction, state) = if kind == Kind::Guerrilla {
                (Faction::M26, State::Underground)
            } else {
                (Faction::Government, State::Ordinary)
            };
            position.add(city, faction, kind, state, -1);
            return Ok(());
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
            let executor = match after.current_card {
                _ if done.government_back => Faction::Government,
                _ if done.syndicate_back => Faction::Syndicate,
                // 26July from Terror or Rally, Directorio from its Rally (#523).
                17 => reporter,
                18 => Faction::Syndicate,
                19 => Faction::Directorio,
                _ => Faction::M26,
            };
            let expected = done.back.flatten().map_or_else(
                || format!("{} goes back to its action choice.", executor.name()),
                |giver| {
                    format!(
                        "{} withdraws its request to {}.",
                        executor.name(),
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
            same("space", &held[0], &"Santiago de Cuba")?;
            let kidnap = after.kidnap.as_ref().unwrap();
            let taken = i32::from(kidnap.die.min(kidnap.government_before));
            let (g, m) = (
                i32::from(kidnap.government_before),
                i32::from(kidnap.m26_before),
            );
            position.pay(Faction::Government, taken);
            position.pay(Faction::M26, -taken);
            let took = if taken == 0 {
                "Government has no Resources to take.".to_owned()
            } else {
                format!(
                    "26July takes {} from Government: Government {g} → {}, 26July {m} → {}.",
                    resources(taken),
                    g - taken,
                    m + taken
                )
            };
            same("die", &article.die, &Some(kidnap.die))?;
            let die = format!("The die shows {}.", kidnap.die);
            return same("sentences", &article.lines, &vec![die, took]);
        }
        if let Some(held) = scan(title, "Terror in {}") {
            let space = held[0];
            let [payment, turn, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            pays(payment, reporter, balance(space)?, position)?;
            let turn = turn.strip_suffix('.').ok_or("no stop")?;
            turns(turn, space, reporter, position)?;
            for line in rest {
                if let Some(held) = scan(line, "{} → {}.") {
                    let now = position.support.get_mut(space).unwrap();
                    same("level", &level(held[0])?, now)?;
                    *now = level(held[1])?;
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
            let from = balance(space)?;
            let expected_payment = format!("Syndicate pays 5 Resources, {from} → {}.", from - 5);
            position.pay(payer, 5);
            let outcome = if constructed.opens {
                position.add(space, payer, Kind::Casino, State::Closed, -1);
                position.add(space, payer, Kind::Casino, State::Open, 1);
                "Syndicate opened 1 closed Casino."
            } else {
                position.add(space, payer, Kind::Casino, State::Closed, 1);
                "Syndicate placed 1 closed Casino."
            };
            let mut expected = vec![expected_payment, outcome.to_owned()];
            expected.extend(constructed.effects.iter().cloned());
            return same("sentences", &article.lines, &expected);
        }
        const NOTHING: &str = "No piece is removed or closed.";
        if scan(title, "Assault in {} spaces").is_some() {
            // R 6.3.1: Firm costs 2 in each.
            let n = done.unchanged.len() as i32;
            position.pay(Faction::Government, 2 * n);
            let expected = vec![
                NOTHING.to_owned(),
                format!(
                    "Government pays 2 Resources in each of {}.",
                    listing(&done.unchanged)
                ),
            ];
            return same("sentences", &article.lines, &expected);
        }
        if title == "Garrison movement" {
            let (bal, moves) = done.garrison_moves.as_ref().ok_or("no Garrison movement")?;
            let [payment, rest @ ..] = &lines[..] else {
                return Err("sentences left out".into());
            };
            pays(payment, Faction::Government, *bal, position)?;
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
            pays(payment, Faction::Government, *bal, position)?;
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
            pays(payment, Faction::Government, *bal, position)?;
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
            pays(payment, Faction::Government, balance(space)?, position)?;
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
        // R 3.3.4: there are 20.
        let supply = |seen: &Observation| -> i32 {
            20 - seen.spaces.iter().map(|s| i32::from(s.terror)).sum::<i32>()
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
        } else if let Some(recorded) = recorded
            && (executor != Faction::Syndicate || matches!(before.current_card, 17 | 20 | 22))
        {
            eligibility.push(if recorded == "Limited Operation" {
                // R 2.3.4–5: Limited Operation has no box on the Sequence of Play track.
                format!("{} recorded Limited Operation.", executor.name())
            } else if recorded == "Operation + Special Activity (local policy)" {
                // Card 20's box is local policy; the glossary names it.
                format!(
                    "{} is in the Operation + Special Activity box (local policy).",
                    executor.name()
                )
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
        let mut say = |line: &str| eligibility.push(line.to_owned());
        match (complete, executor, recorded) {
            (false, Faction::Directorio, _)
                if before.current_card == 19
                    && before.executing == Some(Faction::Directorio)
                    && after.executing.is_none() =>
            {
                say("Next: Directorio, 2nd Eligible.");
            }
            // Back from Construct (Limited or, since #563, ordinary) to Syndicate's choice.
            (false, Faction::Syndicate, _)
                if before.executing == Some(Faction::Syndicate) && after.executing.is_none() =>
            {
                if let Some(line) = back_next(Faction::Syndicate) {
                    say(&line);
                }
            }
            // #524, #563: back from an Assault to Government's choice.
            (false, Faction::Government, _)
                if before.executing == Some(Faction::Government) && after.executing.is_none() =>
            {
                if let Some(line) = back_next(Faction::Government) {
                    say(&line);
                }
            }
            (false, ..) => {}
            // R 2.3.4, 2.3.7: after the 1st Eligible's Event the 2nd decides, and the
            // executing faction will be Ineligible for the next card.
            (_, Faction::M26, Some("Event")) if before.current_card == 20 => {
                say("26July is Ineligible for the next card.");
                say("Next: Syndicate, 2nd Eligible.");
            }
            (_, Faction::M26, Some("Event")) if before.current_card == 19 => {
                say("26July is Eligible for the next card.");
                say("Next: Directorio, 2nd Eligible.");
            }
            (_, Faction::Government, Some("Event")) if before.current_card == 21 => {
                say("Next: Directorio, 2nd Eligible.");
            }
            (_, Faction::M26, Some("Pass")) => {
                say("26July is Eligible for the next card.");
                if before.current_card == 22 {
                    say("Next: Syndicate, 1st Eligible.");
                } else {
                    say("Next: Directorio, 1st Eligible.");
                }
            }
            (_, Faction::M26, Some("Operation Only")) if before.current_card == 22 => {
                say("Next: Syndicate, 2nd Eligible.");
            }
            (_, Faction::M26, _) => {
                say("26July is Ineligible for the next card.");
                if before.eligibility.event_restriction != after.eligibility.event_restriction
                    && after.eligibility.event_restriction.is_some()
                {
                    say("The Event keeps 26July Ineligible through card 18.");
                }
                say("Next: Directorio, 2nd Eligible.");
            }
            (_, Faction::Directorio, Some("Pass")) if before.current_card == 17 => {
                if before.passed[Faction::M26.index()] {
                    say("Next: Government, 1st Eligible.");
                } else {
                    say("Next: Government, 2nd Eligible.");
                }
            }
            (_, Faction::Government, Some("Pass")) if before.current_card == 17 => {
                if before.passed[Faction::M26.index()] && before.passed[Faction::Directorio.index()]
                {
                    say("Next: Syndicate, 1st Eligible.");
                } else {
                    say("Next: Syndicate, 2nd Eligible.");
                }
            }
            (_, Faction::Syndicate, Some("Pass")) if before.current_card == 17 => {
                let those = |want: bool| {
                    let names: Vec<String> = Faction::ALL
                        .into_iter()
                        .filter(|f| after.eligibility.eligible[f.index()] == want)
                        .map(|f| f.name().to_owned())
                        .collect();
                    listing(&names)
                };
                let ineligible = those(false);
                if ineligible.is_empty() {
                    say("All four factions are Eligible for card 18.");
                } else {
                    say(&format!(
                        "Card 18: {} Eligible, {ineligible} Ineligible.",
                        those(true)
                    ));
                }
            }
            (_, Faction::Directorio, Some("Pass")) if before.current_card == 21 => {
                say("Card 22: 26July, Directorio and Syndicate Eligible, Government Ineligible.");
            }
            (_, Faction::Directorio, _) if before.current_card == 21 => {
                say(
                    "Card 22: 26July and Syndicate Eligible, Government and Directorio Ineligible.",
                );
            }
            (_, Faction::Directorio, _) if before.current_card == 19 => {
                say("Card 20: Government, 26July and Syndicate Eligible, Directorio Ineligible.");
            }
            (_, _, _) if before.current_card == 17 => {
                if after.eligibility.next_card.is_none()
                    && executor != Faction::M26
                    && recorded == Some("Event")
                {
                    say(&format!(
                        "{} is Ineligible for the next card.",
                        executor.name()
                    ));
                }
                if before.eligibility.m26_next_card != after.eligibility.m26_next_card
                    && let Some(eligible) = after.eligibility.m26_next_card
                {
                    say(&format!(
                        "26July is {} for the next card.",
                        if eligible { "Eligible" } else { "Ineligible" }
                    ));
                }
                if after.eligibility.next_card.is_some() {
                    let those = |want: bool| {
                        let names: Vec<String> = Faction::ALL
                            .into_iter()
                            .filter(|f| after.eligibility.eligible[f.index()] == want)
                            .map(|f| f.name().to_owned())
                            .collect();
                        listing(&names)
                    };
                    say(&format!(
                        "Card 18: {} Eligible, {} Ineligible.",
                        those(true),
                        those(false)
                    ));
                }
                if before.eligibility.event_restriction != after.eligibility.event_restriction
                    && after.eligibility.event_restriction.is_some()
                {
                    say("The Event keeps 26July Ineligible through card 18.");
                }
                if before.next != after.next
                    && let Some(next) = &after.next
                {
                    say(&format!("Next: {}, {}.", next.faction.name(), next.role));
                }
            }
            // R 2.3.3: Syndicate's Pass hands the 2nd Eligible role to Government on card 20,
            // or Directorio (if Eligible) on card 22; otherwise settles card 22.
            (_, Faction::Syndicate, Some("Pass")) if before.current_card == 20 => {
                say("Next: Government, 2nd Eligible.");
            }
            (_, Faction::Syndicate, Some("Pass")) if before.current_card == 22 => {
                if after.eligibility.next_card.is_some() {
                    say(
                        "Card 23: Government, Directorio and Syndicate Eligible, 26July Ineligible.",
                    );
                } else {
                    say("Next: Directorio, 2nd Eligible.");
                }
            }
            (_, Faction::Syndicate, _) if before.current_card == 20 => {
                say(
                    "Card 21: Government and Directorio Eligible, 26July and Syndicate Ineligible.",
                );
            }
            (_, Faction::Syndicate, Some("Limited Operation")) if before.current_card == 22 => {
                say(
                    "Card 23: Government and Directorio Eligible, 26July and Syndicate Ineligible.",
                );
            }
            (_, Faction::Syndicate, Some("Limited Operation")) => {
                say(
                    "Card 19: 26July and Directorio Eligible, Government and Syndicate Ineligible.",
                );
            }
            (_, Faction::Syndicate, Some("Operation Only")) => {
                say("Card 19: Government, 26July and Directorio Eligible, Syndicate Ineligible.");
            }
            (_, Faction::Syndicate, _) => {
                if before.passed[Faction::Government.index()] {
                    say("All four factions are Eligible for card 19.");
                } else {
                    say(
                        "Card 19: 26July, Directorio and Syndicate Eligible, Government Ineligible.",
                    );
                }
            }
            (_, _, Some("Pass")) => say("Next: Syndicate, 1st Eligible."),
            _ => say("Next: Syndicate, 2nd Eligible."),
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
