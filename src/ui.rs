use crate::game::Choice;

pub fn print_header(rounds: u32) {
    println!();
    println!("==================================================");
    println!(" ROCK • PAPER • SCISSORS — IPC PROCESS EDITION");
    println!("==================================================");
    println!(" Players : 3 child processes");
    println!(" Rounds  : {rounds}");
    println!(" IPC     : stdin/stdout pipes");
    println!("==================================================");
}

pub fn print_round_summary(
    round: u32,
    total_rounds: u32,
    choices: [Choice; 3],
    round_scores: [u32; 3],
    totals: [u32; 3],
) {
    println!();
    println!("Round {round} / {total_rounds}");
    println!("--------------------------------------------------");
    println!(" Player 1 : {}", choices[0]);
    println!(" Player 2 : {}", choices[1]);
    println!(" Player 3 : {}", choices[2]);
    println!();
    println!(" Round points");
    println!(
        "   P1: +{}   P2: +{}   P3: +{}",
        round_scores[0], round_scores[1], round_scores[2]
    );
    println!();
    println!(" Standings");
    println!(
        "   P1: {}    P2: {}    P3: {}",
        totals[0], totals[1], totals[2]
    );
    println!("--------------------------------------------------");
}

pub fn print_final_summary(totals: [u32; 3]) {
    println!();
    println!("==================================================");
    println!(" FINAL RESULTS");
    println!("==================================================");
    println!(" Player 1 : {}", totals[0]);
    println!(" Player 2 : {}", totals[1]);
    println!(" Player 3 : {}", totals[2]);
    println!();
    println!(" Winner   : {}", winner_text(totals));
    println!("==================================================");
}

fn winner_text(totals: [u32; 3]) -> String {
    let max_score = totals.iter().copied().max().unwrap_or(0);

    let winners: Vec<usize> = totals
        .iter()
        .enumerate()
        .filter_map(|(idx, &score)| if score == max_score { Some(idx + 1) } else { None })
        .collect();

    if winners.len() == 3 {
        return "Draw between Player 1, Player 2 and Player 3".to_string();
    }

    if winners.len() == 2 {
        return format!("Draw between Player {} and Player {}", winners[0], winners[1]);
    }

    format!("Player {}", winners[0])
}