import { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { Trash2, RefreshCw, CheckCircle2, ChevronDown, ChevronUp, Zap, Star, Coins } from "lucide-react";
import type { Account } from "../types/account";
import { getRankLabel, getRankIconUrl, getInitials } from "../utils/rankHelpers";

interface AccountCardProps {
  account: Account;
  isActive: boolean;
  onSelect: () => void;
  onLaunch: () => void;
  onRemove: () => void;
  onRefresh: () => void;
  launching: boolean;
}

export function AccountCard({
  account,
  isActive,
  onSelect,
  onLaunch,
  onRemove,
  onRefresh,
  launching,
}: AccountCardProps) {
  const [expanded, setExpanded] = useState(false);
  const overview = account.overview;
  const rank = overview?.rank;

  // Split Riot ID into name and tag for clean display
  const riotIdStr = account.riotId || account.displayName;
  const [gameName, tagLine] = riotIdStr.includes("#")
    ? riotIdStr.split("#")
    : [account.displayName, ""];

  const rankTier = rank?.tier ?? "Unranked";
  const rankDivision = rank?.division ?? 0;
  const rankIconUrl = getRankIconUrl(rankTier, rankDivision);

  // Player card fallback: if not yet captured or endpoint failed, use official Valorant default card or initial
  const cardUrl = overview?.playerCardUrl || (account.puuid ? "https://media.valorant-api.com/playercards/1711d20d-4b1c-c64a-14be-d4ae58a457c6/smallart.png" : null);

  return (
    <motion.div
      layout
      initial={{ opacity: 0, y: 14 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.95 }}
      transition={{ type: "spring", stiffness: 450, damping: 32 }}
      className="group relative rounded-2xl overflow-hidden transition-all duration-200 border"
      style={{
        background: "#121217",
        borderColor: isActive ? "rgba(255, 70, 85, 0.55)" : "rgba(255, 255, 255, 0.08)",
        boxShadow: isActive ? "0 4px 24px -2px rgba(255, 70, 85, 0.2)" : "0 2px 10px rgba(0,0,0,0.3)",
      }}
    >
      {/* Top Banner / Card Content Area */}
      <div className="p-4 sm:p-5">
        {/* Row 1: Profile Player Card + Riot ID + Active/Switch Button */}
        <div className="flex items-center justify-between gap-3">
          <div className="flex items-center gap-3.5 min-w-0">
            {/* Player Card Avatar */}
            <div className="relative w-12 h-12 rounded-xl overflow-hidden shrink-0 bg-[#1e1e28] border border-white/10 flex items-center justify-center shadow-inner">
              {cardUrl ? (
                <img
                  src={cardUrl}
                  alt={gameName}
                  className="w-full h-full object-cover"
                  onError={(e) => {
                    // If image fails, hide image so initials show
                    (e.currentTarget as HTMLElement).style.display = "none";
                  }}
                />
              ) : (
                <span className="font-bold text-sm text-gray-300">
                  {getInitials(gameName)}
                </span>
              )}
            </div>

            {/* Game Name & Tag */}
            <div className="min-w-0">
              <div className="flex items-center gap-1.5 truncate">
                <span className="font-bold text-[15px] text-white tracking-tight truncate">
                  {gameName}
                </span>
                {tagLine && (
                  <span className="text-xs text-gray-400 font-medium shrink-0">
                    #{tagLine}
                  </span>
                )}
              </div>
              <p className="text-[11px] text-gray-400 font-medium">
                {account.displayName !== gameName ? `${account.displayName} • ` : ""}
                {account.region ?? "AP"}
              </p>
            </div>
          </div>

          {/* Action Button: Active Tag or Switch/Launch Button (Red/Neutral Valet styling) */}
          <div className="flex items-center gap-2 shrink-0">
            {isActive ? (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onLaunch();
                }}
                disabled={launching}
                className="flex items-center gap-1.5 px-3.5 py-1.5 rounded-full text-xs font-semibold bg-[#ff4655]/20 border border-[#ff4655]/50 text-[#ff4655] hover:bg-[#ff4655]/30 transition-all cursor-pointer"
                title="Active Account - Click to Launch"
              >
                <CheckCircle2 size={13} className="text-[#ff4655]" />
                <span>{launching ? "Launching…" : "Active"}</span>
              </button>
            ) : (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onSelect();
                  onLaunch();
                }}
                disabled={launching}
                className="px-4 py-1.5 rounded-full text-xs font-semibold bg-[#221c20] hover:bg-[#ff4655]/20 text-gray-200 hover:text-white border border-white/10 hover:border-[#ff4655]/40 transition-all shadow-sm cursor-pointer disabled:opacity-50"
              >
                {launching ? "Starting…" : "Switch"}
              </button>
            )}

            {/* Quick Actions (Refresh / Delete) */}
            <button
              onClick={(e) => {
                e.stopPropagation();
                onRefresh();
              }}
              title="Refresh stats"
              className="p-1.5 rounded-lg text-gray-400 hover:text-white hover:bg-white/5 transition-all opacity-0 group-hover:opacity-100 cursor-pointer"
            >
              <RefreshCw size={13} />
            </button>
            <button
              onClick={(e) => {
                e.stopPropagation();
                onRemove();
              }}
              title="Remove account"
              className="p-1.5 rounded-lg text-gray-400 hover:text-[#ff4655] hover:bg-[#ff4655]/10 transition-all opacity-0 group-hover:opacity-100 cursor-pointer"
            >
              <Trash2 size={13} />
            </button>
          </div>
        </div>

        {/* Row 2: Rank Icon + Division + RR / Level & XP Bar */}
        <div className="mt-4 pt-3.5 border-t border-white/5 flex items-center justify-between gap-4">
          {/* Rank Section */}
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 shrink-0 flex items-center justify-center">
              <img
                src={rankIconUrl}
                alt={rankTier}
                className="max-w-full max-h-full object-contain drop-shadow"
                onError={(e) => {
                  (e.currentTarget as HTMLElement).style.display = "none";
                }}
              />
            </div>
            <div>
              <p className="font-extrabold text-xs tracking-wider text-white">
                {getRankLabel(rankTier, rankDivision)}
              </p>
              <p className="text-[11px] text-gray-400 font-mono">
                {rank?.rr ?? 0} RR
              </p>
            </div>
          </div>

          {/* Level & XP Progress Section (Valet Red Accent) */}
          <div className="flex flex-col items-end min-w-[100px]">
            <span className="text-xs font-semibold text-gray-200">
              Level {overview?.level ?? 1}
            </span>
            <div className="w-24 h-1.5 rounded-full bg-white/10 overflow-hidden mt-1.5">
              <div
                className="h-full rounded-full bg-gradient-to-r from-[#ff4655] to-[#ff7885] transition-all duration-300"
                style={{
                  width: `${Math.round((overview?.xpProgress ?? 0) * 100)}%`,
                }}
              />
            </div>
          </div>
        </div>
      </div>

      {/* Expand/Collapse Toggle Pill */}
      <button
        onClick={() => setExpanded(!expanded)}
        className="w-full py-1.5 px-4 bg-black/30 hover:bg-black/50 border-t border-white/5 flex items-center justify-center gap-1.5 text-[11px] font-medium text-gray-400 hover:text-gray-200 transition-all cursor-pointer"
      >
        <span>{expanded ? "Show less" : "More details (Wallet & Currencies)"}</span>
        {expanded ? <ChevronUp size={12} /> : <ChevronDown size={12} />}
      </button>

      {/* Expandable Section for Wallets */}
      <AnimatePresence>
        {expanded && (
          <motion.div
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={{ duration: 0.2 }}
            className="overflow-hidden bg-[#0c0c10] border-t border-white/5"
          >
            <div className="p-4 grid grid-cols-3 gap-2.5">
              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center">
                <div className="flex items-center gap-1 text-[#ffd700] mb-0.5">
                  <Zap size={12} />
                  <span className="text-xs font-bold">
                    {(overview?.vpBalance ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-wider font-medium">
                  Valorant Points
                </span>
              </div>

              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center">
                <div className="flex items-center gap-1 text-[#00c8b4] mb-0.5">
                  <Star size={12} />
                  <span className="text-xs font-bold">
                    {(overview?.radianiteBalance ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-wider font-medium">
                  Radianite
                </span>
              </div>

              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center">
                <div className="flex items-center gap-1 text-[#ff7885] mb-0.5">
                  <Coins size={12} />
                  <span className="text-xs font-bold">
                    {(overview?.kingdomCredits ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-wider font-medium">
                  Kingdom Credits
                </span>
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.div>
  );
}
