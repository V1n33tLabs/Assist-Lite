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
  // Episode 9 / Current competitive tier mapping
  // 0: Unranked
  // 3,4,5: Iron 1,2,3
  // 6,7,8: Bronze 1,2,3
  // 9,10,11: Silver 1,2,3
  // 12,13,14: Gold 1,2,3
  // 15,16,17: Platinum 1,2,3
  // 18,19,20: Diamond 1,2,3
  // 21,22,23: Ascendant 1,2,3
  // 24,25,26: Immortal 1,2,3
  // 27: Radiant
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
