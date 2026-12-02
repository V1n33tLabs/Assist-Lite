import { useState, useEffect } from "react";
import { FolderOpen, Info, Search, Heart, ExternalLink, RefreshCw, Download, CheckCircle2 } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { UpdateInfo } from "../hooks/useUpdateChecker";

interface SettingsViewProps {
  riotClientPath: string;
  onSaveRiotClientPath: (path: string) => void;
  updateInfo: UpdateInfo & { checkForUpdates: (manual?: boolean) => void };
}

export function SettingsView({ riotClientPath, onSaveRiotClientPath, updateInfo }: SettingsViewProps) {
  const [pathInput, setPathInput] = useState(riotClientPath);
  const [detected, setDetected] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    invoke<string>("detect_riot_client_path")
      .then(p => {
        setDetected(p);
        if (!riotClientPath) setPathInput(p);
      })
      .catch(() => {});
  }, [riotClientPath]);

  const handleSave = () => {
    onSaveRiotClientPath(pathInput.trim());
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div className="flex flex-col h-full overflow-y-auto px-7 py-6">
      {/* Header */}
      <div className="mb-6">
        <h1 className="font-extrabold text-2xl tracking-tight text-white">Settings</h1>
        <p className="text-xs text-gray-400 mt-1">Manage configuration and application preferences</p>
      </div>

      <div className="flex flex-col gap-5 max-w-xl pb-10">
        {/* Riot Client Section */}
        <SettingsSection title="Riot Client Path" icon={<FolderOpen size={16} />}>
          <div className="flex flex-col gap-2.5">
            <label className="text-xs text-gray-400">
              Target location for <span className="font-mono text-gray-300">RiotClientServices.exe</span>
            </label>
            <div className="flex gap-2">
              <input
                value={pathInput}
                onChange={e => setPathInput(e.target.value)}
                placeholder={detected ?? "Auto-detecting path..."}
                className="flex-1 px-3.5 py-2 rounded-xl text-xs outline-none bg-white/[0.04] border border-white/10 text-white font-mono transition-colors focus:border-[#ff4655]"
              />
              {detected && (
                <button
                  onClick={() => setPathInput(detected)}
                  title="Use auto-detected path"
                  className="px-3 py-2 rounded-xl text-xs font-semibold flex items-center gap-1.5 bg-white/[0.06] hover:bg-white/10 border border-white/10 text-gray-200 transition-all cursor-pointer"
                >
                  <Search size={12} />
                  Auto
                </button>
              )}
            </div>
            {detected && (
              <p className="text-[11px] text-gray-500">
                Auto-detected: <span className="font-mono text-gray-400">{detected}</span>
              </p>
            )}

            <button
              onClick={handleSave}
              className="mt-2 self-start px-5 py-2 rounded-xl text-xs font-bold transition-all cursor-pointer hover:brightness-110 active:scale-95"
              style={{
                background: saved ? "#10b981" : "var(--color-riot-red)",
                color: "#fff",
              }}
            >
              {saved ? "✓ Saved Path" : "Save Changes"}
            </button>
          </div>
        </SettingsSection>

        {/* About Valet Section */}
        <SettingsSection title="About Valet" icon={<Info size={16} />}>
          <div className="flex flex-col gap-4">
            {/* Branding Banner Card with Valet Red Gradient */}
            <div className="relative overflow-hidden rounded-xl border border-white/10 bg-gradient-to-br from-[#ff4655]/20 via-[#181216] to-[#0d0d12] p-4">
              <div className="flex items-center gap-3.5">
                <img
                  src="/valet-icon.png"
                  alt="Valet"
                  className="w-12 h-12 rounded-xl object-contain drop-shadow-md"
                />
                <div>
                  <div className="flex items-center gap-2">
                    <span className="font-black text-lg text-white tracking-wider">VALET</span>
                    <span className="px-2 py-0.5 rounded-full text-[10px] font-bold bg-[#ff4655]/20 text-[#ff4655] border border-[#ff4655]/30">
                      v0.2.2
                    </span>
                  </div>
                  <p className="text-xs text-gray-300 mt-0.5 font-medium">
                    Your Riot accounts, ready at the door.
                  </p>
                </div>
              </div>
            </div>

            <div className="divide-y divide-white/5">
              <div className="flex items-center justify-between py-2.5">
                <span className="text-xs text-gray-400 font-medium">Creator & Lead Developer</span>
                <button
                  onClick={() => openUrl("https://github.com/V1n33tLabs")}
                  className="flex items-center gap-1.5 text-xs font-mono font-bold text-[#ff4655] hover:text-[#ff7885] transition-colors cursor-pointer group"
                  title="Open Vineet's GitHub profile in browser"
                >
                  <span className="underline decoration-dotted underline-offset-4">Vineet Shah (@V1n33tLabs)</span>
                  <ExternalLink size={12} className="transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
                </button>
              </div>
              <InfoRow label="Application Version" value="0.2.2 (Stable)" />
              <InfoRow label="Engine" value="Rust + Local RSO Session Protocol" />
              <InfoRow label="Frontend Stack" value="Tauri v2 + React 19 + Tailwind v4" />
              <InfoRow label="Vanguard Compliance" value="100% Safe (Uses official Riot Client)" />
            </div>

            {/* Update Checker */}
            <div className="p-3 rounded-xl bg-white/[0.03] border border-white/10 flex items-center justify-between gap-3">
              <div className="flex flex-col">
                <span className="text-xs font-bold text-white">Software Updates</span>
                <span className="text-[11px] text-gray-400">
                  {updateInfo.checking
                    ? "Checking GitHub Releases…"
                    : updateInfo.error
                      ? updateInfo.error
                      : updateInfo.updateAvailable
                        ? `New version v${updateInfo.latestVersion} is available!`
                        : updateInfo.latestVersion
                          ? `You are on the latest version (v${updateInfo.currentVersion})`
                          : `Current version: v${updateInfo.currentVersion}`}
                </span>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                {updateInfo.updateAvailable && updateInfo.downloadUrl ? (
                  <button
                    onClick={() => openUrl(updateInfo.downloadUrl!)}
                    className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-bold bg-[#ff4655] hover:bg-[#ff5e6c] text-white transition-all cursor-pointer"
                  >
                    <Download size={12} />
                    <span>Download v{updateInfo.latestVersion}</span>
                  </button>
                ) : (
                  <button
                    onClick={() => updateInfo.checkForUpdates(true)}
                    disabled={updateInfo.checking}
                    className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-white/[0.06] hover:bg-white/10 border border-white/10 text-gray-200 transition-all cursor-pointer disabled:opacity-50"
                  >
                    {updateInfo.checking ? (
                      <RefreshCw size={12} className="animate-spin" />
                    ) : (
                      <CheckCircle2 size={12} className="text-[#00f0d6]" />
                    )}
                    <span>{updateInfo.checking ? "Checking…" : "Check for Updates"}</span>
                  </button>
                )}
              </div>
            </div>

            {/* Footer Credits */}
            <div className="pt-2 flex items-center justify-between text-xs text-gray-400 border-t border-white/5">
              <button
                onClick={() => openUrl("https://github.com/V1n33tLabs")}
                className="flex items-center gap-1.5 text-gray-300 hover:text-white transition-colors cursor-pointer"
              >
                <Heart size={13} className="text-[#ff4655] fill-[#ff4655]/40" />
                <span>Crafted by Vineet Shah</span>
              </button>
              <button
                onClick={() => openUrl("https://github.com/V1n33tLabs/Assist-Lite")}
                className="text-[11px] text-gray-400 hover:text-[#ff4655] font-mono flex items-center gap-1 transition-colors cursor-pointer"
              >
                <span>GitHub Repository</span>
                <ExternalLink size={11} />
              </button>
            </div>
          </div>
        </SettingsSection>
      </div>
    </div>
  );
}

function SettingsSection({ title, icon, children }: { title: string; icon: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="rounded-2xl p-5 bg-[#121217] border border-white/10 shadow-sm">
      <div className="flex items-center gap-2.5 mb-4">
        <span style={{ color: "var(--color-riot-red)" }}>{icon}</span>
        <span className="font-bold text-sm text-white">{title}</span>
      </div>
      {children}
    </div>
  );
}

function InfoRow({ label, value, highlight }: { label: string; value: string; highlight?: boolean }) {
  return (
    <div className="flex items-center justify-between py-2.5">
      <span className="text-xs text-gray-400 font-medium">{label}</span>
      <span className={`text-xs font-mono font-medium ${highlight ? "text-[#ff4655] font-bold" : "text-gray-200"}`}>
        {value}
      </span>
    </div>
  );
}
