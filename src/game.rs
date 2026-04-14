use rand::Rng;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Rock,
    Paper,
    Scissors,
}

impl Choice {
    pub fn random<R: Rng + ?Sized>(rng: &mut R) -> Self {
        match rng.random_range(0..3) {
            0 => Self::Rock,
            1 => Self::Paper,
            _ => Self::Scissors,
        }
    }

    pub fn beats(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Rock, Self::Scissors)
                | (Self::Paper, Self::Rock)
                | (Self::Scissors, Self::Paper)
        )
    }

    pub fn as_string(self) -> &'static str {
        match self {
            Self::Rock => "ROCK",
            Self::Paper => "PAPER",
            Self::Scissors => "SCISSORS",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ROCK" => Some(Self::Rock),
            "PAPER" => Some(Self::Paper),
            "SCISSORS" => Some(Self::Scissors),
            _ => None,
        }
    }
}

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rock => write!(f, "Rock"),
            Self::Paper => write!(f, "Paper"),
            Self::Scissors => write!(f, "Scissors"),
        }
    }
}

pub fn evaluate_round(choices: [Choice; 3]) -> [u32; 3] {
    let [a, b, c] = choices;

    if a == b && b == c {
        return [0, 0, 0];
    }

    let mut scores = [0_u32; 3];
    let players = [a, b, c];

    for i in 0..3 {
        let mut wins = 0;
        for j in 0..3 {
            if i != j && players[i].beats(players[j]) {
                wins += 1;
            }
        }

        if wins == 2 {
            scores[i] = 2;
        }
    }

    if scores != [0, 0, 0] {
        return scores;
    }

    for i in 0..3 {
        let same_count = players
            .iter()
            .filter(|&&choice| choice == players[i])
            .count();

        if same_count == 2 {
            let beats_third = (0..3)
                .filter(|&j| players[j] != players[i])
                .all(|j| players[i].beats(players[j]));

            if beats_third {
                scores[i] = 1;
            }
        }
    }

    scores
}