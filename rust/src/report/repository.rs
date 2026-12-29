use crate::model::RoundScore;
use crate::report::service::{parse_integer, set_string_to_zero, trim_string};
use anyhow::{Context, Result};
use csv::ReaderBuilder;
use std::fs::File;
use std::io::Read;

pub struct TrapDataRepository;

impl TrapDataRepository {
    pub fn read_round_scores(trap_type: &str) -> Result<Vec<RoundScore>> {
        let path = format!("{trap_type}.csv");
        let mut file = File::open(&path)
            .with_context(|| format!("Failed to open {path}"))?;
        let mut csv = String::new();
        file.read_to_string(&mut csv)
            .with_context(|| format!("Failed to read {path}"))?;
        Self::parse_csv(&csv, trap_type)
    }

    pub fn parse_csv(csv: &str, score_type: &str) -> Result<Vec<RoundScore>> {
        let mut reader = ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(csv.as_bytes());
        let mut rows = reader.records();
        let _ = rows.next();

        let mut result = Vec::new();
        for row in rows {
            let row = row.with_context(|| format!("Failed to parse CSV for {score_type}"))?;
            result.push(Self::create_round_score(&row, score_type));
        }
        Ok(result)
    }

    fn create_round_score(row: &csv::StringRecord, score_type: &str) -> RoundScore {
        RoundScore {
            event_id: parse_integer(&value_at(row, 1).replace(',', "")),
            event: trim_string(&value_at(row, 2)),
            location_id: parse_integer(&value_at(row, 3).replace(',', "")),
            location: trim_string(&value_at(row, 4)),
            event_date: trim_string(&value_at(row, 5)),
            squad_name: trim_string(&value_at(row, 6)),
            team: trim_string(&value_at(row, 7)).replace("Club", "Team"),
            athlete: trim_string(&value_at(row, 8)),
            classification: trim_string(&value_at(row, 10)),
            gender: trim_string(&value_at(row, 11)),
            round1: set_string_to_zero(&value_at(row, 12)),
            round2: set_string_to_zero(&value_at(row, 13)),
            round3: set_string_to_zero(&value_at(row, 14)),
            round4: set_string_to_zero(&value_at(row, 15)),
            round5: set_string_to_zero(&value_at(row, 16)),
            round6: set_string_to_zero(&value_at(row, 17)),
            round7: set_string_to_zero(&value_at(row, 18)),
            round8: set_string_to_zero(&value_at(row, 19)),
            score_type: score_type.to_string(),
        }
    }
}

fn value_at(row: &csv::StringRecord, index: usize) -> String {
    row.get(index).unwrap_or("").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_numbers_and_missing_columns() {
        let csv = "Header\n0,\"26,587\",Event,\"1,943\",New Pioneer,2026,Squad,Albia,Ledger Smith,,Senior/Varsity,M,47,49\n";
        let scores = TrapDataRepository::parse_csv(csv, "doublesskeet").unwrap();
        assert_eq!(scores.len(), 1);
        assert_eq!(scores[0].event_id, 26587);
        assert_eq!(scores[0].location_id, 1943);
        assert_eq!(scores[0].team, "Albia");
        assert_eq!(scores[0].round1, 47);

        let missing = TrapDataRepository::parse_csv("Header\n0,1,Event", "singles").unwrap();
        assert_eq!(missing[0].event, "Event");
        assert_eq!(missing[0].location, "");
        assert_eq!(missing[0].round1, 0);
    }
}
