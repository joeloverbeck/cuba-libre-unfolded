//! A removed holder's Cash (R 4.5.2): "If a piece holding Cash is removed, the owner
//! must immediately transfer the Cash marker to another Guerrilla or cube or remove
//! it." In this build the only such removal is Syndicate's return of its own pieces
//! during Construct (R 1.4.1), so the return names where the Cash goes: under another
//! Guerrilla or cube in the space, of any faction, as Profit mode's holder rows list
//! them, or to Available. One decision returns the piece and moves its Cash.
//!
//! A return takes the group's pieces holding no Cash first; a return that must take a
//! holder takes the group's last holder, one at a time. Choosing to return a holder
//! while a piece holding none stays would amount to a voluntary Cash transfer, which
//! this build offers for inspection only (`docs/local-rule-policies.md`, "Voluntary
//! Cash transfers").
use super::profit::cash_holders;
use super::*;

/// What a return's id adds when it takes a holder: `remove:havana:underground:1:cash:…`.
const CASH: &str = ":cash:";
const AVAILABLE: &str = "available";
/// The inspection-only voluntary transfer (R 1.5.1, 4.5.2).
pub(in crate::game) const VOLUNTARY: &str = "cash-transfer";
const VOLUNTARY_POLICY: &str = "This build offers voluntary Cash transfers for inspection only: no Cash moves by its owner's choice during Syndicate's action (local policy, “Voluntary Cash transfers”).";

/// Where a removed holder's Cash goes (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum CashDestination {
    /// Back to Available: nobody owns it.
    Available,
    /// Under another Guerrilla or cube in the space, whose faction then owns it.
    Holder(CashPlacement),
}

impl CashDestination {
    /// The part of a return's id after `:cash:`: `available`, or the holder as
    /// `<faction>:<group>`, with `:<n>` for that group's n-th holder.
    fn slug(&self) -> String {
        match self {
            Self::Available => AVAILABLE.into(),
            Self::Holder(p) => {
                let mut slug = format!(
                    "{}:{}",
                    p.faction.name().to_ascii_lowercase(),
                    removal_group(p.kind, p.state)
                );
                if let Some(n) = p.holder {
                    slug.push_str(&format!(":{n}"));
                }
                slug
            }
        }
    }

    fn parse(space: &str, slug: &str) -> Option<Self> {
        if slug == AVAILABLE {
            return Some(Self::Available);
        }
        let mut parts = slug.split(':');
        let faction = Faction::named(parts.next()?)?;
        let (kind, state) = removal_piece(parts.next()?)
            .filter(|(kind, _)| matches!(kind, Kind::Troops | Kind::Police | Kind::Guerrilla))?;
        let holder = match parts.next() {
            None => None,
            Some(n) => Some(n.parse().ok().filter(|n| *n > 0)?),
        };
        parts.next().is_none().then(|| {
            Self::Holder(CashPlacement {
                space: space.into(),
                faction,
                kind,
                state,
                holder,
            })
        })
    }

    /// The faction that owns the Cash there, if any.
    pub fn owner(&self) -> Option<Faction> {
        match self {
            Self::Available => None,
            Self::Holder(p) => Some(p.faction),
        }
    }

    /// The return's id with this destination.
    fn action(&self, plain: &str) -> String {
        format!("{plain}{CASH}{}", self.slug())
    }
}

/// A return's id without its Cash destination, and the destination it names.
pub(crate) fn split(action: &str) -> (&str, Option<&str>) {
    match action.split_once(CASH) {
        Some((plain, destination)) => (plain, Some(destination)),
        None => (action, None),
    }
}

/// The destination a return's `action` names, if it names one.
pub(crate) fn destination(action: &str) -> Option<CashDestination> {
    let (plain, slug) = split(action);
    let (space, ..) = piece_selection(plain.strip_prefix("remove:")?)?;
    CashDestination::parse(space, slug?)
}

/// What returning `n` pieces of `group` takes of its holders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Taken {
    /// Pieces holding no Cash only.
    None,
    /// The group's last holder, at this index of the space's `cash`.
    One(usize),
    /// More than one holder: each holder's Cash needs its own decision.
    Several,
}

fn taken(space: &Space, group: &Group, n: u8) -> Taken {
    let holders: Vec<usize> = space
        .cash
        .iter()
        .enumerate()
        .filter(|(_, held)| held.of(group))
        .map(|(i, _)| i)
        .collect();
    let free = usize::from(group.count).saturating_sub(holders.len());
    match usize::from(n).saturating_sub(free) {
        0 => Taken::None,
        1 => Taken::One(*holders.last().expect("a holder is taken")),
        _ => Taken::Several,
    }
}

/// `space` once `n` pieces of `group` and the holder at `holder` have left it.
fn without(space: &Space, group: &Group, n: u8, holder: usize) -> Space {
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
fn destinations(after: &Space) -> Vec<CashDestination> {
    cash_holders(after)
        .into_iter()
        .map(CashDestination::Holder)
        .chain([CashDestination::Available])
        .collect()
}

impl Space {
    /// Puts `cash` markers under the piece `to` names: one of its group's existing
    /// holders, or a piece of the group holding none (R 4.5.2).
    pub(in crate::game) fn give_cash(&mut self, to: &CashPlacement, cash: u8) {
        let piece = (to.faction, to.kind, to.state);
        let existing = to.holder.and_then(|n| {
            self.cash
                .iter_mut()
                .filter(|held| held.piece() == piece)
                .nth(usize::from(n) - 1)
        });
        match existing {
            Some(held) => held.cash += cash,
            None => self.cash.push(CashHolder {
                faction: to.faction,
                kind: to.kind,
                state: to.state,
                cash,
            }),
        }
    }
}

impl Game {
    /// The return choices of `n` pieces of Syndicate's `group` in `space` when the
    /// return takes a holder: the return itself, refused until its Cash has a
    /// destination, then one choice per destination. `None` when no holder is taken.
    pub(super) fn holder_return_choices(
        &self,
        space: &Space,
        group: &Group,
        n: u8,
        label: &str,
        refusal: impl Fn(&str) -> Option<String>,
    ) -> Option<Vec<Choice>> {
        let plain = format!(
            "remove:{}:{}:{n}",
            space.id,
            removal_group(group.kind, group.state)
        );
        let holder = match taken(space, group, n) {
            Taken::None => return None,
            Taken::Several => {
                return Some(vec![self.offer(
                    &plain,
                    label,
                    false,
                    "Return the pieces holding Cash one at a time: each holder's Cash needs its own decision (R 4.5.2).",
                )]);
            }
            Taken::One(holder) => holder,
        };
        let cash = space.cash[holder].cash;
        let after = without(space, group, n, holder);
        let warning = self.no_syndicate_left(&after);
        let mut choices = vec![self.offer(
            &plain,
            label,
            false,
            format!(
                "Its Guerrilla holds {}: choose another Guerrilla or cube in {} to receive it, or remove it to Available (R 4.5.2).{}",
                cash_words(cash),
                space.name,
                warning.map_or(String::new(), |w| format!(" {w}"))
            ),
        )];
        for destination in destinations(&after) {
            let action = destination.action(&plain);
            let (head, outcome) = match &destination {
                CashDestination::Available => (
                    "Remove the Cash to Available".to_owned(),
                    format!("{} returns to Available", cash_words(cash)),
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
            let supported = refused.is_none();
            choices.push(self.offer(
                &action,
                head,
                supported,
                refused.unwrap_or_else(|| {
                    format!("{} · {label}; its {outcome} (R 1.4.1, 4.5.2).", space.name)
                }),
            ));
        }
        Some(choices)
    }

    /// The warning a return gives when no Syndicate Guerrilla stays in the space to
    /// receive the Cash.
    fn no_syndicate_left(&self, after: &Space) -> Option<String> {
        let stays = after
            .pieces
            .iter()
            .any(|p| p.faction == SYNDICATE && p.kind == Kind::Guerrilla);
        (!stays).then(|| {
            format!(
                "No Syndicate Guerrilla stays in {}: a transfer gives the Cash to another faction.",
                after.name
            )
        })
    }

    /// Returns Syndicate's pieces as `selection` (`<space>:<group>:<n>`, with `:cash:…`
    /// when it takes a holder) names them, and moves a taken holder's Cash to the
    /// destination it names. Checks everything before anything moves.
    pub(super) fn return_construct_pieces(&mut self, selection: &str) -> Result<(), &'static str> {
        const CHOOSE: &str = "Choose who receives its Cash, or remove it to Available (R 4.5.2).";
        let (plain, slug) = split(selection);
        let (id, group, n) = piece_selection(plain).ok_or("Unknown choice.")?;
        let (kind, state) = removal_piece(group).ok_or("Unknown choice.")?;
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == id)
            .ok_or("Unknown choice.")?;
        let Some(group) = space
            .pieces
            .iter()
            .find(|p| p.piece() == (SYNDICATE, kind, state))
            .filter(|p| p.count >= n)
        else {
            return Err("Unknown choice.");
        };
        let holder = match (taken(space, group, n), slug) {
            (Taken::None, None) => return self.return_own_pieces(SYNDICATE, plain),
            (Taken::None, Some(_)) => return Err("That return takes no piece holding Cash."),
            (Taken::Several, _) => {
                return Err("Return the pieces holding Cash one at a time (R 4.5.2).");
            }
            (Taken::One(_), None) => return Err(CHOOSE),
            (Taken::One(holder), Some(slug)) => (holder, slug),
        };
        let (holder, slug) = holder;
        let after = without(space, group, n, holder);
        let destination = CashDestination::parse(id, slug)
            .filter(|d| destinations(&after).contains(d))
            .ok_or("That piece is not there to receive the Cash (R 4.5.2).")?;
        let space = self.spaces.iter_mut().find(|s| s.id == id).unwrap();
        let cash = space.cash.remove(holder).cash;
        if let CashDestination::Holder(to) = &destination {
            space.give_cash(to, cash);
        }
        self.return_own_pieces(SYNDICATE, plain)
    }

    /// The space and the Cash of the holder the return `plain` takes, if it takes one.
    fn taken_cash(&self, plain: &str) -> Option<(&Space, u8)> {
        let (id, group, n) = piece_selection(plain.strip_prefix("remove:")?)?;
        let (kind, state) = removal_piece(group)?;
        let space = self.spaces.iter().find(|s| s.id == id)?;
        let group = space
            .pieces
            .iter()
            .find(|p| p.piece() == (SYNDICATE, kind, state))?;
        match taken(space, group, n) {
            Taken::One(holder) => Some((space, space.cash[holder].cash)),
            Taken::None | Taken::Several => None,
        }
    }

    /// What a return that moves Cash states: where the Cash goes and who owns it, or
    /// the Cash Available, and the warning when no Syndicate Guerrilla stays.
    pub(in crate::game) fn forced_transfer_notes(&self, after: &Game, action: &str) -> Vec<String> {
        let (plain, _) = split(action);
        let (Some(destination), Some((space, cash))) =
            (destination(action), self.taken_cash(plain))
        else {
            return vec![];
        };
        let Some(here) = after.spaces.iter().find(|s| s.id == space.id) else {
            return vec![];
        };
        let mut notes = vec![match &destination {
            CashDestination::Available => format!(
                "{}: {} returns to Available. Cash Available {} → {} (R 4.5.2).",
                here.name,
                cash_words(cash),
                self.cash_available(),
                after.cash_available()
            ),
            CashDestination::Holder(p) => format!(
                "{}: {} goes {}. {} owns it (R 4.5.2).",
                here.name,
                cash_words(cash),
                p.under(),
                p.faction.name()
            ),
        }];
        notes.extend(self.no_syndicate_left(here));
        notes
    }

    /// A voluntary Cash transfer, for inspection only, while any Cash is held.
    pub(in crate::game) fn voluntary_cash_transfer_choice(&self) -> Option<Choice> {
        (self.cash_available() < CASH_MARKERS).then(|| {
            self.offer(
                VOLUNTARY,
                "Transfer Cash",
                false,
                format!("A Cash owner may transfer its Cash to another Guerrilla or cube in the same space at any time (R 4.5.2); R 1.5.1 limits the timing of Resource transfers only. {VOLUNTARY_POLICY}"),
            )
        })
    }
}

/// "1 Cash", "2 Cash".
fn cash_words(cash: u8) -> String {
    format!("{cash} Cash")
}

/// The played position is the Havana tie route returning one Directorio and one
/// Syndicate Guerrilla, then Construct with Profit placing Cash under Syndicate's
/// Guerrilla in Havana (review W1's route). The positions play does not reach are
/// labelled rule fixtures.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;
    use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
    use crate::game::the_twelve::fixture::deploy;

    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
    const HOLDER: &str = "remove:havana:underground:1";
    const SYNDICATE_U: (Faction, Kind, State) = (SYNDICATE, Kind::Guerrilla, State::Underground);

    fn ok(game: &mut Game, action: &str) {
        game.apply(action)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    /// The played route: Las Villas paid, Profit's Cash under Syndicate's only Havana
    /// Guerrilla, then "Manage own pieces".
    fn played() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS.iter().copied().chain([
            "event:shaded",
            SPLIT,
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "remove",
        ]) {
            ok(&mut game, action);
        }
        game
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

    fn available_guerrillas(game: &Game) -> u8 {
        game.available
            .iter()
            .find(|a| a.faction == SYNDICATE && a.kind == Kind::Guerrilla)
            .unwrap()
            .count
    }

    /// Review W1: the return of Syndicate's Cash holder is offered only with a
    /// destination: each other Guerrilla or cube in Havana, of any faction, or
    /// Available (R 4.5.2). Each moves the Cash and its ownership as the rule says.
    #[test]
    fn returning_the_played_holder_names_where_its_cash_goes() {
        let mut game = played();
        assert_eq!(
            held(&game),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(
            offered(&game, HOLDER),
            [
                (HOLDER.to_owned(), false),
                (format!("{HOLDER}:cash:government:troops"), true),
                (format!("{HOLDER}:cash:government:police"), true),
                (format!("{HOLDER}:cash:directorio:underground"), true),
                (format!("{HOLDER}:cash:available"), true),
            ]
        );
        let plain = choice(&game, HOLDER);
        assert!(
            plain.explanation.contains("holds 1 Cash"),
            "{}",
            plain.explanation
        );
        // No Syndicate Guerrilla stays in Havana: a transfer gives the Cash away.
        assert!(
            plain
                .explanation
                .ends_with("No Syndicate Guerrilla stays in Havana: a transfer gives the Cash to another faction."),
            "{}",
            plain.explanation
        );
        let troops = choice(&game, &format!("{HOLDER}:cash:government:troops"));
        assert_eq!(troops.label, "Government Troops");
        assert_eq!(
            troops.cash_destination().and_then(|d| d.owner()),
            Some(Faction::Government)
        );
        let notes = &troops.preview.as_ref().unwrap().notes;
        assert!(
            notes.contains(
                &"Havana: 1 Cash goes under Government's Troops. Government owns it (R 4.5.2)."
                    .to_owned()
            ),
            "{notes:?}"
        );
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("No Syndicate Guerrilla stays")),
            "{notes:?}"
        );
        let available = choice(&game, &format!("{HOLDER}:cash:available"));
        assert_eq!(available.label, "Remove the Cash to Available");
        assert_eq!(
            available.cash_destination(),
            Some(CashDestination::Available)
        );
        assert!(available.preview.as_ref().unwrap().notes.contains(
            &"Havana: 1 Cash returns to Available. Cash Available 3 → 4 (R 4.5.2).".to_owned()
        ));

        // The return without a destination, a wrong seat, a stale revision and an
        // absent receiver change nothing.
        let at = game.revision;
        let reason = refuse(&mut game, SYNDICATE, at, HOLDER);
        assert!(reason.contains("holds 1 Cash"), "{reason}");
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
            assert_eq!(after.cash_violation(), None);
        }
        ok(&mut game, &format!("{HOLDER}:cash:available"));
        assert!(held(&game).is_empty());
        assert_eq!(game.cash_available(), 4);
        assert_eq!(available_guerrillas(&game), returned);
        assert_eq!(game.cash_violation(), None);
        // Construct carries on: Done, then Finish ends the card.
        ok(&mut game, "done-removal");
        ok(&mut game, "end-construct");
    }

    /// A voluntary transfer is offered for inspection only while Cash is held, citing
    /// R 1.5.1, R 4.5.2 and the local policy.
    #[test]
    fn a_voluntary_cash_transfer_is_for_inspection_only() {
        let mut game = played();
        ok(&mut game, "done-removal");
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

    /// Rule fixture: another Syndicate Guerrilla (Active) stays in Havana, so it is a
    /// destination and no warning is given; a return of the Guerrilla holding none
    /// moves no Cash.
    #[test]
    fn a_staying_syndicate_guerrilla_can_keep_the_cash() {
        let mut game = played();
        deploy(
            &mut game,
            "havana",
            SYNDICATE,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        let plain = choice(&game, HOLDER);
        assert!(!plain.explanation.contains("No Syndicate Guerrilla stays"));
        ok(&mut game, &format!("{HOLDER}:cash:syndicate:active"));
        assert_eq!(
            held(&game),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(
            game.spaces.iter().find(|s| s.id == "havana").unwrap().cash[0].state,
            State::Active
        );
        assert_eq!(game.cash_violation(), None);
    }

    /// Rule fixture: with no other Guerrilla or cube in the space, removal to
    /// Available is the only option.
    #[test]
    fn with_no_guerrilla_or_cube_left_the_cash_returns_to_available() {
        let mut game = played();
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
        let plain = "remove:pinar-del-rio:underground:1";
        assert_eq!(
            offered(&game, plain),
            [
                (plain.to_owned(), false),
                (format!("{plain}:cash:available"), true)
            ]
        );
        ok(&mut game, &format!("{plain}:cash:available"));
        assert_eq!(game.cash_available(), 4);
    }

    /// Rule fixture: two holders in one group. Returning one takes the last holder
    /// with its own Cash; returning both at once is refused, one at a time.
    #[test]
    fn holders_of_one_group_are_returned_one_at_a_time() {
        let mut game = played();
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
        let at = game.revision;
        refuse(&mut game, SYNDICATE, at, two);
        let before = game.cash_available();
        ok(&mut game, &format!("{HOLDER}:cash:available"));
        // Holder 2 held 2 Cash; holder 1 keeps its 1.
        assert_eq!(game.cash_available(), before + 2);
        assert_eq!(
            held(&game),
            [("havana".into(), SYNDICATE, Kind::Guerrilla, 1, 1)]
        );
        assert_eq!(game.cash_violation(), None);
    }

    #[test]
    fn destinations_round_trip() {
        let game = played();
        for choice in game.choices() {
            let Some(destination) = choice.cash_destination() else {
                continue;
            };
            assert_eq!(destination.action(HOLDER), choice.action());
        }
        assert_eq!(
            destination("remove:havana:underground:1:cash:nobody:troops"),
            None
        );
        assert_eq!(
            destination("remove:havana:underground:1:cash:government:base"),
            None
        );
        assert_eq!(
            destination("remove:havana:underground:1:cash:government:troops:0"),
            None
        );
    }
}
