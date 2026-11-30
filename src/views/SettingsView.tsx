import { useState, useEffect } from "react";
import { FolderOpen, Info, Search, Heart, ExternalLink } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface SettingsViewProps {
  riotClientPath: string;
  onSaveRiotClientPath: (path: string) => void;
}

export function SettingsView({ riotClientPath, onSaveRiotClientPath }: SettingsViewProps) {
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
                className="flex-1 px-3.5 py-2 rounded-xl text-xs outline-none bg-white/[0.04] border border-white/10 text-white font-mono transition-colors focus:border-purple-500/50"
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
              className="mt-2 self-start px-5 py-2 rounded-xl text-xs font-bold transition-all cursor-pointer"
              style={{
                background: saved ? "#10b981" : "#a855f7",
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
            {/* Branding Banner Card */}
            <div className="relative overflow-hidden rounded-xl border border-white/10 bg-gradient-to-br from-purple-900/30 via-[#13111c] to-black/80 p-4">
              <div className="flex items-center gap-3.5">
                <img
                  src="/valet-icon.png"
                  alt="Valet"
                  className="w-12 h-12 rounded-xl object-contain drop-shadow-md"
                />
                <div>
                  <div className="flex items-center gap-2">
                    <span className="font-black text-lg text-white tracking-wider">VALET</span>
                    <span className="px-2 py-0.5 rounded-full text-[10px] font-bold bg-purple-500/20 text-purple-300 border border-purple-500/30">
                      v0.2.0
                    </span>
                  </div>
                  <p className="text-xs text-gray-300 mt-0.5 font-medium">
                    Your Riot accounts, ready at the door.
                  </p>
                </div>
              </div>
            </div>

            <div className="divide-y divide-white/5">
              <InfoRow label="Creator & Lead Developer" value="Vineet Shah (@vineetshah11)" highlight />
              <InfoRow label="Application Version" value="0.2.0 (Stable)" />
              <InfoRow label="Engine" value="Rust + Local RSO Session Protocol" />
              <InfoRow label="Frontend Stack" value="Tauri v2 + React 19 + Tailwind v4" />
              <InfoRow label="Vanguard Compliance" value="100% Safe (Uses official Riot Client)" />
            </div>

            {/* Links & Credits */}
            <div className="pt-2 flex items-center justify-between text-xs text-gray-400 border-t border-white/5">
              <div className="flex items-center gap-1.5 text-gray-300 font-medium">
                <Heart size={13} className="text-red-400 fill-red-400/30" />
                <span>Crafted by Vineet</span>
              </div>
              <a
                href="https://github.com/vineetshah11/Assist-Lite"
                target="_blank"
                rel="noreferrer"
                className="flex items-center gap-1 text-purple-400 hover:text-purple-300 font-semibold transition-colors"
              >
                <span>GitHub Repository</span>
                <ExternalLink size={12} />
              </a>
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
        <span className="text-purple-400">{icon}</span>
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
      <span className={`text-xs font-mono font-medium ${highlight ? "text-purple-300 font-bold" : "text-gray-200"}`}>
        {value}
      </span>
    </div>
  );
}
