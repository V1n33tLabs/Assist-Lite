use std::fs;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use reqwest::header::{AUTHORIZATION, COOKIE, HeaderMap, HeaderValue, USER_AGENT};
use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::riot_client::{extract_cookies_from_yaml, get_lockfile_path, get_profiles_dir};

const CLIENT_PLATFORM: &str = "ew0KCSJwbGF0Zm9ybVR5cGUiOiAiUEMiLA0KCSJwbGF0Zm9ybU9TIjogIldpbmRvd3MiLA0KCSJwbGF0Zm9ybU9TVmVyc2lvbiI6ICIxMC4wLjE5MDQyLjEuMjU2LjY0Yml0IiwNCgkicGxhdGZvcm1DaGlwc2V0IjogIlVua25vd24iDQp9";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FetchedRank {
    pub tier: String,
    pub division: u32,
    pub rr: u32,
    #[serde(rename = "peakTier")]
    pub peak_tier: Option<String>,
    #[serde(rename = "peakDivision")]
    pub peak_division: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FetchedAccountData {
    pub puuid: String,
    #[serde(rename = "riotId")]
    pub riot_id: String,
    pub region: String,
    pub shard: String,
    pub level: u32,
    #[serde(rename = "xpProgress")]
    pub xp_progress: f64,
    pub rank: FetchedRank,
    #[serde(rename = "vpBalance")]
    pub vp_balance: u32,
    #[serde(rename = "radianiteBalance")]
    pub radianite_balance: u32,
    #[serde(rename = "kingdomCredits")]
    pub kingdom_credits: u32,
    #[serde(rename = "playerCardUrl")]
    pub player_card_url: Option<String>,
}

pub struct RiotTokens {
    access_token: String,
    id_token: Option<String>,
    entitlements_token: String,
    puuid: String,
    riot_id: String,
}

fn tier_id_to_rank(tier_id: u32) -> (String, u32) {
    match tier_id {
        0..=2 => ("Unranked".to_string(), 0),
        3 => ("Iron".to_string(), 1),
        4 => ("Iron".to_string(), 2),
        5 => ("Iron".to_string(), 3),
        6 => ("Bronze".to_string(), 1),
        7 => ("Bronze".to_string(), 2),
        8 => ("Bronze".to_string(), 3),
        9 => ("Silver".to_string(), 1),
        10 => ("Silver".to_string(), 2),
        11 => ("Silver".to_string(), 3),
        12 => ("Gold".to_string(), 1),
        13 => ("Gold".to_string(), 2),
        14 => ("Gold".to_string(), 3),
        15 => ("Platinum".to_string(), 1),
        16 => ("Platinum".to_string(), 2),
        17 => ("Platinum".to_string(), 3),
        18 => ("Diamond".to_string(), 1),
        19 => ("Diamond".to_string(), 2),
        20 => ("Diamond".to_string(), 3),
        21 => ("Ascendant".to_string(), 1),
        22 => ("Ascendant".to_string(), 2),
        23 => ("Ascendant".to_string(), 3),
        24 => ("Immortal".to_string(), 1),
        25 => ("Immortal".to_string(), 2),
        26 => ("Immortal".to_string(), 3),
        27 => ("Radiant".to_string(), 0),
        _ => ("Unranked".to_string(), 0),
    }
}

fn region_to_display(live: &str) -> (String, String) {
    let lower = live.to_lowercase();
    match lower.as_str() {
        "na" => ("NA".to_string(), "na".to_string()),
        "latam" => ("LATAM".to_string(), "na".to_string()),
        "br" => ("BR".to_string(), "na".to_string()),
        "eu" => ("EU".to_string(), "eu".to_string()),
        "ap" => ("AP".to_string(), "ap".to_string()),
        "kr" => ("KR".to_string(), "kr".to_string()),
        "pbe" => ("NA".to_string(), "pbe".to_string()),
        _ => (live.to_uppercase(), lower),
    }
}

/// Get tokens from the running Riot Client local API (lockfile).
/// This is the MOST RELIABLE method — works whenever Riot Client is open and signed in.
pub async fn get_tokens_from_lockfile() -> Result<RiotTokens, String> {
    let lockfile_path = get_lockfile_path()?;
    if !lockfile_path.exists() {
        return Err("Riot Client is not running. Please open Riot Client and sign in.".to_string());
    }

    // Lockfile is locked while Riot is running — read with retry
    let content = read_locked_file(&lockfile_path)?;
    let parts: Vec<&str> = content.trim().split(':').collect();
    if parts.len() < 4 {
        return Err("Invalid lockfile format. Try restarting Riot Client.".to_string());
    }
    let port = parts[2];
    let password = parts[3];
    let auth_header = format!("Basic {}", BASE64.encode(format!("riot:{}", password)));

    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    // Get access token + entitlements from local Riot Client
    let ent_res: Value = client
        .get(format!("https://127.0.0.1:{}/entitlements/v1/token", port))
        .header(AUTHORIZATION, &auth_header)
        .send()
        .await
        .map_err(|e| format!("Could not reach Riot Client at port {}: {}. Is Riot Client fully loaded?", port, e))?
        .json()
        .await
        .map_err(|e| format!("Failed to parse Riot Client response: {}", e))?;

    let access_token = ent_res["accessToken"]
        .as_str()
        .ok_or_else(|| "Riot Client is open but not signed in yet. Please complete login first.".to_string())?
        .to_string();
    let entitlements_token = ent_res["token"]
        .as_str()
        .ok_or_else(|| "Missing entitlements token from Riot Client.".to_string())?
        .to_string();
    let puuid = ent_res["subject"]
        .as_str()
        .ok_or_else(|| "Missing PUUID from Riot Client.".to_string())?
        .to_string();

    // Get id_token separately for region detection
    let id_token = get_id_token_from_lockfile(&client, &auth_header, port).await.ok();

    // Get Riot ID from userinfo
    let riot_id = fetch_riot_id_from_userinfo(&access_token).await
        .unwrap_or_else(|_| "Unknown#0000".to_string());

    Ok(RiotTokens {
        access_token,
        id_token,
        entitlements_token,
        puuid,
        riot_id,
    })
}

/// Try to get the id_token from the local Riot Client session endpoint
async fn get_id_token_from_lockfile(
    client: &reqwest::Client,
    auth_header: &str,
    port: &str,
) -> Result<String, String> {
    let resp: Value = client
        .get(format!("https://127.0.0.1:{}/rso-auth/v2/authorizations", port))
        .header(AUTHORIZATION, auth_header)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    resp["authorization"]["id_token"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "No id_token in session".to_string())
}

/// Read a file that may be locked, with simple retry
fn read_locked_file(path: &std::path::PathBuf) -> Result<String, String> {
    for _ in 0..5 {
        match fs::read_to_string(path) {
            Ok(s) if !s.is_empty() => return Ok(s),
            _ => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
    fs::read_to_string(path).map_err(|e| format!("Failed to read lockfile: {}", e))
}

/// Get tokens from a saved profile's YAML file using refresh_token exchange.
/// Used when Riot Client is NOT running but we have a saved refresh_token.
pub async fn get_tokens_from_profile(profile_id: &str) -> Result<RiotTokens, String> {
    let profile_yaml = get_profiles_dir()?
        .join(profile_id)
        .join("RiotGamesPrivateSettings.yaml");
    if !profile_yaml.exists() {
        return Err("No saved session for this account. Please re-add it.".to_string());
    }
    let yaml = fs::read_to_string(&profile_yaml).map_err(|e| e.to_string())?;

    // Try modern 2026+ refresh_token from psl.authorization.riot-client.refresh_token
    if let Ok(doc) = serde_yaml::from_str::<serde_yaml::Value>(&yaml) {
        if let Some(refresh_token) = doc
            .get("psl")
            .and_then(|v| v.get("authorization"))
            .and_then(|v| v.get("riot-client"))
            .and_then(|v| v.get("refresh_token"))
            .and_then(|v| v.as_str())
        {
            if !refresh_token.is_empty() {
                match exchange_refresh_token(refresh_token).await {
                    Ok(tokens) => return Ok(tokens),
                    Err(e) => {
                        // Refresh token may be expired — log but try cookie fallback
                        eprintln!("Refresh token exchange failed: {}", e);
                    }
                }
            }
        }
    }

    // Fallback: legacy cookie re-auth (pre-2025 Riot Client format)
    if let Some((cookie_header, _)) = extract_cookies_from_yaml(&yaml) {
        if let Ok(tokens) = try_cookie_reauth(&cookie_header).await {
            return Ok(tokens);
        }
    }

    Err("Session expired. Please open Riot Client, sign in, then use 'Import Currently Signed-In Account'.".to_string())
}

async fn exchange_refresh_token(refresh_token: &str) -> Result<RiotTokens, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .post("https://auth.riotgames.com/token")
        .header(USER_AGENT, "RiotClient/99.0.0.2279282.4374337 rso-auth (Windows;10;;Professional, x64)")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "grant_type=refresh_token&refresh_token={}&client_id=riot-client&redirect_uri=http%3A%2F%2Flocalhost%2Fredirect",
            urlencoding::encode(refresh_token)
        ))
        .send()
        .await
        .map_err(|e| format!("Refresh token request failed: {}", e))?;

    let status = resp.status();
    let body = resp.text().await.map_err(|e| format!("Failed to read response: {}", e))?;
    let json: Value = serde_json::from_str(&body)
        .map_err(|_| format!("Invalid response from Riot auth server (status {}): {}", status, &body[..body.len().min(200)]))?;

    let access_token = json["access_token"]
        .as_str()
        .ok_or_else(|| {
            if let Some(err) = json["error"].as_str() {
                format!("Riot rejected refresh token: {} (token may be expired)", err)
            } else {
                format!("No access token in response (status {})", status)
            }
        })?
        .to_string();

    let id_token = json["id_token"].as_str().map(|s| s.to_string());

    build_tokens_from_access(access_token, id_token).await
}

async fn try_cookie_reauth(cookie_header: &str) -> Result<RiotTokens, String> {
    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let auth_url = "https://auth.riotgames.com/authorize?redirect_uri=https%3A%2F%2Fplayvalorant.com%2Fopt_in&client_id=play-valorant-web-prod&response_type=token%20id_token&nonce=1&scope=account%20openid";

    let resp = client
        .get(auth_url)
        .header(COOKIE, cookie_header)
        .header(USER_AGENT, "RiotClient/99.0.0.2279282.4374337 rso-auth (Windows;10;;Professional, x64)")
        .send()
        .await
        .map_err(|e| format!("Cookie re-auth request failed: {}", e))?;

    let location = resp
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Session expired (no redirect)".to_string())?;

    let access_token = extract_fragment_param(location, "access_token")
        .ok_or_else(|| "Session expired".to_string())?;
    let id_token = extract_fragment_param(location, "id_token");

    build_tokens_from_access(access_token, id_token).await
}

async fn build_tokens_from_access(
    access_token: String,
    id_token: Option<String>,
) -> Result<RiotTokens, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let ent_resp: Value = client
        .post("https://entitlements.auth.riotgames.com/api/token/v1")
        .header(AUTHORIZATION, format!("Bearer {}", access_token))
        .json(&serde_json::json!({}))
        .send()
        .await
        .map_err(|e| format!("Entitlements request failed: {}", e))?
        .json()
        .await
        .map_err(|e| format!("Entitlements parse failed: {}", e))?;

    let entitlements_token = ent_resp["entitlements_token"]
        .as_str()
        .ok_or_else(|| "Failed to obtain entitlements token.".to_string())?
        .to_string();

    let (riot_id, puuid) = fetch_userinfo_with_puuid(&access_token).await?;

    Ok(RiotTokens {
        access_token,
        id_token,
        entitlements_token,
        puuid,
        riot_id,
    })
}

fn extract_fragment_param(url: &str, key: &str) -> Option<String> {
    let fragment = url.split('#').nth(1)?;
    for pair in fragment.split('&') {
        let mut kv = pair.splitn(2, '=');
        if kv.next() == Some(key) {
            return kv.next().map(|s| s.to_string());
        }
    }
    None
}

async fn fetch_riot_id_from_userinfo(access_token: &str) -> Result<String, String> {
    let (riot_id, _) = fetch_userinfo_with_puuid(access_token).await?;
    Ok(riot_id)
}

async fn fetch_userinfo_with_puuid(access_token: &str) -> Result<(String, String), String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let info: Value = client
        .get("https://auth.riotgames.com/userinfo")
        .header(AUTHORIZATION, format!("Bearer {}", access_token))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch userinfo: {}", e))?
        .json()
        .await
        .map_err(|e| format!("Failed to parse userinfo: {}", e))?;

    let puuid = info["sub"]
        .as_str()
        .ok_or_else(|| "Missing PUUID in userinfo.".to_string())?
        .to_string();
    let game_name = info["acct"]["game_name"].as_str().unwrap_or("Player");
    let tag_line = info["acct"]["tag_line"].as_str().unwrap_or("0000");

    Ok((format!("{}#{}", game_name, tag_line), puuid))
}

async fn fetch_client_version(client: &reqwest::Client) -> String {
    if let Ok(resp) = client
        .get("https://valorant-api.com/v1/version")
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(v) = json["data"]["riotClientVersion"].as_str() {
                return v.to_string();
            }
        }
    }
    "release-09.10-shipping-10-2954791".to_string()
}

async fn fetch_region_and_shard(
    client: &reqwest::Client,
    access_token: &str,
    id_token: Option<&str>,
    fallback_region: Option<&str>,
) -> (String, String) {
    if let Some(idt) = id_token {
        if let Ok(resp) = client
            .put("https://riot-geo.pas.si.riotgames.com/pas/v1/product/valorant")
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .json(&serde_json::json!({ "id_token": idt }))
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await
        {
            if let Ok(json) = resp.json::<Value>().await {
                if let Some(live) = json["affinities"]["live"].as_str() {
                    return region_to_display(live);
                }
            }
        }
    }
    region_to_display(fallback_region.unwrap_or("ap"))
}

/// Fetches full live account data.
/// Order of token resolution:
/// 1. Lockfile (Riot Client is running) — MOST RELIABLE
/// 2. Profile YAML refresh_token exchange — for offline stats refresh
/// 3. Profile YAML legacy cookie re-auth — last resort
pub async fn fetch_full_account_data(
    profile_id: Option<&str>,
    fallback_region: Option<&str>,
) -> Result<FetchedAccountData, String> {
    // Always try lockfile first if Riot Client is running
    let tokens = match get_tokens_from_lockfile().await {
        Ok(t) => t,
        Err(lockfile_err) => {
            // Riot Client is not running — try profile YAML methods
            match profile_id {
                Some(pid) => get_tokens_from_profile(pid)
                    .await
                    .map_err(|profile_err| {
                        format!(
                            "Could not get tokens. Lockfile: {}. Profile: {}",
                            lockfile_err, profile_err
                        )
                    })?,
                None => return Err(format!("Please open Riot Client first. {}", lockfile_err)),
            }
        }
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let client_version = fetch_client_version(&client).await;
    let (region, shard) = fetch_region_and_shard(
        &client,
        &tokens.access_token,
        tokens.id_token.as_deref(),
        fallback_region,
    )
    .await;

    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {}", tokens.access_token)).map_err(|e| e.to_string())?,
    );
    headers.insert(
        "X-Riot-Entitlements-JWT",
        HeaderValue::from_str(&tokens.entitlements_token).map_err(|e| e.to_string())?,
    );
    headers.insert(
        "X-Riot-ClientPlatform",
        HeaderValue::from_static(CLIENT_PLATFORM),
    );
    headers.insert(
        "X-Riot-ClientVersion",
        HeaderValue::from_str(&client_version).map_err(|e| e.to_string())?,
    );

    let pd_base = format!("https://pd.{}.a.pvp.net", shard);

    // 1. Account Level & XP
    let (mut level, mut xp_progress) = (1u32, 0.0f64);
    if let Ok(resp) = client
        .get(format!("{}/account-xp/v1/players/{}", pd_base, tokens.puuid))
        .headers(headers.clone())
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(lvl) = json["Progress"]["Level"].as_u64() {
                level = lvl as u32;
            }
            if let Some(xp) = json["Progress"]["XP"].as_f64() {
                xp_progress = (xp / 5000.0).clamp(0.0, 1.0);
            }
        }
    }

    // 2. MMR / Competitive Rank & RR
    let mut rank = FetchedRank {
        tier: "Unranked".to_string(),
        division: 0,
        rr: 0,
        peak_tier: None,
        peak_division: None,
    };
    if let Ok(resp) = client
        .get(format!("{}/mmr/v1/players/{}", pd_base, tokens.puuid))
        .headers(headers.clone())
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(comp) = json["QueueSkills"]["competitive"]["SeasonalInfoBySeasonID"].as_object() {
                let mut best_tier_id = 0u32;
                let mut latest_tier_id = 0u32;
                let mut latest_rr = 0u32;

                for (_season_id, s_val) in comp {
                    let tier = s_val["CompetitiveTier"].as_u64().unwrap_or(0) as u32;
                    let rr = s_val["RankedRating"].as_u64().unwrap_or(0) as u32;
                    if tier > best_tier_id {
                        best_tier_id = tier;
                    }
                    if tier > 0 {
                        latest_tier_id = tier;
                        latest_rr = rr;
                    }
                }

                if let Some(lcu_tier) = json["LatestCompetitiveUpdate"]["TierAfterUpdate"].as_u64() {
                    if lcu_tier > 0 {
                        latest_tier_id = lcu_tier as u32;
                        latest_rr = json["LatestCompetitiveUpdate"]["RankedRatingAfterUpdate"]
                            .as_u64()
                            .unwrap_or(latest_rr as u64) as u32;
                    }
                }

                let (t_name, t_div) = tier_id_to_rank(latest_tier_id);
                rank.tier = t_name;
                rank.division = t_div;
                rank.rr = latest_rr;

                if best_tier_id > 0 {
                    let (p_name, p_div) = tier_id_to_rank(best_tier_id);
                    rank.peak_tier = Some(p_name);
                    rank.peak_division = Some(p_div);
                }
            }
        }
    }

    // 3. Wallet (VP, Radianite, Kingdom Credits)
    let (mut vp_balance, mut radianite_balance, mut kingdom_credits) = (0u32, 0u32, 0u32);
    if let Ok(resp) = client
        .get(format!("{}/store/v1/wallet/{}", pd_base, tokens.puuid))
        .headers(headers.clone())
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            vp_balance = json["Balances"]["85ad13f7-3d1b-5128-9eb2-7cd8ee0b5741"]
                .as_u64()
                .unwrap_or(0) as u32;
            radianite_balance = json["Balances"]["e59aa87c-4cbf-517a-5983-6e81511be9b7"]
                .as_u64()
                .unwrap_or(0) as u32;
            kingdom_credits = json["Balances"]["85ca954a-41f2-ce94-9b45-8ca3dd39a00d"]
                .as_u64()
                .unwrap_or(0) as u32;
        }
    }

    // 4. Player Card & Identity
    let mut player_card_url = None;
    if let Ok(resp) = client
        .get(format!("{}/personalization/v2/players/{}/playerloadout", pd_base, tokens.puuid))
        .headers(headers.clone())
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(card_id) = json["Identity"]["PlayerCardID"].as_str() {
                player_card_url = Some(format!(
                    "https://media.valorant-api.com/playercards/{}/smallart.png",
                    card_id
                ));
            }
        }
    }

    // Fallback: If playerloadout endpoint didn't give a card, try player-preferences or default card
    if player_card_url.is_none() {
        if let Ok(resp) = client
            .get(format!("{}/player-preferences/v1/data", pd_base))
            .headers(headers)
            .send()
            .await
        {
            if let Ok(json) = resp.json::<Value>().await {
                if let Some(card_id) = json["Identity"]["PlayerCardID"].as_str() {
                    player_card_url = Some(format!(
                        "https://media.valorant-api.com/playercards/{}/smallart.png",
                        card_id
                    ));
                }
            }
        }
    }

    Ok(FetchedAccountData {
        puuid: tokens.puuid,
        riot_id: tokens.riot_id,
        region,
        shard,
        level,
        xp_progress,
        rank,
        vp_balance,
        radianite_balance,
        kingdom_credits,
        player_card_url,
    })
}
