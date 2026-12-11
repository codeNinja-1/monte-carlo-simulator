use crate::team::TeamNumber;
use fastrand;

pub fn generate_quals_schedule(teams: &Vec<TeamNumber>, matches_per_team: u16) -> Vec<((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber))> {
    let num_teams = teams.len() as u16;
    let num_matches = matches_per_team * num_teams / 6;
    let mut quals_matches = vec![((0, 0, 0), (0, 0, 0)); num_matches as usize];
    let mut open_matches: Vec<usize> = (0..num_matches as usize).collect();
    let mut joined_matches: Vec<usize> = Vec::new();

    for team_ref in teams {
        let team = *team_ref;

        for _ in 0..matches_per_team {
            if open_matches.is_empty() {
                let mut destination_matches: Vec<usize> = Vec::new();
                for (i, match_teams) in quals_matches.iter().enumerate() {
                    if is_open(match_teams) {
                        destination_matches.push(i);
                    }
                }

                let mut origin_matches: Vec<usize> = Vec::new();
                for (m, match_teams) in quals_matches.iter().enumerate() {
                    if !is_open(match_teams) && !is_within(match_teams, team) {
                        origin_matches.push(m);
                    }
                }

                loop {
                    let destination = destination_matches[fastrand::usize(0..destination_matches.len())];
                    let origin = origin_matches[fastrand::usize(0..origin_matches.len())];

                    if try_move_random_team_from_full_match(&mut quals_matches, origin, destination) {
                        open_matches.push(destination);
                        joined_matches.retain(|&m| m != destination);
                        joined_matches.push(origin);
                        remove_from_match(&mut quals_matches, destination, team);
                        place_in_match(&mut quals_matches[origin], team);
                        break;
                    }
                }
            }

            let match_index_in_open_matches = fastrand::usize(0..open_matches.len());
            let match_number = open_matches[match_index_in_open_matches];
            place_in_match(&mut quals_matches[match_number], team);
            joined_matches.push(match_number);
            open_matches.remove(match_index_in_open_matches);
        }

        for match_number in joined_matches.iter() {
            if is_open(&quals_matches[*match_number]) {
                open_matches.push(*match_number);
            }
        }

        joined_matches.clear();
    }

    quals_matches
}

fn remove_from_match(matches: &mut Vec<((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber))>, match_index: usize, team: TeamNumber) {
    let match_teams = &mut matches[match_index];
    if match_teams.0 .0 == team {
        match_teams.0 .0 = 0;
    } else if match_teams.0 .1 == team {
        match_teams.0 .1 = 0;
    } else if match_teams.0 .2 == team {
        match_teams.0 .2 = 0;
    } else if match_teams.1 .0 == team {
        match_teams.1 .0 = 0;
    } else if match_teams.1 .1 == team {
        match_teams.1 .1 = 0;
    } else if match_teams.1 .2 == team {
        match_teams.1 .2 = 0;
    } else {
        panic!("Team not found in the match");
    }
}

fn place_in_match(match_teams: &mut ((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber)), team: TeamNumber) {
    let alliance_1_open = match_teams.0 .0 == 0 || match_teams.0 .1 == 0 || match_teams.0 .2 == 0;
    let alliance_2_open = match_teams.1 .0 == 0 || match_teams.1 .1 == 0 || match_teams.1 .2 == 0;

    if alliance_1_open && alliance_2_open {
        if fastrand::bool() {
            place_in_alliance(&mut match_teams.0, team);
        } else {
            place_in_alliance(&mut match_teams.1, team);
        }
    } else if alliance_1_open {
        place_in_alliance(&mut match_teams.0, team);
    } else if alliance_2_open {
        place_in_alliance(&mut match_teams.1, team);
    } else {
        panic!("No open alliance to place the team in");
    }
}

fn place_in_alliance(alliance: &mut (TeamNumber, TeamNumber, TeamNumber), team: TeamNumber) {
    if alliance.0 == 0 {
        alliance.0 = team;
        return;
    } else if alliance.1 == 0 {
        alliance.1 = team;
        return;
    } else if alliance.2 == 0 {
        alliance.2 = team;
        return;
    } else {
        panic!("No open spot in the alliance to place the team in");
    }
}

fn is_open(match_teams: &((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber))) -> bool {
    match_teams.0.0 == 0 || match_teams.0.1 == 0 || match_teams.0.2 == 0 || match_teams.1.0 == 0 || match_teams.1.1 == 0 || match_teams.1.2 == 0
}

fn is_within(match_teams: &((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber)), team: TeamNumber) -> bool {
    match_teams.0.0 == team || match_teams.0.1 == team || match_teams.0.2 == team || match_teams.1.0 == team || match_teams.1.1 == team || match_teams.1.2 == team
}

fn try_move_random_team_from_full_match(matches: &mut Vec<((TeamNumber, TeamNumber, TeamNumber), (TeamNumber, TeamNumber, TeamNumber))>, origin_index: usize, destination_index: usize) -> bool {
    let mut origin_teams = vec![];

    let team_to_move: u16;

    {
        let origin = &mut matches[origin_index];
        if origin.0 .0 != 0 {
            origin_teams.push(origin.0 .0);
        }
        if origin.0 .1 != 0 {
            origin_teams.push(origin.0 .1);
        }
        if origin.0 .2 != 0 {
            origin_teams.push(origin.0 .2);
        }
        if origin.1 .0 != 0 {
            origin_teams.push(origin.1 .0);
        }
        if origin.1 .1 != 0 {
            origin_teams.push(origin.1 .1);
        }
        if origin.1 .2 != 0 {
            origin_teams.push(origin.1 .2);
        }

        team_to_move = origin_teams[fastrand::usize(0..origin_teams.len())];
    }

    {
        let destination = &mut matches[destination_index];

        if is_within(destination, team_to_move) {
            return false;
        }

        place_in_match(destination, team_to_move);
    }

    {
        let origin = &mut matches[origin_index];
        if origin.0 .0 == team_to_move {
            origin.0 .0 = 0;
        } else if origin.0 .1 == team_to_move {
            origin.0 .1 = 0;
        } else if origin.0 .2 == team_to_move {
            origin.0 .2 = 0;
        } else if origin.1 .0 == team_to_move {
            origin.1 .0 = 0;
        } else if origin.1 .1 == team_to_move {
            origin.1 .1 = 0;
        } else if origin.1 .2 == team_to_move {
            origin.1 .2 = 0;
        }
    }

    true
}