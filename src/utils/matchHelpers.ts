export interface ResolvedAgent {
  name: string;
  iconUrl: string | null;
}

const agentCache = new Map<string, ResolvedAgent>();
let mapsCache: Map<string, string> | null = null;

export async function resolveAgent(agentUuid?: string): Promise<ResolvedAgent> {
  if (!agentUuid) return { name: "Agent", iconUrl: null };
  const cached = agentCache.get(agentUuid);
  if (cached) return cached;

  try {
    const resp = await fetch(`https://valorant-api.com/v1/agents/${agentUuid}`);
    if (resp.ok) {
      const json = await resp.json();
      const d = json.data;
      const agent: ResolvedAgent = {
        name: d?.displayName ?? "Agent",
        iconUrl: d?.displayIcon ?? null,
      };
      agentCache.set(agentUuid, agent);
      return agent;
    }
  } catch {
    // ignore
  }
  return { name: "Agent", iconUrl: null };
}

export async function resolveMapName(mapUrl: string): Promise<string> {
  if (!mapUrl) return "Unknown";
  if (!mapsCache) {
    mapsCache = new Map<string, string>();
    try {
      const resp = await fetch("https://valorant-api.com/v1/maps");
      if (resp.ok) {
        const json = await resp.json();
        for (const m of json.data ?? []) {
          if (m.mapUrl && m.displayName) {
            mapsCache.set(m.mapUrl.toLowerCase(), m.displayName);
          }
        }
      }
    } catch {
      // ignore
    }
  }

  const found = mapsCache.get(mapUrl.toLowerCase());
  if (found) return found;

  // Fallback: map Riot internal codenames to official names
  const parts = mapUrl.split("/").filter(Boolean);
  const raw = (parts[parts.length - 1] ?? "Unknown").toLowerCase();
  const CODENAMES: Record<string, string> = {
    jam: "Lotus",
    plummet: "Abyss",
    infinity: "Abyss",
    pitt: "Pearl",
    canyon: "Fracture",
    foxtrot: "Breeze",
    port: "Icebox",
    juliett: "Sunset",
    triad: "Haven",
    duality: "Bind",
    bonsai: "Split",
    ascent: "Ascent",
    rook: "Corrode",
  };
  return CODENAMES[raw] ?? parts[parts.length - 1] ?? "Unknown";
}
