use std::collections::{HashMap, HashSet};
use crate::alliance_selection::simulate_alliance_selection;
use crate::districts::{calculate_district_points, SeasonRecord, SingleEventResult};
use crate::event::{EventData, EventType};
use crate::matches::{simulate_double_elimination_bracket, simulate_quals_match};
use crate::quals_schedule::generate_quals_schedule;
use crate::rankings::Rankings;
use crate::team::{TeamData, TeamNumber, TeamStats};
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
pub struct SeasonSimulation {
    pub team_data: HashMap<TeamNumber, TeamData>,
    pub team_stats: HashMap<TeamNumber, TeamStats>,
    pub event_data: HashMap<String, EventData>,
    pub iterations: u32,
}

impl SeasonSimulation {
    pub fn new(teams: Vec<TeamData>, local_events: Vec<EventData>) -> Self {
        Self {
            team_data: teams.into_iter().map(|team| (team.team_number, team)).collect(),
            team_stats: HashMap::new(),
            event_data: local_events
                .into_iter()
                .map(|event| (event.name.clone(), event))
                .collect(),
            iterations: 0,
        }
    }

    pub fn generate_team_stats(&mut self) {
        if self.team_stats.is_empty() && !self.team_data.is_empty() {
            for (team_number, team_data) in &self.team_data {
                let team_stats = TeamStats::new(team_data);
                self.team_stats.insert(*team_number, team_stats);
            }
        }

        for (team_number, team_data) in &self.team_data {
            self.team_stats
                .get_mut(team_number)
                .unwrap()
                .generate_from_data(team_data);
        }
    }

    pub fn simulate_event(&self, event_name: &str) -> SingleEventResult {
        let event_data = self.event_data.get(event_name).expect("Event not found");

        let matches_per_team = match event_data.event_type {
            EventType::DistrictEvent | EventType::DistrictChampionship => 12,
            _ => 10,
        };

        let quals_schedule = generate_quals_schedule(&event_data.teams, matches_per_team);
        let mut rankings = Rankings::new();
        let mut quals_results = Vec::new();

        for match_teams in &quals_schedule {
            let (a1_rps, a2_rps) = simulate_quals_match(match_teams.0, match_teams.1, &self.team_stats);
            rankings.record_match(match_teams.0, a1_rps);
            rankings.record_match(match_teams.1, a2_rps);
            quals_results.push((a1_rps, a2_rps));
        }

        rankings.calculate_rankings();
        let alliances = simulate_alliance_selection(&rankings.rankings, &self.team_stats);

        let (playoff_finishes_map, playoff_matches) =
            simulate_double_elimination_bracket(&alliances, &self.team_stats);

        let mut team_playoff_finishes = HashMap::new();
        for (a_idx, alliance) in alliances.iter().enumerate() {
            let finish = *playoff_finishes_map.get(&a_idx).unwrap();
            for &team in alliance {
                team_playoff_finishes.insert(team, finish);
            }
        }

        SingleEventResult {
            quals_schedule,
            quals_results,
            ranks: rankings.ranks,
            alliances,
            playoff_matches,
            playoff_finishes: team_playoff_finishes,
        }
    }

    pub fn simulate_norcal_iteration(
        &mut self,
        dcmp_capacity: usize,
        cmp_allocation: usize,
        norcal_teams: &HashSet<TeamNumber>, // <- NEW PARAMETER
    ) -> SeasonRecord {
        let mut season_points: HashMap<TeamNumber, u32> = HashMap::new();
        let mut events_played: HashMap<TeamNumber, u8> = HashMap::new();

        let district_events: Vec<String> = self
            .event_data
            .iter()
            .filter(|(_, data)| data.event_type == EventType::DistrictEvent)
            .map(|(name, _)| name.clone())
            .collect();

        for event_name in &district_events {
            let result = self.simulate_event(event_name);
            let num_teams = result.ranks.len() as u8;

            for (&team, &rank) in &result.ranks {
                // NEW: Ignore any team that is not a NorCal team
                if !norcal_teams.contains(&team) {
                    continue; 
                }

                let play_count = events_played.entry(team).or_insert(0);
                *play_count += 1;

                if *play_count <= 2 {
                    let mut alliance_placement = None;
                    for (a_idx, alliance) in result.alliances.iter().enumerate() {
                        if let Some(pick_idx) = alliance.iter().position(|&t| t == team) {
                            alliance_placement = Some(((a_idx + 1) as u8, pick_idx as u8));
                            break;
                        }
                    }

                    let playoff_finish = *result.playoff_finishes.get(&team).unwrap_or(&8);
                    let points = calculate_district_points(
                        rank,
                        num_teams,
                        alliance_placement,
                        playoff_finish,
                        1, 
                    );
                    *season_points.entry(team).or_insert(0) += points;
                }
            }
        }

        // 2. Determine DCMP Qualifiers
        let mut ranked_teams: Vec<_> = season_points.iter().collect();
        ranked_teams.sort_by(|a, b| b.1.cmp(a.1));

        let dcmp_teams: Vec<TeamNumber> = ranked_teams
            .into_iter()
            .take(dcmp_capacity)
            .map(|(&team, _)| team)
            .collect();

        // 3. NorCal DCMP (Simulate and save full match data)
        let dcmp_name = "2027_norcal_dcmp".to_string();
        self.event_data.insert(
            dcmp_name.clone(),
            EventData::new(
                dcmp_name.clone(),
                dcmp_teams.clone(),
                EventType::DistrictChampionship,
            ),
        );

        let dcmp_result = self.simulate_event(&dcmp_name);
        let num_dcmp_teams = dcmp_teams.len() as u8;

        for team in dcmp_teams {
            let rank = *dcmp_result.ranks.get(&team).unwrap();
            let mut alliance_placement = None;
            for (a_idx, alliance) in dcmp_result.alliances.iter().enumerate() {
                if let Some(pick_idx) = alliance.iter().position(|&t| t == team) {
                    alliance_placement = Some(((a_idx + 1) as u8, pick_idx as u8));
                    break;
                }
            }

            let playoff_finish = *dcmp_result.playoff_finishes.get(&team).unwrap_or(&8);
            let points = calculate_district_points(
                rank,
                num_dcmp_teams,
                alliance_placement,
                playoff_finish,
                3, // 3x Multiplier for DCMP
            );
            *season_points.entry(team).or_insert(0) += points;
        }

        // 4. CMP Qualifiers
        let mut final_rankings: Vec<_> = season_points.iter().collect();
        final_rankings.sort_by(|a, b| b.1.cmp(a.1));

        let cmp_qualifiers = final_rankings
            .into_iter()
            .take(cmp_allocation)
            .map(|(&team, _)| team)
            .collect();

        self.iterations += 1;

        SeasonRecord {
            dcmp_result,
            season_points,
            cmp_qualifiers,
        }
    }

    pub fn get_iterations(&self) -> u32 {
        self.iterations
    }
}