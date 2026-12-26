//! The Twelve's rule fixtures on the rendered table (#301). Each starts from the
//! played Havana tie at card 20 and prepares a position in memory only:
//! `Session::prepare_rule_fixture` never writes it, so no save holds it and the
//! played save stays as it was. The six-group list does not occur in play, since only
//! 26July's Guerrillas turn Active in this build. No Guerrilla on the map does: the
//! fixture is a quicker copy of a case `persistence::` plays at the selection and after
//! 26July's own removals. Positions reached by play are the integration and
//! `tests/native` regressions'.
use super::*;
use crate::Game;
use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
use std::fs;
use std::path::Path;

/// The played save at card 20, then the table on it with `edit` prepared in memory.
pub(super) fn prepared(
    root: &Path,
    edit: impl FnOnce(&mut Game),
) -> (App, shared::Seat<Table>, Vec<u8>) {
    let save = root.join("played.json");
    let mut played = Session::create_seeded(&save, Session::KIDNAP_ROLLS_1).unwrap();
    for action in HAVANA_TIE_ACTIONS {
        let seen = played.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(seen.owner, |c| c.owner);
        played.submit(owner, seen.revision, &id).unwrap();
    }
    drop(played);
    let saved = fs::read(&save).unwrap();
    let cards = PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").expect("Set CUBA_TEST_CARDS"));
    let (mut app, mut seat) = table(&cards, &save, UVec2::new(3840, 2160));
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(edit);
    ask(&mut seat, &mut app, json!({"op":"advance","steps":2}));
    ask(&mut seat, &mut app, json!({"op":"settle"}));
    (app, seat, saved)
}

pub(super) fn act(seat: &mut shared::Seat<Table>, app: &mut App, request: Value) -> Value {
    ask(seat, app, request);
    ask(seat, app, json!({"op":"settle"}))
}
