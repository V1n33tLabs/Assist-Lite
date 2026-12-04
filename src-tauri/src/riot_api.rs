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
    entitlements_token: &str,
    puuid: &str,
    client_version: &str,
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

    // Fallback: probe account-xp across shards and pick the shard with actual level/XP progress
    for shard in ["ap", "na", "eu", "kr"] {
        if let Ok(resp) = client
            .get(format!("https://pd.{}.a.pvp.net/account-xp/v1/players/{}", shard, puuid))
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .header("X-Riot-Entitlements-JWT", entitlements_token)
            .header("X-Riot-ClientPlatform", CLIENT_PLATFORM)
            .header("X-Riot-ClientVersion", client_version)
            .timeout(std::time::Duration::from_secs(4))
            .send()
            .await
        {
            if let Ok(json) = resp.json::<Value>().await {
                let lvl = json["Progress"]["Level"].as_u64().unwrap_or(0);
                let xp = json["Progress"]["XP"].as_u64().unwrap_or(0);
                if lvl > 1 || xp > 0 {
                    return region_to_display(shard);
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
    let tokens = match profile_id {
        Some(pid) => get_tokens_from_profile(pid).await?,
        None => get_tokens_from_lockfile().await?,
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
        &tokens.entitlements_token,
        &tokens.puuid,
        &client_version,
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

    // 4. Player Card & Identity (Check modern v3 first, then v2 fallback)
    let mut player_card_url = None;
    for endpoint in [
        format!("{}/personalization/v3/players/{}/playerloadout", pd_base, tokens.puuid),
        format!("{}/personalization/v2/players/{}/playerloadout", pd_base, tokens.puuid),
    ] {
        if let Ok(resp) = client.get(&endpoint).headers(headers.clone()).send().await {
            if let Ok(json) = resp.json::<Value>().await {
                if let Some(card_id) = json["Identity"]["PlayerCardID"].as_str() {
                    if !card_id.is_empty() && card_id != "00000000-0000-0000-0000-000000000000" {
                        player_card_url = Some(format!(
                            "https://media.valorant-api.com/playercards/{}/smallart.png",
                            card_id
                        ));
                        break;
                    }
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StoreOffer {
    pub uuid: String,
    pub cost: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NightMarketOffer {
    pub uuid: String,
    #[serde(rename = "baseCost")]
    pub base_cost: u32,
    #[serde(rename = "discountCost")]
    pub discount_cost: u32,
    #[serde(rename = "discountPercent")]
    pub discount_percent: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NightMarketData {
    #[serde(rename = "remainingSeconds")]
    pub remaining_seconds: u64,
    pub offers: Vec<NightMarketOffer>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AccessoryOffer {
    pub uuid: String,
    #[serde(rename = "itemTypeId")]
    pub item_type_id: String,
    pub cost: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AccessoryStoreData {
    #[serde(rename = "remainingSeconds")]
    pub remaining_seconds: u64,
    pub offers: Vec<AccessoryOffer>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FetchedStoreData {
    #[serde(rename = "dailyRemainingSeconds")]
    pub daily_remaining_seconds: u64,
    #[serde(rename = "dailyOffers")]
    pub daily_offers: Vec<StoreOffer>,
    #[serde(rename = "nightMarket")]
    pub night_market: Option<NightMarketData>,
    pub accessories: Option<AccessoryStoreData>,
}

const VP_CURRENCY_ID: &str = "85ad13f7-3d1b-5128-9eb2-7cd8ee0b5741";
const KC_CURRENCY_ID: &str = "85ca954a-41f2-ce94-9b45-8ca3dd39a00d";

pub async fn fetch_account_store(
    profile_id: Option<&str>,
    fallback_region: Option<&str>,
) -> Result<FetchedStoreData, String> {
    let tokens = match profile_id {
        Some(pid) => get_tokens_from_profile(pid).await?,
        None => get_tokens_from_lockfile().await?,
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let client_version = fetch_client_version(&client).await;
    let (_region, shard) = fetch_region_and_shard(
        &client,
        &tokens.access_token,
        tokens.id_token.as_deref(),
        &tokens.entitlements_token,
        &tokens.puuid,
        &client_version,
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
    headers.insert("X-Riot-ClientPlatform", HeaderValue::from_static(CLIENT_PLATFORM));
    headers.insert(
        "X-Riot-ClientVersion",
        HeaderValue::from_str(&client_version).map_err(|e| e.to_string())?,
    );

    let pd_base = format!("https://pd.{}.a.pvp.net", shard);

    // Try modern POST /store/v3/storefront/{puuid} first, then GET /store/v2/storefront/{puuid}
    let mut store_json: Option<Value> = None;
    if let Ok(resp) = client
        .post(format!("{}/store/v3/storefront/{}", pd_base, tokens.puuid))
        .headers(headers.clone())
        .json(&serde_json::json!({}))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(json) = resp.json::<Value>().await {
                if json.get("SkinsPanelLayout").is_some() {
                    store_json = Some(json);
                }
            }
        }
    }

    if store_json.is_none() {
        if let Ok(resp) = client
            .get(format!("{}/store/v2/storefront/{}", pd_base, tokens.puuid))
            .headers(headers)
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<Value>().await {
                    store_json = Some(json);
                }
            }
        }
    }

    let json = store_json.ok_or_else(|| "Could not fetch store data from Riot.".to_string())?;

    // 1. Daily Store
    let daily_remaining_seconds = json["SkinsPanelLayout"]["SingleItemOffersRemainingDurationInSeconds"]
        .as_u64()
        .unwrap_or(0);

    let mut daily_offers = Vec::new();
    if let Some(offers) = json["SkinsPanelLayout"]["SingleItemStoreOffers"].as_array() {
        for o in offers {
            if let Some(uuid) = o["OfferID"].as_str() {
                let cost = o["Cost"][VP_CURRENCY_ID].as_u64().unwrap_or(0) as u32;
                daily_offers.push(StoreOffer {
                    uuid: uuid.to_string(),
                    cost,
                });
            }
        }
    } else if let Some(ids) = json["SkinsPanelLayout"]["SingleItemOffers"].as_array() {
        for id in ids {
            if let Some(uuid) = id.as_str() {
                daily_offers.push(StoreOffer {
                    uuid: uuid.to_string(),
                    cost: 0,
                });
            }
        }
    }

    // 2. Night Market (BonusStore)
    let night_market = json.get("BonusStore").and_then(|bs| {
        let offers_arr = bs["BonusStoreOffers"].as_array()?;
        if offers_arr.is_empty() {
            return None;
        }
        let rem = bs["BonusStoreRemainingDurationInSeconds"].as_u64().unwrap_or(0);
        let mut offers = Vec::new();
        for o in offers_arr {
            let offer = &o["Offer"];
            if let Some(uuid) = offer["OfferID"].as_str() {
                let base_cost = offer["Cost"][VP_CURRENCY_ID].as_u64().unwrap_or(0) as u32;
                let discount_cost = o["DiscountCosts"][VP_CURRENCY_ID].as_u64().unwrap_or(0) as u32;
                let discount_percent = o["DiscountPercent"].as_u64().unwrap_or(0) as u32;
                offers.push(NightMarketOffer {
                    uuid: uuid.to_string(),
                    base_cost,
                    discount_cost,
                    discount_percent,
                });
            }
        }
        Some(NightMarketData {
            remaining_seconds: rem,
            offers,
        })
    });

    // 3. Accessories Store (AccessoryStore)
    let accessories = json.get("AccessoryStore").and_then(|acc| {
        let offers_arr = acc["AccessoryStoreOffers"].as_array()?;
        if offers_arr.is_empty() {
            return None;
        }
        let rem = acc["AccessoryStoreRemainingDurationInSeconds"].as_u64().unwrap_or(0);
        let mut offers = Vec::new();
        for o in offers_arr {
            let offer = &o["Offer"];
            let cost = offer["Cost"][KC_CURRENCY_ID].as_u64().unwrap_or(0) as u32;
            if let Some(rewards) = offer["Rewards"].as_array() {
                if let Some(first) = rewards.first() {
                    if let (Some(uuid), Some(item_type_id)) = (
                        first["ItemID"].as_str(),
                        first["ItemTypeID"].as_str(),
                    ) {
                        offers.push(AccessoryOffer {
                            uuid: uuid.to_string(),
                            item_type_id: item_type_id.to_string(),
                            cost,
                        });
                    }
                }
            }
        }
        Some(AccessoryStoreData {
            remaining_seconds: rem,
            offers,
        })
    });

    Ok(FetchedStoreData {
        daily_remaining_seconds,
        daily_offers,
        night_market,
        accessories,
    })
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MatchHistoryEntry {
    #[serde(rename = "matchId")]
    pub match_id: String,
    #[serde(rename = "mapId")]
    pub map_id: String,
    pub queue: String,
    #[serde(rename = "isRanked")]
    pub is_ranked: bool,
    #[serde(rename = "agentId")]
    pub agent_id: Option<String>,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    #[serde(rename = "teamScore")]
    pub team_score: u32,
    #[serde(rename = "enemyScore")]
    pub enemy_score: u32,
    pub won: bool,
    #[serde(rename = "rrChange")]
    pub rr_change: i32,
    #[serde(rename = "startTimeMs")]
    pub start_time_ms: u64,
}

pub async fn fetch_match_history(
    profile_id: Option<&str>,
    fallback_region: Option<&str>,
) -> Result<Vec<MatchHistoryEntry>, String> {
    let tokens = match profile_id {
        Some(pid) => get_tokens_from_profile(pid).await?,
        None => get_tokens_from_lockfile().await?,
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let client_version = fetch_client_version(&client).await;
    let (_region, shard) = fetch_region_and_shard(
        &client,
        &tokens.access_token,
        tokens.id_token.as_deref(),
        &tokens.entitlements_token,
        &tokens.puuid,
        &client_version,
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
    headers.insert("X-Riot-ClientPlatform", HeaderValue::from_static(CLIENT_PLATFORM));
    headers.insert(
        "X-Riot-ClientVersion",
        HeaderValue::from_str(&client_version).map_err(|e| e.to_string())?,
    );

    let pd_base = format!("https://pd.{}.a.pvp.net", shard);

    // 1. Fetch competitive updates to map MatchID -> RankedRatingEarned
    let mut rr_map = std::collections::HashMap::<String, i32>::new();
    let cu_url = format!(
        "{}/mmr/v1/players/{}/competitiveupdates?startIndex=0&endIndex=10&queue=competitive",
        pd_base, tokens.puuid
    );
    if let Ok(cu_resp) = client.get(&cu_url).headers(headers.clone()).send().await {
        if let Ok(cu_json) = cu_resp.json::<Value>().await {
            if let Some(arr) = cu_json["Matches"].as_array() {
                for m in arr {
                    if let Some(id) = m["MatchID"].as_str() {
                        let rr = m["RankedRatingEarned"].as_i64().unwrap_or(0) as i32;
                        rr_map.insert(id.to_string(), rr);
                    }
                }
            }
        }
    }

    // 2. Fetch all-mode match history
    let hist_url = format!(
        "{}/match-history/v1/history/{}?startIndex=0&endIndex=5",
        pd_base, tokens.puuid
    );
    let hist_resp = client
        .get(&hist_url)
        .headers(headers.clone())
        .send()
        .await
        .map_err(|e| format!("Failed to fetch match history: {}", e))?;

    let hist_json: Value = hist_resp
        .json()
        .await
        .map_err(|e| format!("Invalid match history JSON: {}", e))?;

    let matches_arr = hist_json["History"]
        .as_array()
        .cloned()
        .unwrap_or_default();

    let mut entries = Vec::new();
    for m in matches_arr.into_iter().take(5) {
        let match_id = match m["MatchID"].as_str() {
            Some(id) if !id.is_empty() => id.to_string(),
            _ => continue,
        };
        let raw_queue = m["QueueID"].as_str().unwrap_or("unrated").to_lowercase();
        let is_ranked = raw_queue == "competitive";
        let queue = match raw_queue.as_str() {
            "competitive" => "Competitive".to_string(),
            "unrated" => "Unrated".to_string(),
            "swiftplay" => "Swiftplay".to_string(),
            "spikerush" => "Spike Rush".to_string(),
            "deathmatch" => "Deathmatch".to_string(),
            "hurm" => "Team Deathmatch".to_string(),
            "premier" => "Premier".to_string(),
            other => other.to_string(),
        };
        let rr_change = rr_map.get(&match_id).copied().unwrap_or(0);
        let start_time_ms = m["GameStartTime"].as_u64().unwrap_or(0);

        let mut map_id = String::new();
        let mut agent_id = None;
        let mut kills = 0u32;
        let mut deaths = 0u32;
        let mut assists = 0u32;
        let mut team_score = 0u32;
        let mut enemy_score = 0u32;
        let mut won = rr_change > 0;

        if let Ok(md_resp) = client
            .get(format!("{}/match-details/v1/matches/{}", pd_base, match_id))
            .headers(headers.clone())
            .send()
            .await
        {
            if let Ok(md_json) = md_resp.json::<Value>().await {
                map_id = md_json["matchInfo"]["mapId"].as_str().unwrap_or("").to_string();
                let mut my_team = String::new();
                if let Some(players) = md_json["players"].as_array() {
                    for p in players {
                        if p["subject"].as_str() == Some(tokens.puuid.as_str()) {
                            agent_id = p["characterId"].as_str().map(|s| s.to_string());
                            my_team = p["teamId"].as_str().unwrap_or("").to_string();
                            kills = p["stats"]["kills"].as_u64().unwrap_or(0) as u32;
                            deaths = p["stats"]["deaths"].as_u64().unwrap_or(0) as u32;
                            assists = p["stats"]["assists"].as_u64().unwrap_or(0) as u32;
                            break;
                        }
                    }
                }
                if let Some(teams) = md_json["teams"].as_array() {
                    for t in teams {
                        let tid = t["teamId"].as_str().unwrap_or("");
                        let rounds = t["roundsWon"].as_u64().unwrap_or(0) as u32;
                        if tid == my_team {
                            team_score = rounds;
                            won = t["won"].as_bool().unwrap_or(won);
                        } else {
                            enemy_score = rounds;
                        }
                    }
                }
            }
        }

        entries.push(MatchHistoryEntry {
            match_id,
            map_id,
            queue,
            is_ranked,
            agent_id,
            kills,
            deaths,
            assists,
            team_score,
            enemy_score,
            won,
            rr_change,
            start_time_ms,
        });
    }

    Ok(entries)
}
