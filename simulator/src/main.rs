mod alliance_selection;
mod districts;
mod event;
mod matches;
mod quals_schedule;
mod rankings;
mod season;
mod tba; 
mod team;

use crate::{season::SeasonSimulation, team::load_team_data, team::TeamNumber, tba::TbaClient};
use std::collections::HashMap;
use std::time::Instant;

fn main() {
    let tba_api_key = "xSN0Lkg9kMyuIvUeN7EaJdhWAFINgWXEVfn5YStBfpK6mFgG2KQknpxckOsF8dQn".to_string();
    let year = 2027;
    
    let tba_client = TbaClient::new(tba_api_key);

    println!("Fetching California events and team rosters from TBA...");
    let local_events = tba_client.fetch_california_events(year);
    
    println!("Fetching NorCal team master list...");
    let norcal_teams = tba_client.fetch_norcal_teams(year);
    
    println!("Loaded {} California events and {} NorCal teams.", local_events.len(), norcal_teams.len());

    println!("Loading team historical data...");
    let team_data = load_team_data().expect("Failed to load historical data");

    let mut season = SeasonSimulation::new(team_data, local_events);
    let mut cmp_qualification_counts: HashMap<TeamNumber, u32> = HashMap::new();
    
    let iterations = 10_000;
    let norcal_dcmp_capacity = 60; 
    let norcal_cmp_slots = 18;     

    println!("Starting Monte Carlo simulation...");
    let start_time = Instant::now();

    for _ in 0..iterations {
        season.generate_team_stats(); 

        let season_record = season.simulate_norcal_iteration(
            norcal_dcmp_capacity, 
            norcal_cmp_slots, 
            &norcal_teams
        );
        
        for team in season_record.cmp_qualifiers {
            *cmp_qualification_counts.entry(team).or_insert(0) += 1;
        }
    }

    let duration = start_time.elapsed();
    println!("Simulation finished in {:?}", duration);

    let mut final_results: Vec<_> = cmp_qualification_counts.into_iter().collect();
    final_results.sort_by(|a, b| b.1.cmp(&a.1));

    println!("\n--- Top 30 NorCal CMP Qualification Probabilities ---");
    for (team, count) in final_results.iter().take(30) {
        let probability = (*count as f64 / iterations as f64) * 100.0;
        println!("Team {}: {:.1}% chance", team, probability);
    }
}