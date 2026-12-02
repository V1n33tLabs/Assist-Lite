export type RankTier =
  | "Unranked"
  | "Iron" | "Bronze" | "Silver" | "Gold"
  | "Platinum" | "Diamond" | "Ascendant"
  | "Immortal" | "Radiant";

export interface AccountRank {
  tier: RankTier;
  division: number; // 1-3, 0 for Immortal/Radiant
  rr: number;       // 0-100
  peakTier?: RankTier;
  peakDivision?: number;
}

export interface AccountOverview {
  level: number;
  xpProgress: number;    // 0-1 float (progress to next level)
  rank?: AccountRank;
  vpBalance: number;
  radianiteBalance: number;
  kingdomCredits: number;
  playerCardUrl?: string;
  titleText?: string;
}

export type AccountRegion = "NA" | "EU" | "AP" | "KR" | "BR" | "LATAM";

export interface Account {
  id: string;             // local uuid
  profileId?: string;     // Rust profile folder ID in %APPDATA%/assist-lite/profiles
  displayName: string;   // e.g. "Main" or "Smurf"
  riotId?: string;        // "GameName#TAG"
  puuid?: string;
  region?: AccountRegion;
  shard?: string;         // "na" | "eu" | "ap" | "kr"
  // Fetched overview data (cached)
  overview?: AccountOverview;
  lastUpdated?: string;   // ISO timestamp
  color?: string;         // user-chosen accent color for the card
  addedAt: string;        // ISO timestamp
  sessionExpired?: boolean;
}

export interface FetchedAccountData {
  puuid: string;
  riotId: string;
  region: AccountRegion;
  shard: string;
  level: number;
  xpProgress: number;
  rank: AccountRank;
  vpBalance: number;
  radianiteBalance: number;
  kingdomCredits: number;
  playerCardUrl?: string;
}
