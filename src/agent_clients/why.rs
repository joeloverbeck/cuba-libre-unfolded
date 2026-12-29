//! Why the table cannot have an agent play a faction, and what the owner can do about it, in
//! plain words. The owner reads them on the notice slip or in a terminal.
//!
//! What the client itself shows is never among them.

use super::profile::GAME;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use unfolded_client_launch::{Client, NotRecorded, Readiness, Refusal, RunError, SettingsFault};
use unfolded_client_terminals::Unopened;

/// The commands of `scripts/play` that the remedies name.
pub(super) const SIGN_IN: &str = "sign-in";
pub(super) const CONFIRM: &str = "confirm-no-charges";

/// Why no agent plays, and the remedy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refused {
    pub why: String,
    pub remedy: String,
    /// Whether a client of the table's runs all the same.
    pub client_runs: bool,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.why, self.remedy)
    }
}

fn refused((why, remedy): (String, String)) -> Refused {
    Refused {
        why,
        remedy,
        client_runs: false,
    }
}

/// Why this client may not play now: the first thing that is missing with its remedy, and
/// how much is left after it. The notice slip has no room for a list.
pub(super) fn not_ready(found: &Readiness) -> Refused {
    let another = |it: &&Refusal| matches!(it, Refusal::OtherVersion { .. });
    // Another version has to be checked first, and everything else follows from that.
    let version = found.refused.iter().find(another);
    let left = found.refused.len().saturating_sub(1);
    let Some(first) = version.or(found.refused.first()) else {
        unreachable!("a client that is not ready has a cause")
    };
    let (why, mut remedy) = cause(first, found.client);
    if version.is_none() && left > 0 {
        let steps = if left == 1 { "step is" } else { "steps are" };
        remedy.push_str(&format!(
            " After that, {left} more {steps} left: see \"Preparing an agent\" in docs/playing.md."
        ));
    }
    refused((why, remedy))
}

/// Why the owner's confirmation or a passed check could not be kept.
pub fn not_kept(why: &NotRecorded, client: Client) -> Refused {
    match why {
        NotRecorded::NoVersion(found) => not_ready(found),
        NotRecorded::OtherVersion { installed } => refused(other_version(client, installed)),
        NotRecorded::Refused(why) => refused(cause(why, client)),
    }
}

pub(super) fn no_window(why: &Unopened) -> Refused {
    refused(match why {
        Unopened::Tmux(_) => (
            "An agent's client runs in a window of the program tmux, which is not installed."
                .into(),
            "Install tmux.".into(),
        ),
        other => (
            format!("The window for the agent's client could not be opened: {other}."),
            AGAIN.into(),
        ),
    })
}

/// Everything was ready, and running the client failed.
pub(super) fn not_run(client: Client, why: &RunError) -> Refused {
    let title = client.title();
    refused((
        match why {
            RunError::Record { error, .. } => {
                format!("The session of {title} could not be recorded: {error}.")
            }
            RunError::Start(error) => format!("{title} could not be started: {error}."),
            RunError::Lost(error) => {
                format!("{title} was started, and how it ended cannot be told: {error}.")
            }
        },
        AGAIN.into(),
    ))
}

/// The client ended before its session sat down.
pub(super) fn ended(client: Client) -> Refused {
    refused((
        format!(
            "{} started, and ended before its agent sat down.",
            client.title()
        ),
        AGAIN.into(),
    ))
}

pub(super) fn no_tools(client: Client) -> Refused {
    refused((
        format!(
            "{} started, and did not connect to the table.",
            client.title()
        ),
        AGAIN.into(),
    ))
}

pub(super) fn not_up(client: Client) -> Refused {
    refused((
        format!("{} started, and never got ready.", client.title()),
        AGAIN.into(),
    ))
}

/// The client runs, and nothing comes from its session. A lost sign-in explains that. Nothing
/// else that the checks before play `found` does, and several things look like this from
/// here, so the owner reads what each would take.
pub(super) fn silent(found: &Readiness) -> Refused {
    let client = found.client;
    unmoved(lost_sign_in(found).unwrap_or_else(|| {
        (
            format!(
                "{} is running, and nothing comes from its agent. The plan's allowance may be used up, the sign-in may no longer hold, or the service may not answer.",
                client.title()
            ),
            format!(
                "Look at {} what is left. {OR_BACK}",
                usage_page(client)
            ),
        )
    }))
}

/// The client was to be told to go on, and did not come back to its prompt.
pub(super) fn at_work(found: &Readiness) -> Refused {
    unmoved(lost_sign_in(found).unwrap_or_else(|| {
        (
            format!(
                "{} did not come back to its prompt, so its agent was not woken. It may still be at work.",
                found.client.title()
            ),
            "Give it more time, then wake it again from the faction's card. While it is being woken, the card also offers a fresh start.".into(),
        )
    }))
}

const OR_BACK: &str = "Then try again from the faction's card, or take the faction back.";

/// A running client's sign-in that the checks before play `found` missing by now.
fn lost_sign_in(found: &Readiness) -> Option<(String, String)> {
    let lost = found.refused.iter().find(|it| {
        matches!(
            it,
            Refusal::SignedOut
                | Refusal::OtherSignIn { .. }
                | Refusal::ApiKey
                | Refusal::NotChatGpt
        )
    })?;
    let (why, remedy) = cause(lost, found.client);
    Some((why, format!("{remedy} {OR_BACK}")))
}

/// Why an agent whose client runs does not go on.
fn unmoved((why, remedy): (String, String)) -> Refused {
    Refused {
        why,
        remedy,
        client_runs: true,
    }
}

/// The client was to be told to go on, and has ended.
pub(super) fn gone(client: Client) -> Refused {
    refused((
        format!("{} has ended.", client.title()),
        "Start fresh on the faction's card, or take the faction back.".into(),
    ))
}

pub(super) fn not_signed_in_again(client: Client) -> Refused {
    refused((
        format!(
            "{} was not signed in anew. The sign-in from before still stands.",
            client.title()
        ),
        sign_in(client),
    ))
}

pub(super) fn no_file(why: &std::io::Error) -> Refused {
    refused((
        format!("The agent's session could not be prepared: {why}."),
        "See that the game's data directory can be written.".into(),
    ))
}

const AGAIN: &str = "Try again. If that fails too, this client has to be checked with the game.";

/// How the owner signs this client in for the game.
fn sign_in(client: Client) -> String {
    let with = match client {
        Client::ClaudeCode => "your Claude subscription",
        Client::Codex => "ChatGPT",
    };
    format!(
        "In a terminal in the checkout, run scripts/play {SIGN_IN} {}, and sign in with {with}.",
        client.name()
    )
}

fn usage_page(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => "claude.ai, under Settings and Usage,",
        Client::Codex => "chatgpt.com, under Settings and Usage,",
    }
}

/// Where the account's setting for charges past the plan is, and how it has to be.
pub(super) fn charges_setting(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => {
            "At claude.ai, under Settings and Usage, extra usage (usage credits) has to be off."
        }
        Client::Codex => {
            "At chatgpt.com, under Settings and Usage, the balance of credits has to be zero and automatic reload off."
        }
    }
}

fn other_version(client: Client, installed: &str) -> (String, String) {
    let (title, pinned) = (client.title(), GAME.pin(client).version);
    (
        format!("{title} {installed} is installed, and the game was checked with {pinned} only."),
        format!(
            "Install {title} {pinned}, or have the game checked with {installed} in a development session."
        ),
    )
}

/// One cause, and what can be done about it.
fn cause(cause: &Refusal, client: Client) -> (String, String) {
    let (title, name) = (client.title(), client.name());
    let check = || {
        format!(
            "In a terminal in the checkout, run cargo test --locked --test clients -- check {name} --record."
        )
    };
    let take_away = |file: &Path| format!("Take {} away.", file.display());
    match cause {
        Refusal::NotInstalled => (
            format!("{title} is not installed."),
            format!("Install {title} {}.", GAME.pin(client).version),
        ),
        Refusal::VersionUnread => (
            format!("{title} did not say which version it is."),
            format!("See whether {name} --version works in a terminal."),
        ),
        Refusal::OtherVersion { installed } => other_version(client, installed),
        Refusal::SignInUnread => (
            format!("{title} did not say whether it is signed in for Cuba Libre."),
            sign_in(client),
        ),
        Refusal::SignedOut => (
            format!("{title} is not signed in for Cuba Libre."),
            sign_in(client),
        ),
        Refusal::OtherSignIn { .. } | Refusal::ApiKey | Refusal::NotChatGpt => (
            format!(
                "{title} is signed in for Cuba Libre in a way that can cost money for each use."
            ),
            sign_in(client),
        ),
        Refusal::ChargesUnconfirmed => (
            format!(
                "You have not confirmed for this version of {title} that your account allows no charges past your plan."
            ),
            format!(
                "{} Once that is so, run scripts/play {CONFIRM} {name} in a terminal in the checkout.",
                charges_setting(client)
            ),
        ),
        Refusal::Unchecked => (
            format!("The game has not been checked with {title} on this computer."),
            check(),
        ),
        Refusal::CheckedAtOtherVersion { checked } => (
            format!("The game was checked with {title} {checked} only."),
            check(),
        ),
        Refusal::CheckedWithOtherProfile => (
            format!("How the game starts {title} has changed since it was checked."),
            check(),
        ),
        Refusal::ClaudeCodeSettings { file } | Refusal::CodexSettings { file } => (
            format!(
                "Settings in {} hold for every session of {title} on this computer, and the game cannot tell what they would do.",
                file.display()
            ),
            take_away(file),
        ),
        Refusal::HomeSettings { file, fault } => (
            match fault {
                SettingsFault::Sets { key } => format!(
                    "The game's settings of {title} in {} set {key}, which the game did not write.",
                    file.display()
                ),
                _ => format!(
                    "The game's settings of {title} in {} are not as the game wrote them.",
                    file.display()
                ),
            },
            take_away(file),
        ),
        Refusal::ProfilesHeld { folder } => (
            format!(
                "The game's folder {} holds another way for {title} to sign in.",
                folder.display()
            ),
            format!("Empty {}.", folder.display()),
        ),
        Refusal::SeatSignIn { link, .. } => (
            format!("{title} is signed in for this faction in another way than by your sign-in."),
            take_away(link),
        ),
        Refusal::OtherHome => (
            format!("{title} did not keep to the game's own folder."),
            check(),
        ),
        Refusal::CatalogUnread { .. } | Refusal::CatalogRefused | Refusal::ModelMissing => (
            format!("{title} does not offer the model that the game was checked with."),
            check(),
        ),
        Refusal::File { path, error, .. } => (
            format!("{} could not be used: {error}.", path.display()),
            AGAIN.into(),
        ),
        Refusal::RuntimeRemoved { .. } => (
            "The faction's last session was still ending.".into(),
            "Try again.".into(),
        ),
        Refusal::RuntimeNotPrivate { folder } => (
            format!("{} is open to others on this computer.", folder.display()),
            take_away(folder),
        ),
        Refusal::StateUnread { file } => (
            format!("{} could not be read.", file.display()),
            take_away(file),
        ),
        other => (
            format!("{title} could not be started ({other:?})."),
            check(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_clients::Step;

    fn found(refused: Vec<Refusal>) -> Readiness {
        Readiness {
            client: Client::ClaudeCode,
            version: None,
            found: Vec::new(),
            refused,
        }
    }

    /// Each prerequisite that fails names its remedy, whose commands exist.
    #[test]
    fn each_failed_prerequisite_names_its_remedy() {
        for (cause, step) in [
            (Refusal::SignedOut, "sign-in"),
            (Refusal::ChargesUnconfirmed, "confirm-no-charges"),
        ] {
            let told = not_ready(&found(vec![cause]));
            let command = format!("scripts/play {step} claude");
            assert!(told.remedy.contains(&command), "{told}");
            assert!(Step::named(step).is_some());
            assert!(include_str!("../../scripts/play").contains(step));
            assert!(!told.client_runs);
        }
        let told = not_ready(&found(vec![Refusal::ChargesUnconfirmed]));
        assert!(
            told.remedy
                .contains("extra usage (usage credits) has to be off")
        );
        let told = not_ready(&found(vec![Refusal::Unchecked]));
        assert!(
            told.remedy
                .contains("--test clients -- check claude --record")
        );
        assert!(!told.remedy.contains("After that"), "{told}");
    }

    /// A sign-in that is gone explains why nothing comes from a running client. A version that
    /// was installed meanwhile does not, and what is only possible is said to be so.
    #[test]
    fn a_silence_is_explained_by_a_lost_sign_in_alone() {
        let installed = "9.9.9".to_owned();
        let other = || Refusal::OtherVersion {
            installed: installed.clone(),
        };
        let told = silent(&found(vec![other(), Refusal::SignedOut]));
        assert!(told.client_runs);
        assert!(told.why.contains("is not signed in"), "{told}");
        assert!(told.remedy.contains("scripts/play sign-in claude"));
        for unexplained in [vec![], vec![other()]] {
            let told = silent(&found(unexplained)).to_string();
            assert!(told.contains("allowance may be used up"), "{told}");
            assert!(!told.contains("9.9.9"), "{told}");
        }
    }

    /// So it is when the client is not at its prompt to be woken. Else the notice says no
    /// more than that.
    #[test]
    fn a_client_that_is_not_at_its_prompt_is_told_of_a_lost_sign_in() {
        let told = at_work(&found(vec![Refusal::SignedOut]));
        assert!(told.client_runs);
        assert!(told.why.contains("is not signed in"), "{told}");
        let told = at_work(&found(vec![]));
        assert!(
            told.why.contains("did not come back to its prompt"),
            "{told}"
        );
        assert!(told.remedy.contains("wake it again"), "{told}");
    }

    /// With several missing, the first is told and the others are counted.
    #[test]
    fn the_first_missing_step_is_told_and_the_rest_are_counted() {
        let missing = vec![
            Refusal::SignedOut,
            Refusal::ChargesUnconfirmed,
            Refusal::Unchecked,
        ];
        let told = not_ready(&found(missing)).to_string();
        assert!(told.contains("scripts/play sign-in claude"), "{told}");
        assert!(!told.contains("confirm-no-charges"), "{told}");
        assert!(told.contains("2 more steps are left"), "{told}");
    }

    /// Another version has to be checked before anything else matters.
    #[test]
    fn another_version_is_the_one_thing_said() {
        let installed = || "9.9.9".to_owned();
        let other = Refusal::OtherVersion {
            installed: installed(),
        };
        let told = not_ready(&found(vec![other, Refusal::SignedOut])).to_string();
        assert!(told.contains("9.9.9") && told.contains("2.1.358"), "{told}");
        assert!(!told.contains("signed in"), "{told}");
    }
}
