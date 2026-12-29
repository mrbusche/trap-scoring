use crate::common::classifications::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundScore {
    pub event_id: i32,
    pub event: String,
    pub location_id: i32,
    pub location: String,
    pub event_date: String,
    pub squad_name: String,
    pub team: String,
    pub athlete: String,
    pub classification: String,
    pub gender: String,
    pub round1: i32,
    pub round2: i32,
    pub round3: i32,
    pub round4: i32,
    pub round5: i32,
    pub round6: i32,
    pub round7: i32,
    pub round8: i32,
    pub score_type: String,
}

#[derive(Debug, Clone)]
pub struct TrapRoundScore {
    pub event_id: i32,
    pub location_id: i32,
    pub team: String,
    pub athlete: String,
    pub classification: String,
    pub gender: String,
    pub round1: i32,
    pub round2: i32,
    pub round3: i32,
    pub round4: i32,
    pub round5: i32,
    pub round6: i32,
    pub round7: i32,
    pub round8: i32,
    pub score_type: String,
}

impl From<RoundScore> for TrapRoundScore {
    fn from(s: RoundScore) -> Self {
        Self {
            event_id: s.event_id,
            location_id: s.location_id,
            team: s.team,
            athlete: s.athlete,
            classification: s.classification,
            gender: s.gender,
            round1: s.round1,
            round2: s.round2,
            round3: s.round3,
            round4: s.round4,
            round5: s.round5,
            round6: s.round6,
            round7: s.round7,
            round8: s.round8,
            score_type: s.score_type,
        }
    }
}

impl TrapRoundScore {
    pub fn unique_name(&self) -> String {
        format!(
            "{} {} {} {}",
            self.athlete, self.team, self.classification, self.score_type
        )
    }
}

#[derive(Debug, Clone)]
pub struct RoundTotal {
    pub event_id: i32,
    pub location_id: i32,
    pub team: String,
    pub athlete: String,
    pub classification: String,
    pub gender: String,
    pub total: i32,
    pub score_type: String,
}

impl RoundTotal {
    pub fn unique_name(&self) -> String {
        format!(
            "{} {} {} {}",
            self.athlete, self.team, self.classification, self.score_type
        )
    }
}

#[derive(Debug, Clone)]
pub struct IndividualTotal {
    pub location_id: i32,
    pub team: String,
    pub athlete: String,
    pub classification: String,
    pub gender: String,
    pub total: i32,
    pub score_type: String,
}

impl IndividualTotal {
    pub fn team_classification(&self) -> String {
        match self.classification.as_str() {
            "Senior/Varsity" => VARSITY.to_string(),
            "Senior/Jr. Varsity" | JUNIOR_VARSITY => JUNIOR_VARSITY.to_string(),
            "Intermediate/Advanced" => INTERMEDIATE_ADVANCED.to_string(),
            "Intermediate/Entry Level" => INTERMEDIATE_ENTRY.to_string(),
            other => other.to_string(),
        }
    }

    pub fn team_classification_for_total(&self) -> String {
        match self.team_classification().as_str() {
            "Senior/Varsity" | "Senior/Jr. Varsity" | VARSITY | JUNIOR_VARSITY => {
                VARSITY.to_string()
            }
            INTERMEDIATE_ADVANCED => INTERMEDIATE_ENTRY.to_string(),
            other => other.to_string(),
        }
    }

    pub fn team_for_scores(&self) -> String {
        format!(
            "{} {} {}",
            self.score_type,
            self.team,
            self.team_classification_for_total()
        )
    }
}
