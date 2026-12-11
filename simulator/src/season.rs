
use crate::alliance_selection::simulate_alliance_selection;
use crate::quals_schedule::generate_quals_schedule;
use crate::team::{TeamNumber, TeamData, TeamStats};
use crate::event::{EventResults, EventData, EventType};
use crate::rankings::Rankings;
use crate::matches::simulate_quals_match;
use crate::matches::simulate_double_elimination_bracket;
use std::collections::HashMap;

#[derive(Debug)]
pub struct SeasonSimulation {
    pub team_data: HashMap<TeamNumber, TeamData>,
    pub team_stats: HashMap<TeamNumber, TeamStats>,
    pub event_data: HashMap<String, EventData>,
    pub event_results: HashMap<String, EventResults>,
    pub iterations: u32,
}

impl SeasonSimulation {
    pub fn new(teams: Vec<TeamData>, local_events: Vec<EventData>) -> Self {
        Self {
            team_data: teams.into_iter().map(|team| (team.team_number, team)).collect(),
            team_stats: HashMap::new(),
            event_data: local_events.into_iter().map(|event| (event.name.clone(), event)).collect(),
            event_results: HashMap::new(),
            iterations: 0,
        }
    }

    fn generate_team_stats(&mut self) {
        if self.team_stats.is_empty() && !self.team_data.is_empty() {
            for (team_number, team_data) in &self.team_data {
                let team_stats = TeamStats::new(team_data);
                self.team_stats.insert(*team_number, team_stats);
            }
        }

        for (team_number, team_data) in &self.team_data {
            self.team_stats.get_mut(team_number).unwrap().generate_from_data(team_data);
        }
    }

    fn simulate_event(&mut self, event_name: &str) {
        let event_data = self.event_data.get(event_name).unwrap();
        let mut event_results = EventResults::new();

        if event_data.event_type != EventType::Einstein {
            let quals_schedule = generate_quals_schedule(
                &event_data.teams,
                match event_data.event_type {
                    EventType::DistrictEvent => 12,
                    EventType::Regional => 10,
                    EventType::DistrictChampionship => 12,
                    EventType::ChampionshipDivision => 10,
                    _ => panic!("Unexpected event type when calculating quals matches per team: {:?}", event_data.event_type),
                }
            );

            let mut rankings = Rankings::new();

            for match_teams in quals_schedule {
                let (a1_rps, a2_rps) = simulate_quals_match(match_teams.0, match_teams.1, &self.team_stats);

                rankings.record_match(match_teams.0, a1_rps);
                rankings.record_match(match_teams.1, a2_rps);
            }

            rankings.calculate_rankings();

            let alliances = simulate_alliance_selection(&rankings.rankings, &self.team_stats);

        for (alliance_idx, alliance) in alliances.iter().enumerate() {
            let alliance_number = (alliance_idx + 1) as u8;
            for (pick_idx, &team) in alliance.iter().enumerate() {
            event_results.pick_distribution.insert((team, pick_idx as u8), 1.0);
            event_results.playoff_distribution.insert((team, alliance_number), 1.0);
            }
        }

        let playoff_finishes = simulate_double_elimination_bracket(&alliances, &self.team_stats);
            
            for (alliance_idx, alliance) in alliances.iter().enumerate() {
                let finish_rank = playoff_finishes.get(&alliance_idx).unwrap();
                
                for (pick_idx, &team) in alliance.iter().enumerate() {
                    event_results.pick_distribution.insert((team, pick_idx as u8), 1.0);
                    event_results.playoff_distribution.insert((team, *finish_rank), 1.0);
                }
            }
            
            event_results.set_rankings(rankings);

            event_results.set_rankings(rankings);
        } else {
            panic!("Einstein is not yet supported");
        }

        self.event_results.entry(event_name.to_string())
            .and_modify(|e| e.add(&event_results))
            .or_insert(event_results);
    }

    pub fn simulate_season(&mut self) {
        self.generate_team_stats();

        let event_keys: Vec<String> = self.event_data.keys().cloned().collect();

        for event_name in event_keys {
            let event_type = self.event_data.get(&event_name).unwrap().event_type;
            if event_type == EventType::Einstein || event_type == EventType::ChampionshipDivision || event_type == EventType::DistrictChampionship {
                continue;
            }
    
            self.simulate_event(&event_name);
        }

        self.iterations += 1;
    }

    pub fn get_iterations(&self) -> u32 {
        self.iterations
    }
}