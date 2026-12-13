use serde::Serialize;
use anyhow::Result;
use tauri::AppHandle;
use std::path::Path;
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_url: String,
    pub notes: String,
    pub asset_url: Option<String>,
    pub asset_size: Option<u64>,
    pub checksums_url: Option<String>,
    /// Which release host this came from ("GitHub" or "git.gtahub.st").
    pub source: String,
}
pub fn cleanup_old_launcher() {}
pub fn check() -> Result<UpdateInfo> { anyhow::bail!("Local build. Updates are disabled.") }
pub fn install_and_restart(_: &AppHandle, _: &Path, _: &Path) -> Result<UpdateInfo> { check() }
