//! Seam 1 of #197 (#925): which action reports the human is to be told, and when (#208).
//! Who acts in each stretch of a line, and so what is told, is written here by hand from
//! the Sequence of Play (R 2.3), never taken from the app's reports.
use crate::SEED;
use Faction::{Directorio, Government, M26, Syndicate};
use cuba_libre_unfolded::{
    Choice, Faction, Game, Observation, Transfer,
    reports::{Report, Reports},
    untold::Untold,
};

/// A match at a table, with the factions the human plays.
pub(super) struct Table {
    game: Game,
    reports: Reports,
    untold: Untold,
    plays: [bool; 4],
    /// What the human is told, until the test takes it.
    told: Vec<Report>,
}

impl Table {
    pub(super) fn new(humans: &[Faction]) -> Self {
        let game = Game::opening_with_seed(SEED);
        let seen = game.observe();
        Self {
            game,
            reports: Reports::new(&seen),
            untold: Untold::from(&seen),
            plays: Faction::ALL.map(|faction| humans.contains(&faction)),
            told: vec![],
        }
    }
    pub(super) fn seen(&self) -> Observation {
        self.game.observe()
    }
    pub(super) fn play(&mut self, actions: &[&str]) {
        for action in actions {
            let before = self.seen();
            let choice = before
                .choices
                .iter()
                .find(|choice| choice.action() == *action)
                .expect("An offered choice");
            self.game
                .submit(choice.owner, before.revision, &choice.id)
                .unwrap_or_else(|error| panic!("{action}: {error}"));
            let seen = self.game.observe();
            self.reports.record(&seen);
            let reports = &self.reports;
            self.told.extend(self.untold.decided(
                &seen,
                choice.owner,
                |revision| reports.since(revision),
                self.plays,
            ));
        }
    }
    /// The human hands `faction` over, or takes it back.
    fn seat(&mut self, faction: Faction, human: bool) {
        self.plays[faction.index()] = human;
        let seen = self.game.observe();
        let reports = &self.reports;
        self.told.extend(
            self.untold
                .seated(&seen, |revision| reports.since(revision), self.plays),
        );
    }
    /// What the human was told since the last take.
    pub(super) fn take(&mut self) -> Vec<Report> {
        std::mem::take(&mut self.told)
    }
    /// The same, as each one's faction, whether it is whole, its revisions and its
    /// headline.
    fn read(&mut self) -> Vec<(Faction, bool, [u64; 2], String)> {
        let about = |report: Report| {
            (
                report.faction,
                report.complete,
                [report.from_revision, report.to_revision],
                report.headline,
            )
        };
        self.take().into_iter().map(about).collect()
    }
    /// The one report the human is told.
    fn one(&mut self) -> (Faction, bool, [u64; 2], String) {
        let mut read = self.read();
        assert_eq!(read.len(), 1, "{read:?}");
        read.remove(0)
    }
    fn none(&mut self) {
        assert_eq!(self.read(), []);
    }
}

/// Terror in Oriente, paid for by the Syndicate: five decisions.
const FUNDED: [&str; 5] = [
    "terror",
    "transfer",
    "ask:3:2",
    "authorize:2",
    "terror:oriente:opposition",
];

pub(super) type Line = Vec<(Faction, Vec<&'static str>)>;

/// Lines of play, each stretch with the faction whose action it is. Every stretch ends as
/// its action does, and turning the card is in no action.
pub(super) fn lines() -> Vec<Line> {
    let terror = |inside: &[&'static str]| {
        let mut line = vec![
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
        ];
        line.extend(inside);
        line.push("terror:finish");
        (M26, line)
    };
    // 26July has no Resources to begin with.
    let with = |then: &[&'static str]| [&FUNDED[..], then].concat();
    let asks = [
        "transfer",
        "ask:0:2",
        "decline",
        "transfer",
        "ask:3:2",
        "authorize:1",
    ];
    let turn = || (Syndicate, vec!["advance-card"]);
    vec![
        vec![(M26, vec!["pass"])],
        vec![(M26, with(&["terror:finish"]))],
        vec![
            terror(&asks),
            (
                Directorio,
                vec![
                    "event:shaded",
                    "transfer",
                    "ask:1:1",
                    "wait",
                    "reopen",
                    "authorize:1",
                    "resolve-shaded",
                ],
            ),
            turn(),
            (
                Government,
                vec![
                    "government:assault",
                    "assault:havana:syndicate",
                    "transfer",
                    "ask:1:1",
                    "authorize:1",
                    "end-assault",
                ],
            ),
        ],
        vec![
            terror(&[]),
            (
                Directorio,
                vec![
                    "event:unshaded",
                    "rally:beneficiary:26july",
                    // 26July's own side decisions are in the Event, and no news to it.
                    "remove",
                    "remove:oriente:underground:1",
                    "done-removal",
                    "rally:sierra-maestra:place:2",
                ],
            ),
            turn(),
            (Government, vec!["government:pass"]),
        ],
        vec![
            terror(&[]),
            (
                Directorio,
                vec!["event:unshaded", "rally:beneficiary:directorio"],
            ),
            turn(),
            // Finish needs a paid space (#563): Syndicate funds Government's 1
            // Resource up to Assault's 2, for a Havana space that removes nothing.
            (
                Government,
                vec![
                    "government:assault",
                    "transfer",
                    "ask:3:1",
                    "authorize:1",
                    "assault:havana:none",
                    "end-assault",
                ],
            ),
        ],
    ]
}

/// Whoever the human plays, all sixteen ways: one report when each action of another
/// faction ends, one each time the human must decide inside it, none for their own, and
/// each starts where the one before it ended.
#[test]
fn an_agents_action_is_told_as_it_ends_and_as_the_human_decides() {
    let (mut whole, mut partway) = (0, 0);
    for line in lines() {
        for humans in 0..16_u8 {
            let humans: Vec<Faction> = Faction::ALL
                .into_iter()
                .filter(|faction| humans & (1 << faction.index()) != 0)
                .collect();
            let mut table = Table::new(&humans);
            for (actor, actions) in &line {
                let turning = actions == &["advance-card"];
                let mut from = table.seen().revision;
                let mut asked = false;
                for (i, action) in actions.iter().enumerate() {
                    table.play(&[action]);
                    let seen = table.seen();
                    let ended = i + 1 == actions.len();
                    let humans_turn = humans.contains(&seen.owner) && !ended;
                    let due =
                        !turning && !humans.contains(actor) && (ended || (humans_turn && !asked));
                    asked = humans_turn;
                    let what = format!("{humans:?} {actor:?} {action}");
                    if !due {
                        assert_eq!(table.read(), [], "{what}");
                        continue;
                    }
                    let (faction, complete, revisions, _) = table.one();
                    assert_eq!((faction, complete), (*actor, ended), "{what}");
                    assert_eq!(revisions, [from, seen.revision], "{what}");
                    from = seen.revision;
                    *(if ended { &mut whole } else { &mut partway }) += 1;
                }
            }
        }
    }
    // Eleven actions, each another faction's in 8 of the 16 ways. A decision inside one is
    // the human's, and the action another's, in 4: Terror's two requests to two givers,
    // the Syndicate's that pays for Terror
    // without Kidnap, the Syndicate's that funds Government's card-18 Assault space
    // (#563), and 26July's three (in the Event, its Rally and in the Assault).
    assert_eq!((whole, partway), (11 * 8, 7 * 4));
}

/// A request the human sets aside and takes up again is no new decision; another request
/// is.
#[test]
fn a_request_set_aside_is_announced_once() {
    let mut table = Table::new(&[Government]);
    table.play(&["terror", "transfer", "ask:0:3"]);
    table.one();
    table.play(&["wait"]);
    table.none();
    table.play(&["reopen"]);
    table.none();
    table.play(&["authorize:2", "transfer"]);
    table.none();
    table.play(&["ask:0:1"]);
    let (faction, complete, revisions, headline) = table.one();
    assert_eq!((faction, complete, revisions), (M26, false, [3, 8]));
    assert_eq!(headline, "26July continues Terror");
}

/// A faction handed over in its action is told from there: what the human did with it is
/// theirs. One taken back is theirs, and what the agent began is not told.
#[test]
fn a_faction_that_changes_hands_is_whoevers_it_is_then() {
    let mut table = Table::new(&[M26, Government, Syndicate]);
    table.play(&FUNDED);
    table.none();
    table.seat(M26, false);
    table.none();
    table.play(&["terror:santiago:opposition"]);
    table.none();
    table.play(&["terror:finish"]);
    let (faction, complete, revisions, headline) = table.one();
    assert_eq!((faction, complete, revisions), (M26, true, [5, 7]));
    assert_eq!(headline, "26July ends Terror: Santiago de Cuba");

    let mut table = Table::new(&[Government]);
    table.play(&FUNDED);
    table.seat(M26, true);
    table.none();
    // Handed over again with nothing decided, the agent's beginning is still told.
    table.seat(M26, false);
    table.play(&["terror:santiago:opposition", "terror:finish"]);
    assert_eq!(table.one().2, [0, 7]);

    let mut table = Table::new(&[Government]);
    table.play(&FUNDED);
    table.seat(M26, true);
    table.play(&["terror:santiago:opposition", "terror:finish"]);
    table.none();
}

/// What an agent began is told when its faction is handed over again undecided, though
/// another agent decided inside it meanwhile (#197's review): the Syndicate's agent pays,
/// and the report says so.
#[test]
fn a_faction_taken_back_and_undecided_loses_nothing() {
    let begun = || {
        let mut table = Table::new(&[Government, Directorio]);
        table.play(&FUNDED[..3]);
        table.seat(M26, true);
        table.none();
        table.play(&FUNDED[3..4]);
        table.none();
        table
    };
    let mut table = begun();
    table.seat(M26, false);
    table.none();
    table.play(&["terror:oriente:opposition", "terror:finish"]);
    let [report] = &table.take()[..] else {
        panic!("One report");
    };
    assert_eq!((report.faction, report.complete), (M26, true));
    assert_eq!([report.from_revision, report.to_revision], [0, 6]);
    assert_eq!(report.headline, "26July executes Terror in Oriente");
    let told: Vec<&String> = report
        .articles
        .iter()
        .flat_map(|article| &article.lines)
        .collect();
    assert_eq!(told[1], "Syndicate 15 → 13, 26July 0 → 2.", "{told:?}");

    // Twice over, and with the giver's seat taken back and handed over too.
    let mut table = begun();
    for human in [false, true, false] {
        table.seat(Syndicate, !human);
        table.seat(M26, human);
        table.none();
    }
    table.play(&["terror:oriente:opposition", "terror:finish"]);
    assert_eq!(table.one().2, [0, 6]);

    // The giver's answer, the human's own, decides nothing for 26July.
    let mut table = Table::new(&[Government, Directorio]);
    table.play(&FUNDED[..3]);
    table.seat(M26, true);
    table.seat(Syndicate, true);
    table.play(&FUNDED[3..4]);
    table.seat(M26, false);
    table.play(&["terror:oriente:opposition", "terror:finish"]);
    assert_eq!(table.one().2, [0, 6]);

    // Once the human decides for it, what went before is theirs.
    let mut table = begun();
    table.play(&["terror:oriente:opposition"]);
    table.seat(M26, false);
    table.none();
    table.play(&["terror:finish"]);
    assert_eq!(table.one().2, [5, 6]);

    // An agent's answer inside the human's own action is the human's action.
    let mut table = Table::new(&[M26, Government, Directorio]);
    table.play(&FUNDED[..4]);
    table.none();
    table.seat(M26, false);
    table.play(&["terror:oriente:opposition", "terror:finish"]);
    assert_eq!(table.one().2, [4, 6]);
}

/// An Event that agents alone began and ended is told, whoever plays its faction as it
/// ends; one the human played is not.
#[test]
fn an_event_that_agents_alone_played_is_told() {
    let event = &lines()[3][1].1;
    let begun = |granted: &[Faction]| {
        let mut table = Table::new(&[Government, Syndicate]);
        table.play(&lines()[3][0].1);
        table.one();
        table.play(&event[..2]);
        table.none();
        for &faction in granted {
            table.seat(faction, true);
        }
        table
    };
    let mut table = begun(&[Directorio]);
    table.none();
    table.play(&event[2..]);
    let (faction, complete, _, headline) = table.one();
    assert_eq!((faction, complete), (Directorio, true));
    assert_eq!(headline, "Directorio executes the Event, unshaded text");

    // The human's 26July Rallies: Directorio is theirs too, so the Event is.
    let mut table = begun(&[Directorio, M26]);
    table.play(&event[2..]);
    table.none();

    // The human chose the Event and 26July's agent ends it.
    let mut table = Table::new(&[Government, Syndicate, Directorio]);
    table.play(&lines()[3][0].1);
    table.one();
    table.play(event);
    table.none();
}

/// Taking back the giver that an agent's faction asked puts the decision before the human,
/// and what led to it; handing the asking faction over does not tell the human's own request.
#[test]
fn a_seat_taken_back_can_put_a_decision_before_the_human() {
    let mut table = Table::new(&[Syndicate]);
    table.play(&["terror", "transfer", "ask:0:2"]);
    table.none();
    assert!(matches!(
        table.seen().transfer,
        Some(Transfer::Authorizing { .. })
    ));
    table.seat(Government, true);
    let (faction, complete, revisions, _) = table.one();
    assert_eq!((faction, complete, revisions), (M26, false, [0, 3]));
    table.seat(Government, false);
    table.seat(Government, true);
    // Nothing happened since.
    table.none();

    let mut table = Table::new(&[M26, Government]);
    table.play(&["terror", "transfer", "ask:0:2"]);
    table.seat(M26, false);
    table.none();
}

/// 26July is the human's to Rally inside Directorio's Event, which is Directorio's all the
/// same (#197, correction 12).
#[test]
fn the_event_is_directorios_while_the_human_rallies() {
    let mut table = Table::new(&[M26, Government, Syndicate]);
    table.play(&lines()[3][0].1);
    table.none();
    table.play(&["event:unshaded"]);
    table.none();
    table.play(&["rally:beneficiary:26july"]);
    assert!(!table.one().1, "partway");
    table.play(&lines()[3][1].1[2..5]);
    table.none();
    table.play(&["rally:sierra-maestra:place:2"]);
    let (faction, complete, ..) = table.one();
    assert_eq!((faction, complete), (Directorio, true));
    assert!(table.seen().choices.iter().any(Choice::turns_the_card));
}

/// A match opens with nothing to tell: what led there is not told later, read or not at
/// Save · quit.
#[test]
fn a_match_that_opens_does_not_tell_what_led_there() {
    let mut table = Table::new(&[Government]);
    table.play(&FUNDED);
    table.untold = Untold::from(&table.seen());
    table.none();
    table.play(&["terror:santiago:opposition", "terror:finish"]);
    assert_eq!(table.one().2, [5, 7]);
}
