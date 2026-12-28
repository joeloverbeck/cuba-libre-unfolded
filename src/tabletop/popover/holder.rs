//! A Syndicate group holding Cash in removal mode (#348, R 4.5.2). The piece popover
//! lists, for the stepper's quantity, the return of pieces holding no Cash, when there
//! are enough (with its reason when it is refused), then each holder's return: its reason, Profit mode's holder rows (one per
//! Guerrilla or cube left in the space, each naming who would own the Cash) and the row
//! that removes the Cash to Available. Nothing is chosen when it opens; choosing a row
//! shows its preview, and Remove acts only on the chosen row.
use super::*;
use crate::CashDestination;

/// The rows of the returns of the quantity whose plain return is `plain`, when the
/// group holds Cash; empty when it holds none.
pub(super) fn rows(
    view: &Observation,
    plain: &Choice,
    selected: Option<&str>,
    button: &str,
    enough_free: bool,
) -> Vec<Row> {
    let lead_prefix = format!("{}:holder:", plain.action());
    let returns: Vec<&Choice> = view
        .choices
        .iter()
        .filter(|c| c.action().starts_with(&lead_prefix))
        .collect();
    if returns.is_empty() {
        return vec![];
    }
    let chosen = |choice: &Choice| choice.supported && selected == Some(choice.action());
    let row = |choice: &Choice, kind: String| {
        let is_chosen = chosen(choice);
        Row {
            chosen: is_chosen,
            head: choice.label.clone(),
            kind,
            lines: if is_chosen {
                removal_lines(view, choice)
            } else if choice.supported {
                vec![]
            } else {
                vec![note(reason(choice))]
            },
            button: is_chosen.then(|| button.to_owned()),
            ..Row::of(choice)
        }
    };
    let mut rows = vec![];
    // Listed whenever enough pieces hold none, with its reason when it is refused.
    if plain.supported || enough_free {
        rows.push(row(plain, "no Cash".into()));
    }
    for lead in returns.iter().filter(|c| c.cash_destination().is_none()) {
        rows.push(Row {
            // Waiting for its Cash's destination, listed below: choosing one is the
            // next step, so the row is "not yet" whether or not the authority names a
            // remedy (a departure from the choice's mark). A remedy it names is kept,
            // as `Row::of` gives it (#567).
            mark: Mark::NotYet,
            head: lead.label.clone(),
            kind: "choose who receives its Cash".into(),
            lines: vec![note(lead.explanation.clone())],
            ..Row::of(lead)
        });
        let prefix = format!("{}:cash:", lead.action());
        for destination in returns.iter().filter(|c| c.action().starts_with(&prefix)) {
            let kind = match destination.cash_destination() {
                Some(CashDestination::Holder(holder)) => {
                    format!("{} owns it", holder.faction.name())
                }
                _ => "nobody owns it".into(),
            };
            rows.push(row(destination, kind));
        }
    }
    rows
}

/// Played routes: the Havana tie with The Twelve's `mix`, Las Villas paid, Profit's
/// Cash under a Syndicate Guerrilla in Havana, then "Manage own pieces".
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;
    use crate::game::the_twelve::fixture::holder_route as played;

    const HOLDER: &str = "remove:havana:underground:1:holder:1";

    fn card(game: &Game, selected: Option<&str>) -> Card {
        let view = game.observe();
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        piece_content(&view, target, 1, selected).unwrap()
    }

    fn heads(card: &Card) -> Vec<(&str, &str, Mark)> {
        card.rows
            .iter()
            .map(|r| (r.head.as_str(), r.kind.as_str(), r.mark))
            .collect()
    }

    /// Review W1's route: Syndicate's only Guerrilla in Havana holds the Cash.
    #[test]
    fn the_holder_s_popover_lists_profit_s_holder_rows_and_available() {
        let game =
            played("the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1");
        let open = card(&game, None);
        assert_eq!(open.kind, CardKind::HolderReturn);
        assert_eq!(
            heads(&open),
            [
                (
                    "Return the Guerrilla holding Cash to Available",
                    "choose who receives its Cash",
                    Mark::NotYet
                ),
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
        assert!(open.rows[0].lines[0].1.text.ends_with(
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
        // The return and where its Cash goes are ON COMMIT items; the rule is a note.
        let items: Vec<&str> = row
            .lines
            .iter()
            .filter(|(k, _)| *k == LineKind::ON_COMMIT)
            .map(|(_, l)| l.text.as_str())
            .collect();
        assert_eq!(
            items,
            [
                "Havana: 1 Underground Syndicate Guerrilla returns to Available",
                "Havana: 1 Cash goes under Government's Troops, Government owns it",
            ]
        );
        assert!(
            row.lines
                .iter()
                .any(|(k, l)| *k == LineKind::RuleNote && l.text.contains("(R 4.5.2)")),
            "{:?}",
            row.lines
        );
    }

    /// Review 3's S1: both Syndicate Guerrillas stay in Havana, one holding the Cash.
    /// The popover offers the one holding none and the holder with its destinations.
    #[test]
    fn the_popover_offers_the_guerrilla_holding_none_or_the_holder() {
        let game = played("the-twelve:remove:havana:directorio-underground-2");
        let open = card(&game, None);
        assert_eq!(open.kind, CardKind::HolderReturn);
        assert_eq!(
            heads(&open),
            [
                (
                    "Return 1 Guerrilla to Available · holding no Cash",
                    "no Cash",
                    Mark::Selectable
                ),
                (
                    "Return the Guerrilla holding Cash to Available",
                    "choose who receives its Cash",
                    Mark::NotYet
                ),
                ("Government Troops", "Government owns it", Mark::Selectable),
                ("Government Police", "Government owns it", Mark::Selectable),
                (
                    "Syndicate Guerrilla · Underground",
                    "Syndicate owns it",
                    Mark::Selectable
                ),
                (
                    "Remove the Cash to Available",
                    "nobody owns it",
                    Mark::Selectable
                ),
            ]
        );
        assert!(open.rows.iter().all(|r| r.button.is_none()));
        let plain = card(&game, Some("remove:havana:underground:1"));
        assert_eq!(plain.rows[0].button.as_deref(), Some("Remove 1 Guerrilla"));
        let available = card(&game, Some(&format!("{HOLDER}:cash:available")));
        let row = available.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row.head, "Remove the Cash to Available");
    }

    /// Review D3 (view fixture): the return of the Guerrilla holding none, refused for
    /// a reason other than too few pieces holding none (the early-Profit guard, for
    /// one), stays listed with that reason.
    #[test]
    fn a_refused_return_of_pieces_holding_none_keeps_its_row_and_reason() {
        let game = played("the-twelve:remove:havana:directorio-underground-2");
        let mut view = game.observe();
        let plain = view
            .choices
            .iter_mut()
            .find(|c| c.action() == "remove:havana:underground:1")
            .unwrap();
        plain.supported = false;
        plain.explain("local policy", "Refused for this test (local policy).");
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        let open = piece_content(&view, target, 1, None).unwrap();
        let row = &open.rows[0];
        assert_eq!(
            (row.head.as_str(), row.mark),
            (
                "Return 1 Guerrilla to Available · holding no Cash",
                Mark::Unavailable
            )
        );
        assert!(
            row.lines[0].1.text.contains("Refused for this test"),
            "{:?}",
            row.lines
        );
    }

    /// #567: a refused return the authority names a remedy for is "not yet" with that
    /// remedy, as the `Mark` contract says, not "unavailable" without it. No return
    /// this popover offers carries a remedy in this build, so the remedy is added to
    /// the view (a synthetic test of the row's mechanics only, `EVID-5`).
    #[test]
    fn a_refused_return_with_a_remedy_is_not_yet_and_keeps_its_remedy() {
        let game = played("the-twelve:remove:havana:directorio-underground-2");
        let mut view = game.observe();
        let plain = view
            .choices
            .iter_mut()
            .find(|c| c.action() == "remove:havana:underground:1")
            .unwrap();
        plain.supported = false;
        plain.explain("local policy", "Refused for this test (local policy).");
        plain.remedies.push("Request a Resource transfer".into());
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        let open = piece_content(&view, target, 1, None).unwrap();
        let row = &open.rows[0];
        assert_eq!(
            (row.head.as_str(), row.mark, row.remedies.as_slice()),
            (
                "Return 1 Guerrilla to Available · holding no Cash",
                Mark::NotYet,
                ["Request a Resource transfer".to_owned()].as_slice()
            )
        );
        assert!(!row.chosen && row.button.is_none(), "{row:?}");
    }

    /// Shaded Fangio Rally (#435): Directorio's lone Havana Underground Guerrilla holds
    /// Cash and its `:holder:` destination choices are supported, opening the selected
    /// Atlas `HolderReturn` popover with every surviving Havana Guerrilla/cube and
    /// Cash Available, plus the warning that no Directorio Guerrilla stays.
    #[test]
    fn shaded_fangio_rally_cash_holder_removal_opens_holder_return_popover() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in crate::game::the_twelve::HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain([
                "event:shaded",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "syndicate:construct",
                "construct:las-villas:place",
                "end-construct",
                "advance-card",
                "event:shaded",
                "fangio:shaded:open:las-villas",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:commit",
                "directorio:rally",
                "remove",
            ])
        {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        let view = game.observe();
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        assert_eq!(
            (target.count, target.removable, target.mark),
            (1, 1, PieceState::Removable)
        );
        let open = piece_content(&view, target, 1, None).unwrap();
        assert_eq!(open.kind, CardKind::HolderReturn);
        assert_eq!(open.title, "Directorio Guerrilla · Underground");
        assert!(open.cancel);
        assert_eq!(
            heads(&open),
            [
                (
                    "Return the Guerrilla holding Cash to Available",
                    "choose who receives its Cash",
                    Mark::NotYet
                ),
                ("Government Troops", "Government owns it", Mark::Selectable),
                ("Government Police", "Government owns it", Mark::Selectable),
                (
                    "Syndicate Guerrilla · Underground",
                    "Syndicate owns it",
                    Mark::Selectable
                ),
                (
                    "Remove the Cash to Available",
                    "nobody owns it",
                    Mark::Selectable
                ),
            ]
        );
        assert!(open.rows[0].lines[0].1.text.ends_with(
            "No Directorio Guerrilla stays in Havana: a transfer gives the Cash to another faction."
        ));
        let police = "remove:havana:underground:1:holder:1:cash:government:police";
        let chosen = piece_content(&view, target, 1, Some(police)).unwrap();
        let row = chosen.rows.iter().find(|r| r.chosen).unwrap();
        assert_eq!(row.button.as_deref(), Some("Remove 1 Guerrilla"));
        assert!(row.lines.iter().any(|(k, l)| {
            *k == LineKind::ON_COMMIT
                && l.text == "Havana: 1 Cash goes under Government's Police, Government owns it"
        }));
    }

    /// View fixture: if all `:holder:` destinations for a Cash holder are refused in
    /// the authority's view, hovering it renders the `"Cash holder · …"` protected tag
    /// with the authority's refusal rather than `"Protected · … · the last one"`.
    #[test]
    fn unsupported_cash_holder_removal_tag_reports_authority_refusal() {
        let game =
            played("the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1");
        let mut view = game.observe();
        for choice in &mut view.choices {
            if choice.action().contains(":holder:1:cash:") {
                choice.supported = false;
                choice.explain("R 4.5.2", "Refused for this view fixture (R 4.5.2).");
            }
        }
        let removal = crate::targets::removal_targets(&view).unwrap();
        let target = removal
            .pieces
            .iter()
            .find(|p| p.space == "havana" && p.group == "underground")
            .unwrap();
        assert_eq!(
            (target.count, target.removable, target.mark),
            (1, 0, PieceState::Protected)
        );
        let tag = piece_content(&view, target, 1, None).unwrap();
        assert_eq!(tag.kind, CardKind::Protected);
        assert_eq!(tag.title, "Cash holder · Syndicate Guerrilla");
        assert_eq!(tag.subtitle, "Havana · Underground · holds Cash");
        assert_eq!(
            tag.rows[0].lines,
            [note("Refused for this view fixture (R 4.5.2).")]
        );
    }
}
