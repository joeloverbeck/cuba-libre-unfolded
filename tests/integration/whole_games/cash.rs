//! Cash that actually moved during a whole game. A selected piece, a pending answer or
//! a preview is not a result. Read the change of holders after the decision (R 4.5.2).
use super::*;
use CashCase::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum CashCase {
    Profit,
    Close,
    Fangio,
    Transfer,
    Give,
    Split,
    Garrison,
    Sweep,
    Transport,
    Reprisal,
    Muscle,
    March(&'static str),
    Activate(&'static str),
    BribeTurn,
    Hide,
    Exchange,
    Train,
    RemoveAndTransfer,
    RemoveAndDiscard,
    SaveFromAssault,
    Seizure,
    FreeAssault,
    AirStrike,
    Attack(&'static str),
    Ambush(&'static str),
    Infiltrate,
    Assassinate,
    Bribe,
    DeclineContraband,
    Twelve,
    Ransom(&'static str),
    Own(&'static str),
    Another(&'static str),
}

/// R 2.3.6, 3.2, 3.3, 4.2–4.5 and the built Events.
pub(super) fn required() -> BTreeSet<CashCase> {
    let mut cases = BTreeSet::from([
        Profit,
        Close,
        Fangio,
        Transfer,
        Give,
        Split,
        Garrison,
        Sweep,
        Transport,
        Reprisal,
        Muscle,
        Activate("Terror"),
        Activate("Sweep"),
        Activate("Garrison"),
        Activate("Attack"),
        Activate("Ambush"),
        BribeTurn,
        Hide,
        Exchange,
        Train,
        RemoveAndTransfer,
        RemoveAndDiscard,
        SaveFromAssault,
        Seizure,
        FreeAssault,
        AirStrike,
        Attack("26July"),
        Attack("Directorio"),
        Ambush("26July"),
        Ambush("Directorio"),
        Infiltrate,
        Assassinate,
        Bribe,
        DeclineContraband,
        Twelve,
        Ransom("Government"),
        Ransom("Syndicate"),
    ]);
    for f in Faction::ALL {
        cases.extend([Own(f.name()), Another(f.name())]);
        if f != Government {
            cases.insert(March(f.name()));
        }
    }
    cases
}

fn count(view: &Observation, include: impl Fn(&CashHolder) -> bool) -> u8 {
    view.spaces
        .iter()
        .flat_map(|s| &s.cash)
        .filter(|h| include(h))
        .map(|h| h.cash)
        .sum()
}

fn owned(view: &Observation, by: Faction) -> u8 {
    count(view, |h| h.faction == by)
}

impl Played {
    /// Count a Launder only at the first effect of the free Operation. Then compare
    /// that Operation's result with the board minus the marker spent on it.
    pub(super) fn cash_changes(
        &mut self,
        before: &Observation,
        paid: &Observation,
        action: &str,
        after: &Observation,
    ) {
        let mut spaces = paid.spaces.iter().zip(&after.spaces);
        let holders_changed = spaces.any(|(a, b)| a.cash != b.cash);
        if paid.cash_available != before.cash_available {
            // A Rally exchange can return other markers in the same decision. Count
            // only unambiguous payments: every holder must match the predicted board
            // after taking one marker from the chosen piece, with no other Cash move.
            assert!(after.cash_available >= paid.cash_available);
            if !holders_changed {
                assert_eq!(after.cash_available, paid.cash_available);
                let launder = before.launder.as_ref().unwrap();
                let payer = launder.cash.as_ref().unwrap().from.faction;
                self.cash.insert(if payer == launder.faction {
                    Own(launder.faction.name())
                } else {
                    Another(launder.faction.name())
                });
            }
        }
        if !holders_changed {
            return;
        }
        let gains = |f| owned(after, f) > owned(paid, f);
        let returned = after.cash_available > paid.cash_available;
        let words = action.split(':').collect::<Vec<_>>();
        let effect = match words[..] {
            ["cash-transfer", ..] => {
                if action.contains(":amount:") {
                    self.cash.insert(Split);
                }
                if Faction::ALL.into_iter().any(gains) {
                    Give
                } else {
                    Transfer
                }
            }
            ["profit", "commit"] if returned => Close,
            ["profit", "commit"] => Profit,
            ["fangio", "shaded", "commit"] => Fangio,
            ["garrison", "commit-moves"] => Garrison,
            ["sweep", "commit"] => Sweep,
            ["transport", "move", ..] => Transport,
            ["reprisal", "move", ..] => Reprisal,
            ["muscle", "commit"] => Muscle,
            ["march", "finish" | "resolve-plan"] => {
                March(paid.march.as_ref().unwrap().faction().name())
            }
            ["remove", ..] if returned => RemoveAndDiscard,
            ["remove", ..] => RemoveAndTransfer,
            ["train", "base", "commit"] => Train,
            ["paid-rally" | "rally", "exchange", "commit"] => Exchange,
            ["kidnap", "ransom", ..] => {
                let target = paid.kidnap_stakes.as_ref().unwrap().target;
                assert_eq!(owned(after, target) + 1, owned(paid, target));
                assert_eq!(owned(after, M26), owned(paid, M26) + 1);
                Ransom(target.name())
            }
            ["assault", "cash", "transfer", ..] if Faction::ALL.into_iter().any(gains) => {
                SaveFromAssault
            }
            _ if action.contains(":cash:transfer:") => return,
            ["assault", ..] if gains(Government) => Seizure,
            ["garrison", "assault", ..] if gains(Government) => FreeAssault,
            ["air-strike", ..] if returned => AirStrike,
            ["the-twelve", ..] if returned => Twelve,
            ["attack", "take" | "cash" | "remove", ..] if gains(paid.executing.unwrap()) => {
                let attacker = paid.executing.unwrap().name();
                let attack = paid.attack.as_ref().unwrap();
                let last = attack.spaces().last().unwrap();
                if last.result.as_ref().unwrap().face.is_some() {
                    Attack(attacker)
                } else {
                    Ambush(attacker)
                }
            }
            ["infiltrate", ..] if gains(M26) => Infiltrate,
            ["directorio", "assassinate", ..] if gains(Faction::Directorio) => Assassinate,
            ["bribe", "take", "available"] if returned => DeclineContraband,
            ["bribe", "take", ..] if Faction::ALL.into_iter().any(gains) => Bribe,
            ["bribe", "commit"] if !returned => BribeTurn,
            ["terror", ..] => Activate("Terror"),
            ["sweep", "activate", ..] => Activate("Sweep"),
            ["garrison", "activate", ..] => Activate("Garrison"),
            ["attack", "ambush", ..] => Activate("Ambush"),
            ["attack", "roll"] => Activate("Attack"),
            ["paid-rally" | "rally", _, "flip", ..] => Hide,
            _ => return,
        };
        let hidden = |view| count(view, |h| h.state == State::Underground);
        match effect {
            Activate(_) => assert!(hidden(after) < hidden(paid)),
            Hide => assert!(hidden(after) > hidden(paid)),
            BribeTurn if hidden(after) == hidden(paid) => return,
            _ => {}
        }
        self.cash.insert(effect);
    }
}
