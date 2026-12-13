//! #58 story 53, found false by #75: a disabled choice's hint says what in this task
//! would make it available, and never offers a remedy that is impossible here. The
//! panel's hover card says "Nothing in this task can make it available" exactly when
//! the authority names no remedy, so the authority's remedies must be honest in both
//! directions:
//! - no remedy: no sequence of offered decisions from here makes the choice
//!   supported;
//! - a remedy: some sequence does, and each remedy named does it.
//!
//! The oracle is reachability through the authority's own offered decisions, not the
//! remedies' wording; the states explored are `support/explore.rs`'s. A disabled
//! choice is judged where that path's one transfer is still unused.
use crate::explore::{
    Action, Explored, Node, action, choose, explored, parallel, predecessors, reaching,
};
use cuba_libre_unfolded::{Choice, Faction, Game, TransferChoice};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Every dishonest hint among the explored states, by label.
fn dishonest(nodes: &[Node]) -> BTreeSet<String> {
    let judged = || nodes.iter().filter(|n| !n.transferred);
    let refused: HashSet<&Action> = judged()
        .flat_map(|n| n.disabled.iter().map(|(action, ..)| action))
        .collect();
    let refused: Vec<_> = refused.into_iter().collect();
    let before = predecessors(nodes);
    let states = parallel(&refused, |_, action| reaching(nodes, &before, action));
    let can_reach: HashMap<_, _> = refused.into_iter().zip(states).collect();
    let mut found = BTreeSet::new();
    for node in judged() {
        for (action, label, remedies) in &node.disabled {
            let possible = node.next.iter().any(|&j| can_reach[action][j]);
            if remedies.is_empty() == possible {
                let (owner, name) = action;
                found.insert(format!(
                    "{}: {label} ({name}): remedies {remedies:?}, but it {} become available",
                    owner.name(),
                    if possible { "can" } else { "cannot" }
                ));
            }
        }
    }
    found
}

#[test]
fn every_disabled_choice_s_remedies_are_exactly_what_this_task_allows() {
    for Explored { start, nodes } in explored() {
        let found = dishonest(nodes);
        assert!(
            found.is_empty(),
            "{start}:\n{}",
            found.into_iter().collect::<Vec<_>>().join("\n")
        );
    }
}

/// Whether `wanted`, as an explored action, is supported in `game`: Kidnap's listing
/// at the action choice (`terror:kidnap`) counts as Kidnap.
fn action_supported(game: &Game, wanted: &Action) -> bool {
    game.observe()
        .choices
        .iter()
        .any(|c| c.supported && action(c) == *wanted)
}

/// Whether a supported choice with exactly this action, as its id names it, is
/// offered in `game`: a decision that can be submitted now.
fn choice_offered(game: &Game, wanted: &str) -> bool {
    game.observe()
        .choices
        .iter()
        .any(|c: &Choice| c.supported && c.action() == wanted)
}

/// A remedy and its timing: "Resolve Santiago's Terror once Directorio has decided"
/// is the remedy "Resolve Santiago's Terror", which waits on Directorio's decision on
/// the pending request. A remedy without timing can be started at once.
fn timing(remedy: &str) -> (&str, Option<&str>) {
    match remedy.rsplit_once(" once ") {
        Some((base, rest)) => match rest.strip_suffix(" has decided") {
            Some(giver) => (base, Some(giver)),
            None => (remedy, None),
        },
        None => (remedy, None),
    }
}

/// The decisions that perform a remedy, as alternatives: each is tried from a copy of
/// `game`. A Resource transfer is requested from each faction that can give, for its
/// limit, which it authorizes in full.
fn performances(game: &Game, remedy: &str) -> Vec<Vec<String>> {
    match remedy {
        "Remove the remaining Government cubes" | "Remove the 26July Guerrilla" => {
            let mut resolving = game.clone();
            let mut removals = vec![];
            while let Some(action) = ["attack:police", "attack:troop", "attack:guerrilla"]
                .into_iter()
                .find(|action| choice_offered(&resolving, action))
            {
                choose(&mut resolving, action);
                removals.push(action.into());
            }
            vec![removals]
        }
        "Choose Attack and pay for Santiago" | "Choose Attack and pay for Havana" => {
            let (open, pay) = if remedy.ends_with("Havana") {
                ("directorio:attack", "attack:havana")
            } else {
                ("attack", "attack:santiago")
            };
            let mut opened = game.clone();
            choose(&mut opened, open);
            let funding = if choice_offered(&opened, pay) {
                vec![vec![]]
            } else {
                performances(&opened, "Request a Resource transfer")
            };
            funding
                .into_iter()
                .map(|funding| {
                    let mut decisions = vec![open.into()];
                    decisions.extend(funding);
                    decisions.push(pay.into());
                    decisions
                })
                .collect()
        }
        // Directorio's Subvert is chosen inside its Rally or March (#548).
        "Choose Rally or March" => vec![
            vec!["directorio:rally".into()],
            vec!["directorio:march".into()],
        ],
        "Plan a March group" => {
            let at = |game: &Game, prefix: &str| -> Vec<String> {
                game.observe()
                    .choices
                    .into_iter()
                    .filter(|c| c.supported && c.action().starts_with(prefix))
                    .map(|c| c.action().to_owned())
                    .collect()
            };
            for origin in at(game, "march:origin:") {
                let mut from = game.clone();
                choose(&mut from, &origin);
                for destination in at(&from, "march:destination:") {
                    let mut to = from.clone();
                    choose(&mut to, &destination);
                    let group = at(&to, "march:group:").pop().unwrap();
                    choose(&mut to, &group);
                    if choice_offered(&to, "march:finish") {
                        return vec![vec![origin, destination, group]];
                    }
                }
            }
            Vec::new()
        }
        "Choose Terror" => vec![vec!["terror".into()]],
        "Choose March" => vec![vec!["march".into()]],
        "Choose Rally and fund its first space" => {
            let mut opened = game.clone();
            choose(&mut opened, "rally");
            if choice_offered(&opened, "infiltrate") {
                vec![vec!["rally".into()]]
            } else {
                performances(&opened, "Request a Resource transfer")
                    .into_iter()
                    .map(|funding| std::iter::once("rally".into()).chain(funding).collect())
                    .collect()
            }
        }
        "Resolve Santiago's Terror" => vec![vec!["terror:santiago".into()]],
        // #524: a Limited Assault's Finish waits for its one paid space, funded first
        // by a Resource transfer when Government cannot pay. #525: so does a Limited
        // Construct's, and a Construct's after Profit is committed.
        "Pay for one space" => {
            let pays = |c: &Choice| {
                c.supported
                    && (c.action().starts_with("assault:")
                        || c.action().starts_with("construct:")
                        || c.action().starts_with("train:select:"))
            };
            let steps_for = |c: &Choice| {
                if c.action().starts_with("train:select:") && !c.label.contains("place 0 cubes") {
                    vec![c.action().to_owned(), "train:place:confirm".into()]
                } else {
                    vec![c.action().to_owned()]
                }
            };
            let paid: Vec<Vec<String>> = game
                .observe()
                .choices
                .iter()
                .filter(|c| pays(c))
                .map(steps_for)
                .collect();
            if !paid.is_empty() {
                return paid;
            }
            performances(game, "Request a Resource transfer")
                .into_iter()
                .map(|mut funded| {
                    let mut after = game.clone();
                    for decision in &funded {
                        if !choice_offered(&after, decision) {
                            return funded;
                        }
                        choose(&mut after, decision);
                    }
                    if let Some(first) = after.observe().choices.into_iter().find(|c| pays(c)) {
                        funded.extend(steps_for(&first));
                    } else {
                        funded.push("assault:havana:none".into());
                    }
                    funded
                })
                .collect()
        }
        // #525: Profit mode's selection. Each selected space's removal is an
        // alternative, as is each selectable item for an empty commit.
        "Remove a space from Profit's selection" => offered_with(game, "profit:unselect:"),
        "Choose a piece to hold the Cash" => offered_with(game, "profit:place:"),
        "Choose a Casino or Cash to close" | "Choose another Casino or Cash to close" => {
            offered_with(game, "profit:close:")
        }
        // Two or more further Close items: every order of that many offered items.
        // Limit (#525 re-review, K2 residual): the search only adds Close items to the
        // current selection and never drops one, so on cards 17 and 20 a commit that only
        // a smaller or different selection reaches is not searched.
        _ if remedy.ends_with(" Casinos or Cash to close") => {
            let n: usize = remedy
                .trim_start_matches("Choose ")
                .split(' ')
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("no count in the remedy {remedy:?}"));
            let mut sequences = vec![vec![]];
            for _ in 0..n {
                sequences = sequences
                    .into_iter()
                    .flat_map(|done: Vec<String>| {
                        let mut after = game.clone();
                        for decision in &done {
                            choose(&mut after, decision);
                        }
                        offered_with(&after, "profit:close:")
                            .into_iter()
                            .map(move |next| [done.clone(), next].concat())
                    })
                    .collect();
            }
            sequences
        }
        "Kidnap here first" => vec![vec!["kidnap".into(), "kidnap:roll".into()]],
        // End Terror before a resolved space (#563): one supported Terror space now, or
        // one a remedy of its own makes supported.
        "Resolve Terror in one space" => {
            let view = game.observe();
            let targets: Vec<_> = view
                .choices
                .into_iter()
                .filter(|c| {
                    (c.action().starts_with("terror:")
                        || c.action().starts_with("directorio:terror:"))
                        && c.space().is_some_and(|id| {
                            view.owed_terror.as_deref().is_none_or(|owed| id == owed)
                        })
                })
                .collect();
            let now: Vec<_> = targets
                .iter()
                .filter(|c| c.supported)
                .map(|c| vec![c.action().to_owned()])
                .collect();
            if !now.is_empty() {
                return now;
            }
            targets
                .iter()
                .flat_map(|target| {
                    target.remedies.iter().flat_map(|remedy| {
                        performances(game, remedy)
                            .into_iter()
                            .filter_map(|mut decisions| {
                                let mut after = game.clone();
                                for decision in &decisions {
                                    if !choice_offered(&after, decision) {
                                        return None;
                                    }
                                    choose(&mut after, decision);
                                }
                                choice_offered(&after, target.action()).then(|| {
                                    decisions.push(target.action().to_owned());
                                    decisions
                                })
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect()
        }
        // Limited Rally's Finish (#523): one supported paid space, after a transfer
        // when no space is payable yet.
        "Pay for one Rally space" => {
            let spaces = |game: &Game| -> Vec<String> {
                game.observe()
                    .choices
                    .iter()
                    .filter(|c| {
                        c.supported
                            && c.action().starts_with("paid-rally:")
                            && c.action() != "paid-rally:finish"
                    })
                    .map(|c| c.action().to_owned())
                    .collect()
            };
            let now = spaces(game);
            if !now.is_empty() {
                return now.into_iter().map(|space| vec![space]).collect();
            }
            performances(game, "Request a Resource transfer")
                .into_iter()
                .filter_map(|mut decisions| {
                    let mut after = game.clone();
                    for decision in &decisions {
                        if !choice_offered(&after, decision) {
                            return None;
                        }
                        choose(&mut after, decision);
                    }
                    decisions.push(spaces(&after).into_iter().next()?);
                    Some(decisions)
                })
                .collect()
        }
        "Request a Resource transfer" => {
            if !choice_offered(game, "transfer") {
                return vec![];
            }
            let mut opened = game.clone();
            choose(&mut opened, "transfer");
            [Faction::Government, Faction::Directorio, Faction::Syndicate]
                .into_iter()
                .filter_map(|giver| {
                    let limit = opened
                        .observe()
                        .choices
                        .iter()
                        .filter_map(|c| match c.transfer()? {
                            TransferChoice::Ask { giver: g, amount } if g == giver => Some(amount),
                            _ => None,
                        })
                        .max()
                        .filter(|&n| n > 0)?;
                    Some(vec![
                        "transfer".into(),
                        format!("ask:{}:{limit}", giver.index()),
                        format!("authorize:{limit}"),
                    ])
                })
                .collect()
        }
        other => panic!("no performance is known for the remedy {other:?}"),
    }
}

/// Each supported choice whose action starts with `prefix`, as one decision.
fn offered_with(game: &Game, prefix: &str) -> Vec<Vec<String>> {
    game.observe()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with(prefix))
        .map(|c| vec![c.action().to_owned()])
        .collect()
}

/// Whether some performance of `remedy` makes `wanted` supported, each decision
/// offered when it is made.
fn performs(game: &Game, wanted: &Action, remedy: &str) -> bool {
    performances(game, remedy).into_iter().any(|decisions| {
        let mut after = game.clone();
        for decision in &decisions {
            if !choice_offered(&after, decision) {
                return false;
            }
            choose(&mut after, decision);
        }
        action_supported(&after, wanted)
    })
}

/// Whether `remedy`, named in `game`, makes `wanted` available at the time it states.
/// A remedy without timing must start now. One timed "once {giver} has decided" is
/// named while a request awaits that giver: it cannot start before the decision,
/// and works after each decision the giver may make (decline, nothing or its limit).
fn works(game: &Game, wanted: &Action, remedy: &str) -> Result<(), String> {
    let (base, giver) = timing(remedy);
    let Some(giver) = giver else {
        return if performs(game, wanted, base) {
            Ok(())
        } else {
            Err("does not make it available from here, now".into())
        };
    };
    let view = game.observe();
    match view.transfer {
        Some(cuba_libre_unfolded::Transfer::Authorizing { giver: g, .. }) if g.name() == giver => {}
        _ => {
            return Err(format!(
                "names {giver}'s decision, but no request awaits {giver}"
            ));
        }
    }
    if performs(game, wanted, base) {
        return Err(format!("can start before {giver} has decided"));
    }
    let mut decisions = vec!["decline".to_owned()];
    decisions.extend(
        view.choices
            .iter()
            .filter_map(|c| match c.transfer()? {
                TransferChoice::Authorize { amount } => Some(amount),
                _ => None,
            })
            .filter(|&n| n == 0 || Some(n) == view.transfer_terms.first().map(|t| t.limit))
            .map(|n| format!("authorize:{n}")),
    );
    for decision in decisions {
        let mut decided = game.clone();
        if !choice_offered(&decided, &decision) {
            return Err(format!("{giver} cannot {decision}"));
        }
        choose(&mut decided, &decision);
        if !performs(&decided, wanted, base) {
            return Err(format!(
                "does not make it available after {giver}'s {decision}"
            ));
        }
    }
    Ok(())
}

/// Story 53's depth: not only does some remedy exist, each remedy a hint names works
/// when it says. Performing it from the state that names it reaches a state where the
/// refused choice is supported: at once, or, for a remedy timed "once {giver} has
/// decided", only after that giver's decision, whichever it is.
#[test]
fn every_named_remedy_makes_its_choice_available() {
    let mut timed = BTreeSet::new();
    for Explored { start, nodes } in explored() {
        let tried = parallel(nodes, |_, node| {
            let mut tried = vec![];
            for (wanted, label, remedies) in &node.disabled {
                for remedy in remedies {
                    let giver = timing(remedy).1.map(str::to_owned);
                    let failure = works(&node.game, wanted, remedy).err().map(|why| {
                        let (owner, name) = wanted;
                        format!("{}: {label} ({name}): {remedy:?} {why}", owner.name())
                    });
                    tried.push((giver, failure));
                }
            }
            tried
        });
        let tried: Vec<_> = tried.into_iter().flatten().collect();
        assert!(!tried.is_empty(), "{start}: no remedy was named");
        timed.extend(tried.iter().filter_map(|(giver, _)| giver.clone()));
        let failed: BTreeSet<_> = tried.into_iter().filter_map(|(_, why)| why).collect();
        assert!(
            failed.is_empty(),
            "{start}:\n{}",
            failed.into_iter().collect::<Vec<_>>().join("\n")
        );
    }
    // A request can await each faction that may give, and the timed remedy was
    // checked for each, so the timing check is not vacuous.
    assert_eq!(
        timed.into_iter().collect::<Vec<_>>(),
        ["Directorio", "Government", "Syndicate"]
    );
}
