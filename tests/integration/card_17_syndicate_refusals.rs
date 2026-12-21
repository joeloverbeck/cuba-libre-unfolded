//! #557: Syndicate can never March or Terror on *Alberto Bayo* (card 17), and both rows
//! say why.
//!
//! March moves Guerrillas on the map (R 3.3.2), Terror needs an Underground one in the
//! space (R 3.3.4), and an Operation must execute in at least one space (R 4.1; local
//! policy, #563). The prepared opening has all 6 Syndicate Guerrillas Available, and the
//! table in #557's Agent Brief goes through every source of one before Syndicate's only
//! card-17 action.
use super::session::act;
use crate::explore::{all_explored, parallel_chunks};
use crate::routes::{CARD_18_ASSAULT, CARDS_17_TO_22};
use cuba_libre_unfolded::{Choice, Faction, Kind, Observation, State, save::Session};
use std::{collections::BTreeSet, path::Path};
use unfolded_record_replacement::previous_path;

use Faction::Syndicate;

const UNBUILT: &str = "This build offers inspection only.";
const NOTHING_TO_MARCH: &str = "Syndicate has no Guerrilla on the map to move.";
const NOTHING_FOR_TERROR: &str =
    "No space has an Underground Syndicate Guerrilla, so Syndicate cannot select a Terror space.";
const ONE_SPACE: &str = "Limited to one space (R 2.3.5).";
const MARCH: &str = "Move Syndicate Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province destination, or 0 for an economic center (R 3.3.2).";
const TERROR: &str = "Activate a Syndicate Underground Guerrilla at each target. Pay 1 Resource per City or Province to place a Terror marker and shift toward Neutral, or 0 per economic center to place Sabotage (R 3.3.4).";

fn offered<'a>(view: &'a Observation, action: &str) -> &'a Choice {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("`{action}` is listed"))
}

/// Syndicate's Guerrillas on the map, or its Underground ones alone.
fn guerrillas(view: &Observation, underground_only: bool) -> u8 {
    view.spaces
        .iter()
        .flat_map(|s| &s.pieces)
        .filter(|p| p.faction == Syndicate && p.kind == Kind::Guerrilla)
        .filter(|p| !underground_only || p.state == State::Underground)
        .map(|p| p.count)
        .sum()
}

/// `parts` as one explanation, without the empty ones.
fn sentences(parts: &[&str]) -> String {
    let said: Vec<_> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    said.join(" ")
}

fn refuse(session: &mut Session, path: &Path, action: &str) {
    let before = session.game().observe();
    let saved = || {
        (
            std::fs::read(path).unwrap(),
            std::fs::read(previous_path(path)).unwrap(),
        )
    };
    let records = saved();
    let id = format!("{}:{action}", before.revision);
    assert!(
        session.submit(Syndicate, before.revision, &id).is_err(),
        "{action}"
    );
    assert_eq!(session.game().observe(), before, "{action}");
    assert_eq!(saved(), records, "{action}");
}

/// Syndicate as 1st Eligible after three Passes; as 2nd Eligible after 26July's Event with
/// either text, and after Directorio's and Government's shaded Event; and in a Limited
/// Operation after each faction's Operation Only and after 26July's Terror with Kidnap, the
/// one Special Activity played here. Rally and Construct stay playable beside the refusals.
#[test]
fn march_and_terror_are_refused_for_want_of_a_guerrilla_in_every_role() {
    let routes: [(&[&str], bool); 9] = [
        (&["pass", "directorio:pass", "government:pass"], false),
        (
            &[
                "event:shaded",
                "resolve-shaded",
                "directorio:pass",
                "government:pass",
            ],
            false,
        ),
        (
            &[
                "event:unshaded",
                "rally:beneficiary:26july",
                "rally:sierra-maestra:place:4",
                "directorio:pass",
                "government:pass",
            ],
            false,
        ),
        (
            &["pass", "event:shaded", "resolve-shaded", "government:pass"],
            false,
        ),
        (
            &["pass", "directorio:pass", "event:shaded", "resolve-shaded"],
            false,
        ),
        // 26July's Terror without Kidnap, funded by Syndicate.
        (
            &[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:santiago",
                "end-terror",
                "directorio:pass",
                "government:pass",
            ],
            true,
        ),
        // The same with Kidnap, its Special Activity.
        (
            &[
                "terror",
                "kidnap",
                "kidnap:roll",
                "terror:santiago",
                "end-terror",
                "directorio:pass",
                "government:pass",
            ],
            true,
        ),
        (
            &[
                "pass",
                "directorio:rally",
                "paid-rally:camaguey-province:place:1",
                "paid-rally:finish",
                "government:pass",
            ],
            true,
        ),
        (
            &[
                "pass",
                "directorio:pass",
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
            ],
            true,
        ),
    ];
    for (route, limited) in routes {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in route {
            act(&mut session, action);
        }
        let menu = session.game().observe();
        assert_eq!(menu.owner, Syndicate, "{route:?}");
        assert_eq!(guerrillas(&menu, false), 0, "{route:?}");
        let (kind, restriction) = if limited {
            ("Limited Operation", ONE_SPACE)
        } else {
            ("Operation", "")
        };
        for (action, name, rule, what, reason) in [
            (
                "syndicate:march",
                "March",
                "R 3.3.2",
                MARCH,
                NOTHING_TO_MARCH,
            ),
            (
                "syndicate:terror",
                "Terror",
                "R 3.3.4",
                TERROR,
                NOTHING_FOR_TERROR,
            ),
        ] {
            let row = offered(&menu, action);
            assert!(!row.supported, "{route:?} {action}");
            assert_eq!(row.label, format!("{name} · {kind}"), "{route:?}");
            assert_eq!(row.rule, rule);
            assert_eq!(row.remedies, Vec::<String>::new(), "{route:?} {action}");
            assert_eq!(
                row.explanation,
                sentences(&[what, restriction, reason]),
                "{route:?} {action}"
            );
            refuse(&mut session, &path, action);
        }
        let playable: &[&str] = if limited {
            &["syndicate:limited-rally", "syndicate:limited-operation"]
        } else {
            &["syndicate:rally", "syndicate:construct"]
        };
        for action in playable {
            assert!(offered(&menu, action).supported, "{route:?} {action}");
        }
    }
}

/// Wherever the explored card-17 graph gives Syndicate its action choice, Syndicate has no
/// Guerrilla on the map. The graph prunes branches (`tests/support/explore.rs`); for those
/// the argument is the table of sources in #557's Agent Brief.
#[test]
fn no_syndicate_guerrilla_is_on_the_map_wherever_syndicate_chooses_its_action() {
    let mut seen = BTreeSet::new();
    for explored in all_explored() {
        for found in parallel_chunks(
            &explored.nodes,
            BTreeSet::new,
            |found: &mut BTreeSet<&str>, _, node| {
                if node.current_card != 17 {
                    return;
                }
                let offers =
                    |action: &str| node.supported.contains(&(Syndicate, action.to_owned()));
                let role = if offers("syndicate:rally") {
                    "ordinary"
                } else if offers("syndicate:limited-rally") {
                    "Limited"
                } else {
                    return;
                };
                assert_eq!(
                    guerrillas(&node.game.observe(), false),
                    0,
                    "{}: a Syndicate Guerrilla before its {role} action",
                    explored.start
                );
                found.insert(role);
            },
        ) {
            seen.extend(found);
        }
    }
    assert_eq!(seen, BTreeSet::from(["ordinary", "Limited"]));
}

/// On cards 18, 20 and 22 both rows are still what this build has not built, in the words
/// they had before #557. Card 22 is reached both ways: after 26July's Rally, where they are
/// Limited, and after its Pass, where they are not.
#[test]
fn later_cards_keep_march_and_terror_for_inspection() {
    let passed: Vec<_> = [CARDS_17_TO_22.before("rally"), &["pass"]].concat();
    let mut seen = BTreeSet::new();
    for (seed, decisions) in [
        (CARDS_17_TO_22.seed, CARDS_17_TO_22.decisions),
        (CARDS_17_TO_22.seed, &passed),
        (CARD_18_ASSAULT.seed, CARD_18_ASSAULT.decisions),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut session = Session::create_seeded(&dir.path().join("match.json"), seed).unwrap();
        for action in decisions {
            act(&mut session, action);
            let view = session.game().observe();
            let listed = view.choices.iter().any(|c| c.action() == "syndicate:march");
            if view.current_card == 17 || !listed {
                continue;
            }
            let march = offered(&view, "syndicate:march");
            let restriction = if march.label.ends_with("· Limited Operation") {
                ONE_SPACE
            } else {
                ""
            };
            assert_eq!(march.explanation, sentences(&[MARCH, restriction, UNBUILT]));
            let no_target = if guerrillas(&view, true) == 0 {
                NOTHING_FOR_TERROR
            } else {
                ""
            };
            let terror = offered(&view, "syndicate:terror");
            assert_eq!(
                terror.explanation,
                sentences(&[TERROR, no_target, restriction, UNBUILT])
            );
            assert!(!march.supported && !terror.supported);
            seen.insert((view.current_card, !restriction.is_empty()));
        }
    }
    assert_eq!(
        seen,
        BTreeSet::from([(18, false), (20, false), (22, false), (22, true)])
    );
}
