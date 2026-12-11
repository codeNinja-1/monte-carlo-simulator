use crate::team::TeamNumber;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Rankings {
    pub ranking_points: HashMap<TeamNumber, u8>,
    pub matches_played: HashMap<TeamNumber, u8>,
    pub ranking_score: HashMap<TeamNumber, f64>,
    pub rankings: Vec<TeamNumber>,
    pub ranks: HashMap<TeamNumber, u8>,
}

impl Rankings {
    pub fn new() -> Self {
        Self {
            ranking_points: HashMap::new(),
            matches_played: HashMap::new(),
            ranking_score: HashMap::new(),
            rankings: Vec::new(),
            ranks: HashMap::new(),
        }
    }

    pub fn record_match(&mut self, alliance: (TeamNumber, TeamNumber, TeamNumber), rps: u8) {
        for &team in &[alliance.0, alliance.1, alliance.2] {
            *self.ranking_points.entry(team).or_insert(0) += rps;
            *self.matches_played.entry(team).or_insert(0) += 1;
            self.ranking_score.insert(team, *self.ranking_points.get(&team).unwrap() as f64 / *self.matches_played.get(&team).unwrap() as f64);
        }
    }

    pub fn calculate_rankings(&mut self) {
        let mut teams: Vec<_> = self.ranking_score.iter().collect();
        teams.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
        self.rankings = teams.iter().map(|(team, _)| **team).collect();
        for (rank, &team) in self.rankings.iter().enumerate() {
            self.ranks.insert(team, (rank + 1) as u8);
        }
    }
}