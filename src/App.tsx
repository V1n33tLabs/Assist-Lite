import { useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { TitleBar } from "./components/TitleBar";
import { Sidebar } from "./components/Sidebar";
import { AccountsView } from "./views/AccountsView";
import { SettingsView } from "./views/SettingsView";
import { AddAccountModal } from "./components/AddAccountModal";
import { AmbientBackground } from "./components/AmbientBackground";
import { useAccountStore } from "./hooks/useAccountStore";
import { useUpdateChecker } from "./hooks/useUpdateChecker";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Download, X as CloseIcon } from "lucide-react";
import type { FetchedAccountData } from "./types/account";

export function App() {
  const [view, setView] = useState<"accounts" | "settings">("accounts");
  const [isAddModalOpen, setIsAddModalOpen] = useState(false);
  const [launchingId, setLaunchingId] = useState<string | null>(null);
  const [downloadingUpdate, setDownloadingUpdate] = useState(false);
  const [toast, setToast] = useState<{ msg: string; error?: boolean } | null>(null);

  const {
    accounts,
    activeId,
    riotClientPath,
    setRiotClientPath,
    upsertCapturedAccount,
    removeAccount,
    updateAccount,
    setActive,
    moveAccount,
    reorderAccounts,
  } = useAccountStore();

  const update = useUpdateChecker();

  const showToast = (msg: string, error = false) => {
    setToast({ msg, error });
    setTimeout(() => setToast(null), 4000);
  };

  const handleInstallUpdate = async () => {
    if (!update.downloadUrl || downloadingUpdate) return;
    setDownloadingUpdate(true);
    try {
      await invoke("download_and_install_update", { url: update.downloadUrl });
      showToast("Installer launched! Follow the setup wizard to finish updating.");
    } catch {
      if (update.releaseUrl) openUrl(update.releaseUrl);
    } finally {
      setDownloadingUpdate(false);
    }
  };

  const handleLaunch = async (id: string) => {
    const acc = accounts.find(a => a.id === id);
    if (!acc) return;
    if (!acc.profileId) {
      showToast("This account has no saved Riot session. Remove it and re-add via Add Account.", true);
      return;
    }

    setActive(id);
    setLaunchingId(id);
    try {
      const msg = await invoke<string>("launch_account", {
        profileId: acc.profileId,
        customPath: riotClientPath || null,
      });
      showToast(msg);
    } catch (err) {
      showToast(typeof err === "string" ? err : String(err), true);
    } finally {
      setLaunchingId(null);
    }
  };

  const handleRefresh = async (id: string) => {
    const acc = accounts.find(a => a.id === id);
    if (!acc?.profileId) {
      showToast("No saved session for this account. Re-add it via Add Account.", true);
      return;
    }

    try {
      const data = await invoke<FetchedAccountData>("refresh_account_stats", {
        profileId: acc.profileId,
        fallbackRegion: acc.region ?? null,
      });
      updateAccount(id, {
        riotId: data.riotId,
        puuid: data.puuid,
        region: data.region,
        shard: data.shard,
        sessionExpired: false,
        overview: {
          level: data.level,
          xpProgress: data.xpProgress,
          rank: data.rank,
          vpBalance: data.vpBalance,
          radianiteBalance: data.radianiteBalance,
          kingdomCredits: data.kingdomCredits,
          playerCardUrl: data.playerCardUrl,
        },
      });
      showToast(`Updated stats for ${data.riotId}`);
    } catch {
      updateAccount(id, { sessionExpired: true });
      showToast(`Session expired for ${acc.riotId ?? acc.displayName}. Click Sign In on the card to reconnect.`, true);
    }
  };

  const handleRemove = async (id: string) => {
    const acc = accounts.find(a => a.id === id);
    if (acc?.profileId) {
      await invoke("delete_account_profile", { profileId: acc.profileId }).catch(() => {});
    }
    removeAccount(id);
  };

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden select-none bg-[var(--color-bg-deep)] text-[var(--color-text-primary)] relative">
      <AmbientBackground />
      <TitleBar />

      {/* Auto-Update Banner */}
      <AnimatePresence>
        {update.updateAvailable && !update.dismissed && (
          <motion.div
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            className="relative z-30 bg-gradient-to-r from-[#ff4655]/20 via-[#ff4655]/15 to-[#12131b] border-b border-[#ff4655]/30 px-4 py-2 flex items-center justify-between gap-3"
          >
            <div className="flex items-center gap-2 text-xs text-white font-medium">
              <span className="px-1.5 py-0.5 rounded bg-[#ff4655] text-[10px] font-black uppercase tracking-wider">
                Update
              </span>
              <span>
                Valet <strong className="font-mono">v{update.latestVersion}</strong> is available!
              </span>
            </div>
            <div className="flex items-center gap-2">
              {update.downloadUrl && (
                <button
                  onClick={handleInstallUpdate}
                  disabled={downloadingUpdate}
                  className="flex items-center gap-1.5 px-3 py-1 rounded-lg text-[11px] font-bold bg-[#ff4655] hover:bg-[#ff5e6c] text-white transition-all cursor-pointer shadow-sm disabled:opacity-60"
                >
                  <Download size={12} />
                  <span>{downloadingUpdate ? "Downloading…" : "Download & Install"}</span>
                </button>
              )}
              <button
                onClick={update.dismiss}
                className="p-1 rounded-md text-gray-400 hover:text-white hover:bg-white/10 transition-colors cursor-pointer"
                title="Dismiss"
              >
                <CloseIcon size={13} />
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      <div className="flex flex-1 overflow-hidden relative">
        <Sidebar
          view={view}
          onViewChange={setView}
          accountCount={accounts.length}
          onAddAccount={() => setIsAddModalOpen(true)}
        />

        <main className="flex-1 h-full overflow-hidden relative">
          {view === "accounts" && (
            <AccountsView
              accounts={accounts}
              activeId={activeId}
              onSelect={setActive}
              onRemove={handleRemove}
              onRefresh={handleRefresh}
              onLaunch={handleLaunch}
              launchingId={launchingId}
              onAddAccount={() => setIsAddModalOpen(true)}
              onMove={moveAccount}
              onReorder={reorderAccounts}
              onRelogin={() => setIsAddModalOpen(true)}
              onUpdate={updateAccount}
            />
          )}

          {view === "settings" && (
            <SettingsView
              riotClientPath={riotClientPath}
              onSaveRiotClientPath={setRiotClientPath}
              updateInfo={update}
            />
          )}
        </main>

        {/* Toast notification */}
        <AnimatePresence>
          {toast && (
            <motion.div
              initial={{ opacity: 0, y: 16 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 16 }}
              className="fixed bottom-4 right-4 z-50 max-w-sm px-4 py-2.5 rounded-xl text-xs font-medium shadow-lg"
              style={{
                background: toast.error ? "#2b1216" : "#112422",
                border: `1px solid ${toast.error ? "#ff465566" : "#00c8b466"}`,
                color: toast.error ? "#ff8a93" : "#5ef2e2",
              }}
            >
              {toast.msg}
            </motion.div>
          )}
        </AnimatePresence>
      </div>

      <AddAccountModal
        open={isAddModalOpen}
        onClose={() => setIsAddModalOpen(false)}
        riotClientPath={riotClientPath}
        onCaptured={(profileId, data, nickname) => {
          upsertCapturedAccount(profileId, data, nickname);
          showToast(`Captured ${data.riotId} (${data.region})`);
        }}
      />
    </div>
  );
}

export default App;
