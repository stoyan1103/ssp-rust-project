#[derive(Debug, Default)]
pub struct Scoreboard {
    totals: [u32; 3],
}

impl Scoreboard {
    pub fn new() -> Self {
        Self { totals: [0; 3] }
    }

    pub fn apply_round(&mut self, round_scores: [u32; 3]) {
        for (total, round_score) in self.totals.iter_mut().zip(round_scores) {
            *total += round_score;
        }
    }

    pub fn totals(&self) -> [u32; 3] {
        self.totals
    }
}