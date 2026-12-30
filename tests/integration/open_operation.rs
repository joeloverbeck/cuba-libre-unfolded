//! #753, #756: what an observation says of the faction that executes now, and of the Special
//! Activity it has committed.
use crate::explore::{Explored, all_explored, parallel, parallel_chunks};
use crate::longest::HANDOFF;
use crate::random_play::{Match, walk};
use cuba_libre_unfolded::{
    Faction::{self, Directorio, Government, M26, Syndicate},
    Observation, SpecialActivity,
    faction_seats::{Player, View},
};
use std::collections::BTreeMap;

/// What `view` says of a faction that does not execute, or nothing when it is right. While a
/// faction executes, no faction is next to act (R 2.3.2–2.3.4): its decision has begun, and
/// the one after it is not due. The Special Activity named is one that the executing faction
/// may take (R 4.2–4.5), and none is named while nobody executes.
fn wrong(view: &Observation) -> Vec<String> {
    let who = view.executing.map_or("nobody", Faction::name);
    let executes = format!("card {}, {who} executes", view.current_card);
    let mut told = vec![];
    if let (Some(_), Some(next)) = (view.executing, &view.next) {
        told.push(format!(
            "{executes}, next: {} {}",
            next.faction.name(),
            next.role
        ));
    }
    if let Some(named) = &view.special_activity
        && !ALL
            .iter()
            .filter(|activity| activity.name() == named)
            .any(|activity| {
                view.executing
                    .is_some_and(|by| takers(*activity).contains(&by))
            })
    {
        told.push(format!("{executes}, Special Activity: {named}"));
    }
    told
}

/// Counts of what is wrong, and of each faction that executes on each card.
#[derive(Default)]
struct Tally {
    wrong: BTreeMap<String, usize>,
    executing: BTreeMap<(u8, &'static str), usize>,
}

impl Tally {
    fn read(&mut self, view: &Observation) {
        for told in wrong(view) {
            *self.wrong.entry(told).or_default() += 1;
        }
        if let Some(by) = view.executing {
            let reached = (view.current_card, by.name());
            *self.executing.entry(reached).or_default() += 1;
        }
    }

    /// Nothing is wrong in any of `parts`, and each of `reached` was read.
    fn check(parts: Vec<Self>, reached: &[(u8, Faction)]) {
        let mut all = Self::default();
        for part in parts {
            for (told, n) in part.wrong {
                *all.wrong.entry(told).or_default() += n;
            }
            for (reached, n) in part.executing {
                *all.executing.entry(reached).or_default() += n;
            }
        }
        assert!(all.wrong.is_empty(), "{:#?}", all.wrong);
        for (card, by) in reached {
            let read = all.executing.contains_key(&(*card, by.name()));
            assert!(read, "{by:?} on card {card}: {:?}", all.executing);
        }
    }
}

/// [`wrong`] in every position the explorer reaches. A faction executes there on card 17 only.
#[test]
fn an_explored_state_speaks_only_of_the_faction_that_executes() {
    let parts = all_explored()
        .flat_map(|Explored { nodes, .. }| {
            parallel_chunks(nodes, Tally::default, |tally: &mut Tally, _, node| {
                tally.read(&node.game.observe());
            })
        })
        .collect();
    Tally::check(parts, &Faction::ALL.map(|faction| (17, faction)));
}

/// [`wrong`] in matches played at random, which go on to card 22.
#[test]
fn a_random_match_speaks_only_of_the_faction_that_executes() {
    let seeds: Vec<u64> = (0..800).collect();
    let parts = parallel(&seeds, |_, &seed| {
        let mut tally = Tally::default();
        walk(seed, 120, |played, _| tally.read(played.now()));
        tally
    });
    Tally::check(
        parts,
        &[
            (18, Government),
            (18, Syndicate),
            (19, M26),
            (19, Directorio),
            (20, M26),
            (20, Syndicate),
            (21, Government),
            (21, Directorio),
            (22, M26),
            (22, Syndicate),
        ],
    );
}

/// The factions that may take a Special Activity (R 4.2–4.5). A new one belongs in [`ALL`]
/// too, which asks for its route.
fn takers(activity: SpecialActivity) -> &'static [Faction] {
    use SpecialActivity::*;
    match activity {
        Transport | AirStrike | Reprisal => &[Government],
        Infiltrate | Kidnap => &[M26],
        Ambush => &[M26, Directorio],
        Subvert | Assassinate => &[Directorio],
        Profit | Muscle | Bribe => &[Syndicate],
    }
}

const ALL: [SpecialActivity; 11] = [
    SpecialActivity::Transport,
    SpecialActivity::AirStrike,
    SpecialActivity::Reprisal,
    SpecialActivity::Infiltrate,
    SpecialActivity::Kidnap,
    SpecialActivity::Ambush,
    SpecialActivity::Subvert,
    SpecialActivity::Assassinate,
    SpecialActivity::Profit,
    SpecialActivity::Muscle,
    SpecialActivity::Bribe,
];

/// One Special Activity in an Operation: the decisions before its commit, the commit, and
/// those after it. The last records the Operation.
struct Route {
    faction: Faction,
    activity: SpecialActivity,
    before: Vec<&'static str>,
    commit: &'static str,
    after: Vec<&'static str>,
}

/// Every Special Activity but Assassinate, which no known route from the opening commits:
/// `game::directorio_terror`'s tests hold it on a prepared board.
fn routes() -> [Route; 11] {
    let route =
        |faction, activity, turn: &[&'static str], before: &[_], commit, after: &[_]| Route {
            faction,
            activity,
            before: [turn, before].concat(),
            commit,
            after: after.to_vec(),
        };
    let funded = ["transfer", "ask:3:1", "authorize:1"];
    let government = ["pass", "directorio:pass"];
    let syndicate = ["pass", "directorio:pass", "government:pass"];
    [
        route(
            M26,
            SpecialActivity::Infiltrate,
            &["rally"],
            &[&funded[..], &["infiltrate"]].concat(),
            "infiltrate:santiago:replace",
            &["paid-rally:oriente:place:1", "paid-rally:finish"],
        ),
        route(
            M26,
            SpecialActivity::Ambush,
            &["attack"],
            &[&funded[..], &["attack:santiago"]].concat(),
            "attack:ambush",
            &[
                "attack:remove:government:troops",
                "attack:remove:government:police",
                "attack:finish",
            ],
        ),
        route(
            M26,
            SpecialActivity::Kidnap,
            &["terror"],
            &["kidnap"],
            "kidnap:roll",
            &["terror:santiago:opposition", "terror:finish"],
        ),
        route(
            Directorio,
            SpecialActivity::Subvert,
            &["pass"],
            &["directorio:rally", "subvert"],
            "subvert:camaguey-province",
            &["paid-rally:matanzas:place:1", "paid-rally:finish"],
        ),
        route(
            Directorio,
            SpecialActivity::Ambush,
            &["pass"],
            &["directorio:attack", "attack:havana"],
            "attack:ambush",
            &[
                "attack:remove:government:troops",
                "attack:remove:government:police",
                "attack:finish",
            ],
        ),
        route(
            Government,
            SpecialActivity::Transport,
            &government,
            &["government:assault", "transport", "transport:origin:havana"],
            "transport:move:sierra-maestra:2",
            &["assault:sierra-maestra:26july", "end-assault"],
        ),
        route(
            Government,
            SpecialActivity::AirStrike,
            &government,
            &["government:garrison", "air-strike"],
            "air-strike:strike:pinar-del-rio:syndicate:casino",
            &["garrison:commit-moves", "garrison:finish"],
        ),
        route(
            Government,
            SpecialActivity::Reprisal,
            &government,
            &[
                "government:sweep",
                "sweep:dest:add:sierra-maestra",
                "sweep:move:sierra-maestra",
                "sweep:origin:santiago",
                "sweep:quantity:troops:add",
                "sweep:quantity:troops:add",
                "sweep:plan-move",
                "sweep:commit",
                "reprisal",
            ],
            "reprisal:here:sierra-maestra",
            &["sweep:finish"],
        ),
        // Its Finish asks Government about the Cash before it records the Construct.
        route(
            Syndicate,
            SpecialActivity::Profit,
            &syndicate,
            &[
                "syndicate:construct",
                "construct:havana:place",
                "profit",
                "profit:place:havana:government:police",
            ],
            "profit:commit",
            &["end-construct", "keep-cash"],
        ),
        route(
            Syndicate,
            SpecialActivity::Muscle,
            &syndicate,
            &[
                "syndicate:construct",
                "muscle",
                "muscle:to:havana",
                "muscle:take:camaguey-city:1",
                "muscle:take:santiago:1",
            ],
            "muscle:commit",
            &["construct:havana:place", "end-construct"],
        ),
        route(
            Syndicate,
            SpecialActivity::Bribe,
            &syndicate,
            &[
                "syndicate:construct",
                "bribe",
                "bribe:remove:santiago:troops",
                "bribe:remove:santiago:police",
            ],
            "bribe:commit",
            &["construct:havana:place", "end-construct"],
        ),
    ]
}

/// The Special Activity published to the table and to an agent player's seat.
fn published(played: &Match) -> Option<String> {
    let seen: &Observation = played.now();
    let seat = View::of(
        seen,
        played.reports.all(),
        &[],
        seen.owner,
        [Player::Agent; 4],
    );
    assert_eq!(seat.state.special_activity, seen.special_activity);
    seen.special_activity.clone()
}

/// A Special Activity is published from its commit until its Operation is recorded (R 4.1),
/// and the record names it.
#[test]
fn a_special_activity_is_named_from_its_commit_until_its_operation_is_recorded() {
    let mut played: Vec<_> = routes().map(|r| (r.faction, r.activity)).into();
    played.push((Directorio, SpecialActivity::Assassinate));
    for activity in ALL {
        for faction in takers(activity) {
            let what = (*faction, activity);
            assert!(played.contains(&what), "{what:?} has no route");
        }
    }
    for Route {
        faction,
        activity,
        before,
        commit,
        after,
    } in routes()
    {
        let name = Some(activity.name());
        let what = format!("{}'s {}", faction.name(), activity.name());
        let mut played = Match::opening(5);
        for action in before {
            played.play(&[action]);
            assert_eq!(
                published(&played),
                None,
                "{what}, not committed after {action}"
            );
        }
        played.play(&[commit]);
        assert_eq!(published(&played).as_deref(), name, "{what}, {commit}");
        let [open @ .., finish] = &after[..] else {
            panic!("{what} is never recorded")
        };
        for action in open {
            played.play(&[action]);
            assert_eq!(published(&played).as_deref(), name, "{what}, {action}");
        }
        played.play(&[finish]);
        assert_eq!(published(&played), None, "{what}, recorded by {finish}");
        let record = &played.now().eligibility.card_actions;
        let recorded = record.iter().find(|action| action.faction == faction);
        let recorded = recorded.and_then(|action| action.kind.special_activity());
        assert_eq!(recorded, Some(activity), "{what}: {record:?}");
    }
}

/// After its own Terror with Kidnap, 26July executes again in the free Rally that
/// Directorio's Event grants it (R 5.1). Kidnap belonged to the finished Terror.
#[test]
fn a_free_rally_names_no_special_activity_of_the_terror_before_it() {
    let mut played = Match::played(5, &HANDOFF);
    assert_eq!(published(&played), None);
    for action in ["event:unshaded", "rally:beneficiary:26july"] {
        played.play(&[action]);
        assert_eq!(published(&played), None, "{action}");
    }
    assert_eq!(played.now().executing, Some(M26));
}

/// Back from the second Operation on a card leaves the first as the card showed it (#788):
/// 26July's finished Rally stays when Directorio opens a Limited Rally and goes back.
#[test]
fn back_from_a_second_rally_keeps_the_first_one_shown() {
    let mut played = Match::played(
        5,
        &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "paid-rally:oriente:place:1",
            "paid-rally:finish",
        ],
    );
    let first = played.now().paid_rally.clone();
    assert_eq!(first.as_ref().map(|rally| rally.faction), Some(M26));
    let told = format!("{:?}", played.last());
    played.play(&["directorio:limited-operation"]);
    let opened = played.revision();
    let second = played.now().paid_rally.as_ref();
    assert_eq!(second.map(|rally| rally.faction), Some(Directorio));
    played.play(&["back-to-choice"]);
    assert_eq!(played.now().paid_rally, first);
    assert!(played.now().effected);
    // Directorio has done nothing, so the last action told is still 26July's.
    assert_eq!(format!("{:?}", played.last()), told);
    let back = played.last_since(opened);
    assert_eq!(back.headline, "Directorio goes back to its action choice");
}

/// The report of the Event's free Rally tells it also where the card has had a paid Rally
/// (#788). 26July's Rally with Infiltrate leaves Directorio the Event (R 2.3.4, 2.3.5).
#[test]
fn the_event_s_free_rally_is_told_after_a_paid_rally() {
    let mut played = Match::opening(5);
    played.play(&["rally", "transfer", "ask:3:1", "authorize:1"]);
    played.play(&["infiltrate", "infiltrate:santiago:replace"]);
    played.play(&["paid-rally:oriente:place:1", "paid-rally:finish"]);
    let event = played.revision();
    played.play(&["event:unshaded", "rally:beneficiary:26july"]);
    played.play(&["rally:sierra-maestra:place:4"]);
    let told = format!("{:?}", played.last_since(event));
    assert!(
        told.contains("Directorio grants the free Rally to 26July."),
        "{told}"
    );
    assert!(told.contains("26July Rallies in Sierra Maestra"), "{told}");
}
