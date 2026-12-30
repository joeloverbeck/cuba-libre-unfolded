//! Syndicate's March and Terror are refused wherever Syndicate has no qualifying Guerrilla
//! on the map (#557, #798), citing the Living Rules (R 3.3.2, 3.3.4).
//!
//! March moves Guerrillas on the map (R 3.3.2), and Terror needs an Underground one in the
//! space (R 3.3.4), or an Active one that Bribe can flip Underground before an ordinary Terror
//! (R 4.1, 4.5.4). The prepared opening has all 6 Syndicate Guerrillas Available, and the
//! table in #557's Agent Brief goes through every source of one before Syndicate's only
//! card-17 action.
use super::session::{act, refused_action};
use crate::explore::{all_explored, parallel_chunks};
use crate::routes::{CARD_18_ASSAULT, CARDS_17_TO_22};
use cuba_libre_unfolded::{Choice, Faction, Kind, Observation, Refusal, State, save::Session};
use std::{collections::BTreeSet, path::Path};

use Faction::Syndicate;

const NOTHING_TO_MARCH: &str = "R 3.3.2. Syndicate has no Guerrilla on the map to move.";
const NOTHING_FOR_TERROR_FULL: &str = "R 3.3.4. No space has an Underground Syndicate Guerrilla, and Syndicate has no Guerrilla on the map to Bribe Underground.";
const NOTHING_FOR_TERROR_LIMITED: &str =
    "R 2.3.4–5, 3.3.4. No space has an Underground Syndicate Guerrilla.";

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

fn refuse(session: &mut Session, path: &Path, action: &str) {
    let revision = session.observe().revision;
    refused_action(session, path, Syndicate, revision, action);
}

/// Syndicate as 1st Eligible after three Passes; as 2nd Eligible after 26July's Event with
/// either text, and after Directorio's and Government's shaded Event; and in a Limited
/// Operation after each faction's Operation Only and after 26July's Terror with Kidnap.
/// With 0 Syndicate Guerrillas on the map, March and Terror are refused by the rules
/// (`Refusal::NoGuerrilla`), while Rally and Construct stay playable beside them.
#[test]
fn march_and_terror_are_refused_without_guerrillas_in_every_role() {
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
                "terror:santiago:opposition",
                "terror:finish",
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
                "terror:santiago:opposition",
                "terror:finish",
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
        let kind = if limited {
            "Limited Operation"
        } else {
            "Operation"
        };
        let (terror_rule, terror_reason) = if limited {
            ("R 2.3.4–5, 3.3.4", NOTHING_FOR_TERROR_LIMITED)
        } else {
            ("R 3.3.4", NOTHING_FOR_TERROR_FULL)
        };
        for (action, name, rule, explanation) in [
            ("syndicate:march", "March", "R 3.3.2", NOTHING_TO_MARCH),
            ("syndicate:terror", "Terror", terror_rule, terror_reason),
        ] {
            let row = offered(&menu, action);
            assert!(!row.supported, "{route:?} {action}");
            assert_eq!(
                row.refusal,
                Some(Refusal::NoGuerrilla),
                "{route:?} {action}"
            );
            assert_eq!(row.label, format!("{name} · {kind}"), "{route:?}");
            assert_eq!(row.rule, rule);
            assert_eq!(row.remedies, Vec::<String>::new(), "{route:?} {action}");
            assert_eq!(row.explanation, explanation, "{route:?} {action}");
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

/// On cards 18, 20 and 22 both rows follow the Guerrillas on the map: refused with
/// `Refusal::NoGuerrilla` on card 18 (0 Syndicate Guerrillas) and supported on cards 20 and 22
/// after Manifesto placed Syndicate Guerrillas.
#[test]
fn march_and_terror_follow_guerrillas_on_cards_18_to_22() {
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
            let has_guerrilla = guerrillas(&view, false) > 0;
            let march = offered(&view, "syndicate:march");
            let limited = march.label.ends_with("· Limited Operation");
            let terror = offered(&view, "syndicate:terror");
            if has_guerrilla {
                assert!(march.supported, "card {} march", view.current_card);
                assert!(terror.supported, "card {} terror", view.current_card);
            } else {
                assert!(!march.supported && !terror.supported);
                assert_eq!(march.refusal, Some(Refusal::NoGuerrilla));
                assert_eq!(march.explanation, NOTHING_TO_MARCH);
                assert_eq!(terror.refusal, Some(Refusal::NoGuerrilla));
                assert_eq!(
                    terror.explanation,
                    if limited {
                        NOTHING_FOR_TERROR_LIMITED
                    } else {
                        NOTHING_FOR_TERROR_FULL
                    }
                );
            }
            seen.insert((view.current_card, limited, has_guerrilla));
        }
    }
    assert_eq!(
        seen,
        BTreeSet::from([
            (18, false, false),
            (18, true, false),
            (20, false, true),
            (22, false, true),
            (22, true, true),
        ])
    );
}
