use std::fs::File;

use csv::ReaderBuilder;
use distrs::Normal;
use serde::Deserialize;

use anyhow::Result;

pub type TeamNumber = u16;

#[derive(Debug, Clone, Deserialize)]
pub struct TeamData {
    pub team_number: TeamNumber,
    #[serde(rename = "xp")]
    pub xp_est: f64,
    #[serde(rename = "std_err")]
    pub xp_est_stderr: f64,
    #[serde(skip_deserializing)]
    pub xstddev: f64,
}

#[derive(Debug, Clone)]
pub struct TeamStats {
    pub team_number: TeamNumber,
    pub xp: f64,
    pub xstddev: f64,
}

impl TeamStats {
    pub fn new(team_data: &TeamData) -> Self {
        Self {
            team_number: team_data.team_number,
            xp: -1.0,
            xstddev: team_data.xstddev,
        }
    }

    pub fn generate_from_data(&mut self, team_data: &TeamData) {
        self.xp = Normal::ppf(fastrand::f64(), team_data.xp_est, team_data.xp_est_stderr);
    }

    pub fn predict_scoring_in_match(&self) -> f64 {
        if self.xstddev > 0.0 {
            Normal::ppf(fastrand::f64(), self.xp, self.xstddev)
        } else {
            self.xp
        }
    }
}

pub fn load_team_data() -> Result<Vec<TeamData>> {
    let file = File::open("data/xp.tsv")?;
    
    // Configure the reader to use a tab delimiter
    let mut rdr = ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(file);

    let mut teams = Vec::new();

    for result in rdr.deserialize() {
        let record: TeamData = result?;
        teams.push(record);
    }

    Ok(teams)
}