import type { RankTier } from "../types/account";

export function getRankColor(tier: RankTier): string {
  const map: Record<RankTier, string> = {
    Unranked: "#9090a8",
    Iron: "#9e9fa5",
    Bronze: "#c8a165",
    Silver: "#b4c4d4",
    Gold: "#d4a843",
    Platinum: "#60c8b4",
    Diamond: "#aad4f5",
    Ascendant: "#77f29a",
    Immortal: "#ff6060",
    Radiant: "#fff48e",
  };
  return map[tier] ?? "#9090a8";
}

export function getRankLabel(tier: RankTier, division: number): string {
  if (tier === "Immortal" || tier === "Radiant" || tier === "Unranked") return tier.toUpperCase();
  return `${tier.toUpperCase()} ${division || 1}`;
}

export function getRankIconUrl(tier: RankTier, division: number = 1): string {
  const baseMap: Record<RankTier, number> = {
    Unranked: 0,
    Iron: 3,
    Bronze: 6,
    Silver: 9,
    Gold: 12,
    Platinum: 15,
    Diamond: 18,
    Ascendant: 21,
    Immortal: 24,
    Radiant: 27,
  };

  let tierId = baseMap[tier] ?? 0;
  if (tier !== "Unranked" && tier !== "Radiant") {
    const divOffset = Math.max(0, Math.min(2, (division || 1) - 1));
    tierId += divOffset;
  }

  return `https://media.valorant-api.com/competitivetiers/03621f52-342b-cf4e-4f86-9350a49c6d04/${tierId}/largeicon.png`;
}

// Curated pool of high-quality official Valorant Agent Player Cards
const CURATED_AGENT_CARDS = [
  "https://media.valorant-api.com/playercards/3432dc3d-47da-4675-67ae-53adb1fdad5e/smallart.png", // Jett + Phoenix
  "https://media.valorant-api.com/playercards/1fb0bee0-49db-fb51-b090-bc834babdb2b/smallart.png", // Reyna ID
  "https://media.valorant-api.com/playercards/50ee5414-45cc-85f6-2ec8-cb96d86f6039/smallart.png", // Omen Mastery
  "https://media.valorant-api.com/playercards/e9c8d760-4d06-4037-4882-6bab3610d9ea/smallart.png", // Jett Mastery
  "https://media.valorant-api.com/playercards/20193915-488b-e8dc-edb8-7cbfe7a99b3c/smallart.png", // Yoru Mastery
  "https://media.valorant-api.com/playercards/6380e65b-4685-904d-1e80-4ab266493bae/smallart.png", // Viper Mastery
  "https://media.valorant-api.com/playercards/52995983-424c-9517-2fe8-3795e092edb8/smallart.png", // Sova Mastery
  "https://media.valorant-api.com/playercards/970c5624-42b9-8808-387e-bd9bacb2ef13/smallart.png", // Iso Mastery
  "https://media.valorant-api.com/playercards/e9368c54-41ba-5d07-f9aa-7f98650e9885/smallart.png", // Clove Mastery
  "https://media.valorant-api.com/playercards/4e2283eb-44c4-dd2e-c0a3-9fbcf5c574fc/smallart.png", // Gekko Mastery
  "https://media.valorant-api.com/playercards/e0d4094a-4ae9-ba8c-5a65-dc8cafbc7b96/smallart.png", // Fade Mastery
];

// Returns an account-unique agent card based on the account's PUUID, ID, or Riot ID
export function getUniqueAccountCard(identifier?: string): string {
  if (!identifier) return CURATED_AGENT_CARDS[0];
  let hash = 0;
  for (let i = 0; i < identifier.length; i++) {
    hash = (hash * 31 + identifier.charCodeAt(i)) % 2147483647;
  }
  const index = Math.abs(hash) % CURATED_AGENT_CARDS.length;
  return CURATED_AGENT_CARDS[index];
}

export function formatVP(amount: number): string {
  return amount.toLocaleString();
}

export function getRegionFlag(region?: string): string {
  const map: Record<string, string> = {
    NA: "🇺🇸", EU: "🇪🇺", AP: "🌏", KR: "🇰🇷", BR: "🇧🇷", LATAM: "🌎",
  };
  return map[region ?? ""] ?? "🌐";
}

export function getInitials(name: string): string {
  return name.slice(0, 2).toUpperCase();
}
