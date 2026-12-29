use crate::config::TrapProperties;
use crate::model::{IndividualTotal, RoundScore};
use crate::report::repository::TrapDataRepository;
use crate::report::service::TrapService;
use crate::report::standings::populate_standings;
use anyhow::{Context, Result};
use chrono::Local;
use std::collections::HashMap;
use umya_spreadsheet::{reader, writer};

pub fn generate_excel(properties: &TrapProperties) -> Result<()> {
    let template = if std::path::Path::new("../src/main/resources/main-template.xlsx").exists() {
        "../src/main/resources/main-template.xlsx"
    } else if std::path::Path::new("src/main/resources/main-template.xlsx").exists() {
        "src/main/resources/main-template.xlsx"
    } else {
        anyhow::bail!("Could not find main-template.xlsx")
    };
    let mut workbook = reader::xlsx::read(template).context("Failed to read Excel template")?;

    let mut all_scores = Vec::new();
    for score_type in &properties.download.trap_types {
        all_scores.extend(TrapDataRepository::read_round_scores(score_type)?);
    }

    let trap_scores = all_scores
        .clone()
        .into_iter()
        .map(Into::into)
        .collect::<Vec<_>>();
    let player_round_totals = TrapService::calculate_player_round_totals(&trap_scores);
    let player_individual_totals =
        TrapService::calculate_player_individual_total(&trap_scores, &player_round_totals);
    let player_final_totals = TrapService::calculate_player_final_total(&player_individual_totals);

    populate_standings(
        &mut workbook,
        &player_final_totals,
        properties.report.season_cutoff_month,
        Local::now().date_naive(),
    )?;
    populate_clean_data(&mut workbook, &all_scores)?;
    populate_all_individual_data(&mut workbook, &player_final_totals)?;

    let timestamp = Local::now()
        .format(&properties.report.output_file_pattern)
        .to_string();
    let filename = format!("{}{}.xlsx", properties.report.output_file_prefix, timestamp);
    writer::xlsx::write(&workbook, &filename)
        .with_context(|| format!("Failed to write {filename}"))?;
    println!("Finished creating file: {filename}");
    Ok(())
}

fn populate_clean_data(
    workbook: &mut umya_spreadsheet::Workbook,
    scores: &[RoundScore],
) -> Result<()> {
    let sheet = workbook
        .sheet_by_name_mut("Clean Data")
        .context("Clean Data sheet is missing")?;
    let first_row = sheet.highest_row() as usize + 1;
    for (row, score) in (first_row..).zip(scores) {
        let values: [String; 19] = [
            score.event_id.to_string(),
            score.event.clone(),
            score.location_id.to_string(),
            score.location.clone(),
            score.event_date.clone(),
            score.squad_name.clone(),
            score.team.clone(),
            score.athlete.clone(),
            score.classification.clone(),
            score.gender.clone(),
            score.round1.to_string(),
            score.round2.to_string(),
            score.round3.to_string(),
            score.round4.to_string(),
            score.round5.to_string(),
            score.round6.to_string(),
            score.round7.to_string(),
            score.round8.to_string(),
            score.score_type.clone(),
        ];
        for (column, value) in values.iter().enumerate() {
            sheet
                .cell_mut(((column + 1) as u32, row as u32))
                .set_value(value);
        }
    }
    Ok(())
}

fn populate_all_individual_data(
    workbook: &mut umya_spreadsheet::Workbook,
    totals: &HashMap<String, IndividualTotal>,
) -> Result<()> {
    let sheet = workbook
        .sheet_by_name_mut("Individual-All-Scores")
        .context("Individual-All-Scores sheet is missing")?;
    let mut values = totals.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.team.cmp(&b.team));
    let first_row = sheet.highest_row() as usize + 1;
    for (row, value) in (first_row..).zip(values) {
        let fields = [
            value.score_type,
            value.team,
            value.classification,
            value.athlete,
            value.total.to_string(),
            value.gender,
        ];
        for (column, field) in fields.iter().enumerate() {
            sheet
                .cell_mut(((column + 1) as u32, row as u32))
                .set_value(field);
        }
    }
    Ok(())
}
