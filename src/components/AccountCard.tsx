import { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { Trash2, RefreshCw, CheckCircle2, ChevronDown, ChevronUp, Zap, Star, Coins } from "lucide-react";
import type { Account } from "../types/account";
import { getRankLabel, getRankIconUrl, getInitials, getUniqueAccountCard } from "../utils/rankHelpers";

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

  // Player card: Use the account's playerCardUrl if returned, or assign a distinct Valorant Agent Card based on puuid/ID
  const cardUrl = overview?.playerCardUrl || getUniqueAccountCard(account.puuid || account.id || gameName);

  return (
    <motion.div
      layout
      initial={{ opacity: 0, y: 14 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, scale: 0.95 }}
      transition={{ type: "spring", stiffness: 450, damping: 32 }}
      className="group relative rounded-2xl overflow-hidden transition-all duration-300 border"
      style={{
        background: isActive 
          ? "linear-gradient(145deg, #16151f 0%, #101017 100%)" 
          : "linear-gradient(145deg, #13131b 0%, #0d0d13 100%)",
        borderColor: isActive ? "rgba(255, 70, 85, 0.65)" : "rgba(255, 255, 255, 0.08)",
        boxShadow: isActive 
          ? "0 10px 30px -5px rgba(255, 70, 85, 0.25), 0 0 0 1px rgba(255, 70, 85, 0.15) inset" 
          : "0 4px 20px -2px rgba(0, 0, 0, 0.4)",
      }}
    >
      {/* Ambient glow accent along the top edge for active account */}
      {isActive && (
        <div className="absolute top-0 left-0 right-0 h-[2px] bg-gradient-to-r from-transparent via-[#ff4655] to-transparent shadow-[0_0_12px_#ff4655]" />
      )}

      {/* Top Banner / Card Content Area */}
      <div className="p-4 sm:p-5">
        {/* Row 1: Profile Player Card + Riot ID + Active/Switch Button */}
        <div className="flex items-center justify-between gap-3">
          <div className="flex items-center gap-3.5 min-w-0">
            {/* Player Card Avatar with subtle neon outline */}
            <div className="relative w-13 h-13 rounded-2xl overflow-hidden shrink-0 bg-[#191924] border border-white/10 flex items-center justify-center shadow-lg group-hover:border-white/20 transition-all">
              {cardUrl ? (
                <img
                  src={cardUrl}
                  alt={gameName}
                  className="w-full h-full object-cover transform group-hover:scale-105 transition-transform duration-300"
                  onError={(e) => {
                    (e.currentTarget as HTMLElement).style.display = "none";
                  }}
                />
              ) : (
                <span className="font-extrabold text-sm tracking-wider text-gray-300">
                  {getInitials(gameName)}
                </span>
              )}
              {isActive && (
                <div className="absolute bottom-1 right-1 w-2.5 h-2.5 rounded-full bg-[#00f0d6] border-2 border-[#12131b] shadow-[0_0_8px_#00f0d6]" />
              )}
            </div>

            {/* Game Name & Tag */}
            <div className="min-w-0">
              <div className="flex items-center gap-1.5 truncate">
                <span className="font-bold text-[16px] text-white tracking-tight truncate group-hover:text-red-100 transition-colors">
                  {gameName}
                </span>
                {tagLine && (
                  <span className="text-xs text-gray-400 font-mono font-medium shrink-0 bg-white/[0.04] px-1.5 py-0.5 rounded-md border border-white/5">
                    #{tagLine}
                  </span>
                )}
              </div>
              <div className="flex items-center gap-2 mt-1">
                {account.displayName !== gameName && (
                  <span className="text-[11px] font-semibold text-gray-400">
                    {account.displayName} •
                  </span>
                )}
                <span className="text-[10px] font-bold uppercase tracking-wider px-1.5 py-0.5 rounded bg-white/[0.06] text-gray-300 border border-white/5">
                  {account.region ?? "AP"}
                </span>
              </div>
            </div>
          </div>

          {/* Action Button: Active Tag or Switch/Launch Button */}
          <div className="flex items-center gap-1.5 shrink-0">
            {isActive ? (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onLaunch();
                }}
                disabled={launching}
                className="flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-bold bg-[#ff4655] hover:bg-[#ff5e6c] text-white transition-all cursor-pointer shadow-[0_4px_16px_rgba(255,70,85,0.35)] active:scale-95 disabled:opacity-50"
                title="Active Account - Click to Launch VALORANT"
              >
                <CheckCircle2 size={13} className="text-white" />
                <span>{launching ? "Launching…" : "Launch"}</span>
              </button>
            ) : (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onSelect();
                  onLaunch();
                }}
                disabled={launching}
                className="px-4 py-2 rounded-xl text-xs font-semibold bg-white/[0.06] hover:bg-[#ff4655] text-gray-200 hover:text-white border border-white/10 hover:border-transparent transition-all shadow-sm cursor-pointer disabled:opacity-50 active:scale-95"
              >
                {launching ? "Starting…" : "Switch"}
              </button>
            )}

            {/* Quick Actions (Refresh / Delete) */}
            <div className="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onRefresh();
                }}
                title="Refresh stats"
                className="p-1.5 rounded-lg text-gray-400 hover:text-white hover:bg-white/10 transition-all cursor-pointer"
              >
                <RefreshCw size={13} />
              </button>
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  onRemove();
                }}
                title="Remove account"
                className="p-1.5 rounded-lg text-gray-400 hover:text-[#ff4655] hover:bg-[#ff4655]/15 transition-all cursor-pointer"
              >
                <Trash2 size={13} />
              </button>
            </div>
          </div>
        </div>

        {/* Row 2: Rank Icon + Division + RR / Level & XP Bar */}
        <div className="mt-4 pt-3.5 border-t border-white/[0.06] flex items-center justify-between gap-4">
          {/* Rank Section */}
          <div className="flex items-center gap-3">
            <div className="w-9 h-9 shrink-0 flex items-center justify-center p-0.5 bg-black/40 rounded-xl border border-white/5 shadow-inner">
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
              <p className="font-black text-xs tracking-wider text-white">
                {getRankLabel(rankTier, rankDivision)}
              </p>
              <p className="text-[11px] text-gray-400 font-mono font-medium">
                {rank?.rr ?? 0} <span className="text-gray-500 text-[10px]">RR</span>
              </p>
            </div>
          </div>

          {/* Level & XP Progress Section */}
          <div className="flex flex-col items-end min-w-[100px]">
            <span className="text-xs font-bold text-gray-300">
              Level {overview?.level ?? 1}
            </span>
            <div className="w-24 h-1.5 rounded-full bg-white/10 overflow-hidden mt-1.5">
              <div
                className="h-full rounded-full bg-gradient-to-r from-[#ff4655] via-[#ff6b78] to-[#ff9aa2] transition-all duration-300 shadow-[0_0_8px_#ff4655]"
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
        className="w-full py-2 px-4 bg-black/30 hover:bg-black/50 border-t border-white/[0.05] flex items-center justify-center gap-1.5 text-[11px] font-semibold text-gray-400 hover:text-white transition-all cursor-pointer"
      >
        <span>{expanded ? "Collapse details" : "Wallet & Currencies"}</span>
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
            className="overflow-hidden bg-black/40 border-t border-white/[0.05]"
          >
            <div className="p-3.5 grid grid-cols-3 gap-2.5">
              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center hover:border-yellow-500/30 transition-colors">
                <div className="flex items-center gap-1 text-[#ffd700] mb-0.5">
                  <Zap size={13} className="fill-[#ffd700]" />
                  <span className="text-xs font-black font-mono">
                    {(overview?.vpBalance ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-widest font-semibold">
                  VP
                </span>
              </div>

              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center hover:border-teal-500/30 transition-colors">
                <div className="flex items-center gap-1 text-[#00f0d6] mb-0.5">
                  <Star size={13} className="fill-[#00f0d6]" />
                  <span className="text-xs font-black font-mono">
                    {(overview?.radianiteBalance ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-widest font-semibold">
                  Radianite
                </span>
              </div>

              <div className="p-2.5 rounded-xl bg-white/[0.03] border border-white/5 flex flex-col items-center justify-center text-center hover:border-red-400/30 transition-colors">
                <div className="flex items-center gap-1 text-[#ff7885] mb-0.5">
                  <Coins size={13} className="fill-[#ff7885]" />
                  <span className="text-xs font-black font-mono">
                    {(overview?.kingdomCredits ?? 0).toLocaleString()}
                  </span>
                </div>
                <span className="text-[10px] text-gray-400 uppercase tracking-widest font-semibold">
                  Kingdom
                </span>
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </motion.div>
  );
}
