use crate::common::{classifications::*, event_types::*};
use crate::model::IndividualTotal;
use crate::report::service::get_rounds_to_count;
use anyhow::{Context, Result};
use chrono::{Datelike, NaiveDate};
use std::collections::{BTreeMap, HashMap};
use umya_spreadsheet::{HorizontalAlignmentValues, Workbook, Worksheet};

const EVENT_TYPES: [&str; 7] = [
    SINGLES,
    HANDICAP,
    DOUBLES,
    SKEET,
    CLAYS,
    FIVESTAND,
    DOUBLESKEET,
];
const CLASSIFICATIONS: [&str; 5] = [
    VARSITY,
    JUNIOR_VARSITY,
    INTERMEDIATE_ADVANCED,
    INTERMEDIATE_ENTRY,
    ROOKIE,
];

type TeamGroups<'a> = BTreeMap<(String, String, String), Vec<&'a IndividualTotal>>;

fn team_groups(totals: &HashMap<String, IndividualTotal>) -> TeamGroups<'_> {
    let mut groups = TeamGroups::new();
    for total in totals.values() {
        groups
            .entry((
                total.score_type.clone(),
                total.team.clone(),
                total.team_classification_for_total(),
            ))
            .or_default()
            .push(total);
    }

    for ((event, _, _), scores) in &mut groups {
        scores.sort_by(|a, b| {
            b.total
                .cmp(&a.total)
                .then_with(|| a.athlete.cmp(&b.athlete))
        });
        let limit = get_rounds_to_count(event) as usize;
        if limit == 0 {
            scores.clear();
        } else if scores.len() > limit {
            let cutoff = scores[limit - 1].total;
            scores.retain(|score| score.total >= cutoff);
        }
    }
    groups
}

pub(super) fn populate_standings(
    workbook: &mut Workbook,
    totals: &HashMap<String, IndividualTotal>,
    season_cutoff_month: u32,
    today: NaiveDate,
) -> Result<()> {
    let groups = team_groups(totals);
    for (name, classification) in [
        ("Team-Senior", VARSITY),
        ("Team-Intermediate", INTERMEDIATE_ENTRY),
        ("Team-Rookie", ROOKIE),
    ] {
        let sheet = workbook
            .sheet_by_name_mut(name)
            .with_context(|| format!("Missing worksheet: {name}"))?;
        set_headers(sheet, season_cutoff_month, today);
        populate_teams(sheet, classification, &groups);
    }

    for (name, gender) in [("Individual-Men", "M"), ("Individual-Ladies", "F")] {
        let sheet = workbook
            .sheet_by_name_mut(name)
            .with_context(|| format!("Missing worksheet: {name}"))?;
        set_headers(sheet, season_cutoff_month, today);
        populate_individuals(sheet, gender, totals);
    }

    let sheet = workbook
        .sheet_by_name_mut("Team-Individual-Scores")
        .context("Missing worksheet: Team-Individual-Scores")?;
    let mut row = sheet.highest_row() + 1;
    for scores in groups.values() {
        for score in scores {
            write_team_individual(sheet, row, score);
            row += 1;
        }
    }
    sheet.set_auto_filter("A1:E1");
    Ok(())
}

fn set_headers(sheet: &mut Worksheet, season_cutoff_month: u32, today: NaiveDate) {
    let season = today.year() + i32::from(today.month() > season_cutoff_month);
    let season_header = sheet.cell_mut("B9").value().to_string();
    sheet
        .cell_mut("B9")
        .set_value_string(format!("{season} {season_header}"));
    let date_header = sheet.cell_mut("B10").value().to_string();
    sheet
        .cell_mut("B10")
        .set_value_string(format!("{date_header}{}", today.format("%m/%d/%Y")));
}

fn populate_teams(sheet: &mut Worksheet, classification: &str, groups: &TeamGroups<'_>) {
    let first_row = sheet.highest_row() + 1;
    let events = if classification == ROOKIE {
        &EVENT_TYPES[..1]
    } else {
        &EVENT_TYPES[..]
    };
    for (index, event) in events.iter().enumerate() {
        let mut results: Vec<(&str, i32)> = groups
            .iter()
            .filter(|((event_type, _, class), scores)| {
                event_type == event && class == classification && !scores.is_empty()
            })
            .map(|((_, team, _), scores)| {
                let limit = get_rounds_to_count(event) as usize;
                (
                    team.as_str(),
                    scores.iter().take(limit).map(|score| score.total).sum(),
                )
            })
            .collect();
        results.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let column = 2 + index as u32 * 3;
        for (offset, (team, total)) in results.into_iter().enumerate() {
            let row = first_row + offset as u32;
            write_text(sheet, column, row, team, false);
            write_number(sheet, column + 1, row, total, true);
        }
    }
}

fn populate_individuals(
    sheet: &mut Worksheet,
    gender: &str,
    totals: &HashMap<String, IndividualTotal>,
) {
    let mut max_row = sheet.highest_row();
    let mut sorted: Vec<&IndividualTotal> = totals.values().collect();
    sorted.sort_by(|a, b| {
        b.total
            .cmp(&a.total)
            .then_with(|| a.athlete.cmp(&b.athlete))
    });

    for (index, classification) in CLASSIFICATIONS.iter().enumerate() {
        let header_row = max_row + if index == 0 { 1 } else { 2 };
        for column in [2, 6, 10, 14, 18] {
            write_text(sheet, column, header_row, classification, true);
        }
        max_row = header_row;
        for (event_index, event) in EVENT_TYPES.iter().enumerate() {
            let column = 2 + event_index as u32 * 4;
            let mut row = header_row;
            for total in sorted.iter().filter(|total| {
                total.gender == gender
                    && total.team_classification() == *classification
                    && total.score_type == *event
            }) {
                row += 1;
                write_text(sheet, column, row, &total.athlete, false);
                write_number(sheet, column + 1, row, total.total, true);
                sheet
                    .cell_mut((column + 1, row))
                    .style_mut()
                    .alignment_mut()
                    .set_horizontal(HorizontalAlignmentValues::Right);
                write_text(sheet, column + 2, row, &total.team, false);
            }
            max_row = max_row.max(row);
        }
    }
    sheet.set_auto_filter("A13:AB13");
}

fn write_team_individual(sheet: &mut Worksheet, row: u32, score: &IndividualTotal) {
    for (column, value) in [
        (1, score.score_type.as_str()),
        (2, score.team.as_str()),
        (3, score.classification.as_str()),
        (4, score.athlete.as_str()),
    ] {
        sheet.cell_mut((column, row)).set_value_string(value);
    }
    write_number(sheet, 5, row, score.total, false);
}

fn write_text(sheet: &mut Worksheet, column: u32, row: u32, value: &str, header: bool) {
    let cell = sheet.cell_mut((column, row));
    cell.set_value_string(value);
    let font = cell.style_mut().font_mut();
    font.set_name("Calibri")
        .set_size(if header { 14.0 } else { 12.0 });
    if header {
        font.set_bold(true).set_italic(true);
    }
}

fn write_number(sheet: &mut Worksheet, column: u32, row: u32, value: i32, styled: bool) {
    let cell = sheet.cell_mut((column, row));
    cell.set_value_number(value);
    if styled {
        cell.style_mut()
            .font_mut()
            .set_name("Calibri")
            .set_size(12.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use umya_spreadsheet::{reader, writer};

    fn total(
        athlete: &str,
        team: &str,
        class: &str,
        gender: &str,
        event: &str,
        score: i32,
    ) -> IndividualTotal {
        IndividualTotal {
            location_id: 0,
            team: team.into(),
            athlete: athlete.into(),
            classification: class.into(),
            gender: gender.into(),
            total: score,
            score_type: event.into(),
        }
    }

    #[test]
    fn writes_standings_and_cutoff_ties_to_template() {
        let template = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("main")
            .join("resources")
            .join("main-template.xlsx");
        let mut workbook = reader::xlsx::read(template).unwrap();
        let mut totals = HashMap::new();
        for (index, score) in [100, 90, 80, 70, 60, 60, 50].iter().enumerate() {
            let athlete = format!("Senior {index}");
            totals.insert(
                athlete.clone(),
                total(
                    &athlete,
                    "Senior Team",
                    "Senior/Varsity",
                    "M",
                    SINGLES,
                    *score,
                ),
            );
        }
        for (key, value) in [
            (
                "lady",
                total(
                    "Lady",
                    "Senior Team",
                    "Senior/Jr. Varsity",
                    "F",
                    HANDICAP,
                    75,
                ),
            ),
            (
                "intermediate",
                total(
                    "Intermediate",
                    "Intermediate Team",
                    "Intermediate/Advanced",
                    "M",
                    SINGLES,
                    65,
                ),
            ),
            (
                "rookie",
                total("Rookie", "Rookie Team", "Rookie", "F", SINGLES, 55),
            ),
            (
                "rookie-handicap",
                total("Rookie", "Rookie Team", "Rookie", "F", HANDICAP, 45),
            ),
        ] {
            totals.insert(key.into(), value);
        }
        for (index, score) in [100, 90, 80, 80, 70].iter().enumerate() {
            let athlete = format!("Clays {index}");
            totals.insert(
                athlete.clone(),
                total(
                    &athlete,
                    "Senior Team",
                    "Senior/Varsity",
                    "M",
                    CLAYS,
                    *score,
                ),
            );
        }
        populate_standings(
            &mut workbook,
            &totals,
            8,
            NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
        )
        .unwrap();

        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("standings.xlsx");
        writer::xlsx::write(&workbook, &output).unwrap();
        let workbook = reader::xlsx::read(&output).unwrap();
        let senior = workbook.sheet_by_name("Team-Senior").unwrap();
        assert_eq!(
            senior.cell("B9").unwrap().value(),
            "2027 State League Standings: Senior Division"
        );
        assert_eq!(senior.cell("B10").unwrap().value(), "As of: 09/01/2026");
        assert_eq!(senior.cell("B13").unwrap().value(), "Senior Team");
        assert_eq!(senior.cell("C13").unwrap().value_number(), Some(400.0));
        assert_eq!(senior.cell("E13").unwrap().value(), "Senior Team");
        assert_eq!(senior.cell("F13").unwrap().value_number(), Some(75.0));
        assert_eq!(senior.cell("N13").unwrap().value(), "Senior Team");
        assert_eq!(senior.cell("O13").unwrap().value_number(), Some(270.0));
        let intermediate = workbook.sheet_by_name("Team-Intermediate").unwrap();
        assert_eq!(
            intermediate.cell("B13").unwrap().value(),
            "Intermediate Team"
        );
        let rookie = workbook.sheet_by_name("Team-Rookie").unwrap();
        assert_eq!(rookie.cell("B13").unwrap().value(), "Rookie Team");
        assert!(rookie.cell("E13").is_none());

        let men = workbook.sheet_by_name("Individual-Men").unwrap();
        assert_eq!(men.cell("B14").unwrap().value(), VARSITY);
        assert_eq!(men.cell("B15").unwrap().value(), "Senior 0");
        assert_eq!(men.cell("C15").unwrap().value_number(), Some(100.0));
        assert_eq!(men.cell("D15").unwrap().value(), "Senior Team");
        assert_eq!(men.cell("R15").unwrap().value(), "Clays 0");
        let ladies = workbook.sheet_by_name("Individual-Ladies").unwrap();
        assert!(ladies.highest_row() >= 15);
        assert!((14..=ladies.highest_row()).any(|row| {
            ladies
                .cell((6, row))
                .is_some_and(|cell| cell.value() == "Lady")
        }));
        assert!((14..=ladies.highest_row()).any(|row| {
            ladies
                .cell((2, row))
                .is_some_and(|cell| cell.value() == "Rookie")
        }));

        let team_individual = workbook.sheet_by_name("Team-Individual-Scores").unwrap();
        let athletes: Vec<String> = (2..=team_individual.highest_row())
            .map(|row| team_individual.cell((4, row)).unwrap().value().to_string())
            .collect();
        assert!(athletes.contains(&"Senior 5".to_string()));
        assert!(!athletes.contains(&"Senior 6".to_string()));
        assert!(athletes.contains(&"Clays 3".to_string()));
        assert!(!athletes.contains(&"Clays 4".to_string()));
        assert_eq!(
            team_individual.cell((5, 2)).unwrap().value_number(),
            Some(100.0)
        );
    }

    #[test]
    fn season_changes_only_after_cutoff_month() {
        let mut sheet = Worksheet::default();
        sheet.cell_mut("B9").set_value_string("Standings");
        sheet.cell_mut("B10").set_value_string("As of: ");
        set_headers(&mut sheet, 8, NaiveDate::from_ymd_opt(2026, 8, 31).unwrap());
        assert_eq!(sheet.cell("B9").unwrap().value(), "2026 Standings");
        assert_eq!(sheet.cell("B10").unwrap().value(), "As of: 08/31/2026");
    }

    #[test]
    fn individual_scores_are_right_aligned_after_saving() {
        let template = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("main")
            .join("resources")
            .join("main-template.xlsx");
        let mut workbook = reader::xlsx::read(template).unwrap();
        let mut totals = HashMap::new();
        for gender in ["M", "F"] {
            for event in EVENT_TYPES {
                totals.insert(
                    format!("{gender}-{event}"),
                    total("Athlete", "Team", "Senior/Varsity", gender, event, 42),
                );
            }
        }
        for (name, gender) in [("Individual-Men", "M"), ("Individual-Ladies", "F")] {
            populate_individuals(workbook.sheet_by_name_mut(name).unwrap(), gender, &totals);
        }

        let dir = tempfile::tempdir().unwrap();
        let output = dir.path().join("alignment.xlsx");
        writer::xlsx::write(&workbook, &output).unwrap();
        let workbook = reader::xlsx::read(output).unwrap();
        for name in ["Individual-Men", "Individual-Ladies"] {
            let sheet = workbook.sheet_by_name(name).unwrap();
            for column in [3, 7, 11, 15, 19, 23, 27] {
                let cell = sheet.cell((column, 15)).unwrap();
                assert_eq!(cell.value_number(), Some(42.0));
                assert_eq!(
                    cell.style().alignment().unwrap().horizontal(),
                    &HorizontalAlignmentValues::Right,
                    "{name} column {column}"
                );
            }
        }
    }
}
