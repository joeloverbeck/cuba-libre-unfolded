//! A removed holder's Cash (R 4.5.2): "If a piece holding Cash is removed, the owner
//! must immediately transfer the Cash marker to another Guerrilla or cube or remove
//! it." Any executing faction returning its own piece holding Cash (R 1.4.1) — such as
//! Syndicate returning a Guerrilla during Construct on card 20 or Government returning
//! a Troop or Police cube during Fangio on card 21 — chooses its Cash's destination in
//! the same decision.
//!
//! The executing faction chooses which of a group's pieces return.
//! `remove:<space>:<group>:<n>` returns `n` pieces holding no Cash.
//! `remove:<space>:<group>:<n>:holder:<k>` returns the group's `k`th holder with
//! `n − 1` pieces holding none; it is refused until its Cash has a destination,
//! `…:holder:<k>:cash:<destination>`: under another Guerrilla or cube in the space, of
//! any faction, as Profit mode's holder rows list them, or Available. One decision
//! returns the piece and moves its Cash (including stacked Cash), so each holder's Cash
//! has its own decision.
use super::profit::cash_holders;
use super::*;
use crate::game::pile_facts::ordinal;

const HOLDER: &str = ":holder:";
const CASH: &str = ":cash:";
const AVAILABLE: &str = "available";
/// The rule a holder's return follows for its Cash, a rule note beside its items.
pub(in crate::game) const CASH_MOVES: &str = "A removed piece's Cash goes at once to another Guerrilla or cube in its space, or back to Available (R 4.5.2).";
/// The refusal of a return that would take a holder without its Cash's destination.
pub(in crate::game) const CHOOSE_DESTINATION: &str =
    "Choose who receives its Cash, or remove it to Available (R 4.5.2).";
/// The inspection-only voluntary transfer (R 1.5.1, 4.5.2).
pub(crate) const VOLUNTARY: &str = crate::game::actions::CASH_TRANSFER;
const VOLUNTARY_POLICY: &str = "This build offers voluntary Cash transfers for inspection only: Cash moves only when the executing faction returns the piece holding it (local policy, “Voluntary Cash transfers”).";

/// Where a removed holder's Cash goes (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CashDestination {
    /// Back to Available: nobody owns it.
    Available,
    /// Under another Guerrilla or cube in the space, whose faction then owns it.
    Holder(CashPlacement),
}

impl CashDestination {
    /// The part of a return's id after `:cash:`: `available`, or the receiving piece as
    /// `profit:place` names it.
    pub(in crate::game) fn slug(&self) -> String {
        match self {
            Self::Available => AVAILABLE.into(),
            Self::Holder(p) => p.slug(),
        }
    }

    pub(in crate::game) fn parse(space: &str, slug: &str) -> Option<Self> {
        if slug == AVAILABLE {
            return Some(Self::Available);
        }
        CashPlacement::from_slug(space, slug).map(Self::Holder)
    }
}

/// A return's id without its holder and destination: `remove:<space>:<group>:<n>`.
pub(crate) fn plain(action: &str) -> &str {
    action.split(HOLDER).next().unwrap_or(action)
}

/// The destination a holder's return `action` names, if it names one.
pub(crate) fn destination(action: &str) -> Option<CashDestination> {
    let (space, ..) = piece_selection(plain(action).strip_prefix("remove:")?)?;
    let (_, slug) = action.split_once(HOLDER)?.1.split_once(CASH)?;
    CashDestination::parse(space, slug)
}

/// A holder's return, checked against the position it is decided in.
struct Return {
    space: usize,
    /// The returned holder's index in the space's `cash`.
    holder: usize,
    /// The returned holder's 1-based ordinal among holders of its group.
    ordinal: u8,
    kind: Kind,
    state: State,
    /// The Cash it holds.
    cash: u8,
    /// The space once the pieces and the holder's Cash have left it.
    after: Space,
    destination: Option<CashDestination>,
}

/// The indices in `space.cash` of `group`'s holders, in their order.
fn holders(space: &Space, group: &Group) -> Vec<usize> {
    space
        .cash
        .iter()
        .enumerate()
        .filter(|(_, held)| held.of(group))
        .map(|(i, _)| i)
        .collect()
}

/// The pieces of `group` holding no Cash.
fn free(space: &Space, group: &Group) -> u8 {
    group.count - holders(space, group).len() as u8
}

/// `space` once `n` pieces of `group` and the holder at `holder` have left it.
pub(in crate::game) fn without(space: &Space, group: &Group, n: u8, holder: usize) -> Space {
    let mut after = space.clone();
    after.cash.remove(holder);
    for piece in &mut after.pieces {
        if piece.piece() == group.piece() {
            piece.count -= n;
        }
    }
    after.pieces.retain(|p| p.count > 0);
    after
}

/// Where the Cash of the holder a return takes may go: each Guerrilla or cube left in
/// the space, as Profit mode's holder rows list them, then Available.
pub(in crate::game) fn destinations(after: &Space) -> Vec<CashDestination> {
    cash_holders(after)
        .into_iter()
        .map(CashDestination::Holder)
        .chain([CashDestination::Available])
        .collect()
}

/// The holder's return that `action` names in `spaces` for `executor`: the group, the
/// holder, and the destination if one is named and present. `None` for a return of
/// pieces holding no Cash, or one that is not a legal holder's return.
fn holder_return(spaces: &[Space], executor: Faction, action: &str) -> Option<Return> {
    let rest = action.strip_prefix("remove:")?;
    let (id, group, n) = piece_selection(plain(rest))?;
    let (kind, state) = removal_piece(group)?;
    let (_, tail) = rest.split_once(HOLDER)?;
    let (k, slug) = match tail.split_once(CASH) {
        Some((k, slug)) => (k, Some(slug)),
        None => (tail, None),
    };
    let k: usize = k.parse().ok().filter(|k| *k > 0)?;
    let ordinal = u8::try_from(k).ok()?;
    let index = spaces.iter().position(|s| s.id == id)?;
    let space = &spaces[index];
    let group = space
        .pieces
        .iter()
        .find(|p| p.piece() == (executor, kind, state))?;
    let holder = *holders(space, group).get(k - 1)?;
    if n == 0 || n - 1 > free(space, group) {
        return None;
    }
    let after = without(space, group, n, holder);
    let destination = match slug {
        Some(slug) => {
            Some(CashDestination::parse(id, slug).filter(|d| destinations(&after).contains(d))?)
        }
        None => None,
    };
    Some(Return {
        space: index,
        holder,
        ordinal,
        kind,
        state,
        cash: space.cash[holder].cash,
        after,
        destination,
    })
}

/// Surviving Cash recipients after the checked holder return, before any effects.
pub(in crate::game) fn destinations_after_return(
    spaces: &[Space],
    executor: Faction,
    selection: &str,
) -> Vec<CashDestination> {
    holder_return(spaces, executor, &format!("remove:{selection}"))
        .map_or_else(Vec::new, |taken| destinations(&taken.after))
}

/// Where a returned holder's Cash went, for a report to state (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnedCash {
    /// The space's name.
    pub space: String,
    pub cash: u8,
    /// The returned holder's faction, which owned the Cash.
    pub owner: Faction,
    /// The returned holder's piece kind (Guerrilla, Troops, or Police).
    pub kind: Kind,
    pub destination: CashDestination,
}

/// What a holder's return committed as `action` by `executor` from `before` did with
/// its Cash, or `None` for any other decision.
pub(crate) fn returned_cash(
    before: &[Space],
    executor: Faction,
    action: &str,
) -> Option<ReturnedCash> {
    let taken = holder_return(before, executor, action)?;
    let space = &before[taken.space];
    Some(ReturnedCash {
        space: space.name.clone(),
        cash: taken.cash,
        owner: space.cash[taken.holder].faction,
        kind: taken.kind,
        destination: taken.destination?,
    })
}

impl Game {
    /// The return choices of `n` pieces of `group` in `space`: the return of pieces
    /// holding no Cash, then, for each holder, its return, refused until its Cash has
    /// a destination, and one choice per destination.
    pub(in crate::game) fn return_choices(
        &self,
        space: &Space,
        group: &Group,
        n: u8,
        label: &str,
        rule: &'static str,
        refusal: impl Fn(&str) -> Option<Said>,
    ) -> Vec<Choice> {
        let plain = format!(
            "remove:{}:{}:{n}",
            space.id,
            removal_group(group.kind, group.state)
        );
        let held = holders(space, group);
        let free = free(space, group);
        let (one, many) = piece_words(group.kind);
        let mut choices = vec![];
        if held.is_empty() {
            let refused = refusal(&plain);
            choices.push(
                self.offer(
                    &plain,
                    label,
                    refused.is_none(),
                    rule,
                    refused.unwrap_or_else(|| {
                        Said::words(format!("{} · {label}.", space.name)).cites()
                    }),
                ),
            );
            return choices;
        }
        let plain_label = format!("{label} · holding no Cash");
        let refused = if n > free {
            Some(
                Said::words(format!(
                    "{} · {plain_label}: only {free} of these {many} {} no Cash.",
                    space.name,
                    if free == 1 { "holds" } else { "hold" }
                ))
                .then(format!(
                    "Return the {one} holding Cash with its Cash's destination instead (R 1.4.1, 4.5.2)."
                ))
                .gist(Gist::Until),
            )
        } else {
            refusal(&plain)
        };
        choices.push(
            self.offer(
                &plain,
                &plain_label,
                refused.is_none(),
                rule,
                refused.unwrap_or_else(|| {
                    Said::words(format!("{} · {plain_label}.", space.name)).cites()
                }),
            ),
        );
        if n - 1 > free {
            return choices;
        }
        for (k, &index) in held.iter().enumerate() {
            let lead = format!("{plain}{HOLDER}{}", k + 1);
            // The first holder is named plainly and a later one by its ordinal, as
            // Profit's rows name them (GLOSSARY.md, "Cash holder").
            let holder = if k == 0 {
                format!("the {one} holding Cash")
            } else {
                format!("the {} {one} holding Cash", ordinal(k as u8 + 1))
            };
            let lead_label = match n {
                1 => format!("Return {holder} to Available"),
                _ => format!(
                    "Return {holder} and {} to Available",
                    pieces_holding_none(group.kind, n - 1)
                ),
            };
            let cash = space.cash[index].cash;
            let after = without(space, group, n, index);
            let destinations = destinations(&after);
            let reason = if destinations.len() == 1 {
                Said::words(format!(
                    "Its {one} holds {}. No other Guerrilla or cube is in {}, so the Cash goes back to Available (R 4.5.2).",
                    cash_words(cash),
                    space.name
                ))
            } else {
                Said::words(format!(
                    "Its {one} holds {}: choose another Guerrilla or cube in {} to receive it, or remove it to Available (R 4.5.2).",
                    cash_words(cash),
                    space.name,
                ))
                .then_any(Gist::NoHolderStays, no_own_holder_left(&after, group.faction))
            };
            choices.push(self.offer(&lead, &lead_label, false, rule, reason));
            for destination in destinations {
                let action = format!("{lead}{CASH}{}", destination.slug());
                let (head, outcome) = match &destination {
                    CashDestination::Available => (
                        "Remove the Cash to Available".to_owned(),
                        format!("{} goes back to Available", cash_words(cash)),
                    ),
                    CashDestination::Holder(p) => (
                        p.row_label(),
                        format!(
                            "{} goes {}, and {} owns it",
                            cash_words(cash),
                            p.under(),
                            p.faction.name()
                        ),
                    ),
                };
                let refused = refusal(&action);
                choices.push(self.offer(
                    &action,
                    head,
                    refused.is_none(),
                    rule,
                    refused.unwrap_or_else(|| {
                        format!(
                            "{} · {lead_label}; its {outcome} (R 1.4.1, 4.5.2).",
                            space.name
                        )
                        .into()
                    }),
                ));
            }
        }
        choices
    }

    /// Returns `executor`'s pieces as `selection` (the return's id without `remove:`)
    /// names them, and moves a returned holder's Cash to the destination it names.
    /// Checks everything before anything moves.
    pub(in crate::game) fn return_pieces_with_cash(
        &mut self,
        executor: Faction,
        selection: &str,
    ) -> Result<(), &'static str> {
        if !selection.contains(HOLDER) {
            // Pieces holding no Cash; `return_own_pieces` refuses taking a holder.
            return self.return_own_pieces(executor, selection);
        }
        let action = format!("remove:{selection}");
        let taken = holder_return(&self.spaces, executor, &action).ok_or(
            "That piece is not there to return, or not there to receive the Cash (R 4.5.2).",
        )?;
        let destination = taken.destination.ok_or(CHOOSE_DESTINATION)?;
        let space_id = self.spaces[taken.space].id.clone();
        let space = &mut self.spaces[taken.space];
        let cash = space.cash.remove(taken.holder).cash;
        let appended_to = if let CashDestination::Holder(to) = &destination {
            let append = to.holder.is_none().then(|| {
                let prior_holders = space
                    .cash
                    .iter()
                    .filter(|held| held.piece() == to.piece())
                    .count();
                (to, prior_holders)
            });
            space.give_cash(to, cash);
            append
        } else {
            None
        };
        self.return_own_pieces(executor, plain(selection))?;
        self.on_holder_removed(&space_id, executor, taken.kind, taken.state, taken.ordinal);
        self.on_paid_rally_holder_removed(
            &space_id,
            executor,
            taken.kind,
            taken.state,
            taken.ordinal,
            appended_to,
        );
        Ok(())
    }

    /// What a holder's return does with its Cash, one effect per item (spec #353):
    /// where the Cash goes and who then owns it, or that it goes back to Available and
    /// the Cash Available.
    pub(in crate::game) fn holder_return_items(
        &self,
        after: &Game,
        action: &str,
    ) -> Vec<ResultItem> {
        let Some(executor) = self.executing() else {
            return vec![];
        };
        let Some(taken) = holder_return(&self.spaces, executor, action) else {
            return vec![];
        };
        let Some(destination) = &taken.destination else {
            return vec![];
        };
        let name = &self.spaces[taken.space].name;
        match destination {
            CashDestination::Available => vec![
                ResultItem::new(format!(
                    "{name}: {} goes back to Available",
                    cash_words(taken.cash)
                )),
                ResultItem::new(format!(
                    "Cash Available {} → {}",
                    self.cash_available(),
                    after.cash_available()
                )),
            ],
            CashDestination::Holder(p) => vec![ResultItem::new(format!(
                "{name}: {} goes {}, {} owns it",
                cash_words(taken.cash),
                p.under(),
                p.faction.name()
            ))],
        }
    }

    /// What a holder's return notes besides its items: the rule that moves the Cash,
    /// and the warning when no piece of `executor` capable of holding Cash stays to
    /// receive it.
    pub(in crate::game) fn holder_return_notes(&self, action: &str) -> Vec<String> {
        let Some(executor) = self.executing() else {
            return vec![];
        };
        let Some(taken) = holder_return(&self.spaces, executor, action) else {
            return vec![];
        };
        if taken.destination.is_none() {
            return vec![];
        }
        let mut notes = vec![CASH_MOVES.to_owned()];
        if destinations(&taken.after).len() > 1 {
            notes.extend(no_own_holder_left(&taken.after, executor));
        }
        notes
    }

    /// A voluntary Cash transfer, for inspection only, while any Cash is held. A turned
    /// card offers its owners' transfers instead (`Game::cash_transfer_choices`).
    pub(in crate::game) fn voluntary_cash_transfer_choice(&self) -> Option<Choice> {
        (!self.is_turned_card() && self.cash_available() < CASH_MARKERS).then(|| {
            self.offer(
                VOLUNTARY,
                "Transfer Cash",
                false,
                "R 1.5.1, 4.5.2",
                format!("A Cash owner may transfer its Cash to another Guerrilla or cube in the same space at any time (R 4.5.2); R 1.5.1 limits the timing of Resource transfers only. {VOLUNTARY_POLICY}"),
            )
            .refused_as(Refusal::NotBuilt)
        })
    }
}

/// The warning a holder's return gives when no Guerrilla or cube of `faction` stays in
/// the space to receive the Cash.
pub(in crate::game) fn no_own_holder_left(after: &Space, faction: Faction) -> Option<String> {
    let stays = after.pieces.iter().any(|p| {
        p.faction == faction && matches!(p.kind, Kind::Troops | Kind::Police | Kind::Guerrilla)
    });
    (!stays).then(|| {
        let who = if faction == Faction::Government {
            "Government cube".to_owned()
        } else {
            format!("{} Guerrilla", faction.name())
        };
        format!(
            "No {who} stays in {}: a transfer gives the Cash to another faction.",
            after.name
        )
    })
}

/// Singular and plural piece words for Cash-holder prompts.
fn piece_words(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Troops => ("Troop", "Troops"),
        Kind::Police => ("Police cube", "Police cubes"),
        Kind::Guerrilla => ("Guerrilla", "Guerrillas"),
        Kind::Base => ("Base", "Bases"),
        Kind::Casino => ("Casino", "Casinos"),
    }
}

/// "1 Cash", "2 Cash".
pub(in crate::game) fn cash_words(cash: u8) -> String {
    format!("{cash} Cash")
}

/// "1 Guerrilla holding no Cash", "2 Troops holding no Cash".
fn pieces_holding_none(kind: Kind, n: u8) -> String {
    let (one, many) = piece_words(kind);
    match n {
        1 => format!("1 {one} holding no Cash"),
        n => format!("{n} {many} holding no Cash"),
    }
}

/// Played positions come from the Havana tie route: the split mix (one Directorio and
/// one Syndicate Guerrilla returned, review W1's route) or the two-Directorio mix (both
/// Syndicate Guerrillas stay), then Construct with Profit placing Cash under one
/// Syndicate Guerrilla in Havana. The positions play does not reach are labelled rule
/// fixtures.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;
    use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
    use crate::game::the_twelve::fixture::deploy;
    use crate::game::the_twelve::fixture::holder_route as played;

    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
    const TWO_DIRECTORIO: &str = "the-twelve:remove:havana:directorio-underground-2";
    const PLAIN: &str = "remove:havana:underground:1";
    const HOLDER: &str = "remove:havana:underground:1:holder:1";
    const SYNDICATE_U: (Faction, Kind, State) = (SYNDICATE, Kind::Guerrilla, State::Underground);

    fn ok(game: &mut Game, action: &str) {
        game.apply(action)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    fn offered(game: &Game, prefix: &str) -> Vec<(String, bool)> {
        game.choices()
            .into_iter()
            .filter(|c| c.action().starts_with(prefix))
            .map(|c| (c.action().to_owned(), c.supported))
            .collect()
    }

    fn choice(game: &Game, action: &str) -> Choice {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"))
    }

    fn held(game: &Game) -> Vec<(String, Faction, Kind, u8, u8)> {
        HeldCash::on(&game.spaces)
            .into_iter()
            .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
            .collect()
    }

    fn refuse(game: &mut Game, owner: Faction, revision: u64, action: &str) -> String {
        let before = game.clone();
        let error = game
            .submit(owner, revision, &format!("{revision}:{action}"))
            .expect_err(action);
        assert_eq!(*game, before, "{action} changed the position");
        error
    }

    fn syndicate_guerrillas(game: &Game, space: &str) -> u8 {
        game.spaces
            .iter()
            .find(|s| s.id == space)
            .unwrap()
            .pieces
            .iter()
            .filter(|p| p.faction == SYNDICATE && p.kind == Kind::Guerrilla)
            .map(|p| p.count)
            .sum()
    }

    fn available_guerrillas(game: &Game) -> u8 {
        game.available
            .iter()
            .find(|a| a.faction == SYNDICATE && a.kind == Kind::Guerrilla)
            .unwrap()
            .count
    }

    /// Review W1: the return of Syndicate's only Guerrilla in Havana, which holds the
    /// Cash, is offered only with a destination: each other Guerrilla or cube in
    /// Havana, of any faction, or Available (R 4.5.2). Each moves the Cash and its
    /// ownership as the rule says, and Construct then finishes.
    #[test]
    fn returning_the_played_holder_names_where_its_cash_goes() {
        let mut game = played(SPLIT);
        assert_eq!(
            held(&game),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(
            offered(&game, PLAIN),
            [
                (PLAIN.to_owned(), false),
                (HOLDER.to_owned(), false),
                (format!("{HOLDER}:cash:government:troops"), true),
                (format!("{HOLDER}:cash:government:police"), true),
                (format!("{HOLDER}:cash:directorio:underground"), true),
                (format!("{HOLDER}:cash:available"), true),
            ]
        );
        let lead = choice(&game, HOLDER);
        assert_eq!(lead.label, "Return the Guerrilla holding Cash to Available");
        assert!(
            lead.explanation.contains("holds 1 Cash"),
            "{}",
            lead.explanation
        );
        // No Syndicate Guerrilla stays in Havana: a transfer gives the Cash away.
        assert!(
            lead.explanation.ends_with(
                "No Syndicate Guerrilla stays in Havana: a transfer gives the Cash to another faction."
            ),
            "{}",
            lead.explanation
        );
        let troops = choice(&game, &format!("{HOLDER}:cash:government:troops"));
        assert_eq!(troops.label, "Government Troops");
        assert!(matches!(
            troops.cash_destination(),
            Some(CashDestination::Holder(p)) if p.faction == Faction::Government
        ));
        let preview = troops.preview.as_ref().unwrap();
        assert!(
            preview.on_commit.contains(&ResultItem::new(
                "Havana: 1 Cash goes under Government's Troops, Government owns it"
            )),
            "{:?}",
            preview.on_commit
        );
        assert!(
            preview.notes.iter().any(|note| note == CASH_MOVES),
            "{:?}",
            preview.notes
        );
        assert!(
            preview
                .notes
                .iter()
                .any(|n| n.starts_with("No Syndicate Guerrilla stays")),
            "{:?}",
            preview.notes
        );
        // Cash counts in no standing: the transfer's preview changes none.
        assert!(preview.standings.is_empty(), "{:?}", preview.standings);
        let available = choice(&game, &format!("{HOLDER}:cash:available"));
        assert_eq!(available.label, "Remove the Cash to Available");
        assert_eq!(
            available.cash_destination(),
            Some(CashDestination::Available)
        );
        let items = &available.preview.as_ref().unwrap().on_commit;
        for item in [
            "Havana: 1 Cash goes back to Available",
            "Cash Available 3 → 4",
        ] {
            assert!(items.contains(&ResultItem::new(item)), "{items:?}");
        }

        // A return without a destination, a wrong seat, a stale revision and an absent
        // receiver change nothing.
        let at = game.revision;
        let reason = refuse(&mut game, SYNDICATE, at, HOLDER);
        assert!(reason.contains("holds 1 Cash"), "{reason}");
        assert!(refuse(&mut game, SYNDICATE, at, PLAIN).contains("only 0 of these"));
        refuse(
            &mut game,
            Faction::Government,
            at,
            &format!("{HOLDER}:cash:available"),
        );
        refuse(
            &mut game,
            SYNDICATE,
            at - 1,
            &format!("{HOLDER}:cash:available"),
        );
        refuse(
            &mut game,
            SYNDICATE,
            at,
            &format!("{HOLDER}:cash:26july:underground"),
        );
        refuse(
            &mut game,
            SYNDICATE,
            at,
            &format!("{HOLDER}:cash:syndicate:underground"),
        );

        let returned = available_guerrillas(&game) + 1;
        let standings = game.standings();
        for (slug, owner, kind) in [
            ("government:troops", Faction::Government, Kind::Troops),
            ("government:police", Faction::Government, Kind::Police),
            (
                "directorio:underground",
                Faction::Directorio,
                Kind::Guerrilla,
            ),
        ] {
            let mut after = game.clone();
            ok(&mut after, &format!("{HOLDER}:cash:{slug}"));
            assert_eq!(
                held(&after),
                [("havana".into(), owner, kind, 1, 1)],
                "{slug}"
            );
            assert_eq!(after.cash_available(), 3);
            assert_eq!(available_guerrillas(&after), returned);
            assert_eq!(after.standings(), standings, "{slug}");
            assert_eq!(after.cash_violation(), None);
            // Construct finishes after the transfer; the Cash stays where it went.
            ok(&mut after, "done-removal");
            ok(&mut after, "end-construct");
            assert_eq!(
                held(&after),
                [("havana".into(), owner, kind, 1, 1)],
                "{slug}"
            );
        }
        ok(&mut game, &format!("{HOLDER}:cash:available"));
        assert!(held(&game).is_empty());
        assert_eq!(game.cash_available(), 4);
        assert_eq!(available_guerrillas(&game), returned);
        assert_eq!(game.cash_violation(), None);
        ok(&mut game, "done-removal");
        ok(&mut game, "end-construct");
    }

    /// Review 3's S1, played: with both Syndicate Guerrillas in Havana and one holding
    /// the Cash, Syndicate chooses which returns. The one holding none returns with
    /// the Cash staying; the holder returns with its Cash under the other Syndicate
    /// Guerrilla, another faction's cube or Available, while the other stays.
    #[test]
    fn syndicate_chooses_whether_the_holder_or_the_other_guerrilla_returns() {
        let game = played(TWO_DIRECTORIO);
        assert_eq!(syndicate_guerrillas(&game, "havana"), 2);
        assert_eq!(
            offered(&game, PLAIN),
            [
                (PLAIN.to_owned(), true),
                (HOLDER.to_owned(), false),
                (format!("{HOLDER}:cash:government:troops"), true),
                (format!("{HOLDER}:cash:government:police"), true),
                (format!("{HOLDER}:cash:syndicate:underground"), true),
                (format!("{HOLDER}:cash:available"), true),
            ]
        );
        assert_eq!(
            choice(&game, PLAIN).label,
            "Return 1 Guerrilla to Available · holding no Cash"
        );
        // A Syndicate Guerrilla stays: no warning.
        assert!(
            !choice(&game, HOLDER)
                .explanation
                .contains("No Syndicate Guerrilla stays")
        );

        let mut other = game.clone();
        ok(&mut other, PLAIN);
        assert_eq!(syndicate_guerrillas(&other, "havana"), 1);
        assert_eq!(
            held(&other),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );

        let mut removed = game.clone();
        ok(&mut removed, &format!("{HOLDER}:cash:available"));
        assert_eq!(syndicate_guerrillas(&removed, "havana"), 1);
        assert!(held(&removed).is_empty());
        assert_eq!(removed.cash_available(), 4);

        let mut kept = game.clone();
        ok(&mut kept, &format!("{HOLDER}:cash:syndicate:underground"));
        assert_eq!(syndicate_guerrillas(&kept, "havana"), 1);
        assert_eq!(
            held(&kept),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(kept.cash_violation(), None);

        // Both at once: the plain return is refused, the holder's return names the
        // destinations left once both have gone.
        let both = "remove:havana:underground:2";
        assert_eq!(
            offered(&game, both),
            [
                (both.to_owned(), false),
                (format!("{both}:holder:1"), false),
                (format!("{both}:holder:1:cash:government:troops"), true),
                (format!("{both}:holder:1:cash:government:police"), true),
                (format!("{both}:holder:1:cash:available"), true),
            ]
        );
        let mut gone = game.clone();
        ok(
            &mut gone,
            &format!("{both}:holder:1:cash:government:police"),
        );
        assert_eq!(syndicate_guerrillas(&gone, "havana"), 0);
        assert_eq!(
            held(&gone),
            [("havana".into(), Faction::Government, Kind::Police, 1, 1)]
        );
        for mut after in [other, removed, kept, gone] {
            ok(&mut after, "done-removal");
            ok(&mut after, "end-construct");
        }
    }

    /// A voluntary transfer is listed for inspection only while Cash is held, in
    /// Construct's list and in piece management, citing R 1.5.1, R 4.5.2 and the
    /// local policy.
    #[test]
    fn a_voluntary_cash_transfer_is_for_inspection_only() {
        let mut game = played(SPLIT);
        for leave in [Some("done-removal"), None] {
            let voluntary = choice(&game, VOLUNTARY);
            assert!(!voluntary.supported);
            for cited in ["R 4.5.2", "R 1.5.1", "“Voluntary Cash transfers”"] {
                assert!(
                    voluntary.explanation.contains(cited),
                    "{}",
                    voluntary.explanation
                );
            }
            let at = game.revision;
            refuse(&mut game, SYNDICATE, at, VOLUNTARY);
            if let Some(action) = leave {
                ok(&mut game, action);
            }
        }
        // Before any Cash is held, nothing is offered.
        let mut before = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS.iter().copied().chain([
            "event:shaded",
            SPLIT,
            "syndicate:construct-profit",
        ]) {
            ok(&mut before, action);
        }
        assert!(offered(&before, VOLUNTARY).is_empty());
    }

    /// Rule fixture: with no other Guerrilla or cube in the space, removal to
    /// Available is the only option, and the reason says so.
    #[test]
    fn with_no_guerrilla_or_cube_left_the_cash_returns_to_available() {
        let mut game = played(SPLIT);
        ok(&mut game, &format!("{HOLDER}:cash:available"));
        deploy(
            &mut game,
            "pinar-del-rio",
            SYNDICATE,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        hold(&mut game, "pinar-del-rio", SYNDICATE_U, 2);
        let pinar = game
            .spaces
            .iter()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap();
        assert!(
            pinar
                .pieces
                .iter()
                .all(|p| p.piece() == SYNDICATE_U || p.kind == Kind::Casino),
            "{:?}",
            pinar.pieces
        );
        let lead = "remove:pinar-del-rio:underground:1:holder:1";
        assert_eq!(
            offered(&game, lead),
            [
                (lead.to_owned(), false),
                (format!("{lead}:cash:available"), true)
            ]
        );
        let reason = choice(&game, lead).explanation;
        assert!(
            reason.contains("No other Guerrilla or cube is in Pinar del Río")
                && !reason.contains("transfer"),
            "{reason}"
        );
        ok(&mut game, &format!("{lead}:cash:available"));
        assert_eq!(game.cash_available(), 4);
    }

    /// Rule fixture: two holders in one group. Each holder's return is its own
    /// choice with its own Cash; both at once is not offered.
    #[test]
    fn each_holder_of_a_group_returns_with_its_own_cash() {
        let mut game = played(SPLIT);
        deploy(
            &mut game,
            "havana",
            SYNDICATE,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        hold(&mut game, "havana", SYNDICATE_U, 2);
        let two = "remove:havana:underground:2";
        assert_eq!(offered(&game, two), [(two.to_owned(), false)]);
        let second = "remove:havana:underground:1:holder:2";
        assert!(
            choice(&game, second)
                .label
                .contains("the 2nd Guerrilla holding Cash")
        );
        // The first is named plainly (GLOSSARY.md, "Cash holder"), never "1st".
        let first = choice(&game, "remove:havana:underground:1:holder:1").label;
        assert!(
            first.contains("Return the Guerrilla holding Cash") && !first.contains("1st"),
            "{first}"
        );
        let before = game.cash_available();
        ok(&mut game, &format!("{second}:cash:available"));
        assert_eq!(game.cash_available(), before + 2);
        assert_eq!(
            held(&game),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(game.cash_violation(), None);
    }

    #[test]
    fn destinations_round_trip() {
        let game = played(SPLIT);
        for choice in game.choices() {
            let Some(destination) = choice.cash_destination() else {
                continue;
            };
            assert_eq!(
                format!("{HOLDER}{CASH}{}", destination.slug()),
                choice.action()
            );
        }
        for bad in [
            "remove:havana:underground:1:holder:1:cash:nobody:troops",
            "remove:havana:underground:1:holder:1:cash:government:base",
            "remove:havana:underground:1:holder:1:cash:government:troops:0",
            "remove:havana:underground:1:cash:available",
        ] {
            assert_eq!(destination(bad), None, "{bad}");
        }
    }
}
