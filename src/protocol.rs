use crate::game::Choice;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentCommand {
    StartRound(u32),
    Terminate
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerResponse {
    pub player_id: u8,
    pub round: u32,
    pub choice: Choice,
}

impl ParentCommand {
    pub fn serialize(self) -> String {
        match self {
            Self::StartRound(round) => format!("START {}\n", round),
            Self::Terminate => "TERM\n".to_string(),
        }
    }

    pub fn parse(line: &str) -> Option<Self> {
        let trimmed = line.trim();

        if trimmed == "TERM" {
            return Some(Self::Terminate);
        }

        let mut parts = trimmed.split_whitespace();
        match (parts.next(), parts.next(), parts.next()) {
            (Some("START"), Some(round), None) => {
                let round = round.parse::<u32>().ok()?;
                Some(Self::StartRound(round))
            }
            _ => None,
        }
    }
}

impl PlayerResponse {
    pub fn serialize(self) -> String {
        format!(
            "CHOICE {} {} {}\n",
            self.player_id,
            self.round,
            self.choice.as_string()
        )
    }

    pub fn parse(line: &str) -> Option<Self> {
        let trimmed = line.trim();
        let mut parts = trimmed.split_whitespace();

        match (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next()
        ) {
            (Some("CHOICE"), Some(player_id), Some(round), Some(choice), None) => {
                let player_id = player_id.parse::<u8>().ok()?;
                let round = round.parse::<u32>().ok()?;
                let choice = Choice::parse(choice)?;

                Some(Self {
                    player_id,
                    round,
                    choice,
                })
            }
            _ => None,
        }
    }
}