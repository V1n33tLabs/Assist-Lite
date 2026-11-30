mod riot_api;
mod riot_client;

use std::fs;
use std::process::Command;
use uuid::Uuid;

use riot_api::FetchedAccountData;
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
            launch_account,
            delete_account_profile,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Assist Lite application");
}
