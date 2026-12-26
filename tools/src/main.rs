//! `cuba-dev`: this repository's development commands, apart from the game's own programs
//! (docs/adr/0005-development-commands-live-in-their-own-crate.md). `scripts/check` runs both.
use anyhow::{Result, bail};
use unfolded_dev_tools::{bevy_version, shared_pins};

const USAGE: &str = "Usage: cuba-dev shared-pins MANIFEST ...
       cuba-dev bevy-version LOCKFILE
       cuba-dev -h | --help

shared-pins: unfolded-tabletop's shared check that every MANIFEST pins that repository, its wgpu-hal patch included, at one full revision. Exits 0 when it passes, 1 when it refuses, 2 when a MANIFEST cannot be read or none is given.

bevy-version: unfolded-tabletop's shared check that LOCKFILE holds one Bevy version and one wgpu version, with unfolded-tabletop's wgpu-hal patch. Exits 0 when it passes, 1 when it refuses, 2 when LOCKFILE cannot be read.";

/// Each shared check prints its own summary or report and chooses its status.
fn run(args: &[String]) -> Result<u8> {
    match args {
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            Ok(0)
        }
        [command, manifests @ ..] if command == "shared-pins" => {
            Ok(shared_pins::run(shared_pins::Args {
                manifests: manifests.iter().map(Into::into).collect(),
            }))
        }
        [command, lockfile] if command == "bevy-version" => {
            Ok(bevy_version::run(bevy_version::Args {
                lockfile: lockfile.into(),
            }))
        }
        _ => bail!("{USAGE}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(status) => std::process::exit(status.into()),
        Err(e) => {
            eprintln!("cuba-dev: {e:#}");
            std::process::exit(1);
        }
    }
}
