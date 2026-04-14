mod game;
mod ipc;
mod protocol;
mod score;
mod ui;

use std::env;
use std::error::Error;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    match args.as_slice() {
        [_program, rounds] => {
            let rounds = parse_rounds(rounds)?;
            ipc::run_parent(rounds)
        }
        [_program, flag, player_id] if flag == "--child" => {
            let player_id = parse_player_id(player_id)?;
            ipc::run_child(player_id)
        }
        [program, ..] => {
            eprintln!("Usage:");
            eprintln!("  {program} <rounds>");
            eprintln!("  {program} --child <player_id>");
            Err("invalid arguments".into())
        }
        [] => Err("failed to read process arguments".into()),
    }
}

fn parse_rounds(value: &str) -> Result<u32, Box<dyn Error>> {
    let rounds = value.parse::<u32>()?;
    if rounds == 0 {
        return Err("rounds must be greater than 0".into());
    }
    Ok(rounds)
}

fn parse_player_id(value: &str) -> Result<u8, Box<dyn Error>> {
    let player_id = value.parse::<u8>()?;
    if !(1..=3).contains(&player_id) {
        return Err("player_id must be between 1 and 3".into());
    }
    Ok(player_id)
}