//! The opening's inspection-only option, shared by the native tests (`tests/native.rs`) and the
//! integration tests, which need an option that the game refuses. Once a change makes it
//! playable, `action_choice::the_inspection_only_option_is_offered_and_refused_at_the_opening`
//! fails: name another action here that 26July is offered at the opening and every choice of
//! which is refused.

/// 26July's action at the card-17 opening that is offered for inspection only: every choice
/// of it is refused at the opening with the prerequisite to choose March.
pub(crate) const INSPECTION_ONLY: &str = "march:infiltrate";
