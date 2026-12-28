//! #62: every irreversible step carries a preview computed by the rules authority, a
//! Terror target that cannot be acted on now is shown disabled with its reason and
//! in-task remedies, and End Terror replaces both Finish choices.
//!
//! Expected values come from the accepted deacd635 tactical handoff's worked
//! arithmetic and the rules, never from the engine: 26July's standing is Opposition
//! `Matanzas 1 + Camagüey Province 1 + Oriente 2 + Sierra Maestra 2 = 6` plus 1 Base,
//! 7, margin `7 − 15 = −8` (handoff "standings"). Santiago Terror gives 8/−7 (Pop 1,
//! Neutral → Passive Opposition); Oriente Terror adds 2 (Pop 2, Passive → Active
//! Opposition). Removing the Base costs 1 and leaves Sierra Maestra uncontrolled;
//! removing a Santiago Guerrilla leaves 1, which does not exceed 1 Police (R 4.3.3).
use cuba_libre_unfolded::{Choice, Faction, Game, Kind, Preview, SequenceBox, State};

const SHADED: &str = "All 26July Guerrillas Active. 26July Ineligible through next card.";

fn choose(game: &mut Game, action: &str) {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|c| c.id == id)
        .map_or(view.owner, |c| c.owner);
    game.submit(owner, view.revision, &id)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
}

fn transfer(game: &mut Game, giver: Faction, recipient: Faction, amount: u8) {
    choose(game, "transfer");
    if giver == Faction::M26 {
        choose(game, &format!("give:{}:{amount}", recipient.index()));
    } else {
        choose(game, &format!("ask:{}:{amount}", giver.index()));
        choose(game, &format!("authorize:{amount}"));
    }
}

fn remove(game: &mut Game, target: &str) {
    choose(game, "remove");
    choose(game, &format!("remove:{target}:1"));
    choose(game, "done-removal");
}

fn choice(game: &Game, action: &str) -> Choice {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    view.choices
        .into_iter()
        .find(|c| c.id == id)
        .unwrap_or_else(|| panic!("{id} is not listed"))
}

fn preview(game: &Game, action: &str) -> Preview {
    choice(game, action)
        .preview
        .unwrap_or_else(|| panic!("{action} has no preview"))
}

/// (score from, score to, margin from, margin to) for one faction, if it changes.
fn standing(preview: &Preview, faction: Faction) -> Option<[i16; 4]> {
    preview
        .standings
        .iter()
        .find(|s| s.faction == faction)
        .map(|s| [s.score_from, s.score_to, s.margin_from, s.margin_to])
}

fn unavailable(preview: &Preview) -> Vec<&str> {
    preview
        .unavailable
        .iter()
        .map(|u| u.choice.as_str())
        .collect()
}

fn funded() -> Game {
    let mut game = crate::terror_chosen(Game::opening());
    transfer(&mut game, Faction::Directorio, Faction::M26, 1);
    game
}

#[test]
fn santiago_terror_previews_its_cost_flip_shift_and_standing_7_to_8() {
    let game = funded();
    let terror = choice(&game, "terror:santiago");
    assert!(
        terror
            .explanation
            .contains("(Neutral → Passive Opposition)"),
        "{}",
        terror.explanation
    );
    let p = terror.preview.expect("Santiago Terror preview");
    let resources: Vec<_> = p
        .resources
        .iter()
        .map(|r| (r.faction, r.from, r.to))
        .collect();
    assert_eq!(resources, [(Faction::M26, 1, 0)]);
    let flips: Vec<_> = p
        .flips
        .iter()
        .map(|f| (f.space.as_str(), f.faction, f.kind, f.from, f.to, f.count))
        .collect();
    assert_eq!(
        flips,
        [(
            "santiago",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            State::Active,
            1
        )]
    );
    assert_eq!(p.terror, ["santiago"]);
    let shifts: Vec<_> = p
        .support
        .iter()
        .map(|s| (s.space.as_str(), s.from, s.to, s.label.as_str()))
        .collect();
    assert_eq!(
        shifts,
        [("santiago", 0, -1, "Neutral → Passive Opposition")]
    );
    // Activation keeps the piece on the map, so Government still Controls Santiago.
    assert!(p.control.is_empty(), "{:?}", p.control);
    assert!(p.removed.is_empty());
    assert_eq!(standing(&p, Faction::M26), Some([7, 8, -8, -7]));
    assert_eq!(p.standings.len(), 1, "{:?}", p.standings);
    // The last Resource pays for it, so Oriente can no longer be afforded. The
    // transfer that funded it was no effect (#531), so this Terror also ends Back.
    assert_eq!(unavailable(&p), ["terror:oriente", "back-to-choice"]);
    assert_eq!((p.records, &p.next), (None, &None));
}

#[test]
fn oriente_terror_previews_a_shift_to_active_opposition_and_standing_plus_2() {
    let terror = choice(&funded(), "terror:oriente");
    assert!(
        terror
            .explanation
            .contains("(Passive Opposition → Active Opposition)"),
        "{}",
        terror.explanation
    );
    let p = terror.preview.expect("Oriente Terror preview");
    assert_eq!(standing(&p, Faction::M26), Some([7, 9, -8, -6]));
    let shifts: Vec<_> = p
        .support
        .iter()
        .map(|s| (s.space.as_str(), s.label.as_str()))
        .collect();
    assert_eq!(
        shifts,
        [("oriente", "Passive Opposition → Active Opposition")]
    );
    assert_eq!(p.flips.len(), 1);
    assert_eq!(p.flips[0].space, "oriente");
}

#[test]
fn removing_a_santiago_guerrilla_before_kidnap_previews_kidnap_becoming_unavailable() {
    // A removal waits for the Resource Terror's first space needs (#563).
    let mut game = funded();
    choose(&mut game, "remove");
    let p = preview(&game, "remove:santiago:underground:1");
    let removed: Vec<_> = p
        .removed
        .iter()
        .map(|r| (r.space.as_str(), r.faction, r.kind, r.state, r.count))
        .collect();
    assert_eq!(
        removed,
        [(
            "santiago",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1
        )]
    );
    // Government 3 against 26July 1 still Controls; no Opposition changes.
    assert!(p.control.is_empty());
    assert!(p.standings.is_empty());
    let kidnap = p.unavailable.iter().find(|u| u.choice == "kidnap").unwrap();
    assert!(kidnap.reason.contains("1 Police"), "{}", kidnap.reason);
    // A removal is a real effect, so going back to the action choice ends too.
    assert!(unavailable(&p).contains(&"back-to-choice"));
    // Removal mode stays open after it; the consequences are the same.
    choose(&mut game, "remove:santiago:underground:1");
    assert_eq!(
        game.observe().removal,
        Some(cuba_libre_unfolded::Removal::Selecting {
            faction: Faction::M26
        })
    );
}

#[test]
fn removing_the_base_previews_standing_minus_1_and_sierra_maestra_uncontrolled() {
    let mut game = funded();
    choose(&mut game, "remove");
    let p = preview(&game, "remove:sierra-maestra:base:1");
    assert_eq!(standing(&p, Faction::M26), Some([7, 6, -8, -9]));
    let control: Vec<_> = p
        .control
        .iter()
        .map(|c| (c.space.as_str(), c.from, c.to))
        .collect();
    assert_eq!(control, [("sierra-maestra", Some(Faction::M26), None)]);
    assert_eq!(p.removed.len(), 1);
    assert_eq!(p.removed[0].kind, Kind::Base);
}

fn target(game: &Game, space: &str) -> Choice {
    choice(game, &format!("terror:{space}"))
}

#[test]
fn at_0_resources_both_targets_are_disabled_with_their_in_task_remedies() {
    let game = crate::terror_chosen(Game::opening());
    let santiago = target(&game, "santiago");
    assert!(!santiago.supported);
    assert!(
        santiago
            .explanation
            .contains("Cost: 1 Resource per space (26July has 0)"),
        "{}",
        santiago.explanation
    );
    assert_eq!(
        santiago.remedies,
        ["Kidnap here first", "Request a Resource transfer"]
    );
    let oriente = target(&game, "oriente");
    assert!(!oriente.supported);
    assert_eq!(oriente.remedies, ["Request a Resource transfer"]);
    // A disabled target is refused with its reason and remedies and changes nothing.
    let mut refused = game.clone();
    let error = refused
        .submit(Faction::M26, 1, "1:terror:santiago")
        .unwrap_err();
    assert_eq!(
        error,
        format!(
            "{} Remedies: {}.",
            santiago.explanation,
            santiago.remedies.join("; ")
        )
    );
    assert_eq!(
        santiago.remedies,
        ["Kidnap here first", "Request a Resource transfer"]
    );
    assert_eq!(refused, game);
}

#[test]
fn after_a_transfer_funds_one_terror_the_other_target_is_disabled_again() {
    let mut game = funded();
    assert!(target(&game, "santiago").supported);
    assert!(target(&game, "oriente").supported);
    assert!(target(&game, "santiago").remedies.is_empty());
    choose(&mut game, "terror:oriente");
    let santiago = target(&game, "santiago");
    assert!(!santiago.supported);
    assert_eq!(
        santiago.remedies,
        ["Kidnap here first", "Request a Resource transfer"]
    );
    let oriente = target(&game, "oriente");
    assert!(!oriente.supported);
    assert!(
        oriente.explanation.contains("already"),
        "{}",
        oriente.explanation
    );
    assert!(oriente.remedies.is_empty());
}

#[test]
fn kidnap_is_no_remedy_when_government_has_nothing_to_take() {
    // Government gives 26July all 6, and 26July gives them on to Directorio: Kidnap
    // would take nothing and cannot guarantee Santiago's payment.
    let mut game = crate::terror_chosen(Game::opening());
    transfer(&mut game, Faction::Government, Faction::M26, 6);
    transfer(&mut game, Faction::M26, Faction::Directorio, 6);
    assert_eq!(game.observe().resources, [0, 0, 11, 15]);
    assert_eq!(
        target(&game, "santiago").remedies,
        ["Request a Resource transfer"]
    );
}

#[test]
fn a_target_lost_to_removal_has_no_remedy() {
    // Before Terror resolves a space, the last Underground Guerrilla in Santiago and
    // Oriente stays (local policy, #563): Oriente's may go, Santiago's last may not.
    let mut game = funded();
    remove(&mut game, "oriente:underground");
    remove(&mut game, "santiago:underground");
    choose(&mut game, "remove");
    let last = choice(&game, "remove:santiago:underground:1");
    assert!(!last.supported, "{}", last.explanation);
    assert!(
        last.explanation
            .contains("last Underground Guerrilla stays"),
        "{}",
        last.explanation
    );
    choose(&mut game, "done-removal");
    // Once Santiago's Terror has resolved, Oriente's target has no remedy.
    choose(&mut game, "terror:santiago");
    let oriente = target(&game, "oriente");
    assert!(!oriente.supported);
    assert!(
        oriente
            .explanation
            .contains("no Underground 26July Guerrilla"),
        "{}",
        oriente.explanation
    );
    assert!(oriente.remedies.is_empty(), "{:?}", oriente.remedies);
}

#[test]
fn while_santiago_terror_is_owed_oriente_is_disabled_by_the_reserve() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(19)); // actual shared roll 1: 26July 0 → 1
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    assert_eq!(game.observe().resources[1], 1);
    assert!(target(&game, "santiago").supported);
    let oriente = target(&game, "oriente");
    assert!(!oriente.supported);
    assert!(
        oriente.explanation.contains("accepted commitment policy"),
        "{}",
        oriente.explanation
    );
    assert_eq!(oriente.remedies, ["Request a Resource transfer"]);
    let end = choice(&game, "end-terror");
    assert!(!end.supported);
    assert!(
        end.explanation.contains("accepted commitment policy"),
        "{}",
        end.explanation
    );
    assert_eq!(end.preview, None);
}

/// #75: the refused End Terror names the in-task step that makes it available, so
/// the panel never says nothing here can (#58 story 53). The commitment policy keeps
/// Santiago's payment and Underground Guerrilla, so that step is always offered.
/// Beside a pending request it is offered only once the giver has decided, so the
/// remedy says so, naming each faction 26July can ask.
#[test]
fn while_santiago_terror_is_owed_end_terror_names_resolving_it_as_the_remedy() {
    for giver in [Faction::Government, Faction::Directorio, Faction::Syndicate] {
        let mut game = crate::terror_chosen(Game::opening_with_seed(19)); // actual shared roll 1: 26July 0 → 1
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:roll");
        let end = choice(&game, "end-terror");
        assert!(!end.supported);
        assert_eq!(end.remedies, ["Resolve Santiago's Terror"]);
        assert!(target(&game, "santiago").supported);
        // The same refusal, offered as 26July's withdrawal beside a pending request:
        // Santiago's Terror is not offered until the giver decides.
        transfer_request(&mut game, giver, 1);
        let withdraw = choice(&game, "end-terror");
        assert!(!withdraw.supported);
        assert_eq!(
            withdraw.remedies,
            [format!(
                "Resolve Santiago's Terror once {} has decided",
                giver.name()
            )]
        );
        assert!(
            !game
                .observe()
                .choices
                .iter()
                .any(|c| c.action() == "terror:santiago")
        );
        choose(&mut game, "decline");
        choose(&mut game, "terror:santiago");
        let end = choice(&game, "end-terror");
        assert!(end.supported);
        assert!(end.remedies.is_empty());
    }
}

/// Foundation 2, "Engine authority": the observation states who acts next, in which
/// role, with which options, once 26July's action is recorded, and the preview of the
/// recording step states the same, with 26July's Eligibility for the next card. After
/// a Pass Directorio is 1st Eligible and 26July stays Eligible (R 2.3.3); after End
/// Terror Directorio is 2nd Eligible and 26July becomes Ineligible (R 2.3.4, 2.3.7).
#[test]
fn the_next_faction_and_its_role_come_with_its_options() {
    let mut game = Game::opening();
    assert_eq!(game.observe().next, None);
    let pass = choice(&game, "pass").preview.unwrap();
    assert_eq!(pass.m26_next_card, Some(true));
    choose(&mut game, "pass");
    let next = game.observe().next.unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Faction::Directorio, "1st Eligible")
    );
    assert_eq!(
        next.options,
        [
            "Pass",
            "Operation (with or without a Special Activity)",
            "Event"
        ]
    );
    assert_eq!(pass.next, Some(next));

    let mut game = funded();
    choose(&mut game, "terror:oriente");
    assert_eq!(game.observe().next, None);
    let end = choice(&game, "end-terror").preview.unwrap();
    assert_eq!(end.m26_next_card, Some(false));
    choose(&mut game, "end-terror");
    let next = game.observe().next.unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Faction::Directorio, "2nd Eligible")
    );
    assert_eq!(end.next, Some(next));
}

/// The Terror 26July resolved and what it paid there (R 3.3.4: 1 Resource per
/// space) are in the observation, and Kidnap's stakes are there until the roll:
/// Government holds 6 in the prepared position, so a die takes 1–6 (R 4.3.3).
#[test]
fn the_observation_records_resolved_terror_and_kidnap_stakes() {
    let mut game = funded();
    let view = game.observe();
    assert!(view.resolved.is_empty());
    let stakes = view.kidnap_stakes.unwrap();
    assert_eq!((stakes.government, stakes.minimum), (6, 1));
    assert_eq!(stakes.proceeds, [1, 2, 3, 4, 5, 6]);
    choose(&mut game, "terror:oriente");
    let resolved = game.observe().resolved;
    assert_eq!(resolved.len(), 1);
    assert_eq!(
        (resolved[0].space.as_str(), resolved[0].paid),
        ("oriente", 1)
    );
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    assert_eq!(game.observe().kidnap_stakes, None);
}

/// Kidnap's record states Government's and 26July's Resources after the roll; the
/// excess beyond 49 is lost (R 1.8).
#[test]
fn a_kidnap_record_states_both_balances_after_the_roll() {
    let roll = cuba_libre_unfolded::Kidnap {
        die: 5,
        proceeds: 5,
        government_before: 8,
        m26_before: 46,
        random_before: 0,
        revision: 1,
    };
    assert_eq!((roll.government_after(), roll.m26_after()), (3, 49));
}

fn transfer_request(game: &mut Game, giver: Faction, amount: u8) {
    choose(game, "transfer");
    choose(game, &format!("ask:{}:{amount}", giver.index()));
}

#[test]
fn end_terror_records_operation_only_and_directorio_may_pass_or_take_a_limited_operation() {
    let mut game = funded();
    choose(&mut game, "terror:oriente");
    let end = choice(&game, "end-terror");
    assert_eq!(end.label, "End Terror");
    let p = end.preview.unwrap();
    assert_eq!(p.records, Some(SequenceBox::OperationOnly));
    let next = p.next.as_ref().unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Faction::Directorio, "2nd Eligible")
    );
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert!(!p.notes.join(" ").contains(SHADED));
    assert!(p.resources.is_empty() && p.standings.is_empty());
    choose(&mut game, "end-terror");
    let view = game.observe();
    assert_eq!(view.eligibility.m26_box, p.records);
    assert_eq!(view.next.as_ref().unwrap().options, next.options);
}

#[test]
fn end_terror_after_kidnap_records_the_special_activity_and_names_card_17_shaded() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(5)); // actual shared roll 3
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    choose(&mut game, "terror:santiago");
    let p = preview(&game, "end-terror");
    assert_eq!(p.records, Some(SequenceBox::OperationWithSpecialActivity));
    let next = p.next.as_ref().unwrap();
    assert_eq!(next.options, ["Pass", "Limited Operation", "Event"]);
    let notes = p.notes.join(" ");
    assert!(notes.contains(SHADED), "{notes}");
    assert!(notes.contains("R 2.3.4, 5.2"), "{notes}");
    choose(&mut game, "end-terror");
    assert_eq!(game.observe().eligibility.m26_box, p.records);
}

/// Before a resolved space, End Terror is refused with no preview of a record: executing
/// nothing in any space is no Operation (R 2.3.4, 3.1, 4.1; #563, replacing the
/// zero-space Terror warning). Going back is offered before an effect; after a removal
/// End Terror stays refused and going back is not offered.
#[test]
fn end_terror_before_a_resolved_space_is_refused_and_back_ends_with_an_effect() {
    let game = crate::terror_chosen(Game::opening());
    let end = choice(&game, "end-terror");
    assert!(!end.supported, "{}", end.explanation);
    assert_eq!(
        end.explanation,
        "Resolve Terror in a space before ending Terror (developer clarification, #563)."
    );
    assert_eq!(end.remedies, ["Resolve Terror in one space"]);
    assert!(choice(&game, "back-to-choice").supported);
    let mut removed = funded();
    remove(&mut removed, "oriente:underground");
    assert!(!choice(&removed, "end-terror").supported);
    assert!(
        removed
            .observe()
            .choices
            .iter()
            .all(|c| !c.id.ends_with(":back-to-choice"))
    );
}

#[test]
fn pass_previews_one_resource_and_directorio_first_eligible() {
    let p = preview(&Game::opening(), "pass");
    let resources: Vec<_> = p
        .resources
        .iter()
        .map(|r| (r.faction, r.from, r.to))
        .collect();
    assert_eq!(resources, [(Faction::M26, 0, 1)]);
    assert_eq!(p.records, Some(SequenceBox::Pass));
    let next = p.next.unwrap();
    assert_eq!(
        (next.faction, next.role.as_str()),
        (Faction::Directorio, "1st Eligible")
    );
    assert_eq!(
        next.options,
        [
            "Pass",
            "Operation (with or without a Special Activity)",
            "Event"
        ]
    );
    assert!(p.notes.join(" ").contains("stays Eligible"));
}

#[test]
fn no_old_finish_labels_remain() {
    for game in [crate::terror_chosen(Game::opening()), funded()] {
        for c in game.observe().choices {
            assert!(!c.label.contains("Finish"), "{}", c.label);
            assert!(!c.label.contains("Full Terror"), "{}", c.label);
        }
    }
}

#[test]
fn reading_every_preview_changes_neither_the_state_nor_the_randomness() {
    let mut owed = crate::terror_chosen(Game::opening_with_seed(19));
    choose(&mut owed, "kidnap");
    choose(&mut owed, "kidnap:roll");
    let mut removing = funded();
    choose(&mut removing, "remove");
    let mut confirming = removing.clone();
    choose(&mut confirming, "remove:santiago:underground:1");
    let mut opened = crate::terror_chosen(Game::opening());
    choose(&mut opened, "kidnap");
    for game in [
        Game::opening(),
        crate::terror_chosen(Game::opening()),
        funded(),
        owed,
        removing,
        confirming,
        opened,
    ] {
        let before = game.clone();
        let random = game.random_state();
        let view = game.observe();
        assert!(view.choices.iter().any(|c| c.preview.is_some()));
        assert_eq!(game, before);
        assert_eq!(game.random_state(), random);
        // Kidnap's roll is never applied to a copy (#63): opening it and its roll show
        // only the stakes, never a Resource result.
        assert!(
            view.choices
                .iter()
                .filter(|c| c.id.ends_with(":kidnap") || c.id.ends_with(":kidnap:roll"))
                .filter_map(|c| c.preview.as_ref())
                .all(|p| p.kidnap.is_some() && p.resources.is_empty())
        );
    }
}

#[test]
fn committing_a_previewed_step_produces_the_previewed_resources_and_standings() {
    let committed_matches = |game: &Game, action: &str| {
        let p = preview(game, action);
        let mut committed = game.clone();
        choose(&mut committed, action);
        let view = committed.observe();
        for r in &p.resources {
            assert_eq!(view.resources[r.faction.index()], r.to, "{action}");
        }
        for s in &p.standings {
            let actual = &view.standings[s.faction.index()];
            assert_eq!((actual.score, actual.margin), (s.score_to, s.margin_to));
        }
    };
    let mut game = funded();
    for action in ["terror:santiago", "terror:oriente"] {
        committed_matches(&game, action);
    }
    // End Terror follows a resolved space (#563).
    choose(&mut game, "terror:oriente");
    committed_matches(&game, "end-terror");
}

/// #84: the observation says whether the first effect has happened, so a step that
/// waits on an open Kidnap can say whether going back is still possible afterwards.
/// Opening Kidnap or the transfer, asking, or an authorized transfer is no effect
/// (local policy, #58; R 1.5.1 and the owner's decision of 2026-12-10, #531); a
/// resolved Terror is.
#[test]
fn the_observation_reports_the_first_effect() {
    let mut game = crate::terror_chosen(Game::opening());
    assert!(!game.observe().effected);
    choose(&mut game, "kidnap");
    assert!(!game.observe().effected, "opening Kidnap rolls nothing");
    choose(&mut game, "kidnap:cancel");
    choose(&mut game, "transfer");
    choose(&mut game, &format!("ask:{}:1", Faction::Directorio.index()));
    assert!(!game.observe().effected, "a request moves nothing");
    choose(&mut game, "authorize:1");
    assert!(
        !game.observe().effected,
        "an authorized transfer is no effect (#531)"
    );
    choose(&mut game, "terror:santiago");
    assert!(game.observe().effected);
}

/// Whether `choice` is a real effect under local policy #58: a Pass's Resource, a
/// Kidnap roll, committed Infiltrate, a resolved Terror, a paid Rally space,
/// a committed March move or a returned piece. Opening a
/// menu, asking, waiting, a Resource transfer (R 1.5.1; #531), choosing Terror and
/// going back are not.
fn effect(choice: &Choice) -> bool {
    let action = choice.action();
    match action.split(':').collect::<Vec<_>>()[..] {
        ["pass"]
        | ["kidnap", "roll"]
        | ["attack", "santiago"]
        | ["march", "finish" | "resolve-plan"]
        | ["infiltrate", _, "remove" | "replace"] => true,
        ["terror", space] => space != "kidnap",
        // Garrison (#551): movement planning is reversible until `garrison:commit-moves`
        // pays the flat US Alliance cost; Activation and free Assault commit per step.
        ["garrison", "commit-moves"]
        | ["garrison", "activate", _, _]
        | ["garrison", "assault", _, _] => true,
        // Sweep (#552): planning is reversible until `sweep:commit` pays and moves Troops.
        ["sweep", "commit"] | ["sweep", "activate", _, _] => true,
        // Transport (#553): origin selection is reversible until `transport:move` moves Troops.
        ["transport", "move", _, _] => true,
        // Air Strike (#554): opening it is reversible until its strike removes or closes.
        ["air-strike", "strike", ..] => true,
        // Reprisal (#555): opening it and choosing its space are reversible until it
        // commits in a space without Guerrillas or with its relocation.
        ["reprisal", "here" | "move", ..] => true,
        ["remove", _, _, n] => n != "0",
        // A paid Rally space pays its Resource (#523). A Base exchange of Guerrillas
        // holding no Cash (`base:<n>`) pays at once; one naming Cash holders
        // (`base:<n>:holders:…`) opens a pending exchange that pays at its commit.
        ["paid-rally", _, "place" | "flip" | "base", _] | ["paid-rally", "exchange", "commit"] => {
            true
        }
        _ => false,
    }
}

/// Whether `choice` commits the Operation another faction is executing: Government's
/// paid Assault space (#524), Syndicate's paid Construct space, Profit commit or Casino
/// management (#525), Directorio's paid Rally space (#523), its Base exchange as
/// 26July's is counted in `effect` (no card-17 position offers Directorio one:
/// `card_17_directorio_rally::no_card_17_position_offers_directorio_a_base_exchange_or_flip`)
/// or a returned piece. A
/// transfer commits no Operation (R 1.5.1; owner's decisions of 2026-12-10, #530 for
/// Limited Operations, #531 for the others). Each such Operation's Back closes at its
/// first one.
fn operation_effect(choice: &Choice) -> bool {
    let action = choice.action();
    match action.split(':').collect::<Vec<_>>()[..] {
        // Directorio's moves before Subvert commit too (#548).
        ["assault", _, _] | ["attack", "havana"] | ["march", "finish" | "resolve-plan"] => true,
        ["construct", "launder", _] => false,
        ["construct", _, _] => true,
        ["directorio", "terror", space] => space != "finish",
        // Muscle (#558) and Bribe (#559): their choices are reversible until the commit.
        ["profit" | "muscle" | "bribe", "commit"] | ["close-casino", ..] => true,
        // Directorio's committed Subvert (#548) gains Resources and shifts a Province.
        ["subvert", space] => space != "cancel",
        ["paid-rally", _, "place" | "flip" | "base", _] | ["paid-rally", "exchange", "commit"] => {
            true
        }
        // Train (#550): placing 0 cubes in a no-Base Province commits on select;
        // Cities/Base-Provinces commit on confirm; non-Cash Base mixes commit at once;
        // Cash-holder mixes commit at `train:base:commit`; Civic Action commits per step.
        ["train", "select", _] => !choice.label.contains("choose cubes"),
        ["train", "place", "confirm"]
        | ["train", "base", "mix", _]
        | ["train", "base", "commit"]
        | ["train", "civic", "space", _]
        | ["train", "civic", "step"] => true,
        // Garrison (#551): movement planning is reversible until `garrison:commit-moves`
        // pays the flat US Alliance cost; Activation and free Assault commit per step.
        ["garrison", "commit-moves"]
        | ["garrison", "activate", _, _]
        | ["garrison", "assault", _, _] => true,
        // Sweep (#552): planning is reversible until `sweep:commit` pays and moves Troops.
        ["sweep", "commit"] | ["sweep", "activate", _, _] => true,
        // Transport (#553): origin selection is reversible until `transport:move` moves Troops.
        ["transport", "move", _, _] => true,
        // Air Strike (#554): opening it is reversible until its strike removes or closes.
        ["air-strike", "strike", ..] => true,
        // Reprisal (#555): opening it and choosing its space are reversible until it
        // commits in a space without Guerrillas or with its relocation.
        ["reprisal", "here" | "move", ..] => true,
        ["remove", _, _, n] => n != "0",
        _ => false,
    }
}

/// The decisions that open another faction's Operation on card 17: Directorio's Rally
/// and Limited Rally, Government's Train, Garrison, Sweep and Assault (Limited or not) and
/// Syndicate's Construct, with Profit or Limited, and its Rally, Limited or not.
const OPENINGS: [&str; 14] = [
    "directorio:attack",
    "directorio:march",
    "directorio:rally",
    "directorio:limited-operation",
    "directorio:terror",
    "government:train",
    "government:garrison",
    "government:sweep",
    "government:assault",
    "syndicate:construct",
    "syndicate:construct-profit",
    "syndicate:limited-operation",
    "syndicate:limited-rally",
    "syndicate:rally",
];

/// #84 and #150: the observation reports the first effect exactly when a decision on
/// the way made one, 26July's Pass included. From seed 5's opening, supported
/// decisions are followed until a path's first effect; the position each first
/// effect reaches and the positions one decision after it are checked too. It is a
/// sample, not every path:
/// - transfer amounts are followed up to 2 (`ask`, `give` and `authorize`);
/// - a path makes at most one transfer in 26July's action and one in each other
///   faction's Operation, since a transfer is no effect (#530, #531) and transfers
///   would chain without end;
/// - each other faction's Operation is followed from the first two positions at which
///   a given opening decision opens it with a given balance of its executor;
/// - Back to an action choice not yet found (after a transfer) is checked but not
///   followed.
///
/// Once another faction executes its own Operation (Directorio's Rally, Government's
/// Assault, Syndicate's Construct on card 17), `effected` is that Operation's first
/// effect, which decides its Back: the flag starts false when the Operation opens and
/// [`operation_effect`] sets it. Between Operations no Operation is open, and those
/// positions are not compared.
#[test]
fn every_position_up_to_the_first_effect_reports_whether_there_was_one() {
    use std::collections::{HashMap, VecDeque};
    /// States expanded at a time; merging each batch sequentially preserves exact BFS order.
    const BATCH: usize = 1024;
    /// 26July's first effect, and the other executing faction's with its own.
    /// The other faction's Operation is (executor, effected, transferred in it).
    type Flags = (bool, Option<(Faction, bool, bool)>);
    struct Step {
        opening_entry: Option<(String, u8)>,
        back_to_choice: bool,
        flags: Flags,
        digest: [u8; 32],
        since: usize,
        m26_transferred: bool,
        after: Box<Game>,
    }
    struct Expanded {
        compared: Option<(Faction, bool)>,
        wrong: Option<String>,
        after_effect: bool,
        steps: Vec<Step>,
    }
    let mut wrong = vec![];
    let mut seen: HashMap<[u8; 32], Flags> = HashMap::new();
    let mut after_effect = 0;
    // Positions compared inside each other faction's Operation, and those in which
    // its first effect has happened.
    let mut compared_other: HashMap<Faction, (usize, usize)> = HashMap::new();
    let mut entries: HashMap<(String, u8), usize> = HashMap::new();
    let opening = Game::opening_with_seed(5);
    seen.insert(crate::explore::state_digest(&opening), (false, None));
    // Each queued position also says whether its path transferred during 26July's
    // action, which only limits the search.
    let mut queue: VecDeque<(Game, Flags, usize, bool)> =
        VecDeque::from([(opening, (false, None), 0, false)]);
    while !queue.is_empty() {
        let batch: Vec<_> = queue.drain(..queue.len().min(BATCH)).collect();
        let expanded = crate::explore::parallel(
            &batch,
            |_, (game, (m26, other), since, m26_transferred)| {
                let (m26, other, since, m26_transferred) = (*m26, *other, *since, *m26_transferred);
                let view = game.observe();
                let mut compared = None;
                let expected = match (view.executing, other) {
                    (Some(f), Some((executor, effected, ..)))
                        if f != Faction::M26 && f == executor =>
                    {
                        compared = Some((f, effected));
                        Some(effected)
                    }
                    (None, Some(_)) => None,
                    _ => Some(m26),
                };
                let wrong = expected.filter(|&e| view.effected != e).map(|expected| {
                    format!(
                        "revision {} executing {:?} action {:?} resources {:?}: observed {}, decisions say {expected}",
                        view.revision, view.executing, view.action, view.resources, view.effected
                    )
                });
                // The turned card repeats the roles that card 17 played: it is not followed.
                if since > 1 || view.current_card != 17 {
                    return Expanded {
                        compared,
                        wrong,
                        after_effect: m26,
                        steps: vec![],
                    };
                }
                // Transfers are followed at amounts up to 2: none, a short one and Assault's
                // cost (or both of 26July's Terror targets); larger amounts commit the same
                // way, which is to say nothing (#530, #531).
                let inside = view.executing.is_some_and(|f| f != Faction::M26);
                // A transfer commits no Operation (#530, #531), so its paths would chain
                // transfers without end: one is followed in each other faction's Operation,
                // and one in 26July's action.
                let transferred_here = if inside {
                    matches!(other, Some((.., true)))
                } else {
                    m26_transferred
                };
                let mut steps = vec![];
                for choice in view.choices.iter().filter(|c| {
                    c.supported
                        && !(transferred_here
                            && (c.action() == "transfer" || crate::explore::transfers(c)))
                        && !(["ask:", "give:", "authorize:"]
                            .iter()
                            .any(|kind| c.action().starts_with(kind))
                            && c.action()
                                .rsplit(':')
                                .next()
                                .and_then(|n| n.parse::<u8>().ok())
                                .is_some_and(|n| n > 2))
                }) {
                    // The staged quantities are reversible. Follow one group, plus
                    // the existing side choices, at this first-effect seam.
                    if view.march.is_some()
                        && choice.action().starts_with("march:")
                        && choice.action() != "march:resolve-plan"
                        && crate::explore::representative_march_step(&view)
                            .is_none_or(|picked| picked.id != choice.id)
                    {
                        continue;
                    }
                    // Train's cube stepper is reversible until confirm; follow one City, one
                    // no-Base Province, one reversible step, one removal and confirm/cancel/finish
                    // at this first-effect seam so the BFS stays bounded.
                    if let Some(train) = &view.train {
                        let action = choice.action();
                        if action.starts_with("train:select:")
                            && (!train.paid.is_empty()
                                || !matches!(
                                    action,
                                    "train:select:havana" | "train:select:las-villas"
                                ))
                        {
                            continue;
                        }
                        if !train.paid.is_empty()
                            && matches!(
                                action,
                                "transfer"
                                    | "remove"
                                    | "train:followup:base"
                                    | "train:followup:civic-action"
                            )
                        {
                            continue;
                        }
                        if view.removal.is_some()
                            && action.starts_with("remove:")
                            && action != "remove:havana:troops:1"
                        {
                            continue;
                        }
                        if matches!(
                            action,
                            "train:place:troops:remove"
                                | "train:place:police:add"
                                | "train:place:police:remove"
                        ) {
                            continue;
                        }
                        if action == "train:place:troops:add"
                            && train.placing.as_ref().is_some_and(|p| p.troops > 0)
                        {
                            continue;
                        }
                    }
                    // Garrison's movement planning is reversible until `garrison:commit-moves`;
                    // follow one origin, one destination, one cube add, plan/cancel/undo, one
                    // removal, and commit/finish so the first-effect BFS stays bounded.
                    if let Some(garrison) = &view.garrison {
                        let action = choice.action();
                        if garrison.paid.is_some() && matches!(action, "transfer" | "remove") {
                            continue;
                        }
                        if action.starts_with("garrison:origin:")
                            && (!garrison.moves.is_empty() || action != "garrison:origin:havana")
                        {
                            continue;
                        }
                        if action.starts_with("garrison:destination:")
                            && action != "garrison:destination:ec-las-villas-camaguey"
                        {
                            continue;
                        }
                        if matches!(
                            action,
                            "garrison:quantity:troops:remove"
                                | "garrison:quantity:police:add"
                                | "garrison:quantity:police:remove"
                        ) {
                            continue;
                        }
                        if action == "garrison:quantity:troops:add"
                            && garrison.planning.as_ref().is_some_and(|p| p.troops > 0)
                        {
                            continue;
                        }
                        if view.removal.is_some()
                            && action.starts_with("remove:")
                            && action != "remove:havana:troops:1"
                        {
                            continue;
                        }
                    }
                    // Sweep's destination and Troop planning is reversible until `sweep:commit`;
                    // follow one destination, one adjacent origin, one Troop add, plan/cancel/undo,
                    // one removal, and commit/finish so the first-effect BFS stays bounded.
                    if let Some(sweep) = &view.sweep {
                        let action = choice.action();
                        if sweep.paid.is_some() && matches!(action, "transfer" | "remove") {
                            continue;
                        }
                        if action.starts_with("sweep:dest:add:")
                            && (!sweep.destinations.is_empty()
                                || action != "sweep:dest:add:camaguey-province")
                        {
                            continue;
                        }
                        if action.starts_with("sweep:move:") && !sweep.moves.is_empty() {
                            continue;
                        }
                        if action.starts_with("sweep:origin:")
                            && action != "sweep:origin:las-villas"
                        {
                            continue;
                        }
                        if action == "sweep:quantity:troops:remove" {
                            continue;
                        }
                        if action == "sweep:quantity:troops:add"
                            && sweep.planning.as_ref().is_some_and(|p| p.troops > 0)
                        {
                            continue;
                        }
                        if view.removal.is_some()
                            && action.starts_with("remove:")
                            && action != "remove:havana:troops:1"
                        {
                            continue;
                        }
                    }
                    // Transport (#553): follow one origin and one destination/count so the
                    // first-effect BFS checks Transport's commit/reversibility without exploding.
                    if view.transport.is_some() {
                        let action = choice.action();
                        if action.starts_with("transport:origin:")
                            && action != "transport:origin:havana"
                        {
                            continue;
                        }
                        if action.starts_with("transport:move:")
                            && action != "transport:move:sierra-maestra:2"
                        {
                            continue;
                        }
                    }
                    // Air Strike (#554): follow only the first target offered, so the BFS
                    // checks its commit without branching over every target.
                    if view.air_strike.as_ref().is_some_and(|a| a.is_open())
                        && choice.action().starts_with("air-strike:strike:")
                        && view
                            .choices
                            .iter()
                            .find(|c| c.supported && c.action().starts_with("air-strike:strike:"))
                            .is_some_and(|first| first.id != choice.id)
                    {
                        continue;
                    }
                    // Muscle (#558) and Bribe (#559): follow the first destination and cubes, or
                    // the first pieces, offered, so the BFS checks each commit without
                    // branching over every one.
                    if (choice.action().starts_with("muscle:")
                        || choice.action().starts_with("bribe:"))
                        && choice.space().is_some()
                        && view
                            .choices
                            .iter()
                            .find(|c| c.supported && c.space().is_some())
                            .is_some_and(|first| first.id != choice.id)
                    {
                        continue;
                    }
                    // Syndicate's Rally (#556): follow the first placement and the first flip,
                    // and in Profit mode the current side's first selection, so the BFS
                    // checks each first effect without branching over every space.
                    if view
                        .paid_rally
                        .as_ref()
                        .is_some_and(|r| r.faction == Faction::Syndicate)
                        && choice.space().is_some()
                    {
                        let kind = |action: &str| {
                            let parts: Vec<&str> = action.split(':').collect();
                            match parts[..] {
                                ["paid-rally", _, procedure, _] => procedure.to_owned(),
                                [head, ..] => head.to_owned(),
                                [] => String::new(),
                            }
                        };
                        let first = view.choices.iter().find(|c| {
                            c.supported
                                && c.space().is_some()
                                && kind(c.action()) == kind(choice.action())
                        });
                        if first.is_some_and(|first| first.id != choice.id) {
                            continue;
                        }
                    }
                    // Reprisal (#555): follow only the first space or relocation offered,
                    // so the BFS checks its commit without branching over every one.
                    if view.reprisal.as_ref().is_some_and(|r| r.is_open())
                        && choice.action().starts_with("reprisal:")
                        && choice.space().is_some()
                        && view
                            .choices
                            .iter()
                            .find(|c| {
                                c.supported
                                    && c.action().starts_with("reprisal:")
                                    && c.space().is_some()
                            })
                            .is_some_and(|first| first.id != choice.id)
                    {
                        continue;
                    }
                    let mut after = game.clone();
                    after
                        .submit(choice.owner, view.revision, &choice.id)
                        .unwrap_or_else(|e| panic!("{}: {e}", choice.id));
                    let made = m26 || effect(choice);
                    let after_view = after.observe();
                    let executing = after_view.executing;
                    let was = other;
                    // Each other faction's Operation is followed from the first two positions
                    // at which a given decision opens it with a given balance of its executor.
                    let opening_entry = executing
                        .filter(|_| OPENINGS.contains(&choice.action()))
                        .map(|f| (choice.action().to_owned(), after_view.resources[f.index()]));
                    let next_other = match (executing, other) {
                        (Some(f), _) if OPENINGS.contains(&choice.action()) => {
                            Some((f, false, false))
                        }
                        (Some(f), Some((executor, effected, transferred))) if f == executor => {
                            Some((
                                f,
                                effected || operation_effect(choice),
                                transferred || crate::explore::transfers(choice),
                            ))
                        }
                        // The decision that ends the Operation still counts its own effect, so
                        // finishing March agrees with moving first and then finishing (#548).
                        (_, Some((executor, effected, transferred))) => {
                            Some((executor, effected || operation_effect(choice), transferred))
                        }
                        // Back returns to an action choice between Operations, which is not
                        // compared; after a transfer (#530, #531) it is a new one.
                        (_, other) => other,
                    };
                    let flags = (made, next_other);
                    let digest = crate::explore::state_digest(&after);
                    // A path is followed one decision past the first effect of its phase:
                    // 26July's action, then each other faction's Operation from its opening.
                    let opened =
                        next_other.is_some_and(|(f, ..)| !was.is_some_and(|(w, ..)| w == f));
                    let phase_effected = next_other.map_or(made, |(_, effected, ..)| effected);
                    let next_since = if choice.action() == "back-to-choice" {
                        // Back after a transfer reaches a new action choice: it is checked
                        // but not followed, since it would open every branch again.
                        2
                    } else if opened {
                        0
                    } else {
                        since + usize::from(phase_effected)
                    };
                    let next_m26_transferred =
                        m26_transferred || (!inside && crate::explore::transfers(choice));
                    steps.push(Step {
                        opening_entry,
                        back_to_choice: choice.action() == "back-to-choice",
                        flags,
                        digest,
                        since: next_since,
                        m26_transferred: next_m26_transferred,
                        after: Box::new(after),
                    });
                }
                Expanded {
                    compared,
                    wrong,
                    after_effect: m26,
                    steps,
                }
            },
        );
        for parent in expanded {
            if let Some((f, effected)) = parent.compared {
                let counts = compared_other.entry(f).or_default();
                counts.0 += 1;
                counts.1 += usize::from(effected);
            }
            if let Some(mismatch) = parent.wrong {
                wrong.push(mismatch);
            }
            after_effect += usize::from(parent.after_effect);
            for step in parent.steps {
                if let Some(entry) = step.opening_entry {
                    let opened = entries.entry(entry).or_insert(0usize);
                    *opened += 1;
                    if *opened > 2 {
                        continue;
                    }
                }
                // Back returns to the position its Operation opened from, whose flags
                // are already known.
                if step.back_to_choice && seen.contains_key(&step.digest) {
                    continue;
                }
                if let Some(known) = seen.get(&step.digest) {
                    // Whether a path transferred only limits the search, so it is not
                    // compared.
                    let decided = |(m26, other): Flags| (m26, other.map(|(f, e, _)| (f, e)));
                    assert_eq!(
                        decided(*known),
                        decided(step.flags),
                        "two paths disagree at {}",
                        crate::explore::key(&step.after)
                    );
                    continue;
                }
                seen.insert(step.digest, step.flags);
                assert!(seen.len() < 50_000, "the explored task grew unexpectedly");
                queue.push_back((*step.after, step.flags, step.since, step.m26_transferred));
            }
        }
    }
    assert!(seen.len() > 100, "reached only {} positions", seen.len());
    assert!(after_effect > 50, "only {after_effect} after an effect");
    for faction in [Faction::Directorio, Faction::Government, Faction::Syndicate] {
        let (inside, effected) = compared_other.get(&faction).copied().unwrap_or_default();
        assert!(
            inside > 20 && effected > 5,
            "{faction:?}'s Operation: {inside} positions, {effected} after its first effect"
        );
    }
    assert!(
        wrong.is_empty(),
        "{} of {} positions:\n{}",
        wrong.len(),
        seen.len(),
        wrong.join("\n")
    );
}

#[test]
fn card_17_end_terror_preview_owner_and_choices_preserve_kidnap_distinction() {
    // Without Kidnap: Operation Only, Directorio is 2nd Eligible with Pass wording preserved
    // and no supported Event choices.
    let mut without = funded();
    choose(&mut without, "terror:oriente");
    let preview_without = preview(&without, "end-terror");
    assert_eq!(preview_without.records, Some(SequenceBox::OperationOnly));
    let next_without = preview_without.next.as_ref().unwrap();
    assert_eq!(
        (next_without.faction, next_without.role.as_str()),
        (Faction::Directorio, "2nd Eligible")
    );
    assert_eq!(next_without.options, ["Pass", "Limited Operation"]);
    choose(&mut without, "end-terror");
    let committed_without = without.observe();
    assert_eq!(committed_without.owner, Faction::Directorio);
    assert_eq!(
        committed_without.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(committed_without.next.as_ref(), Some(next_without));
    assert_eq!(
        committed_without
            .choices
            .iter()
            .map(|c| (c.id.split_once(':').unwrap().1, c.supported))
            .collect::<Vec<_>>(),
        [
            ("directorio:pass", true),
            ("directorio:limited-operation", true),
            ("directorio:march", true),
            ("directorio:attack", true),
            ("directorio:terror", true),
        ]
    );

    // With Kidnap: Operation + Special Activity opens card 17's Event to Directorio.
    let mut with_kidnap = crate::terror_chosen(Game::opening_with_seed(5));
    for action in ["kidnap", "kidnap:roll", "terror:santiago"] {
        choose(&mut with_kidnap, action);
    }
    let preview_with = preview(&with_kidnap, "end-terror");
    assert_eq!(
        preview_with.records,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    let next_with = preview_with.next.as_ref().unwrap();
    assert_eq!(
        (next_with.faction, next_with.role.as_str()),
        (Faction::Directorio, "2nd Eligible")
    );
    assert_eq!(next_with.options, ["Pass", "Limited Operation", "Event"]);
    choose(&mut with_kidnap, "end-terror");
    let committed_with = with_kidnap.observe();
    assert_eq!(committed_with.owner, Faction::Directorio);
    assert_eq!(
        committed_with.eligibility.m26_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert_eq!(committed_with.next.as_ref(), Some(next_with));
    for action in ["event:unshaded", "event:shaded"] {
        assert!(committed_with.choices.iter().any(|choice| {
            choice.action() == action && choice.supported && choice.owner == Faction::Directorio
        }));
    }
}
