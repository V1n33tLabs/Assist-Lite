use std::fs;
use std::path::PathBuf;
use std::process::Command;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RiotClientInstalls {
    rc_default: Option<String>,
    rc_live: Option<String>,
}

/// Returns %LOCALAPPDATA%\Riot Games\Riot Client
pub fn get_riot_local_dir() -> Result<PathBuf, String> {
    let local_app_data = dirs::data_local_dir()
        .ok_or_else(|| "Could not locate %LOCALAPPDATA%".to_string())?;
    Ok(local_app_data.join("Riot Games").join("Riot Client"))
}

/// Returns %LOCALAPPDATA%\Riot Games\Riot Client\Data\RiotGamesPrivateSettings.yaml
pub fn get_private_settings_path() -> Result<PathBuf, String> {
    Ok(get_riot_local_dir()?.join("Data").join("RiotGamesPrivateSettings.yaml"))
}

/// Returns %LOCALAPPDATA%\Riot Games\Riot Client\Config\lockfile
pub fn get_lockfile_path() -> Result<PathBuf, String> {
    Ok(get_riot_local_dir()?.join("Config").join("lockfile"))
}

/// Returns %APPDATA%\assist-lite\profiles
pub fn get_profiles_dir() -> Result<PathBuf, String> {
    let app_data = dirs::config_dir()
        .ok_or_else(|| "Could not locate %APPDATA%".to_string())?;
    let dir = app_data.join("assist-lite").join("profiles");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profiles dir: {}", e))?;
    Ok(dir)
}

/// Auto-detect RiotClientServices.exe from RiotClientInstalls.json or common paths
pub fn find_riot_client_exe(custom_path: Option<&str>) -> Result<PathBuf, String> {
    if let Some(p) = custom_path {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Ok(pb);
        }
    }

    let installs_json = PathBuf::from(r"C:\ProgramData\Riot Games\RiotClientInstalls.json");
    if installs_json.exists() {
        if let Ok(content) = fs::read_to_string(&installs_json) {
            if let Ok(parsed) = serde_json::from_str::<RiotClientInstalls>(&content) {
                for candidate in [parsed.rc_live, parsed.rc_default].into_iter().flatten() {
                    let pb = PathBuf::from(candidate);
                    if pb.exists() {
                        return Ok(pb);
                    }
                }
            }
        }
    }

    let fallbacks = [
        r"C:\Riot Games\Riot Client\RiotClientServices.exe",
        r"D:\Riot Games\Riot Client\RiotClientServices.exe",
        r"E:\Games\Riot Games\Riot Client\RiotClientServices.exe",
    ];
    for f in fallbacks {
        let pb = PathBuf::from(f);
        if pb.exists() {
            return Ok(pb);
        }
    }

    Err("Could not find RiotClientServices.exe. Set the path in Settings.".to_string())
}

/// Kills running Riot Client and VALORANT processes silently without console window popups
pub fn kill_riot_processes() {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        for proc_name in [
            "VALORANT-Win64-Shipping.exe",
            "VALORANT.exe",
            "RiotClientServices.exe",
            "RiotClientUx.exe",
            "RiotClientUxRender.exe",
            "RiotClientCrashHandler.exe",
        ] {
            let _ = Command::new("taskkill")
                .args(["/F", "/IM", proc_name])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        std::thread::sleep(std::time::Duration::from_millis(800));
    }
}

/// Extracts all cookies (including ssid) from RiotGamesPrivateSettings.yaml as a Cookie header string
pub fn extract_cookies_from_yaml(yaml_content: &str) -> Option<(String, Option<String>)> {
    let doc: serde_yaml::Value = serde_yaml::from_str(yaml_content).ok()?;
    let cookies = doc
        .get("riot-login")?
        .get("persist")?
        .get("session")?
        .get("cookies")?
        .as_sequence()?;

    let mut pairs = Vec::new();
    let mut ssid = None;

    for cookie in cookies {
        let name = cookie.get("name").and_then(|v| v.as_str());
        let value = cookie.get("value").and_then(|v| v.as_str());
        if let (Some(n), Some(v)) = (name, value) {
            if !v.is_empty() {
                if n == "ssid" {
                    ssid = Some(v.to_string());
                }
                pairs.push(format!("{}={}", n, v));
            }
        }
    }

    if pairs.is_empty() {
        None
    } else {
        Some((pairs.join("; "), ssid))
    }
}

/// Checks if RiotGamesPrivateSettings.yaml contains either the modern 2026 `psl.authorization.riot-client.refresh_token`
/// or the legacy `riot-login.persist.session.cookies` session.
pub fn has_persisted_auth(yaml_content: &str) -> bool {
    let Ok(doc) = serde_yaml::from_str::<serde_yaml::Value>(yaml_content) else {
        return false;
    };

    // Modern Riot Client (2025/2026): psl.authorization.riot-client.refresh_token
    if let Some(rt) = doc
        .get("psl")
        .and_then(|v| v.get("authorization"))
        .and_then(|v| v.get("riot-client"))
        .and_then(|v| v.get("refresh_token"))
        .and_then(|v| v.as_str())
    {
        if !rt.is_empty() {
            return true;
        }
    }

    // Legacy Riot Client: riot-login.persist.session.cookies (ssid)
    extract_cookies_from_yaml(yaml_content)
        .and_then(|(_, ssid)| ssid)
        .is_some()
}

/// Checks if the current RiotGamesPrivateSettings.yaml has an active persisted session
pub fn has_saved_session() -> bool {
    let Ok(path) = get_private_settings_path() else { return false };
    let Ok(content) = fs::read_to_string(path) else { return false };
    has_persisted_auth(&content)
}

/// Copies the current RiotGamesPrivateSettings.yaml into a profile folder
pub fn snapshot_current_session(profile_id: &str) -> Result<(), String> {
    let src = get_private_settings_path()?;
    if !src.exists() {
        return Err("No Riot Client session file found yet. Sign into Riot Client with 'Stay signed in' checked.".to_string());
    }
    let content = fs::read_to_string(&src)
        .map_err(|e| format!("Failed to read RiotGamesPrivateSettings.yaml: {}", e))?;

    if !has_persisted_auth(&content) {
        return Err("Not signed in yet (or 'Stay signed in' wasn't checked).".to_string());
    }

    let profile_dir = get_profiles_dir()?.join(profile_id);
    fs::create_dir_all(&profile_dir).map_err(|e| format!("Failed to create profile dir: {}", e))?;
    let dest = profile_dir.join("RiotGamesPrivateSettings.yaml");
    fs::write(&dest, content).map_err(|e| format!("Failed to save session snapshot: {}", e))?;

    Ok(())
}

/// Restores a profile's RiotGamesPrivateSettings.yaml into Riot Client Data dir
pub fn restore_profile_session(profile_id: &str) -> Result<(), String> {
    let profile_yaml = get_profiles_dir()?
        .join(profile_id)
        .join("RiotGamesPrivateSettings.yaml");

    if !profile_yaml.exists() {
        return Err("No saved session file for this account. Re-capture or sign in again.".to_string());
    }

    let dest = get_private_settings_path()?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to ensure Riot Data dir: {}", e))?;
    }

    fs::copy(&profile_yaml, &dest)
        .map_err(|e| format!("Failed to swap Riot session file: {}", e))?;
    Ok(())
}

/// Clears active session and opens Riot Client so the user can sign into a new account
pub fn open_riot_for_fresh_login(custom_path: Option<&str>) -> Result<(), String> {
    kill_riot_processes();
    let private_settings = get_private_settings_path()?;
    if private_settings.exists() {
        let _ = fs::remove_file(&private_settings);
    }
    let exe = find_riot_client_exe(custom_path)?;
    Command::new(exe)
        .spawn()
        .map_err(|e| format!("Failed to launch Riot Client: {}", e))?;
    Ok(())
}
