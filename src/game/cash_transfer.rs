//! Cash transfers (#560, #801). A Cash owner moves any number of a holder's markers to
//! another Guerrilla or cube in the same space, of any faction, whose faction then owns it
//! (R 1.5.1, 4.5.2). It is each owner's own choice, whichever faction decides, at every
//! decision until the card settles (local policy, “Voluntary Cash transfers”).
//!
//! `cash-transfer:<space>:<holder>:to:<receiver>[:amount:<n>]` names both pieces as
//! `profit:place` names a receiving piece, omitting `:amount:<n>` when moving all Cash on
//! the holder. The receiver's ordinal among its group's holders is counted with the giving
//! piece set aside.
use super::cash::{
    CashDestination, CashMoved, CashPlacement, Pick, cash_holders, cash_words, holder_kind,
};
use super::*;

const PREFIX: &str = "cash-transfer:";
const TO: &str = ":to:";
const AMOUNT: &str = ":amount:";
const RULE: &str = "R 1.5.1, 4.5.2";
const NOT_THERE: &str =
    "That Cash, or another Guerrilla or cube as named to receive it, is not there (R 4.5.2).";
const UNCHANGED: &str = "The receiving piece is like the one that holds the Cash, so the transfer would change nothing (R 4.5.2).";
const REPEATS: &str = "Another transfer offered here leaves the same position: pieces of one kind and face are alike (R 4.5.2).";
const CLOSED: &str =
    "This build plays Cash transfers until the card settles (local policy; R 4.5.2).";
const ASSASSINATE_ASKS: &str =
    "Assassinate asks where the Cash of this piece goes; that answer comes first (R 4.4.3, 4.5.2).";

/// Whether `action` transfers Cash, or names a holder whose Cash cannot be transferred.
pub(crate) fn is_transfer(action: &str) -> bool {
    action.starts_with(PREFIX)
}

/// Strips any trailing `:amount:<n>` from the receiver tail of a transfer action.
#[cfg(feature = "tabletop")]
pub(crate) fn receiver_without_amount(rest: &str) -> &str {
    rest.split_once(AMOUNT).map_or(rest, |(to, _)| to)
}

/// One Cash transfer: the piece that held the Cash and the piece that receives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CashTransfer {
    pub from: CashPlacement,
    pub to: CashPlacement,
    pub cash: u8,
}

impl CashTransfer {
    /// The transfer as the preview, the seats and the reports state it: "Havana: 1 Cash
    /// goes from Government's Police to Directorio's Guerrilla (Underground), Directorio
    /// owns it", or "…, Government still owns it".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "{space}: {} goes from {} to {}, {}",
            cash_words(self.cash),
            piece(&self.from),
            piece(&self.to),
            self.ownership()
        )
    }

    /// The transfer as an ON COMMIT item: who holds the Cash and who receives it, whose
    /// faction then owns it.
    fn item(&self, space: &str) -> ResultItem {
        let held = [Shown::holder(&self.from), Shown::cash(self.cash)];
        ResultItem::new(self.sentence(space))
            .drawn(PieceLine::new(space, held).into_pieces([Shown::holder(&self.to)]))
    }

    /// The transfer as its commit states it, beside the lines that draw both pieces:
    /// "Transfer 2 Cash to Directorio Guerrilla".
    pub fn commit_words(&self) -> String {
        format!(
            "Transfer {} to {} {}",
            cash_words(self.cash),
            self.to.faction.name(),
            holder_kind(self.to.kind)
        )
    }

    /// Who owns the Cash afterwards (R 4.5.2).
    pub fn ownership(&self) -> String {
        let owner = self.to.faction.name();
        if self.from.faction == self.to.faction {
            format!("{owner} still owns it")
        } else {
            format!("{owner} owns it")
        }
    }
}

/// A piece by its faction, kind and face: "Directorio's Guerrilla (Underground)".
fn piece(at: &CashPlacement) -> String {
    format!(
        "{}'s {}{}",
        at.faction.name(),
        holder_kind(at.kind),
        at.face_parenthetical()
    )
}

/// One offered transfer from a holder: which piece receives the Cash and how many markers move.
pub(crate) struct Move {
    pub to: Receiver,
    pub amount: u8,
}

/// A holder in `space`, and the transfers its Cash may make.
pub(crate) struct Held {
    pub at: CashPlacement,
    pub cash: u8,
    pub moves: Vec<Move>,
    /// Transfers whose result repeats an earlier offered one.
    repeats: Vec<(CashPlacement, u8)>,
    /// Transfers that would leave the space unchanged (pieces like the holder).
    unchanged: Vec<(CashPlacement, u8)>,
    /// Whether Assassinate's current target was skipped as a receiver in this space.
    blocked_by_assassinate: bool,
}

impl Held {
    /// Whether any transfer left the space unchanged (only pieces like the holder beside it).
    pub(crate) fn alike(&self) -> bool {
        !self.unchanged.is_empty()
    }

    /// Whether Assassinate's target stood beside this holder and was excluded as a receiver.
    pub(crate) fn blocked_by_assassinate(&self) -> bool {
        self.blocked_by_assassinate
    }

    /// The action that transfers `amount` of this holder's Cash to `to` (omitting `:amount:`
    /// when moving all of it), or without a receiver the action that says why no piece can
    /// receive it.
    pub(crate) fn action(&self, to: Option<(&CashPlacement, u8)>) -> String {
        let from = format!("{PREFIX}{}:{}", self.at.space, self.at.slug());
        match to {
            Some((to, amount)) if amount < self.cash => {
                format!("{from}{TO}{}{AMOUNT}{amount}", to.slug())
            }
            Some((to, _)) => format!("{from}{TO}{}", to.slug()),
            None => from,
        }
    }
}

/// A piece that may receive a holder's Cash, with the Cash it holds already.
pub(crate) struct Receiver {
    pub at: CashPlacement,
    pub holds: u8,
}

impl Receiver {
    /// "Government Police", or "Government Police · holding 2 Cash": pieces of a group are
    /// alike but for their Cash, so the amount says which one is meant.
    pub(crate) fn label(&self) -> String {
        let piece = piece_label(&self.at);
        match self.holds {
            0 => piece,
            holds => format!("{piece} · holding {}", cash_words(holds)),
        }
    }
}

/// A piece's faction, kind and face, whether it holds Cash or not: "Government Police",
/// "Directorio Guerrilla · Underground".
fn piece_label(at: &CashPlacement) -> String {
    let bare = CashPlacement {
        holder: None,
        ..at.clone()
    };
    bare.row_label()
}

/// Every Cash holder in `space` with the transfers its Cash may make: any number of its
/// markers (1..=held) to any other Guerrilla or cube there (R 4.5.2), excluding a piece
/// currently being removed by Assassinate (and its group as givers, since only holder order
/// tells them apart), and pausing the space while another action's Cash-removal question is
/// open there (#804). Transfers that leave the space unchanged, or that leave the same
/// position as one before them (#824), are withheld.
pub(crate) fn held(
    space: &Space,
    assassinated: Option<&CashPlacement>,
    paused_space: Option<&str>,
) -> Vec<Held> {
    if paused_space == Some(space.id.as_str()) {
        return vec![];
    }
    let before = canonical_holders(space);
    let mut left: Vec<Vec<CashHolder>> = vec![];
    cash_holders(space)
        .into_iter()
        .filter_map(|at| {
            let total = space.held_by(&at);
            let holder = at.holder?;
            if assassinated
                .is_some_and(|asked| asked.space == at.space && asked.piece() == at.piece())
            {
                return None;
            }
            let beside = space.without(&Pick::holder(at.piece(), holder))?;
            let mut moves = vec![];
            let mut repeats = vec![];
            let mut unchanged = vec![];
            let mut blocked_by_assassinate = false;
            for to in cash_holders(&beside) {
                if assassinated.is_some_and(|asked| asked == &to) {
                    blocked_by_assassinate = true;
                    continue;
                }
                let holds = beside.held_by(&to);
                for amount in 1..=total {
                    let after = holders_after(space, &at, &to, amount);
                    if after == before {
                        unchanged.push((to.clone(), amount));
                    } else if left.contains(&after) {
                        repeats.push((to.clone(), amount));
                    } else {
                        left.push(after);
                        moves.push(Move {
                            to: Receiver {
                                at: to.clone(),
                                holds,
                            },
                            amount,
                        });
                    }
                }
            }
            Some(Held {
                cash: total,
                at,
                moves,
                repeats,
                unchanged,
                blocked_by_assassinate,
            })
        })
        .collect()
}

fn canonical_holders(space: &Space) -> Vec<CashHolder> {
    let mut cash = space.cash.clone();
    cash.sort_by_key(|held| {
        let (faction, kind, state) = held.piece();
        (faction.index(), kind as u8, state as u8, held.cash)
    });
    cash
}

/// The holders in `space` once `amount` Cash of `at` has gone to `to`. Holders of one group are
/// alike but for their Cash, so they stand in an order that does not tell which was which.
fn holders_after(
    space: &Space,
    at: &CashPlacement,
    to: &CashPlacement,
    amount: u8,
) -> Vec<CashHolder> {
    let mut after = space.clone();
    after.transfer_cash(at, to, amount);
    canonical_holders(&after)
}

/// Parses `cash-transfer:<space>:<holder>:to:<receiver>[:amount:<n>]`.
fn parse_action(action: &str) -> Option<(&str, CashPlacement, CashPlacement, Option<u8>)> {
    let (from, rest) = action.strip_prefix(PREFIX)?.split_once(TO)?;
    let (to_slug, explicit_amount) = match rest.split_once(AMOUNT) {
        Some((to_slug, amt)) => (to_slug, Some(amt.parse::<u8>().ok().filter(|n| *n > 0)?)),
        None => (rest, None),
    };
    let (id, from_slug) = from.split_once(':')?;
    let from = CashPlacement::from_slug(id, from_slug)?;
    let to = CashPlacement::from_slug(id, to_slug)?;
    Some((id, from, to, explicit_amount))
}

/// Resolves an optional explicit `:amount:<n>` against a holder's `total` Cash.
fn resolve_amount(total: u8, explicit: Option<u8>) -> Option<u8> {
    match explicit {
        Some(n) if n < total => Some(n),
        Some(_) => None,
        None => Some(total),
    }
}

/// The holder in `spaces` that `action` names, the receiving piece, and the Cash amount.
fn pieces_named(
    spaces: &[Space],
    action: &str,
    assassinated: Option<&CashPlacement>,
    paused_space: Option<&str>,
) -> Option<(Held, CashPlacement, u8)> {
    let (id, from, to, explicit_amount) = parse_action(action)?;
    let space = spaces.iter().find(|s| s.id == id)?;
    let held = held(space, assassinated, paused_space)
        .into_iter()
        .find(|held| held.at == from)?;
    let amount = resolve_amount(held.cash, explicit_amount)?;
    Some((held, to, amount))
}

/// The transfer that `action` names in `spaces`, or why the pieces there cannot make it.
fn named(
    spaces: &[Space],
    action: &str,
    assassinated: Option<&CashPlacement>,
    paused_space: Option<&str>,
) -> Result<CashTransfer, &'static str> {
    let (held, to, amount) =
        pieces_named(spaces, action, assassinated, paused_space).ok_or(NOT_THERE)?;
    if held
        .moves
        .iter()
        .any(|m| m.to.at == to && m.amount == amount)
    {
        Ok(CashTransfer {
            from: held.at,
            to,
            cash: amount,
        })
    } else if held.repeats.contains(&(to.clone(), amount)) {
        Err(REPEATS)
    } else if held.unchanged.contains(&(to, amount)) {
        Err(UNCHANGED)
    } else {
        Err(NOT_THERE)
    }
}

/// The Cash transfer that `action` made from the position `before` it, or `None` for any
/// other decision.
pub(crate) fn transferred_cash(before: &[Space], action: &str) -> Option<CashTransfer> {
    let (id, from, to, explicit_amount) = parse_action(action)?;
    let space = before.iter().find(|s| s.id == id)?;
    let total = space.held_by(&from);
    if total == 0 {
        return None;
    }
    let amount = resolve_amount(total, explicit_amount)?;
    // Verify `to` exists in `beside` without needing Assassinate context (reports replay
    // accepted decisions that already passed `named`).
    let beside = space.without(&Pick::holder(from.piece(), from.holder?))?;
    cash_holders(&beside).contains(&to).then_some(CashTransfer {
        from,
        to,
        cash: amount,
    })
}

/// The table's notice for a Cash owner's transfer: what moved and who owns it.
#[cfg(feature = "tabletop")]
pub(crate) fn notice(before: &Observation, action: &str) -> Option<String> {
    let transfer = transferred_cash(&before.spaces, action)?;
    let space = before
        .spaces
        .iter()
        .find(|space| space.id == transfer.from.space)
        .expect("the transfer's space");
    Some(format!("{}. Saved.", transfer.sentence(&space.name)))
}

impl Game {
    /// Whether Cash owners may transfer their Cash now: on any card until it settles.
    pub(super) fn cash_transfers_open(&self) -> bool {
        !self.card_settled()
    }

    /// Whether Assassinate asks where this holder's Cash goes. Its answers are the transfer, and
    /// one made beside them would leave the question without its Cash. Holders in one group are
    /// told apart by their order alone, so it covers the group.
    fn assassinate_asks_about(&self, held: &CashPlacement) -> bool {
        self.assassinated_holder()
            .is_some_and(|asked| asked.space == held.space && asked.piece() == held.piece())
    }

    /// Each Cash owner's transfers, whichever faction decides now: one choice for each
    /// position that they can leave, or a refused one for a holder with no other Guerrilla
    /// or cube in its space, or only pieces like it. A holder whose every transfer repeats
    /// another's has none.
    pub(super) fn cash_transfer_choices(&self) -> Vec<Choice> {
        if !self.cash_transfers_open() {
            return vec![];
        }
        let mut choices = vec![];
        let effect = "It costs nothing, moves no piece and leaves the open decision as it is.";
        let assassinated = self.assassinated_holder();
        let paused = self.pending_cash_removal_space().map(|(space, _)| space);
        for space in &self.spaces {
            for held in held(space, assassinated, paused) {
                let cash = held.cash;
                let giver = piece_label(&held.at);
                let mut offer = |to: Option<(&CashPlacement, u8)>, label: String, said: Said| {
                    let mut choice = self
                        .offer(&held.action(to), label, to.is_some(), RULE, said)
                        .refused_as(Refusal::Rules);
                    choice.owner = held.at.faction;
                    choices.push(choice);
                };
                if held.moves.is_empty() && held.repeats.is_empty() {
                    let label = format!(
                        "Transfer {} in {} from {giver}",
                        cash_words(cash),
                        space.name
                    );
                    let why = if held.blocked_by_assassinate() {
                        if held.alike() {
                            format!(
                                "Only pieces like the one that holds the Cash and Assassinate's target are in {}, and Assassinate's Cash question comes first (R 4.4.3).",
                                space.name
                            )
                        } else {
                            format!(
                                "The only other Guerrilla or cube in {} is Assassinate's target, whose Cash question comes first (R 4.4.3).",
                                space.name
                            )
                        }
                    } else if held.alike() {
                        format!(
                            "Only pieces like the one that holds the Cash are in {}, so a transfer would change nothing.",
                            space.name
                        )
                    } else {
                        format!(
                            "No other Guerrilla or cube is in {} to receive the Cash of {}.",
                            space.name,
                            piece(&held.at)
                        )
                    };
                    offer(None, label, Said::words(why).cites());
                    continue;
                }
                for m in &held.moves {
                    let transfer = CashTransfer {
                        from: held.at.clone(),
                        to: m.to.at.clone(),
                        cash: m.amount,
                    };
                    let moved_words = if m.amount < cash {
                        format!("{} of {}", m.amount, cash_words(cash))
                    } else {
                        cash_words(m.amount)
                    };
                    let label = format!(
                        "Transfer {moved_words} in {} from {giver} to {}",
                        space.name,
                        m.to.label()
                    );
                    let mut said =
                        Said::words(format!("{}.", transfer.sentence(&space.name))).cites();
                    if m.amount < cash {
                        said = said.then(format!(
                            "{} stays with {}.",
                            cash_words(cash - m.amount),
                            piece(&held.at)
                        ));
                    }
                    offer(Some((&m.to.at, m.amount)), label, said.then(effect));
                }
            }
        }
        choices
    }

    /// What a commit does with owned Cash, one effect per item.
    pub(super) fn cash_transfer_items(&self, action: &str) -> Vec<ResultItem> {
        let Some(transfer) = transferred_cash(&self.spaces, action) else {
            return vec![];
        };
        let space = &self.space_named(&transfer.from.space).name;
        vec![transfer.item(space)]
    }

    /// Why a Cash transfer is not offered.
    pub(super) fn cash_transfer_refusal(&self, action: &str) -> Option<String> {
        if !is_transfer(action) {
            return None;
        }
        if !self.cash_transfers_open() {
            return Some(CLOSED.into());
        }
        if let Some((id, from, to, _)) = parse_action(action) {
            if let Some((paused_id, question_action)) = self.pending_cash_removal_space()
                && paused_id == id
            {
                return Some(format!(
                    "{} asks where the Cash in {} goes; that answer comes first ({}; local policy, #804).",
                    question_action.name(),
                    self.space_named(paused_id).name,
                    question_action.rule()
                ));
            }
            if self.assassinate_asks_about(&from)
                || self.assassinated_holder().is_some_and(|asked| asked == &to)
            {
                return Some(ASSASSINATE_ASKS.into());
            }
        }
        let assassinated = self.assassinated_holder();
        let paused = self.pending_cash_removal_space().map(|(space, _)| space);
        named(&self.spaces, action, assassinated, paused)
            .err()
            .map(str::to_owned)
    }

    /// Moves the Cash the checked transfer `action` names. Nothing else changes.
    pub(super) fn apply_cash_transfer(&mut self, action: &str) -> Result<(), String> {
        let assassinated = self.assassinated_holder().cloned();
        let paused = self
            .pending_cash_removal_space()
            .map(|(space, _)| space.to_owned());
        let transfer = named(
            &self.spaces,
            action,
            assassinated.as_ref(),
            paused.as_deref(),
        )?;
        let space = self
            .spaces
            .iter_mut()
            .find(|s| s.id == transfer.from.space)
            .expect("the named holder's space");
        let remained = space.transfer_cash(&transfer.from, &transfer.to, transfer.cash);
        self.follow_cash(&CashMoved {
            from: transfer.from,
            cash: transfer.cash,
            remained,
            left: false,
            to: CashDestination::Holder(transfer.to),
        });
        Ok(())
    }
}
