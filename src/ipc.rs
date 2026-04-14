use crate::game::{self, Choice};
use crate::protocol::{ParentCommand, PlayerResponse};
use crate::score::Scoreboard;
use crate::ui;

use rand::rng;
use std::env;
use std::error::Error;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct ChildProcess {
    player_id: u8,
    child: Child,
    writer: BufWriter<ChildStdin>,
    reader: BufReader<ChildStdout>,
}

impl ChildProcess {
    fn spawn(player_id: u8) -> Result<Self, Box<dyn Error>> {
        let current_exe = env::current_exe()?;

        let mut child = Command::new(current_exe)
            .arg("--child")
            .arg(player_id.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;

        let child_stdin = child
            .stdin
            .take()
            .ok_or("failed to open child stdin pipe")?;

        let child_stdout = child
            .stdout
            .take()
            .ok_or("failed to open child stdout pipe")?;

        Ok(Self {
            player_id,
            child,
            writer: BufWriter::new(child_stdin),
            reader: BufReader::new(child_stdout),
        })
    }

    fn send_command(&mut self, command: ParentCommand) -> Result<(), Box<dyn Error>> {
        let serialized_command = command.serialize();
        self.writer.write_all(serialized_command.as_bytes())?;
        self.writer.flush()?;
        Ok(())
    }

    fn read_response(&mut self) -> Result<PlayerResponse, Box<dyn Error>> {
        let mut line = String::new();
        let bytes_read = self.reader.read_line(&mut line)?;

        if bytes_read == 0 {
            return Err(format!(
                "child process for player {} closed stdout unexpectedly",
                self.player_id
            )
                .into());
        }

        let response = PlayerResponse::parse(&line).ok_or_else(|| {
            format!(
                "invalid response from child process for player {}: {:?}",
                self.player_id, line
            )
        })?;

        Ok(response)
    }

    fn wait_for_exit(&mut self) -> Result<(), Box<dyn Error>> {
        let status = self.child.wait()?;
        if !status.success() {
            return Err(format!(
                "child process for player {} exited with status {}",
                self.player_id, status
            )
                .into());
        }

        Ok(())
    }
}

pub fn run_parent(rounds: u32) -> Result<(), Box<dyn Error>> {
    let mut scoreboard = Scoreboard::new();
    let mut children = vec![
        ChildProcess::spawn(1)?,
        ChildProcess::spawn(2)?,
        ChildProcess::spawn(3)?,
    ];

    ui::print_header(rounds);

    for round in 1..=rounds {
        for child in &mut children {
            child.send_command(ParentCommand::StartRound(round))?;
        }

        let mut choices: [Option<Choice>; 3] = [None, None, None];

        for child in &mut children {
            let response = child.read_response()?;
            validate_response(response, round)?;

            let index = usize::from(response.player_id - 1);

            if choices[index].is_some() {
                return Err(format!(
                    "duplicate response from player {} in round {}",
                    response.player_id, round
                )
                    .into());
            }

            choices[index] = Some(response.choice);
        }

        let resolved_choices = [
            choices[0].ok_or("missing response from player 1")?,
            choices[1].ok_or("missing response from player 2")?,
            choices[2].ok_or("missing response from player 3")?,
        ];

        let round_scores = game::evaluate_round(resolved_choices);
        scoreboard.apply_round(round_scores);

        ui::print_round_summary(
            round,
            rounds,
            resolved_choices,
            round_scores,
            scoreboard.totals(),
        );
    }

    for child in &mut children {
        child.send_command(ParentCommand::Terminate)?;
    }

    for child in &mut children {
        child.wait_for_exit()?;
    }

    ui::print_final_summary(scoreboard.totals());

    Ok(())
}

pub fn run_child(player_id: u8) -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin();
    let stdout = io::stdout();

    let mut reader = BufReader::new(stdin.lock());
    let mut writer = BufWriter::new(stdout.lock());
    let mut rng = rng();

    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line)?;

        if bytes_read == 0 {
            return Err(format!(
                "child {}: parent closed input stream unexpectedly",
                player_id
            )
                .into());
        }

        let command = ParentCommand::parse(&line)
            .ok_or_else(|| format!("child {}: invalid command: {:?}", player_id, line))?;

        match command {
            ParentCommand::StartRound(round) => {
                let choice = Choice::random(&mut rng);

                let response = PlayerResponse {
                    player_id,
                    round,
                    choice,
                };

                let serialized_response = response.serialize();
                writer.write_all(serialized_response.as_bytes())?;
                writer.flush()?;
            }
            ParentCommand::Terminate => {
                break;
            }
        }
    }

    Ok(())
}

fn validate_response(
    response: PlayerResponse,
    expected_round: u32,
) -> Result<(), Box<dyn Error>> {
    if !(1..=3).contains(&response.player_id) {
        return Err(format!("invalid player ID in response: {}", response.player_id).into());
    }

    if response.round != expected_round {
        return Err(format!(
            "invalid round in response from player {}: expected {}, got {}",
            response.player_id, expected_round, response.round
        )
            .into());
    }

    Ok(())
}