use crate::team::{TeamNumber, TeamStats};
use std::collections::HashMap;

pub fn simulate_alliance_selection(
    ranked_teams: &[TeamNumber],
    team_stats: &HashMap<TeamNumber, TeamStats>,
) -> Vec<Vec<TeamNumber>> {
    let mut unpicked_teams = ranked_teams.to_vec();
    let mut alliances: Vec<Vec<TeamNumber>> = vec![Vec::new(); 8];

    // Round 1: Alliances 1-8 (Captains and 1st Picks)
    for i in 0..8 {
        if unpicked_teams.is_empty() { break; }
        
        // The highest ranked remaining team becomes the captain
        let captain = unpicked_teams.remove(0);
        alliances[i].push(captain);

        if unpicked_teams.is_empty() { break; }

        // 1st Pick with Geometric Decay
        let first_pick = sample_first_pick(&unpicked_teams, team_stats);
        
        // Remove first pick from the unpicked pool
        unpicked_teams.retain(|&t| t != first_pick);
        alliances[i].push(first_pick);
    }

    // Round 2: Alliances 8-1 (Serpentine 2nd Picks)
    for i in (0..8).rev() {
        if unpicked_teams.is_empty() { break; }
        
        // 2nd Pick: Uniform random from top 5 remaining XP
        let second_pick = sample_second_pick(&unpicked_teams, team_stats);
        
        // Remove second pick
        unpicked_teams.retain(|&t| t != second_pick);
        alliances[i].push(second_pick);
    }

    alliances
}

fn sample_first_pick(pool: &[TeamNumber], team_stats: &HashMap<TeamNumber, TeamStats>) -> TeamNumber {
    if pool.len() == 1 {
        return pool[0];
    }

    // Sort the available pool by XP descending
    let mut sorted_pool = pool.to_vec();
    sorted_pool.sort_by(|a, b| {
        let xp_a = team_stats.get(a).unwrap().xp;
        let xp_b = team_stats.get(b).unwrap().xp;
        xp_b.partial_cmp(&xp_a).unwrap_or(std::cmp::Ordering::Equal)
    });

    // 80% chance for the highest available
    if fastrand::f64() < 0.80 {
        return sorted_pool[0];
    }

    // Out of the remaining pool, 60% chance for the next best, cascading down
    for i in 1..(sorted_pool.len() - 1) {
        if fastrand::f64() < 0.60 {
            return sorted_pool[i];
        }
    }

    // Fallback if we reach the bottom of the list
    *sorted_pool.last().unwrap()
}

fn sample_second_pick(pool: &[TeamNumber], team_stats: &HashMap<TeamNumber, TeamStats>) -> TeamNumber {
    let mut sorted_pool = pool.to_vec();
    
    sorted_pool.sort_by(|a, b| {
        let xp_a = team_stats.get(a).unwrap().xp;
        let xp_b = team_stats.get(b).unwrap().xp;
        xp_b.partial_cmp(&xp_a).unwrap_or(std::cmp::Ordering::Equal)
    });

    // Uniformly random from the top 5 (or fewer if less than 5 teams remain)
    let limit = std::cmp::min(5, sorted_pool.len());
    let idx = fastrand::usize(0..limit);
    sorted_pool[idx]
}