import { AnimatePresence, motion } from "framer-motion";
import { Search, Users, Sparkles, UserPlus } from "lucide-react";
import { useState } from "react";
import type { Account } from "../types/account";
import { AccountCard } from "../components/AccountCard";

interface AccountsViewProps {
  accounts: Account[];
  activeId: string | null;
  onSelect: (id: string) => void;
  onRemove: (id: string) => void;
  onRefresh: (id: string) => void;
  onLaunch: (id: string) => void;
  launchingId: string | null;
  onAddAccount: () => void;
}

export function AccountsView({
  accounts,
  activeId,
  onSelect,
  onRemove,
  onRefresh,
  onLaunch,
  launchingId,
  onAddAccount,
}: AccountsViewProps) {
  const [search, setSearch] = useState("");

  const filtered = accounts.filter(
    (a) =>
      a.displayName.toLowerCase().includes(search.toLowerCase()) ||
      (a.riotId?.toLowerCase().includes(search.toLowerCase()) ?? false)
  );

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-6 pt-5 pb-4">
        <div>
          <h1
            className="font-black text-xl tracking-tight text-white"
          >
            Accounts
          </h1>
          <p className="text-xs mt-0.5 text-gray-400">
            {accounts.length} account{accounts.length !== 1 ? "s" : ""} saved
          </p>
        </div>

        {/* Right Actions: Search + Prominent Add Account Button */}
        <div className="flex items-center gap-2.5">
          <div
            className="flex items-center gap-2 px-3 py-2 rounded-xl"
            style={{
              background: "var(--color-bg-elevated)",
              border: "1px solid var(--color-border)",
              width: 220,
            }}
          >
            <Search size={13} style={{ color: "var(--color-text-muted)" }} />
            <input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Search accounts…"
              className="bg-transparent outline-none text-xs flex-1 text-white"
            />
          </div>

          <button
            onClick={onAddAccount}
            className="flex items-center gap-1.5 px-3.5 py-2 rounded-xl text-xs font-bold text-white transition-all cursor-pointer shadow-md hover:brightness-110 active:scale-95"
            style={{
              background: "var(--color-riot-red)",
            }}
          >
            <UserPlus size={14} />
            <span>Add Account</span>
          </button>
        </div>
      </div>

      {/* Account List */}
      <div className="flex-1 overflow-y-auto px-6 pb-6">
        {filtered.length === 0 ? (
          <EmptyState onAdd={onAddAccount} hasAccounts={accounts.length > 0} />
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5 max-w-5xl">
            <AnimatePresence mode="popLayout">
              {filtered.map((account) => (
                <AccountCard
                  key={account.id}
                  account={account}
                  isActive={account.id === activeId}
                  onSelect={() => onSelect(account.id)}
                  onLaunch={() => onLaunch(account.id)}
                  onRemove={() => onRemove(account.id)}
                  onRefresh={() => onRefresh(account.id)}
                  launching={launchingId === account.id}
                />
              ))}
            </AnimatePresence>
          </div>
        )}
      </div>
    </div>
  );
}

function EmptyState({
  onAdd,
  hasAccounts,
}: {
  onAdd: () => void;
  hasAccounts: boolean;
}) {
  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      className="flex flex-col items-center justify-center h-64 gap-4"
    >
      <div
        className="w-16 h-16 rounded-2xl flex items-center justify-center"
        style={{
          background: "var(--color-bg-elevated)",
          border: "1px solid var(--color-border)",
        }}
      >
        {hasAccounts ? (
          <Search size={24} style={{ color: "var(--color-text-muted)" }} />
        ) : (
          <Users size={24} style={{ color: "var(--color-text-muted)" }} />
        )}
      </div>
      <div className="text-center">
        <p
          className="font-semibold text-sm"
          style={{ color: "var(--color-text-primary)" }}
        >
          {hasAccounts ? "No results found" : "No accounts yet"}
        </p>
        <p className="text-xs mt-1" style={{ color: "var(--color-text-muted)" }}>
          {hasAccounts
            ? "Try a different search term"
            : "Add your first Riot account to get started"}
        </p>
      </div>
      {!hasAccounts && (
        <button
          onClick={onAdd}
          className="px-4 py-2 rounded-xl text-sm font-bold flex items-center gap-2 transition-all cursor-pointer shadow-lg"
          style={{ background: "var(--color-riot-red)", color: "#fff" }}
        >
          <Sparkles size={14} />
          Add Account
        </button>
      )}
    </motion.div>
  );
}
