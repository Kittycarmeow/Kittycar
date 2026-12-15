use std::{fs, io::{self, Read}, path::{Component, Path, PathBuf}, time::Duration};

use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/skuza-oss/vodka/releases/latest";
const MAX_ZIP: u64 = 256 * 1024 * 1024;
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
const PAYLOAD: [&str; 2] = ["shader-replace", "kittycar.exe"];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    current_version: String,
    latest_version: String,
    update_available: bool,
    release_name: String,
    release_url: String,
    notes: String,
    asset_size: Option<u64>,
    source: &'static str,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

pub fn cleanup_old_launcher() {}

pub(crate) fn managed_root(root: &Path) -> bool {
    root.join("kittycar-engine.txt").is_file() && root.join("kittycar.exe").is_file()
}

fn bundled_root(base: &Path, exe: &Path) -> Result<PathBuf> {
    ensure!(managed_root(base), "Updates are available for the Kittycar engine bundle");
    let root = base.canonicalize().context("Opening the portable bundle")?;
    let bundled = root.join("kittycar.exe");
    ensure!(exe.canonicalize().ok().as_ref() == Some(&bundled),
        "Select the bundled kittycar.exe before updating");
    Ok(root)
}

fn version(raw: &str) -> Result<[u32; 3]> {
    let mut parts = raw.trim_start_matches('v').split('.');
    let mut value = [0; 3];
    for piece in &mut value {
        *piece = parts.next().context("Incomplete version")?.parse().context("Invalid version")?;
    }
    ensure!(parts.next().is_none(), "Unexpected version suffix");
    Ok(value)
}

fn client() -> Result<Client> {
    Ok(Client::builder().https_only(true).user_agent("Kittycar portable updater")
        .timeout(Duration::from_secs(120)).build()?)
}

fn latest(client: &Client, root: &Path) -> Result<(UpdateInfo, Asset)> {
    let output = crate::process::command(root.join("kittycar.exe")).arg("--version").output()
        .context("Reading the installed Kittycar engine version")?;
    ensure!(output.status.success(), "Could not read the installed Kittycar engine version");
    let stdout = String::from_utf8(output.stdout)?;
    let current = stdout.trim().strip_prefix("vodka ").context("Unrecognized engine version")?;
    let body = client.get(API).send()?.error_for_status()?.text()?;
    let release: Release = serde_json::from_str(&body)?;
    let new = release.tag_name.trim_start_matches('v');
    let asset = release.assets.into_iter().find(|asset| asset.name == "vodka-win64.zip")
        .context("The current release has no Windows package")?;
    ensure!(asset.size > 0 && asset.size <= MAX_ZIP, "Unexpected update archive size");
    let expected_url = format!("https://github.com/skuza-oss/vodka/releases/download/v{new}/vodka-win64.zip");
    ensure!(asset.browser_download_url == expected_url, "Unexpected update download URL");
    let info = UpdateInfo {
        current_version: current.into(),
        latest_version: new.into(),
        update_available: version(new)? > version(current)?,
        release_name: release.name.unwrap_or_else(|| release.tag_name.clone()),
        release_url: release.html_url,
        notes: release.body.unwrap_or_default(),
        asset_size: Some(asset.size),
        source: "GitHub",
    };
    Ok((info, asset))
}

pub fn check(base: &Path, exe: &Path) -> Result<UpdateInfo> {
    let root = bundled_root(base, exe)?;
    Ok(latest(&client()?, &root)?.0)
}

#[derive(Serialize, Clone)]
struct Progress {
    stage: &'static str,
    message: &'static str,
    bytes: u64,
    total: Option<u64>,
}

fn progress(app: &AppHandle, stage: &'static str, message: &'static str, bytes: u64, total: Option<u64>) {
    let _ = app.emit("update-progress", Progress { stage, message, bytes, total });
}

fn unpack(zip: fs::File, stage: &Path) -> Result<()> {
    let mut archive = ZipArchive::new(zip).context("Opening the verified release archive")?;
    let mut total = 0u64;
    let mut seen = std::collections::HashSet::new();
    let mut has_shader = false;
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let raw = entry.name();
        if raw != "vodka.exe" && !raw.starts_with("shader-replace/") {
            continue;
        }
        let name = entry.enclosed_name().context("Unsafe update path")?;
        ensure!(name.components().all(|part| {
            matches!(part, Component::Normal(value) if value.to_str().is_some_and(|v| !v.is_empty()
                && !v.ends_with('.') && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')))
        }), "Unsafe update filename");
        ensure!(!entry.is_symlink(), "Unexpected link in update");
        ensure!(seen.insert(raw.to_ascii_lowercase()), "Duplicate update file");
        has_shader |= raw.starts_with("shader-replace/") && raw.ends_with(".dxil");
        let size = entry.size();
        total = total.checked_add(size).context("Update archive exceeds size limit")?;
        ensure!(total <= MAX_UNPACKED, "Update archive exceeds size limit");
        let output = if raw == "vodka.exe" { stage.join("kittycar.exe") } else { stage.join(&name) };
        fs::create_dir_all(output.parent().context("Update file has no parent")?)?;
        let mut file = fs::File::options().write(true).create_new(true).open(output)?;
        ensure!(io::copy(&mut entry.take(size + 1), &mut file)? == size, "Update member size mismatch");

    }
    ensure!(has_shader && PAYLOAD[1..].iter().all(|name| stage.join(name).is_file()),
        "The release is missing the engine or replacement shaders");
    Ok(())
}

fn swap_payload(root: &Path, stage: &Path, backup: &Path) -> Result<()> {
    let mut changed = Vec::new();
    for name in PAYLOAD {
        let root_file = root.join(name);
        let old_file = backup.join(name);
        let had_old = root_file.exists();
        let step = (|| -> Result<()> {
            if had_old {
                fs::rename(&root_file, &old_file)?;
            }
            changed.push((name, had_old));
            fs::rename(stage.join(name), &root_file)?;
            Ok(())
        })();
        if let Err(error) = step {
            let mut rollback = Vec::new();
            for (previous, old) in changed.into_iter().rev() {
                let current = root.join(previous);
                if current.exists() && let Err(error) = fs::rename(&current, stage.join(previous)) {
                    rollback.push(error.to_string());
                    continue;
                }
                if old && let Err(error) = fs::rename(backup.join(previous), current) {
                    rollback.push(error.to_string());
                }
            }
            ensure!(rollback.is_empty(), "Update failed: {error:#}. Restore the previous files from {}. Rollback errors: {}",
                backup.display(), rollback.join("; "));
            return Err(error).with_context(|| format!("Replacing {name}; previous files restored"));
        }
    }
    Ok(())
}

pub fn install(app: &AppHandle, base: &Path, exe: &Path) -> Result<UpdateInfo> {
    let root = bundled_root(base, exe)?;
    let client = client()?;
    let (mut info, asset) = latest(&client, &root)?;
    if !info.update_available {
        return Ok(info);
    }
    let expected = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:"))
        .filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("GitHub did not provide a SHA-256 digest for this release")?;
    progress(app, "downloading", "Downloading the verified engine package", 0, Some(asset.size));
    let mut response = client.get(&asset.browser_download_url).send()?.error_for_status()?;
    let stage = tempfile::tempdir_in(&root)?;
    let zip_path = stage.path().join("release.zip");
    let mut file = fs::File::create(&zip_path)?;
    let mut sha = Sha256::new();
    let mut bytes = 0u64;
    let mut chunk = vec![0; 128 * 1024];
    loop {
        let read = response.read(&mut chunk)?;
        if read == 0 { break; }
        bytes += read as u64;
        ensure!(bytes <= asset.size, "Update download exceeds its advertised size");
        sha.update(&chunk[..read]);
        io::Write::write_all(&mut file, &chunk[..read])?;
        progress(app, "downloading", "Downloading the VODKA package", bytes, Some(asset.size));
    }
    ensure!(bytes == asset.size && format!("{:x}", sha.finalize()).eq_ignore_ascii_case(expected),
        "Engine download failed SHA-256 verification");
    drop(file);
    progress(app, "installing", "Installing the engine and matching shader pack", bytes, Some(bytes));
    unpack(fs::File::open(zip_path)?, stage.path())?;
    // Store the previous matched payload outside the live shader directory.
    let backup = tempfile::Builder::new().prefix("kittycar-engine-backup-").tempdir_in(&root)?.keep();
    crate::ensure_no_game_process(exe)?;
    swap_payload(&root, stage.path(), &backup)?;
    info.current_version = info.latest_version.clone();
    info.update_available = false;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_is_numeric_and_stable_release_only() {
        assert!(version("v0.7.10").unwrap() > version("0.7.5").unwrap());
        assert!(version("0.7.10-rc.1").is_err());
    }

    #[test]
    fn failed_install_restores_the_previous_engine_and_pack() {
        let root = tempfile::tempdir().unwrap();
        let stage = tempfile::tempdir_in(root.path()).unwrap();
        let backup = tempfile::tempdir_in(root.path()).unwrap();
        for name in PAYLOAD {
            fs::write(root.path().join(name), b"old").unwrap();
        }
        for name in &PAYLOAD[..1] {
            fs::write(stage.path().join(name), b"new").unwrap();
        }
        assert!(swap_payload(root.path(), stage.path(), backup.path()).is_err());
        for name in PAYLOAD {
            assert_eq!(fs::read(root.path().join(name)).unwrap(), b"old");
        }
    }

    #[test]
    #[ignore = "uses a local release bundle and the GitHub API"]
    fn verifies_real_windows_package_and_checks_current_version() {
        let zip = std::env::var_os("KITTYCAR_UPDATER_TEST_ZIP").unwrap();
        let bundle = PathBuf::from(std::env::var_os("KITTYCAR_UPDATER_TEST_BUNDLE").unwrap());
        let stage = tempfile::tempdir().unwrap();
        unpack(fs::File::open(zip).unwrap(), stage.path()).unwrap();
        assert!(stage.path().join("kittycar.exe").is_file());
        assert!(!stage.path().join("vodka-launcher.exe").exists());
        let info = check(&bundle, &bundle.join("kittycar.exe")).unwrap();
        assert_eq!(info.current_version, "0.7.5");
        assert!(version(&info.latest_version).unwrap() >= version(&info.current_version).unwrap());
    }
}