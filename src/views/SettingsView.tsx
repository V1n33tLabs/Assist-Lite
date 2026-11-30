import { useState, useEffect } from "react";
import { FolderOpen, Info, Search } from "lucide-react";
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
    <div className="flex flex-col h-full px-6 py-5">
      <div className="mb-5">
        <h1 className="font-black text-lg tracking-tight" style={{ color: "var(--color-text-primary)" }}>Settings</h1>
        <p className="text-xs mt-0.5" style={{ color: "var(--color-text-muted)" }}>Configure Assist Lite</p>
      </div>

      <div className="flex flex-col gap-4 max-w-lg">
        <SettingsSection title="Riot Client" icon={<FolderOpen size={14} />}>
          <div className="flex flex-col gap-2">
            <label className="text-xs" style={{ color: "var(--color-text-muted)" }}>
              Path to RiotClientServices.exe
            </label>
            <div className="flex gap-2">
              <input
                value={pathInput}
                onChange={e => setPathInput(e.target.value)}
                placeholder={detected ?? "Auto-detecting..."}
                className="flex-1 px-3 py-2 rounded-lg text-xs outline-none"
                style={{
                  background: "var(--color-bg-elevated)",
                  border: "1px solid var(--color-border)",
                  color: "var(--color-text-primary)",
                  fontFamily: "monospace",
                }}
              />
              {detected && (
                <button
                  onClick={() => setPathInput(detected)}
                  title="Use auto-detected path"
                  className="px-3 py-2 rounded-lg text-xs font-semibold flex items-center gap-1"
                  style={{ background: "var(--color-bg-elevated)", border: "1px solid var(--color-border)", color: "var(--color-text-secondary)" }}
                >
                  <Search size={12} />
                  Auto
                </button>
              )}
            </div>
            {detected && (
              <p className="text-[11px]" style={{ color: "var(--color-text-muted)" }}>
                Detected: <span className="font-mono">{detected}</span>
              </p>
            )}
          </div>
        </SettingsSection>

        <SettingsSection title="About" icon={<Info size={14} />}>
          <div className="flex flex-col gap-1">
            <InfoRow label="Version" value="0.1.0" />
            <InfoRow label="Framework" value="Tauri v2 + React" />
            <InfoRow label="Engine" value="Rust + Riot RSO Session Swap" />
          </div>
        </SettingsSection>

        <button
          onClick={handleSave}
          className="self-start px-5 py-2 rounded-xl text-sm font-bold transition-all"
          style={{ background: saved ? "var(--color-riot-teal)" : "var(--color-riot-red)", color: "#fff" }}
        >
          {saved ? "✓ Saved!" : "Save Settings"}
        </button>
      </div>
    </div>
  );
}

function SettingsSection({ title, icon, children }: { title: string; icon: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="rounded-xl p-4" style={{ background: "var(--color-bg-card)", border: "1px solid var(--color-border)" }}>
      <div className="flex items-center gap-2 mb-3">
        <span style={{ color: "var(--color-riot-red)" }}>{icon}</span>
        <span className="font-bold text-sm" style={{ color: "var(--color-text-primary)" }}>{title}</span>
      </div>
      {children}
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between py-1">
      <span className="text-xs" style={{ color: "var(--color-text-muted)" }}>{label}</span>
      <span className="text-xs font-mono" style={{ color: "var(--color-text-secondary)" }}>{value}</span>
    </div>
  );
}
