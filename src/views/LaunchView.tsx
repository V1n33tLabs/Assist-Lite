import { motion } from "framer-motion";
import { Rocket, ChevronRight, AlertTriangle } from "lucide-react";
import type { Account } from "../types/account";
import { getRegionFlag, getRankColor, getRankLabel } from "../utils/rankHelpers";

interface LaunchViewProps {
  accounts: Account[];
  activeId: string | null;
  onSelect: (id: string) => void;
  onLaunch: (id: string) => void;
  launchingId: string | null;
}

export function LaunchView({ accounts, activeId, onSelect, onLaunch, launchingId }: LaunchViewProps) {
  const active = accounts.find(a => a.id === activeId);

  return (
    <div className="flex flex-col h-full px-6 py-5">
      <div className="mb-5">
        <h1 className="font-black text-lg tracking-tight" style={{ color: "var(--color-text-primary)" }}>Launch</h1>
        <p className="text-xs mt-0.5" style={{ color: "var(--color-text-muted)" }}>Select an account and launch VALORANT</p>
      </div>

      {accounts.length === 0 ? (
        <div className="flex-1 flex items-center justify-center">
          <p className="text-sm" style={{ color: "var(--color-text-muted)" }}>No accounts added yet.</p>
        </div>
      ) : (
        <div className="flex flex-col gap-3">
          {/* Account selector list */}
          <div
            className="rounded-xl overflow-hidden"
            style={{ border: "1px solid var(--color-border)", background: "var(--color-bg-card)" }}
          >
            {accounts.map((acc, i) => {
              const sel = acc.id === activeId;
              const accent = acc.color ?? "#ff4655";
              const rank = acc.overview?.rank;
              return (
                <button
                  key={acc.id}
                  onClick={() => onSelect(acc.id)}
                  className="w-full flex items-center gap-3 px-4 py-3 text-left transition-colors"
                  style={{
                    background: sel ? `${accent}11` : "transparent",
                    borderBottom: i < accounts.length - 1 ? "1px solid var(--color-border-subtle)" : "none",
                  }}
                >
                  {/* Color dot */}
                  <div className="w-2 h-2 rounded-full shrink-0" style={{ background: sel ? accent : "var(--color-border)" }} />

                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="font-semibold text-sm truncate" style={{ color: "var(--color-text-primary)" }}>
                        {acc.displayName}
                      </span>
                      {acc.riotId && (
                        <span className="text-xs truncate" style={{ color: "var(--color-text-muted)" }}>
                          {acc.riotId}
                        </span>
                      )}
                    </div>
                    <div className="flex items-center gap-2 mt-0.5">
                      <span className="text-xs">{getRegionFlag(acc.region)} {acc.region}</span>
                      {rank && (
                        <span className="text-xs font-semibold" style={{ color: getRankColor(rank.tier) }}>
                          {getRankLabel(rank.tier, rank.division)}
                        </span>
                      )}
                    </div>
                  </div>

                  <ChevronRight size={14} style={{ color: sel ? accent : "var(--color-text-muted)", opacity: sel ? 1 : 0.4 }} />
                </button>
              );
            })}
          </div>

          {/* Launch button */}
          {active && (
            <motion.div
              key={activeId}
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              className="rounded-xl p-4"
              style={{ background: "var(--color-bg-card)", border: `1px solid ${active.color ?? "var(--color-border)"}` }}
            >
              <p className="text-xs mb-3" style={{ color: "var(--color-text-muted)" }}>
                Ready to launch as <span className="font-bold" style={{ color: "var(--color-text-primary)" }}>{active.displayName}</span>
                {active.riotId && ` (${active.riotId})`}
              </p>

              <div
                className="flex items-start gap-2 p-2 rounded-lg mb-3 text-xs"
                style={{ background: "#c8a16511", border: "1px solid #c8a16533", color: "#c8a165" }}
              >
                <AlertTriangle size={12} className="mt-0.5 shrink-0" />
                <span>VALORANT and the Riot Client will be restarted. Save any in-progress games first.</span>
              </div>

              <motion.button
                onClick={() => onLaunch(active.id)}
                disabled={launchingId !== null}
                whileHover={{ scale: 1.01 }}
                whileTap={{ scale: 0.98 }}
                className="w-full py-3 rounded-xl font-black text-sm flex items-center justify-center gap-2 transition-all"
                style={{ background: active.color ?? "var(--color-riot-red)", color: "#fff", opacity: launchingId ? 0.7 : 1 }}
              >
                <Rocket size={16} className={launchingId === active.id ? "animate-spin" : ""} />
                {launchingId === active.id ? "Launching VALORANT…" : "Launch VALORANT"}
              </motion.button>
            </motion.div>
          )}
        </div>
      )}
    </div>
  );
}
