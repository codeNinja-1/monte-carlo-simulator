use crate::team::TeamNumber;
use std::collections::{HashMap, HashSet};
use distrs::Normal;

#[derive(Debug, Clone)]
pub struct SingleEventResult {
    // Qualification schedule: ((Red1, Red2, Red3), (Blue1, Blue2, Blue3))
    pub quals_schedule: Vec<((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber))>,
    // Qualification results: (Red RPs, Blue RPs)
    pub quals_results: Vec<(u8, u8)>,
    
    pub ranks: HashMap<TeamNumber, u8>,
    pub alliances: Vec<Vec<TeamNumber>>,
    
    // Playoff matches: (Alliance A Index, Alliance B Index, Winner Index)
    pub playoff_matches: Vec<(usize, usize, usize)>,
    pub playoff_finishes: HashMap<TeamNumber, u8>,
}

#[derive(Debug, Clone)]
pub struct SeasonRecord {
    pub dcmp_result: SingleEventResult,
    pub season_points: HashMap<TeamNumber, u32>,
    pub cmp_qualifiers: HashSet<TeamNumber>,
}

pub fn calculate_district_points(
    rank: u8,
    num_teams: u8,
    alliance_placement: Option<(u8, u8)>, 
    playoff_finish: u8,
    multiplier: u32,
) -> u32 {
    let mut total = 0;

    // 1. Qual Rank Points (Inverse Normal CDF)
    let n = num_teams as f64;
    let r = rank as f64;
    let alpha = 1.07;
    
    let num_prob = (n - 2.0 * r + 2.0) / (alpha * n);
    let den_prob = 1.0 / alpha;
    
    let inv_norm_num = Normal::ppf(num_prob, 0.0, 1.0);
    let inv_norm_den = Normal::ppf(den_prob, 0.0, 1.0);
    
    total += (10.0 * (inv_norm_num / inv_norm_den) + 12.0).ceil() as u32;

    // 2. Alliance Selection Points
    if let Some((alliance_num, pick_idx)) = alliance_placement {
        if pick_idx == 0 || pick_idx == 1 { // Captain or 1st Pick
            total += 17 - alliance_num as u32;
        } else if pick_idx == 2 { // 2nd Pick
            total += alliance_num as u32;
        }
    }

    // 3. Playoff Advancement Points (Standard Double Elim)
    total += match playoff_finish {
        1 => 30, // Winner
        2 => 20, // Finalist
        3 => 13, // 3rd Place
        4 => 7,  // 4th Place
        _ => 0,
    };

    total * multiplier
}