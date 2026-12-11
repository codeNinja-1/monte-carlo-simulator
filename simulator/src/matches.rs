use std::collections::HashMap;
use crate::team::TeamStats;
use crate::team::TeamNumber;

pub fn simulate_quals_match(alliance_1: (TeamNumber, TeamNumber, TeamNumber), alliance_2: (TeamNumber, TeamNumber, TeamNumber), team_stats: &HashMap<TeamNumber, TeamStats>) -> (u8, u8) {
    let alliance_1_score = team_stats.get(&alliance_1.0).unwrap().predict_scoring_in_match()
        + team_stats.get(&alliance_1.1).unwrap().predict_scoring_in_match()
        + team_stats.get(&alliance_1.2).unwrap().predict_scoring_in_match();

    let alliance_2_score = team_stats.get(&alliance_2.0).unwrap().predict_scoring_in_match()
        + team_stats.get(&alliance_2.1).unwrap().predict_scoring_in_match()
        + team_stats.get(&alliance_2.2).unwrap().predict_scoring_in_match();

    if alliance_1_score > alliance_2_score {
        (3, 0)
    } else if alliance_2_score > alliance_1_score {
        (0, 3)
    } else {
        (1, 1)
    }
}