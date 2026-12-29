mod download;
mod excel;
mod repository;
mod service;
mod standings;

pub use download::DownloadService;
pub use repository::TrapDataRepository;
pub use service::TrapService;

use crate::config::TrapProperties;

pub fn generate_report() -> anyhow::Result<()> {
    let properties = TrapProperties::default();
    let download = DownloadService::new(properties.clone());
    download.download_files()?;
    excel::generate_excel(&properties)
}
