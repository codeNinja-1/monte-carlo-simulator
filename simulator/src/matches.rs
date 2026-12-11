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

pub fn simulate_playoff_match(
    a1_idx: usize,
    a2_idx: usize,
    alliances: &[Vec<TeamNumber>],
    team_stats: &HashMap<TeamNumber, TeamStats>,
) -> (usize, usize) {

    let alliance_1 = &alliances[a1_idx];
    let alliance_2 = &alliances[a2_idx];

    let a1_score: f64 = alliance_1.iter().map(|t| team_stats.get(t).unwrap().predict_scoring_in_match()).sum();
    let a2_score: f64 = alliance_2.iter().map(|t| team_stats.get(t).unwrap().predict_scoring_in_match()).sum();

    if a1_score > a2_score {
        (a1_idx, a2_idx)
    } else {
        (a2_idx, a1_idx)
    }
}

pub fn simulate_double_elimination_bracket(
    alliances: &[Vec<TeamNumber>],
    team_stats: &HashMap<TeamNumber, TeamStats>,
) -> HashMap<usize, u8> {

    let mut finishes = HashMap::new();

    let play = |a1, a2| simulate_playoff_match(a1, a2, alliances, team_stats);

    // Round 1
    let (w1, l1) = play(0, 7); // Alliance 1 vs 8
    let (w2, l2) = play(3, 4); // Alliance 4 vs 5
    let (w3, l3) = play(1, 6); // Alliance 2 vs 7
    let (w4, l4) = play(2, 5); // Alliance 3 vs 6

    // Round 2
    let (w5, l5) = play(l1, l2);
    finishes.insert(l5, 7); // Eliminated: Tied 7th/8th place
    
    let (w6, l6) = play(l3, l4);
    finishes.insert(l6, 7); // Eliminated: Tied 7th/8th place

    let (w7, l7) = play(w1, w2);
    let (w8, l8) = play(w3, w4);

    // Round 3
    let (w9, l9) = play(l8, w5);
    finishes.insert(l9, 5); // Eliminated: Tied 5th/6th place
    
    let (w10, l10) = play(l7, w6);
    finishes.insert(l10, 5); // Eliminated: Tied 5th/6th place

    // Round 4
    let (w11, l11) = play(w7, w8); // W11 advances to Finals
    let (w12, l12) = play(w9, w10);
    finishes.insert(l12, 4); // Eliminated: 4th place

    // Round 5 (Lower Bracket Final)
    let (w13, l13) = play(l11, w12);
    finishes.insert(l13, 3); // Eliminated: 3rd place

    // Finals (Best of 3)
    let mut w11_wins = 0;
    let mut w13_wins = 0;
    
    while w11_wins < 2 && w13_wins < 2 {
        let (winner, _) = play(w11, w13);
        if winner == w11 {
            w11_wins += 1;
        } else {
            w13_wins += 1;
        }
    }

    if w11_wins == 2 {
        finishes.insert(w11, 1); // Event Winner
        finishes.insert(w13, 2); // Event Finalist
    } else {
        finishes.insert(w13, 1); // Event Winner
        finishes.insert(w11, 2); // Event Finalist
    }

    finishes
}