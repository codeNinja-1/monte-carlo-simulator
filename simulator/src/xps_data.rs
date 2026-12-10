use csv::ReaderBuilder;
use serde::Deserialize;
use std::error::Error;
use std::fs::File;

#[derive(Debug, Deserialize)]
struct Team {
    number: u16,
    xp: f64,
    std_err: f64,
}