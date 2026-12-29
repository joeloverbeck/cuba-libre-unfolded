//! What the owner does once for each client, in a terminal: sign the game in, and confirm
//! that the account allows no charges past the plan. The game has homes of its own for the
//! clients, so neither changes how the owner uses them otherwise.

use super::launch::data;
use super::official::launcher;
use super::why::{self, Refused};
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;
use unfolded_client_launch::{Client, Found, Readiness, Refusal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    SignIn,
    ConfirmNoCharges,
}

impl Step {
    /// The step that the command `word` takes.
    pub fn named(word: &str) -> Option<Self> {
        match word {
            why::SIGN_IN => Some(Self::SignIn),
            why::CONFIRM => Some(Self::ConfirmNoCharges),
            _ => None,
        }
    }

    /// Take it for `client`, whose home is in the game's `data` directory.
    pub fn take(self, client: Client, data: &Path) -> Result<String, Refused> {
        match self {
            Self::SignIn => sign_in(client, data),
            Self::ConfirmNoCharges => confirm_no_charges(client, data),
        }
    }
}

/// Take the step that `words` name, as `scripts/play` passes them on, and say in the terminal
/// what came of it. Nothing of the window starts for it.
pub fn take_step(words: &[String]) -> Option<Result<(), String>> {
    let [step, client] = words else {
        return None;
    };
    let step = Step::named(step)?;
    let client = Client::named(client).ok_or("name claude or codex".to_owned());
    Some(client.and_then(|client| {
        let done = step.take(client, &data()?).map_err(|why| why.to_string())?;
        println!("{done}");
        Ok(())
    }))
}

/// Run the client's own way to sign in, in this terminal. A client that is signed in too is
/// asked again, since a sign-in can stop to hold without the client's knowing.
fn sign_in(client: Client, data: &Path) -> Result<String, Refused> {
    let launcher = launcher(data);
    let before = launcher.readiness(client);
    let cannot_run = |it: &Refusal| {
        matches!(
            it,
            Refusal::NotInstalled | Refusal::VersionUnread | Refusal::OtherVersion { .. }
        )
    };
    if before.refused.iter().any(cannot_run) {
        return Err(why::not_ready(&before));
    }
    let sign_in = launcher.machine.sign_in(client);
    let [program, arguments @ ..] = sign_in.command else {
        unreachable!("a command has a program")
    };
    let ran = Command::new(program)
        .args(arguments)
        .env(sign_in.variable, sign_in.home)
        .status();
    let after = launcher.readiness(client);
    if !signed_in(&after) {
        return Err(why::not_ready(&after));
    }
    match ran {
        Ok(ran) if ran.success() => {
            let done = format!("{} is signed in for Cuba Libre.", client.title());
            Ok(match after.ready() {
                true => done,
                false => format!("{done} What is left: {}", why::not_ready(&after)),
            })
        }
        _ => Err(why::not_signed_in_again(client)),
    }
}

fn signed_in(found: &Readiness) -> bool {
    let mut found = found.found.iter();
    found.any(|it| matches!(it, Found::SignedIn { .. }))
}

/// Keep the owner's word that the client's account allows no charges past the plan, for the
/// version that is installed now.
fn confirm_no_charges(client: Client, data: &Path) -> Result<String, Refused> {
    let version = launcher(data)
        .confirm_no_charges(client, SystemTime::now())
        .map_err(|error| why::not_kept(&error, client))?;
    Ok(format!(
        "Noted for {} {version}: your account allows no charges past your plan. {} If you ever change that, change it back before you play.",
        client.title(),
        why::charges_setting(client)
    ))
}
