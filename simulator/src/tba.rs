use crate::event::{EventData, EventType};
use crate::team::TeamNumber;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::Path;

#[derive(Deserialize)]
struct TbaEvent {
    key: String,
    event_type: i32,
    state_prov: String,
}

#[derive(Deserialize)]
struct TbaTeam {
    team_number: TeamNumber,
    postal_code: Option<String>,
}

pub struct TbaClient {
    client: Client,
    auth_key: String,
}

impl TbaClient {
    pub fn new(auth_key: String) -> Self {
        Self {
            client: Client::new(),
            auth_key,
        }
    }

    pub fn fetch_california_events(&self, year: u32) -> Vec<EventData> {
        let cache_file = format!("data/events_{year}.json");
        
        // 1. Check Cache
        if Path::new(&cache_file).exists() {
            println!("Loading events from local cache...");
            let data = fs::read_to_string(&cache_file).expect("Failed to read event cache");
            return serde_json::from_str(&data).expect("Failed to parse event cache");
        }

        // 2. Fetch from API if cache doesn't exist
        println!("Fetching events from TBA API...");
        let url = format!("https://www.thebluealliance.com/api/v3/events/{year}");
        let response: Vec<TbaEvent> = self.client
            .get(&url)
            .header("X-TBA-Auth-Key", &self.auth_key)
            .send()
            .expect("Failed to fetch events from TBA")
            .json()
            .expect("Failed to parse TBA events");

        let mut events = Vec::new();

        for tba_event in response {
            if tba_event.state_prov == "CA" && tba_event.event_type <= 5 {
                let event_type = match tba_event.event_type {
                    0 | 1 => EventType::Regional,
                    2 => EventType::DistrictEvent,
                    5 => EventType::DistrictChampionship,
                    _ => continue,
                };

                let teams = self.fetch_teams_at_event(&tba_event.key);
                events.push(EventData::new(tba_event.key, teams, event_type));
            }
        }
        
        // 3. Save to Cache
        fs::create_dir_all("data").unwrap_or_default(); // Ensure the data directory exists
        let json_string = serde_json::to_string_pretty(&events).expect("Failed to serialize events");
        fs::write(&cache_file, json_string).expect("Failed to write event cache");

        events
    }

    /// Fetches NorCal teams, checking local cache first
    pub fn fetch_norcal_teams(&self, year: u32) -> HashSet<TeamNumber> {
        let cache_file = format!("data/norcal_teams_{year}.json");

        // 1. Check Cache
        if Path::new(&cache_file).exists() {
            println!("Loading NorCal teams from local cache...");
            let data = fs::read_to_string(&cache_file).expect("Failed to read team cache");
            let team_list: Vec<TeamNumber> = serde_json::from_str(&data).expect("Failed to parse team cache");
            return team_list.into_iter().collect();
        }

        // 2. Fetch from API
        println!("Fetching NorCal teams from TBA API...");
        let url = format!("https://www.thebluealliance.com/api/v3/teams/{year}/0");
        let mut norcal_teams = HashSet::new();
        let mut page = 0;

        loop {
            let page_url = format!("https://www.thebluealliance.com/api/v3/teams/{year}/{page}");
            let response: Vec<TbaTeam> = self.client
                .get(&page_url)
                .header("X-TBA-Auth-Key", &self.auth_key)
                .send()
                .expect("Failed to fetch teams")
                .json()
                .expect("Failed to parse teams");

            if response.is_empty() { break; }

            for team in response {
                if let Some(zip_str) = team.postal_code {
                    let base_zip: String = zip_str.chars().take(5).collect();
                    if let Ok(zip) = base_zip.parse::<u32>() {
                        if zip >= 93600 && zip <= 96199 {
                            norcal_teams.insert(team.team_number);
                        }
                    }
                }
            }
            page += 1;
        }

        // 3. Save to Cache
        fs::create_dir_all("data").unwrap_or_default();
        let team_list: Vec<TeamNumber> = norcal_teams.iter().copied().collect();
        let json_string = serde_json::to_string_pretty(&team_list).expect("Failed to serialize teams");
        fs::write(&cache_file, json_string).expect("Failed to write team cache");

        norcal_teams
    }

    /// Fetches all California events for a given year and populates their team lists
    pub fn fetch_california_events(&self, year: u32) -> Vec<EventData> {
        let url = format!("https://www.thebluealliance.com/api/v3/events/{year}");
        let response: Vec<TbaEvent> = self.client
            .get(&url)
            .header("X-TBA-Auth-Key", &self.auth_key)
            .send()
            .expect("Failed to fetch events from TBA")
            .json()
            .expect("Failed to parse TBA events");

        let mut events = Vec::new();

        for tba_event in response {
            // Filter to only California events (and ignore offseason events)
            if tba_event.state_prov == "CA" && tba_event.event_type <= 5 {
                let event_type = match tba_event.event_type {
                    0 | 1 => EventType::Regional,
                    2 => EventType::DistrictEvent,
                    5 => EventType::DistrictChampionship,
                    _ => continue, // Skip championships, offseasons, etc. here
                };

                let teams = self.fetch_teams_at_event(&tba_event.key);
                
                events.push(EventData::new(tba_event.key, teams, event_type));
            }
        }
        
        events
    }

    /// Gets the list of team numbers registered for a specific event key
    fn fetch_teams_at_event(&self, event_key: &str) -> Vec<TeamNumber> {
        let url = format!("https://www.thebluealliance.com/api/v3/event/{event_key}/teams/simple");
        let response: Vec<TbaTeam> = self.client
            .get(&url)
            .header("X-TBA-Auth-Key", &self.auth_key)
            .send()
            .unwrap_or_else(|_| panic!("Failed to fetch teams for {}", event_key))
            .json()
            .unwrap_or_else(|_| panic!("Failed to parse teams for {}", event_key));

        response.into_iter().map(|t| t.team_number).collect()
    }

    /// Pulls all CA teams and uses ZIP codes to return only the NorCal teams
    pub fn fetch_norcal_teams(&self, year: u32) -> HashSet<TeamNumber> {
        let url = format!("https://www.thebluealliance.com/api/v3/teams/{year}/0"); // Pagination starts at 0
        let mut norcal_teams = HashSet::new();
        let mut page = 0;

        loop {
            let page_url = format!("https://www.thebluealliance.com/api/v3/teams/{year}/{page}");
            let response: Vec<TbaTeam> = self.client
                .get(&page_url)
                .header("X-TBA-Auth-Key", &self.auth_key)
                .send()
                .expect("Failed to fetch teams")
                .json()
                .expect("Failed to parse teams");

            if response.is_empty() {
                break; // No more teams to paginate
            }

            for team in response {
                if let Some(zip_str) = team.postal_code {
                    // Extract the first 5 characters (handles ZIP+4 formats)
                    let base_zip: String = zip_str.chars().take(5).collect();
                    if let Ok(zip) = base_zip.parse::<u32>() {
                        // ZIP codes 93600 and above belong to Northern California (Fresno/Monterey and north)
                        if zip >= 93600 && zip <= 96199 {
                            norcal_teams.insert(team.team_number);
                        }
                    }
                }
            }
            page += 1;
        }

        norcal_teams
    }
}