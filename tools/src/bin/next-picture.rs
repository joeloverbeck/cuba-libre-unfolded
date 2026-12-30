//! Hands the owner one request for a Gemini picture at a time and files what they download
//! (docs/agents/art-tools.md, "Ordering pictures from Gemini"). The tool is the family's. This
//! names the game and says where its requests are: outside the repository, so that every
//! checkout sees the same ones and the pictures stay out of Git.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(home) = std::env::home_dir() else {
        eprintln!("Error: this computer names no home folder for you");
        return ExitCode::FAILURE;
    };
    let requests = home.join(".local/share/cuba-libre-unfolded-pictures");
    unfolded_drawing_requests::run("Cuba Libre Unfolded", &requests)
}
