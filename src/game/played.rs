//! Which Operations, Special Activities and Events this build plays. Ordinary coverage
//! comes from the menus offered in each role.
//! The free Rally uses its own declaration of the factions that can make it.
use super::*;
use std::sync::LazyLock;

/// Where this build lets a faction take an Operation or a Special Activity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Played {
    /// The roles in which any card offers it (R 2.3.4–5): "as 1st Eligible",
    /// "as 2nd Eligible after the Event" and "as a Limited Operation after an Operation".
    pub roles: Vec<&'static str>,
    /// Card whose unshaded Event conditionally grants this faction a free Rally in each
    /// space where it has a Base (R 5.1, 5.5).
    pub free_rally: Option<u8>,
}

fn opening_at_card(card: u8) -> Game {
    let mut game = Game::opening();
    game.current_card = card;
    game
}

/// What each faction is offered in each role on a card of the deck, at the opening. The card is
/// not *Alberto Bayo*, whose prepared position also opens 26July's fixed Terror.
static ROLE_MENUS: LazyLock<Vec<(Faction, &'static str, Vec<Choice>)>> = LazyLock::new(|| {
    let game = opening_at_card(23);
    let roles = [
        ("as 1st Eligible", Offered::First),
        ("as 2nd Eligible after the Event", Offered::AfterEvent),
        (
            "as a Limited Operation after an Operation",
            Offered::AfterOperation,
        ),
    ];
    let menu = |faction| {
        let game = &game;
        roles.map(move |(role, offered)| (faction, role, game.role_menu(faction, offered)))
    };
    Faction::ALL.into_iter().flat_map(menu).collect()
});

fn option_matches_action(option: &Choice, action: &str) -> bool {
    option.action().rsplit(':').next() == Some(action)
        || (action == "construct" && option.action() == construct::LIMITED)
        || (action == "rally"
            && matches!(
                option.action(),
                paid_rally::LIMITED | paid_rally::SYNDICATE_LIMITED
            ))
}

/// Whether `menu` has `action` in a row that this build plays, though the rules may refuse it
/// where the pieces stand now, as they refuse Assassinate where Police are too many.
fn offers(menu: &[Choice], action: &str) -> bool {
    menu.iter().any(|option| {
        option_matches_action(option, action) && option.refusal != Some(Refusal::NotBuilt)
    })
}

impl Played {
    /// Where this build plays `name`, an Operation or Special Activity of `faction`, plus card
    /// 17's conditional free Rally grant when applicable.
    pub fn of(faction: Faction, name: &str) -> Self {
        let action = name.to_lowercase().replace(' ', "-");
        let roles = ROLE_MENUS
            .iter()
            .filter(|(of, _, menu)| *of == faction && offers(menu, &action))
            .map(|(_, role, _)| *role)
            .collect();
        let free_rally =
            (action == "rally" && rally::BENEFICIARIES.contains(&faction)).then_some(17);
        Self { roles, free_rally }
    }
}

/// The factions that may execute `text` of the Event of `card` in this build: whichever its
/// roles leave it to (R 2.3.4), where the text is built.
pub(super) fn event_by(card: u8, text: Option<EventText>) -> Vec<Faction> {
    let built = match card {
        17 | 21 => text.is_some(),
        19 => text.is_none(),
        20 => text == Some(EventText::Shaded),
        _ => false,
    };
    if built { Faction::ALL.to_vec() } else { vec![] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An action is played in the roles in which the rules let its faction take it (R 2.3.4–5)
    /// on any card, a Special Activity in none that is Limited.
    #[test]
    fn an_action_is_played_by_role() {
        const FULL: [&str; 2] = ["as 1st Eligible", "as 2nd Eligible after the Event"];
        const EVERY: [&str; 3] = [
            "as 1st Eligible",
            "as 2nd Eligible after the Event",
            "as a Limited Operation after an Operation",
        ];
        for (faction, name, roles, free_rally) in [
            (Faction::Directorio, "Rally", &EVERY[..], Some(17)),
            (Faction::M26, "Rally", &EVERY[..], Some(17)),
            (Faction::Syndicate, "Construct", &EVERY[..], None),
            (Faction::Syndicate, "Profit", &FULL[..], None),
            (Faction::M26, "Infiltrate", &FULL[..], None),
            (Faction::Government, "Transport", &FULL[..], None),
            (Faction::Government, "Assault", &EVERY[..], None),
            (Faction::M26, "March", &EVERY[..], None),
            (Faction::M26, "Attack", &EVERY[..], None),
            (Faction::Directorio, "Ambush", &FULL[..], None),
            (Faction::M26, "Terror", &EVERY[..], None),
            // Not built yet: stage 2 of #785 brings it to 26July.
            (Faction::M26, "Kidnap", &[][..], None),
        ] {
            assert_eq!(
                Played::of(faction, name),
                Played {
                    roles: roles.to_vec(),
                    free_rally,
                },
                "{faction:?} {name}"
            );
        }
    }

    #[test]
    fn a_built_text_is_for_any_faction_and_an_unbuilt_one_for_none() {
        use EventText::{Shaded, Unshaded};
        for (card, text) in [
            (17, Some(Unshaded)),
            (17, Some(Shaded)),
            (19, None),
            (20, Some(Shaded)),
            (21, Some(Unshaded)),
            (21, Some(Shaded)),
        ] {
            assert_eq!(event_by(card, text), Faction::ALL, "{card} {text:?}");
        }
        for (card, text) in [
            (18, Some(Shaded)),
            (20, Some(Unshaded)),
            (22, Some(Unshaded)),
        ] {
            assert!(event_by(card, text).is_empty(), "{card} {text:?}");
        }
    }
}
