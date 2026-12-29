use crate::common::event_types::*;
use crate::model::{IndividualTotal, RoundTotal, TrapRoundScore};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

pub struct TrapService;

pub fn trim_string(value: &str) -> String {
    value.trim().to_string()
}

pub fn parse_integer(value: &str) -> i32 {
    value.parse().unwrap_or(0)
}

pub fn set_string_to_zero(value: &str) -> i32 {
    if value.is_empty() {
        0
    } else {
        parse_integer(value)
    }
}

pub fn get_events_to_count(score_type: &str) -> i32 {
    match score_type {
        SINGLES | DOUBLES | HANDICAP | SKEET | FIVESTAND | DOUBLESKEET => 6,
        CLAYS => 3,
        _ => 0,
    }
}

pub fn get_rounds_to_count(score_type: &str) -> i32 {
    match score_type {
        SINGLES | DOUBLES | HANDICAP | FIVESTAND => 5,
        SKEET | CLAYS | DOUBLESKEET => 3,
        _ => 0,
    }
}

pub fn is_single_round(score_type: &str) -> bool {
    matches!(score_type, CLAYS | DOUBLES | DOUBLESKEET)
}

impl TrapService {
    pub fn calculate_player_round_totals(
        round_scores: &[TrapRoundScore],
    ) -> HashMap<String, Vec<RoundTotal>> {
        let mut result: HashMap<String, Vec<RoundTotal>> = HashMap::new();
        for score in round_scores {
            for total in expand_round_totals(score) {
                result.entry(total.unique_name()).or_default().push(total);
            }
        }
        result
    }

    pub fn calculate_player_individual_total(
        round_scores: &[TrapRoundScore],
        player_round_totals: &HashMap<String, Vec<RoundTotal>>,
    ) -> HashMap<String, Vec<IndividualTotal>> {
        let mut result = HashMap::new();
        for score in round_scores {
            result.entry(score.unique_name()).or_insert_with(Vec::new);
        }
        for (player, totals) in player_round_totals {
            if !totals.is_empty() {
                result.insert(player.clone(), select_best_scores(totals));
            }
        }
        result
    }

    pub fn calculate_player_final_total(
        player_individual_totals: &HashMap<String, Vec<IndividualTotal>>,
    ) -> HashMap<String, IndividualTotal> {
        let mut result = HashMap::new();
        for (name, list) in player_individual_totals {
            if let Some(first) = list.first() {
                let sum = list.iter().map(|item| item.total).sum();
                result.insert(
                    name.clone(),
                    IndividualTotal {
                        location_id: 0,
                        team: first.team.clone(),
                        athlete: first.athlete.clone(),
                        classification: first.classification.clone(),
                        gender: first.gender.clone(),
                        total: sum,
                        score_type: first.score_type.clone(),
                    },
                );
            }
        }
        result
    }
}

fn expand_round_totals(score: &TrapRoundScore) -> Vec<RoundTotal> {
    if is_single_round(&score.score_type) {
        let mut rounds = vec![create_round_total(score, score.round1)];
        if score.round2 > 0 {
            rounds.push(create_round_total(score, score.round2));
        }
        return rounds;
    }

    let mut rounds = vec![create_round_total(score, score.round1 + score.round2)];
    for total in [
        score.round3 + score.round4,
        score.round5 + score.round6,
        score.round7 + score.round8,
    ] {
        if total <= 0 {
            break;
        }
        rounds.push(create_round_total(score, total));
    }
    rounds
}

fn create_round_total(score: &TrapRoundScore, total: i32) -> RoundTotal {
    RoundTotal {
        event_id: score.event_id,
        location_id: score.location_id,
        team: score.team.clone(),
        athlete: score.athlete.clone(),
        classification: score.classification.clone(),
        gender: score.gender.clone(),
        total,
        score_type: score.score_type.clone(),
    }
}

fn select_best_scores(totals: &[RoundTotal]) -> Vec<IndividualTotal> {
    let mut sorted = totals.to_vec();
    sorted.sort_by_key(|round| Reverse(round.total));
    let rounds_to_count = get_events_to_count(&sorted[0].score_type);
    let mut final_list = Vec::new();
    let mut remainder = Vec::new();
    let mut used_locations = HashSet::new();

    for round in &sorted {
        if used_locations.len() < 3 && used_locations.insert(round.location_id) {
            final_list.push(to_individual_total(round));
        } else {
            remainder.push(to_individual_total(round));
        }
    }

    let unique_found = used_locations.len();
    let target_size = if unique_found >= 3 {
        rounds_to_count
    } else {
        rounds_to_count - (3 - unique_found as i32)
    };
    let needed = (target_size - final_list.len() as i32).max(0) as usize;
    final_list.extend(remainder.into_iter().take(needed));
    final_list.sort_by_key(|round| Reverse(round.total));
    final_list
}

fn to_individual_total(total: &RoundTotal) -> IndividualTotal {
    IndividualTotal {
        location_id: total.location_id,
        team: total.team.clone(),
        athlete: total.athlete.clone(),
        classification: total.classification.clone(),
        gender: total.gender.clone(),
        total: total.total,
        score_type: total.score_type.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(score_type: &str, rounds: [i32; 8]) -> TrapRoundScore {
        TrapRoundScore {
            event_id: 1,
            location_id: 1,
            team: "Team".into(),
            athlete: "Athlete".into(),
            classification: "Senior/Varsity".into(),
            gender: "M".into(),
            round1: rounds[0],
            round2: rounds[1],
            round3: rounds[2],
            round4: rounds[3],
            round5: rounds[4],
            round6: rounds[5],
            round7: rounds[6],
            round8: rounds[7],
            score_type: score_type.into(),
        }
    }

    #[test]
    fn expands_singles_and_clays_rounds() {
        let totals = TrapService::calculate_player_round_totals(&[score(
            SINGLES,
            [25, 24, 23, 22, 21, 20, 19, 18],
        )]);
        assert_eq!(totals.values().next().unwrap().len(), 4);

        let totals =
            TrapService::calculate_player_round_totals(&[score(CLAYS, [47, 49, 0, 0, 0, 0, 0, 0])]);
        assert_eq!(totals.values().next().unwrap().len(), 2);
    }

    #[test]
    fn classifies_event_counts() {
        assert_eq!(get_events_to_count(SINGLES), 6);
        assert_eq!(get_events_to_count(CLAYS), 3);
        assert_eq!(get_rounds_to_count(DOUBLES), 5);
        assert_eq!(get_rounds_to_count(CLAYS), 3);
    }
}
