mod riot_api;
mod riot_client;

use std::fs;
use std::process::Command;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;

use riot_api::{FetchedAccountData, FetchedStoreData, MatchHistoryEntry};
use riot_client::{
    find_riot_client_exe, get_profiles_dir, has_saved_session, kill_riot_processes,
    open_riot_for_fresh_login, restore_profile_session, snapshot_current_session,
};

#[derive(serde::Serialize)]
pub struct CaptureResult {
    #[serde(rename = "profileId")]
    pub profile_id: String,
    pub data: FetchedAccountData,
}

/// Returns the auto-detected Riot Client path, or error message
#[tauri::command]
fn detect_riot_client_path() -> Result<String, String> {
    let path = find_riot_client_exe(None)?;
    Ok(path.to_string_lossy().to_string())
}

/// Returns true if RiotGamesPrivateSettings.yaml has a persisted session
#[tauri::command]
fn check_active_riot_session() -> bool {
    has_saved_session()
}

/// Captures the currently active Riot session.
/// Strategy: Try lockfile first (Riot Client is running), then fall back to saved YAML refresh_token.
#[tauri::command]
async fn capture_current_account(fallback_region: Option<String>) -> Result<CaptureResult, String> {
    let profile_id = Uuid::new_v4().to_string();

    // Snapshot the current RiotGamesPrivateSettings.yaml first (we need this for future launches)
    snapshot_current_session(&profile_id)?;

    // Fetch live Riot account info & Valorant stats
    // We pass the profile_id so it can try refresh_token from YAML,
    // but fetch_full_account_data also falls back to lockfile automatically
    let data = riot_api::fetch_full_account_data(Some(&profile_id), fallback_region.as_deref())
        .await
        .map_err(|e| {
            // Clean up snapshot if auth failed completely
            if let Ok(dir) = get_profiles_dir() {
                let _ = fs::remove_dir_all(dir.join(&profile_id));
            }
            format!("Could not fetch account data: {}. Make sure Riot Client is open and you are signed in.", e)
        })?;

    Ok(CaptureResult { profile_id, data })
}

/// Clears active session and opens Riot Client for signing into a new account
#[tauri::command]
fn open_fresh_riot_login(custom_path: Option<String>) -> Result<(), String> {
    open_riot_for_fresh_login(custom_path.as_deref())
}

/// Refreshes live Valorant stats for a saved account profile
#[tauri::command]
async fn refresh_account_stats(
    profile_id: String,
    fallback_region: Option<String>,
) -> Result<FetchedAccountData, String> {
    riot_api::fetch_full_account_data(Some(&profile_id), fallback_region.as_deref())
        .await
        .map_err(|e| format!("Refresh failed: {}. If Riot Client is running on this account, try again.", e))
}

/// Fetches live Daily Store, Night Market, and Accessories for a saved account profile
#[tauri::command]
async fn fetch_account_store(
    profile_id: String,
    fallback_region: Option<String>,
) -> Result<FetchedStoreData, String> {
    riot_api::fetch_account_store(Some(&profile_id), fallback_region.as_deref())
        .await
        .map_err(|e| format!("Store fetch failed: {}", e))
}

/// Fetches last 5 competitive matches for a saved account profile
#[tauri::command]
async fn fetch_match_history(
    profile_id: String,
    fallback_region: Option<String>,
) -> Result<Vec<MatchHistoryEntry>, String> {
    riot_api::fetch_match_history(Some(&profile_id), fallback_region.as_deref())
        .await
        .map_err(|e| format!("Match history fetch failed: {}", e))
}

/// Swaps the saved Riot session for `profile_id` and launches VALORANT
#[tauri::command]
fn launch_account(profile_id: String, custom_path: Option<String>) -> Result<String, String> {
    // 1. Kill any running Riot Client / VALORANT processes
    kill_riot_processes();

    // 2. Restore this account's RiotGamesPrivateSettings.yaml
    restore_profile_session(&profile_id)?;

    // 3. Find RiotClientServices.exe
    let riot_client = find_riot_client_exe(custom_path.as_deref())?;

    // 4. Launch directly into VALORANT
    Command::new(&riot_client)
        .args(["--launch-product=valorant", "--launch-patchline=live"])
        .spawn()
        .map_err(|e| format!("Failed to launch Riot Client: {}", e))?;

    Ok(format!("Launched VALORANT via {}", riot_client.display()))
}

/// Deletes a saved profile folder when removing an account
#[tauri::command]
fn delete_account_profile(profile_id: String) -> Result<(), String> {
    let dir = get_profiles_dir()?.join(profile_id);
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|e| format!("Failed to delete profile: {}", e))?;
    }
    Ok(())
}

/// Opens an in-app Redeem Code webview window (incognito so accounts never share cookies)
#[tauri::command]
async fn open_redeem_window(app: AppHandle, profile_id: String, account_name: String) -> Result<(), String> {
    let label = format!("redeem-{}", profile_id.replace('-', ""));
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.set_focus();
        return Ok(());
    }

    let url = WebviewUrl::External("https://redeem.riotgames.com/".parse().map_err(|e| format!("{}", e))?);
    WebviewWindowBuilder::new(&app, label, url)
        .title(format!("Redeem Code — {}", account_name))
        .inner_size(960.0, 720.0)
        .center()
        .incognito(true)
        .build()
        .map_err(|e| format!("Failed to open redeem window: {}", e))?;

    Ok(())
}

/// Downloads the new Valet.exe to %TEMP%, replaces the current executable in-place, and relaunches
#[tauri::command]
async fn download_and_install_update(app: AppHandle, url: String) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(&url)
        .header("User-Agent", "Valet-Updater")
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read update bytes: {}", e))?;

    let temp_path = std::env::temp_dir().join("Valet_new.exe");
    fs::write(&temp_path, &bytes)
        .map_err(|e| format!("Failed to write update: {}", e))?;

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not locate current executable: {}", e))?;
    let current_str = current_exe.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let temp_str = temp_path.to_string_lossy().trim_start_matches(r"\\?\").to_string();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let bat_path = std::env::temp_dir().join("valet_update.bat");
        let bat_content = format!(
            "@echo off\r\nping 127.0.0.1 -n 2 > nul\r\nmove /Y \"{}\" \"{}\"\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
            temp_str,
            current_str,
            current_str
        );
        fs::write(&bat_path, bat_content)
            .map_err(|e| format!("Failed to write updater script: {}", e))?;

        let bat_str = bat_path.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        Command::new("cmd")
            .args(["/C", &bat_str])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to launch updater: {}", e))?;
    }

    app.exit(0);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            detect_riot_client_path,
            check_active_riot_session,
            capture_current_account,
            open_fresh_riot_login,
            refresh_account_stats,
            fetch_account_store,
            fetch_match_history,
            launch_account,
            delete_account_profile,
            open_redeem_window,
            download_and_install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Assist Lite application");
}
