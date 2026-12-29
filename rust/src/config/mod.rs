use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    pub trap_types: Vec<String>,
    pub file_ids: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct ReportConfig {
    pub output_file_prefix: String,
    pub output_file_pattern: String,
    pub season_cutoff_month: u32,
}

#[derive(Debug, Clone)]
pub struct TrapProperties {
    pub download: DownloadConfig,
    pub report: ReportConfig,
}

impl Default for TrapProperties {
    fn default() -> Self {
        let ids = [
            ("singles", "77009b20-98d6-4a72-978f-b9a7915d6f67"),
            ("doubles", "93e760dc-5eb3-4dc8-99b0-888940fa6cc2"),
            ("handicap", "1b7b0a6b-9bc9-4961-9682-3456a1cb4639"),
            ("skeet", "493ddc58-a891-4614-999f-3947d14afd76"),
            ("clays", "43eaa17c-abf7-4cc7-81eb-4a8885b6e6d6"),
            ("fivestand", "a84359f2-b915-4abe-b967-2cc4294b42eb"),
            ("doublesskeet", "4f209d11-17eb-49cf-b279-fc1f5ac3217a"),
        ];
        let file_ids = ids
            .into_iter()
            .map(|(name, id)| (name.to_string(), id.to_string()))
            .collect();
        Self {
            download: DownloadConfig {
                trap_types: vec![
                    "singles",
                    "doubles",
                    "handicap",
                    "skeet",
                    "clays",
                    "fivestand",
                    "doublesskeet",
                ]
                .into_iter()
                .map(str::to_string)
                .collect(),
                file_ids,
            },
            report: ReportConfig {
                output_file_prefix: "league-data-".to_string(),
                output_file_pattern: "%Y%m%d%H%M%S".to_string(),
                season_cutoff_month: 8,
            },
        }
    }
}
