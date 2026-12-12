//! The opening's inspection-only option, shared by the native regressions (`tests/native.rs`)
//! and the integration tests (`tests/integration/main.rs`).
//!
//! Native regressions that need an option the game refuses pin this one through
//! `activate_inspection_only` in `tests/native.rs`, which first checks that every choice of
//! it is unsupported. The integration test
//! `action_choice::the_inspection_only_option_is_offered_and_refused_at_the_opening` fails in
//! `scripts/check` once a change makes it playable. Then pick another action that 26July is
//! offered at the opening and every choice of which is refused, and change the constant
//! here. `scripts/native --changed-since` selects every regression that names it. Those
//! regressions also check the refusal's own wording (`inline_emblems`' notice text, for
//! one), so run them and update what they report.
//!
//! In #521, #522 made the opening Rally playable, and the natives that used Rally as their
//! refused option failed only in later native runs. Directorio's 2nd Eligible refusal in
//! `native_directorio_previews_the_inherited_kidnap_handoff` (`directorio:terror`) is
//! another position and is not covered here.

/// 26July's action at the card-17 opening that is offered for inspection only: every choice
/// of it is refused at the opening with the prerequisite to choose March.
pub(crate) const INSPECTION_ONLY: &str = "march:infiltrate";
