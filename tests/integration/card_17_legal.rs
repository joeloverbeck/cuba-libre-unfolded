//! #561: where the March 2019 Living Rules let each Operation and Special Activity of card
//! 17 be executed, worked from the board alone, and compared with what the game offers in
//! every position `card_17_whole` plays. A legal choice the game does not offer is a
//! defect, and so is one it offers that is not legal.
//!
//! Compared where a faction selects: an Operation's next space, and a Special Activity's
//! space while its panel is open. A Special Activity's own button is compared too, so one
//! that is legal before, between or after the Operation's spaces must be open there (R
//! 4.1).
use super::card_17_whole::{Turn, is_ec, on_map, pieces, space};
use cuba_libre_unfolded::{Faction, Kind, Observation, Space, State, Terrain};
use std::collections::{BTreeMap, BTreeSet};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Base, Casino, Guerrilla, Police, Troops};
use State::{Active, Open, Underground};

/// The board's Provinces and Cities beside each other, and each Economic Center beside its
/// two Provinces (R 1.3; the game board).
const ADJACENT: [(&str, &str); 15] = [
    ("havana", "la-habana"),
    ("pinar-del-rio", "la-habana"),
    ("la-habana", "matanzas"),
    ("matanzas", "las-villas"),
    ("las-villas", "camaguey-province"),
    ("camaguey-province", "camaguey-city"),
    ("camaguey-province", "oriente"),
    ("oriente", "sierra-maestra"),
    ("sierra-maestra", "santiago"),
    ("ec-pinar-la-habana", "pinar-del-rio"),
    ("ec-pinar-la-habana", "la-habana"),
    ("ec-las-villas-camaguey", "las-villas"),
    ("ec-las-villas-camaguey", "camaguey-province"),
    ("ec-oriente-sierra", "oriente"),
    ("ec-oriente-sierra", "sierra-maestra"),
];

fn beside(a: &str, b: &str) -> bool {
    ADJACENT.contains(&(a, b)) || ADJACENT.contains(&(b, a))
}

fn all(space: &Space, faction: Faction, kind: Kind) -> u32 {
    pieces(space, faction, kind, None)
}
fn cubes(space: &Space) -> u32 {
    all(space, Government, Troops) + all(space, Government, Police)
}
/// Pieces that count for Control: closed Casinos do not (R 1.7).
fn strength(space: &Space, faction: Faction) -> u32 {
    match faction {
        Government => cubes(space) + all(space, Government, Base),
        Syndicate => {
            all(space, Syndicate, Guerrilla) + pieces(space, Syndicate, Casino, Some(Open))
        }
        _ => all(space, faction, Guerrilla) + all(space, faction, Base),
    }
}
/// R 1.7: more pieces than every other faction together, in a City or Province.
fn controls(space: &Space, faction: Faction) -> bool {
    let others = Faction::ALL.into_iter().filter(|&f| f != faction);
    !is_ec(&space.id) && strength(space, faction) > others.map(|f| strength(space, f)).sum::<u32>()
}
fn bases(space: &Space) -> u32 {
    all(space, Government, Base) + all(space, M26, Base) + all(space, Directorio, Base)
}
fn available(view: &Observation, faction: Faction, kind: Kind) -> u32 {
    let groups = view.available.iter();
    groups
        .filter(|g| g.faction == faction && g.kind == kind)
        .map(|g| u32::from(g.count))
        .sum()
}

/// What `start` is followed by among the choices that can be made now, up to `keep` words.
fn offered(view: &Observation, start: &str, keep: usize) -> BTreeSet<String> {
    let choices = view.choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(start))
        .map(|rest| rest.split(':').take(keep).collect::<Vec<_>>().join(":"))
        .collect()
}

fn spaces(view: &Observation, legal: impl Fn(&Space) -> bool) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces.map(|space| space.id.clone()).collect()
}

/// One comparison: what was asked, what the game offers and what the rules allow.
pub(super) struct Compared {
    pub(super) what: String,
    pub(super) offered: BTreeSet<String>,
    pub(super) legal: BTreeSet<String>,
}

/// R 3.3.1's results in `space` for `faction`, named `place:<n>`, `base:<Underground
/// replaced>` and `flip`. Placing or flipping none changes nothing and is left out.
fn rally_results(view: &Observation, faction: Faction, space: &Space) -> BTreeSet<String> {
    let own = all(space, faction, Guerrilla);
    let active = pieces(space, faction, Guerrilla, Some(Active));
    let bases_here = all(space, faction, Base);
    let population = u32::from(space.population);
    let most = match faction {
        M26 if bases_here > 0 => 2 * bases_here + 2 * population,
        Directorio if bases_here > 0 => bases_here + population,
        _ => 1,
    };
    let mut results: BTreeSet<String> = (1..=most.max(1).min(available(view, faction, Guerrilla)))
        .map(|n| format!("place:{n}"))
        .collect();
    let insurgent = matches!(faction, M26 | Directorio);
    if insurgent && own >= 2 && bases(space) < 2 && available(view, faction, Base) > 0 {
        let (least, most) = (2u32.saturating_sub(active), (own - active).min(2));
        results.extend((least..=most).map(|hidden| format!("base:{hidden}")));
    }
    let hides = if faction == Syndicate {
        pieces(space, Syndicate, Casino, Some(Open)) > 0
    } else {
        bases_here > 0
    };
    if hides && active > 0 {
        results.insert("flip".into());
    }
    results
}

/// The same results as the game offers them after `start`, by space.
fn offered_results(view: &Observation, start: &str) -> BTreeSet<String> {
    let mut results = BTreeSet::new();
    for rest in offered(view, start, 3) {
        match *rest.split(':').collect::<Vec<_>>().as_slice() {
            [_, "place" | "flip", "0"] => {}
            [space, "flip", ..] => {
                results.insert(format!("{space}:flip"));
            }
            [space, how, n] => {
                results.insert(format!("{space}:{how}:{n}"));
            }
            _ => {}
        }
    }
    results
}

fn results_in(
    view: &Observation,
    faction: Faction,
    legal: impl Fn(&Space) -> bool,
) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces
        .flat_map(|space| {
            let results = rally_results(view, faction, space).into_iter();
            results.map(|result| format!("{}:{result}", space.id))
        })
        .collect()
}

/// Every comparison `view` allows in `turn`. A faction selects its Operation's next space
/// where the menu of that Operation is open: `transfer` is listed there and in no panel.
pub(super) fn compare(turn: &Turn, view: &Observation) -> Vec<Compared> {
    let mut compared = vec![];
    let mut add = |what: &str, offered: BTreeSet<String>, legal: BTreeSet<String>| {
        compared.push(Compared {
            what: format!("{}: {what}", turn.name),
            offered,
            legal,
        });
    };
    let has = |action: &str| view.choices.iter().any(|c| c.action() == action);
    let lists = |start: &str| view.choices.iter().any(|c| c.action().starts_with(start));
    let balance = u32::from(view.resources[turn.actor.index()]);
    let limited = turn.name.starts_with("Limited");
    let operation = turn.name.trim_start_matches("Limited ");
    let open_spaces = !(limited && turn.paid > 0);
    let unselected = |space: &Space| !turn.selected.contains(&space.id);
    let province = |space: &Space| !is_ec(&space.id) && space.terrain != Terrain::City;
    let open = has("transfer") && !has("back") && !has("done-removal");
    // A group of March, Garrison or Sweep half selected: finish or cancel it first.
    let half = [
        "march:cancel-selection",
        "garrison:cancel-move",
        "sweep:cancel-move",
    ];
    let top = open && !half.into_iter().any(has);
    let cost = u32::from(view.alliance.coin_cost());
    // What a Kidnap before Santiago's Terror still owes it (R 4.3.3).
    let owes_santiago =
        matches!(turn.activity, Some(("Kidnap", _))) && !turn.selected.contains("santiago");

    if turn.name.starts_with("Event") {
        if turn.free_rally.is_some() && top {
            add(
                "the free Rally",
                offered_results(view, "rally:"),
                results_in(view, M26, |s| all(s, M26, Base) > 0 && unselected(s)),
            );
        }
        return compared;
    }
    if open && operation == "March" && turn.paid == 0 && turn.groups.is_empty() {
        let (from, to) = (&turn.origin, &turn.destination);
        if !from.is_empty() && to.is_empty() {
            add(
                "March's destination",
                offered(view, "march:destination:", 1),
                spaces(view, |s| beside(from, &s.id)),
            );
        }
    }
    if top {
        match operation {
            "Rally" => {
                let paid = open_spaces && balance >= 1;
                add(
                    "Rally",
                    offered_results(view, "paid-rally:"),
                    results_in(view, turn.actor, |s| {
                        let support = match turn.actor {
                            M26 => s.support <= 0,
                            Directorio => s.support.abs() < 2,
                            _ => true,
                        };
                        paid && !is_ec(&s.id) && support && unselected(s)
                    }),
                );
            }
            "Terror" => {
                let start = if turn.actor == M26 {
                    "terror:"
                } else {
                    "directorio:terror:"
                };
                let mut found = offered(view, start, 1);
                found.remove("finish");
                add(
                    "Terror",
                    found,
                    spaces(view, |s| {
                        let price = u32::from(!is_ec(&s.id));
                        let owed = u32::from(owes_santiago && s.id != "santiago");
                        open_spaces
                            && unselected(s)
                            && balance >= price + owed
                            && pieces(s, turn.actor, Guerrilla, Some(Underground)) > 0
                    }),
                );
            }
            "Attack"
                if ![
                    "attack:roll",
                    "attack:troop",
                    "attack:police",
                    "attack:guerrilla",
                ]
                .into_iter()
                .any(has) =>
            {
                let mut found = offered(view, "attack:", 1);
                found.remove("finish");
                add(
                    "Attack",
                    found,
                    spaces(view, |s| {
                        let enemy = Faction::ALL
                            .into_iter()
                            .filter(|&f| f != turn.actor)
                            .any(|f| s.pieces.iter().any(|g| g.faction == f));
                        open_spaces
                            && unselected(s)
                            && balance >= 1
                            && enemy
                            && all(s, turn.actor, Guerrilla) > 0
                    }),
                );
            }
            "March" if turn.paid == 0 && turn.groups.is_empty() => {
                // Moves are planned before their payment, so none is refused for its cost.
                add(
                    "March's origin",
                    offered(view, "march:origin:", 1),
                    spaces(view, |s| all(s, turn.actor, Guerrilla) > 0),
                );
            }
            "Train" if !has("train:place:confirm") => add(
                "Train",
                offered(view, "train:select:", 1),
                spaces(view, |s| {
                    open_spaces
                        && !turn.followed_up
                        && !is_ec(&s.id)
                        && unselected(s)
                        && balance >= cost
                }),
            ),
            "Assault" => add(
                "Assault",
                offered(view, "assault:", 1),
                spaces(view, |s| open_spaces && unselected(s) && balance >= cost),
            ),
            "Construct" => {
                let paid = open_spaces && balance >= 5;
                let mut legal = BTreeSet::new();
                for s in &view.spaces {
                    if paid && unselected(s) && (controls(s, Government) || controls(s, Syndicate))
                    {
                        if all(s, Syndicate, Casino) < 2 && available(view, Syndicate, Casino) > 0 {
                            legal.insert(format!("{}:place", s.id));
                        }
                        if pieces(s, Syndicate, Casino, Some(State::Closed)) > 0 {
                            legal.insert(format!("{}:open", s.id));
                        }
                    }
                }
                add("Construct", offered(view, "construct:", 2), legal);
            }
            _ => {}
        }
    }
    if let Some(sweep) = view.sweep.as_ref().filter(|s| s.paid.is_none()) {
        let chosen = &sweep.destinations;
        if top {
            add(
                "Sweep",
                offered(view, "sweep:dest:add:", 1),
                spaces(view, |s| {
                    !is_ec(&s.id) && !chosen.contains(&s.id) && !(limited && !chosen.is_empty())
                }),
            );
        }
        if let Some(to) = &sweep.destination
            && sweep.moves.is_empty()
            && lists("sweep:origin:")
        {
            add(
                "Sweep's origin",
                offered(view, "sweep:origin:", 1),
                spaces(view, |s| {
                    beside(&s.id, to) && all(s, Government, Troops) > 0
                }),
            );
        }
    }
    if let Some(garrison) = view.garrison.as_ref().filter(|g| g.paid.is_none())
        && garrison.moves.is_empty()
    {
        if let Some(from) = &garrison.origin {
            if lists("garrison:destination:") {
                add(
                    "Garrison's destination",
                    offered(view, "garrison:destination:", 1),
                    spaces(view, |s| {
                        (is_ec(&s.id) || s.terrain == Terrain::City) && s.id != *from
                    }),
                );
            }
        } else if top {
            add(
                "Garrison's origin",
                offered(view, "garrison:origin:", 1),
                spaces(view, |s| cubes(s) > 0),
            );
        }
    }
    if lists("train:base:space:") {
        add(
            "Train's Base",
            offered(view, "train:base:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && cubes(s) >= 2
                    && bases(s) < 2
                    && available(view, Government, Base) > 0
            }),
        );
    }
    if lists("train:civic:space:") {
        add(
            "Civic Action",
            offered(view, "train:civic:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && all(s, Government, Troops) > 0
                    && all(s, Government, Police) > 0
                    && controls(s, Government)
                    && balance >= 4
                    && (s.terror > 0 || s.support < 2)
            }),
        );
    }

    // R 4.3.2, 4.4.2: Ambush replaces the roll in the space just selected.
    if has("attack:roll") {
        let open = turn.activity.is_none()
            && !limited
            && pieces(
                space(view, &turn.placing),
                turn.actor,
                Guerrilla,
                Some(Underground),
            ) > 0;
        add(
            "Ambush",
            offered(view, "attack:", 1)
                .into_iter()
                .filter(|w| w == "ambush")
                .collect(),
            open.then(|| "ambush".to_owned()).into_iter().collect(),
        );
    }
    // R 4.3.3: Kidnap is in Santiago, the only City with a 26July Guerrilla, where Terror was
    // or will be selected. A Terror still to come must be paid for: by 26July's balance, or by
    // the Kidnap, which takes at least 1 from a Government that has any. "If a targeted
    // Faction runs out of Resources, no more is transferred", so Government may have none.
    if top && turn.name == "Terror" && turn.actor == M26 {
        let santiago = space(view, "santiago");
        let terror = turn.selected.contains("santiago")
            || pieces(santiago, M26, Guerrilla, Some(Underground)) > 0;
        let open = turn.activity.is_none()
            && terror
            && all(santiago, M26, Guerrilla) > all(santiago, Government, Police)
            && (turn.selected.contains("santiago")
                || balance > 0
                || view.resources[Government.index()] > 0);
        let yes = |open: bool| -> BTreeSet<String> {
            open.then(|| "open".to_owned()).into_iter().collect()
        };
        let kidnap = view
            .choices
            .iter()
            .any(|c| c.supported && c.action() == "kidnap");
        add("Kidnap's button", yes(kidnap), yes(open));
    }
    // R 4.5.1, before anything is selected in its panel.
    let casinos = |s: &Space| pieces(s, Syndicate, Casino, Some(Open)) > 0;
    if lists("profit:") && has("profit:leave") && !lists("profit:unselect:") {
        if lists("profit:place:") {
            add(
                "Profit places Cash",
                offered(view, "profit:place:", 1),
                spaces(view, |s| {
                    let holder = s.pieces.iter().any(|g| !matches!(g.kind, Base | Casino));
                    casinos(s) && holder && view.cash_available > 0
                }),
            );
        } else if lists("profit:close:") {
            add(
                "Profit closes Casinos",
                offered(view, "profit:close:", 1),
                spaces(view, |s| {
                    casinos(s) || s.cash.iter().any(|holder| holder.faction == Syndicate)
                }),
            );
        }
    }

    // Special Activities: each one's legal spaces, its panel's prefixes and its button.
    let hidden_26july = |s: &Space| {
        let hidden = |s: &Space| pieces(s, M26, Guerrilla, Some(Underground)) > 0;
        hidden(s)
            || view
                .spaces
                .iter()
                .any(|by| beside(&by.id, &s.id) && hidden(by))
    };
    let mut activities: BTreeMap<&str, (&[&str], BTreeSet<String>)> = BTreeMap::new();
    match (turn.actor, operation) {
        (M26, "Rally" | "March") => {
            // R 4.3.1.
            let legal = spaces(view, |s| {
                (is_ec(&s.id) || s.support <= 0) && cubes(s) > 0 && hidden_26july(s)
            });
            activities.insert("infiltrate", (&["infiltrate:"], legal));
        }
        (Directorio, "Rally" | "March") => {
            // R 4.4.1. Adding 0 to a Neutral Province changes nothing.
            let legal = spaces(view, |s| {
                province(s) && controls(s, Directorio) && (s.population > 0 || s.support != 0)
            });
            activities.insert("subvert", (&["subvert:"], legal));
        }
        (Government, _) => {
            // R 4.2.1.
            let legal = spaces(view, |s| {
                (s.terrain == Terrain::City || all(s, Government, Base) > 0)
                    && all(s, Government, Troops) > 0
            });
            activities.insert("transport", (&["transport:origin:"], legal));
            if operation != "Train" {
                // R 4.2.2, Alliance Firm throughout card 17.
                let legal = spaces(view, |s| {
                    s.terrain != Terrain::City
                        && Faction::ALL.into_iter().any(|f| {
                            let own = all(s, f, Guerrilla);
                            pieces(s, f, Guerrilla, Some(Active)) > 0
                                || (f != Government
                                    && own == 0
                                    && (all(s, f, Base) > 0
                                        || pieces(s, f, Casino, Some(Open)) > 0))
                        })
                });
                activities.insert("air-strike", (&["air-strike:strike:"], legal));
                // R 4.2.3.
                let legal = spaces(view, |s| controls(s, Government));
                activities.insert("reprisal", (&["reprisal:space:", "reprisal:here:"], legal));
            }
        }
        (Syndicate, _) => {
            // R 4.5.3: a City takes Police, a Province or Economic Center Troops.
            let elsewhere = |to: &Space| {
                let kind = if to.terrain == Terrain::City {
                    Police
                } else {
                    Troops
                };
                on_map(view, Government, kind, None) > all(to, Government, kind)
            };
            let legal = spaces(view, |s| {
                (is_ec(&s.id) || pieces(s, Syndicate, Casino, Some(Open)) > 0) && elsewhere(s)
            });
            activities.insert("muscle", (&["muscle:to:"], legal));
            // R 4.5.1: closing a Casino needs no piece beside it.
            activities.insert("profit", (&[], spaces(view, casinos)));
            // R 4.5.4: 3 Resources.
            let legal = spaces(view, |s| {
                balance >= 3
                    && s.pieces
                        .iter()
                        .any(|g| g.kind != Casino && !(g.faction == Syndicate && g.kind == Base))
            });
            activities.insert("bribe", (&["bribe:remove:", "bribe:flip:"], legal));
        }
        _ => {}
    }
    // R 4.1: a Special Activity accompanies an Operation "in at least 1 space", so before the
    // first one that space must still be affordable.
    let first_space = match operation {
        "Rally" => 1,
        "March" => u32::from(!view.spaces.iter().any(|s| {
            let leaves = |ec: &Space| is_ec(&ec.id) && beside(&ec.id, &s.id);
            all(s, turn.actor, Guerrilla) > 0 && view.spaces.iter().any(leaves)
        })),
        "Construct" => 5,
        _ => cost,
    };
    for (name, (panel, legal)) in activities {
        let left = match name {
            // R 4.4.1 adds a Province's Population to the balance.
            "subvert" => {
                let earns = legal.iter().map(|id| u32::from(space(view, id).population));
                balance + earns.max().unwrap_or(0)
            }
            // R 4.5.4.
            "bribe" => balance.saturating_sub(3),
            // R 4.5.1: +3 for each Casino closed.
            "profit" => balance + 3 * on_map(view, Syndicate, Casino, Some(Open)),
            _ => balance,
        };
        let affordable = turn.paid > 0 || left >= first_space;
        if panel.iter().any(|start| lists(start)) {
            if name == "bribe" && !turn.bribed.is_empty() {
                continue;
            }
            let found = panel.iter().flat_map(|start| offered(view, start, 1));
            let is_space = |word: &String| view.spaces.iter().any(|s| s.id == *word);
            add(name, found.filter(is_space).collect(), legal);
        } else if top && view.choices.iter().any(|c| c.action() == name) {
            // The button: open whenever the Special Activity has a legal space, at any one
            // time around the Operation's spaces (R 4.1).
            let open = turn.activity.is_none() && !limited && affordable && !legal.is_empty();
            let yes = |open: bool| -> BTreeSet<String> {
                open.then(|| "open".to_owned()).into_iter().collect()
            };
            let supported = view
                .choices
                .iter()
                .any(|c| c.supported && c.action() == name);
            add(&format!("{name}'s button"), yes(supported), yes(open));
        } else if top && turn.activity.is_none() && !limited && affordable && !legal.is_empty() {
            let open = BTreeSet::from(["open".to_owned()]);
            add(&format!("{name}'s button, unlisted"), BTreeSet::new(), open);
        }
    }
    compared
}
