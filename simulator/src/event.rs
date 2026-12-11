use crate::{rankings::Rankings, team::TeamNumber};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy, Serialize, Deserialize)]
pub enum EventType {
    DistrictEvent,
    Regional,
    DistrictChampionship,
    ChampionshipDivision,
    Einstein
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventData {
    pub name: String,
    pub teams: Vec<TeamNumber>,
    pub event_type: EventType,
}

impl EventData {
    pub fn new(name: String, teams: Vec<TeamNumber>, event_type: EventType) -> Self {
        Self { name, teams, event_type }
    }
}

#[derive(Debug, Clone)]
pub struct EventResults {
    pub team_distribution: HashMap<TeamNumber, f64>,
    pub rank_distribution: HashMap<(TeamNumber, u8), f64>,
    pub ranking_score_distribution: HashMap<(TeamNumber, u32), f64>,
    pub pick_distribution: HashMap<(TeamNumber, u8), f64>,
    pub playoff_distribution: HashMap<(TeamNumber, u8), f64>,
}

impl EventResults {
    pub fn new() -> Self {
        Self {
            team_distribution: HashMap::new(),
            rank_distribution: HashMap::new(),
            ranking_score_distribution: HashMap::new(),
            pick_distribution: HashMap::new(),
            playoff_distribution: HashMap::new(),
        }
    }

    pub fn set_rankings(&mut self, rankings: Rankings) {
        for (rank_index, team) in rankings.rankings.iter().enumerate() {
            self.rank_distribution.insert((*team, (rank_index + 1) as u8), 1.0);
        }
    }

    pub fn add(&mut self, other: &EventResults) {
        for (team, value) in &other.team_distribution {
            *self.team_distribution.entry(*team).or_insert(0.0) += *value;
        }
        for ((team, rank), value) in &other.rank_distribution {
            *self.rank_distribution.entry((*team, *rank)).or_insert(0.0) += *value;
        }
        for ((team, score), value) in &other.ranking_score_distribution {
            *self.ranking_score_distribution.entry((*team, *score)).or_insert(0.0) += *value;
        }
        for ((team, pick), value) in &other.pick_distribution {
            *self.pick_distribution.entry((*team, *pick)).or_insert(0.0) += *value;
        }
        for ((team, playoff), value) in &other.playoff_distribution {
            *self.playoff_distribution.entry((*team, *playoff)).or_insert(0.0) += *value;
        }
    }

    pub fn div(&mut self, divisor: f64) {
        for value in self.team_distribution.values_mut() {
            *value /= divisor;
        }
        for value in self.rank_distribution.values_mut() {
            *value /= divisor;
        }
        for value in self.ranking_score_distribution.values_mut() {
            *value /= divisor;
        }
        for value in self.pick_distribution.values_mut() {
            *value /= divisor;
        }
        for value in self.playoff_distribution.values_mut() {
            *value /= divisor;
        }
    }
}