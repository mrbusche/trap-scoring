use crate::config::TrapProperties;
use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use std::collections::HashSet;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const MAX_CONCURRENT_DOWNLOADS: usize = 10;

pub struct DownloadService {
    properties: TrapProperties,
    client: Client,
}

impl DownloadService {
    pub fn new(properties: TrapProperties) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to create HTTP client");
        Self { properties, client }
    }

    pub fn download_files(&self) -> Result<()> {
        let start = Instant::now();
        println!("Started downloading files");
        parallel_downloads(&self.properties.download.trap_types, |score_type| {
            self.process_file(score_type)
        })?;
        println!("Files downloaded in {} ms", start.elapsed().as_millis());
        Ok(())
    }
}

fn parallel_downloads<F>(types: &[String], download: F) -> Result<()>
where
    F: Fn(&str) -> Result<()> + Sync,
{
    let mut seen = HashSet::new();
    let types: Vec<&str> = types
        .iter()
        .map(String::as_str)
        .filter(|score_type| seen.insert(*score_type))
        .collect();
    let next = AtomicUsize::new(0);
    let mut failures = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..types.len().min(MAX_CONCURRENT_DOWNLOADS))
            .map(|_| {
                let types = &types;
                let next = &next;
                let download = &download;
                scope.spawn(move || {
                    let mut failures = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&score_type) = types.get(index) else {
                            break;
                        };
                        if let Err(error) = download(score_type)
                            .with_context(|| format!("Download failed for {score_type}"))
                        {
                            failures.push((index, error));
                        }
                    }
                    failures
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("download worker panicked"))
            .collect::<Vec<_>>()
    });
    if !failures.is_empty() {
        failures.sort_by_key(|(index, _)| *index);
        let details = failures
            .into_iter()
            .map(|(_, error)| format!("{error:#}"))
            .collect::<Vec<_>>()
            .join("\n");
        bail!("One or more downloads failed:\n{details}");
    }
    Ok(())
}

impl DownloadService {
    fn process_file(&self, score_type: &str) -> Result<()> {
        let file_id = self
            .properties
            .download
            .file_ids
            .get(score_type)
            .with_context(|| format!("Missing file ID for {score_type}"))?;
        println!("Downloading {score_type} file");
        let mut attempts = 0;
        let content = loop {
            attempts += 1;
            let response = self
                .client
                .get(format!(
                    "https://metabase.sssfonline.com/public/question/{file_id}.csv"
                ))
                .send();
            match response {
                Ok(response) if response.status().is_success() => {
                    break response.text().context("Failed to read CSV response")?;
                }

                Ok(response)
                    if response.status().as_u16() == 429 || response.status().is_server_error() =>
                {
                    if attempts > 4 {
                        bail!("Failed to download {score_type}: {}", response.status());
                    }
                    std::thread::sleep(Duration::from_millis(200 * 2_u64.pow(attempts - 1)));
                }
                Ok(response) => bail!("Failed to download {score_type}: {}", response.status()),
                Err(error) => {
                    if attempts > 4 {
                        return Err(error).context(format!("Failed to download {score_type}"));
                    }
                    std::thread::sleep(Duration::from_millis(200 * 2_u64.pow(attempts - 1)));
                }
            }
        };

        let clean = content.replace("  ", " ").replace('\u{2019}', "'");
        fs::write(format!("{score_type}.csv"), clean)
            .with_context(|| format!("Failed to write {score_type}.csv"))?;
        println!("Finished downloading {score_type} file");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Arc, Condvar, Mutex};

    #[test]
    fn downloads_concurrently_and_reports_all_failures() {
        let mut types: Vec<String> = ["one", "two", "three", "four", "five", "six", "one"]
            .into_iter()
            .map(str::to_string)
            .collect();
        types.extend((6..MAX_CONCURRENT_DOWNLOADS + 2).map(|i| format!("extra-{i}")));
        let mut expected = types.clone();
        expected.sort();
        expected.dedup();
        let (started_tx, started_rx) = mpsc::channel();
        let gate = Arc::new((Mutex::new(false), Condvar::new()));

        std::thread::scope(|scope| {
            let gate_for_downloads = Arc::clone(&gate);
            let worker = scope.spawn(move || {
                parallel_downloads(&types, |score_type| {
                    started_tx.send(score_type.to_string()).unwrap();
                    let (lock, condition) = &*gate_for_downloads;
                    let mut released = lock.lock().unwrap();
                    while !*released {
                        released = condition.wait(released).unwrap();
                    }
                    if score_type == "two" || score_type == "five" {
                        bail!("test failure for {score_type}");
                    }
                    Ok(())
                })
            });

            let first: Vec<_> = (0..MAX_CONCURRENT_DOWNLOADS)
                .filter_map(|_| started_rx.recv_timeout(Duration::from_secs(5)).ok())
                .collect();
            let additional = started_rx.try_recv().ok();
            let (lock, condition) = &*gate;
            *lock.lock().unwrap() = true;
            condition.notify_all();
            let error = worker.join().unwrap().unwrap_err().to_string();

            assert_eq!(first.len(), MAX_CONCURRENT_DOWNLOADS);
            assert!(additional.is_none());
            let mut attempted = first;
            attempted.extend(started_rx.try_iter());
            attempted.sort();
            assert_eq!(attempted, expected);
            assert!(error.contains("test failure for two"));
            assert!(error.contains("test failure for five"));
        });
    }
}
