//! A Syndicate return that takes a piece holding Cash (#348, R 4.5.2): the piece
//! popover lists Profit mode's holder rows, one per Guerrilla or cube left in the
//! space and each naming who would own the Cash, then the row that removes the Cash to
//! Available. Choosing a row shows its preview; Remove acts only on a chosen row.
use super::*;
use crate::CashDestination;

/// The rows of the return `plain`, when it takes a holder: first the return itself,
/// refused until a destination is chosen, with the authority's reason and warning,
/// then each destination. Empty when the return moves no Cash.
pub(super) fn rows(
    view: &Observation,
    plain: &Choice,
    selected: Option<&str>,
    button: &str,
) -> Vec<Row> {
    let prefix = format!("{}:cash:", plain.action());
    let destinations: Vec<&Choice> = view
        .choices
        .iter()
        .filter(|c| c.action().starts_with(&prefix))
        .collect();
    if destinations.is_empty() {
        return vec![];
    }
    let mut rows = vec![Row {
        choice: Some(plain.id.clone()),
        owner: plain.owner,
        mark: Mark::NotYet,
        chosen: false,
        head: "Holds Cash".into(),
        kind: "choose who receives it".into(),
        lines: vec![(Tone::Plain, plain.explanation.clone())],
        remedies: vec![],
        no_remedy: None,
        button: None,
    }];
    for choice in destinations {
        let chosen = choice.supported && selected == Some(choice.action());
        let kind = match choice.cash_destination() {
            Some(CashDestination::Holder(holder)) => format!("{} owns it", holder.faction.name()),
            _ => "nobody owns it".into(),
        };
        rows.push(Row {
            choice: Some(choice.id.clone()),
            owner: choice.owner,
            mark: if choice.supported {
                Mark::Selectable
            } else {
                Mark::Unavailable
            },
            chosen,
            head: choice.label.clone(),
            kind,
            lines: if chosen {
                removal_lines(view, choice)
            } else if choice.supported {
                vec![]
            } else {
                vec![(Tone::Plain, reason(&choice.explanation))]
            },
            remedies: vec![],
            no_remedy: None,
            button: chosen.then(|| button.to_owned()),
        });
    }
    rows
}

/// The played route of review W1: Las Villas paid, Profit's Cash under Syndicate's
/// only Guerrilla in Havana, then "Manage own pieces".
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;

    const HOLDER: &str = "remove:havana:underground:1";

    fn played() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct-profit",
                "construct:las-villas:place",
                "profit",
                "profit:place:havana:syndicate:underground",
                "profit:commit",
                "remove",
            ])
        {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        game
    }

    fn card(game: &Game, selected: Option<&str>) -> Card {
        let view = game.observe();
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        assert_eq!(target.removable, 1);
        piece_content(&view, target, 1, selected).unwrap()
    }

    #[test]
    fn the_holder_s_popover_lists_profit_s_holder_rows_and_available() {
        let game = played();
        let open = card(&game, None);
        assert_eq!(open.kind, CardKind::Piece);
        let rows: Vec<(&str, &str, Mark)> = open
            .rows
            .iter()
            .map(|r| (r.head.as_str(), r.kind.as_str(), r.mark))
            .collect();
        assert_eq!(
            rows,
            [
                ("Holds Cash", "choose who receives it", Mark::NotYet),
                ("Government Troops", "Government owns it", Mark::Selectable),
                ("Government Police", "Government owns it", Mark::Selectable),
                (
                    "Directorio Guerrilla · Underground",
                    "Directorio owns it",
                    Mark::Selectable
                ),
                (
                    "Remove the Cash to Available",
                    "nobody owns it",
                    Mark::Selectable
                ),
            ]
        );
        // Nothing commits until a destination is chosen; the warning is shown first.
        assert!(open.rows.iter().all(|r| r.button.is_none()));
        assert!(open.rows[0].lines[0].1.ends_with(
            "No Syndicate Guerrilla stays in Havana: a transfer gives the Cash to another faction."
        ));

        let troops = format!("{HOLDER}:cash:government:troops");
        let chosen = card(&game, Some(&troops));
        let row = chosen.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row.head, "Government Troops");
        assert_eq!(row.button.as_deref(), Some("Remove 1 Guerrilla"));
        assert_eq!(
            row.choice.as_deref(),
            Some(format!("{}:{troops}", game.revision).as_str())
        );
        let lines: Vec<&str> = row.lines.iter().map(|(_, l)| l.as_str()).collect();
        assert!(
            lines.contains(&"1 Underground Guerrilla returns to Available."),
            "{lines:?}"
        );
        assert!(
            lines.contains(
                &"Havana: 1 Cash goes under Government's Troops. Government owns it (R 4.5.2)."
            ),
            "{lines:?}"
        );
    }
}
