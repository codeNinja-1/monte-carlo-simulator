use crate::{event::EventData, season::SeasonSimulation, team::load_team_data};

mod alliance_selection;
mod event;
mod matches;
mod quals_schedule;
mod rankings;
mod season;
mod team;


fn main() {
    let mut season = SeasonSimulation::new(load_team_data().unwrap(), vec![
        EventData::new("2027casac".to_string(), vec![
            115, 199, 670, 701, 971, 1072, 1280, 1678, 1857, 2073, 2135, 2141, 2204, 2288, 2551, 3189, 3257, 3598, 3859, 4135, 4255, 4643, 4698, 5419, 5458, 5499, 6238, 6665, 6962, 6981, 7137, 7335, 7401, 8016, 9400, 9584, 10212, 10644, 11274, 11296, 11501
        ], event::EventType::DistrictEvent)
    ]);

    for _ in 0..100 {
        season.simulate_season();
    }
    
    let mut results = season.event_results.get("2027casac").unwrap().clone();
    results.div(season.get_iterations() as f64);

    println!("{:?}", results);

    // let start = std::time::Instant::now();
    // for _ in 0..100000 {
    //     let schedule = generate_quals_schedule(&vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30], 12);
    //     // println!("{:?}", &schedule);
    //     for m in &schedule {
    //         if m.0 .0 == 0 || m.0 .1 == 0 || m.0 .2 == 0 || m.1 .0 == 0 || m.1 .1 == 0 || m.1 .2 == 0 {
    //             panic!("Open match: {:?}", m);
    //         }
    //     }
    // }
    // let duration = start.elapsed();
    // println!("Time taken: {:?}", duration);
    // println!("Time per iteration: {:?}", duration / 100000);

    // println!("Loading teams");
    // let teams = xps_data::load_teams().expect("Failed to load teams");
    // println!("Loaded {} teams", teams.len());
    // let alliance_1 = vec![
    //     teams.iter().find(|t| t.team_number == 4414).unwrap().clone(),
    //     teams.iter().find(|t| t.team_number == 1323).unwrap().clone(),
    //     teams.iter().find(|t| t.team_number == 6962).unwrap().clone()
    // ];
    // let alliance_2 = vec![
    //     teams.iter().find(|t| t.team_number == 6665).unwrap().clone(),
    //     teams.iter().find(|t| t.team_number == 5430).unwrap().clone(),
    //     teams.iter().find(|t| t.team_number == 7777).unwrap().clone()
    // ];
    // // let (points_a1, points_a2) = matches::simulate_match_points(alliance_1.clone(), alliance_2);
    // let mut a1_wins = 0;
    
    // for _ in 0..100000 {
    //     let (points_a1, points_a2) = matches::simulate_match_points(&alliance_1, &alliance_2);
    //     if points_a1 > points_a2 {
    //         a1_wins += 1;
    //     }
    // }
    // println!("Alliance 1 win probability: {}", a1_wins as f64 / 100000.0);
    // println!("Alliance 2 win probability: {}", 1.0 - a1_wins as f64 / 100000.0);
}
