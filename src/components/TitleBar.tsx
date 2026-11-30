import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";

export function TitleBar() {
  const win = getCurrentWindow();

  return (
    <div
      data-tauri-drag-region
      className="flex items-center justify-between h-10 px-4 border-b shrink-0"
      style={{ borderColor: "var(--color-border-subtle)", background: "var(--color-bg-deep)" }}
    >
      {/* Left: App identity */}
      <div className="flex items-center gap-2 pointer-events-none select-none">
        <div className="relative">
          <img
            src="/valet-icon.png"
            alt="Valet"
            className="w-5 h-5 rounded-md object-contain shadow-sm"
          />
          <div className="absolute -inset-0.5 bg-[#ff4655]/20 blur-xs rounded-md -z-10" />
        </div>
        <span className="text-xs font-black tracking-widest text-white uppercase">
          VALET
        </span>
        <span className="text-[10px] px-1.5 py-0.2 rounded-full font-mono font-medium text-gray-400 bg-white/[0.06] border border-white/5">
          v0.2.1
        </span>
      </div>

      {/* Right: Window controls */}
      <div className="flex items-center gap-1" style={{ WebkitAppRegion: "no-drag" } as React.CSSProperties}>
        <WinBtn onClick={() => win.minimize()} title="Minimize">
          <Minus size={12} />
        </WinBtn>
        <WinBtn onClick={() => win.toggleMaximize()} title="Maximize">
          <Square size={11} />
        </WinBtn>
        <WinBtn onClick={() => win.close()} title="Close" danger>
          <X size={13} />
        </WinBtn>
      </div>
    </div>
  );
}

function WinBtn({
  children, onClick, title, danger,
}: {
  children: React.ReactNode;
  onClick: () => void;
  title: string;
  danger?: boolean;
}) {
  return (
    <button
      onClick={onClick}
      title={title}
      className="w-7 h-7 rounded flex items-center justify-center transition-colors duration-150"
      style={{ color: "var(--color-text-muted)" }}
      onMouseEnter={e => {
        (e.currentTarget as HTMLElement).style.background = danger ? "var(--color-riot-red)" : "var(--color-bg-hover)";
        (e.currentTarget as HTMLElement).style.color = "#fff";
      }}
      onMouseLeave={e => {
        (e.currentTarget as HTMLElement).style.background = "transparent";
        (e.currentTarget as HTMLElement).style.color = "var(--color-text-muted)";
      }}
    >
      {children}
    </button>
  );
}
