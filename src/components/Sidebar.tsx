import { motion } from "framer-motion";
import { User, Settings, Plus } from "lucide-react";

type View = "accounts" | "settings";

interface SidebarProps {
  view: View;
  onViewChange: (v: View) => void;
  accountCount: number;
  onAddAccount: () => void;
}

const NAV = [
  { id: "accounts" as View, icon: User, label: "Accounts" },
  { id: "settings" as View, icon: Settings, label: "Settings" },
];

export function Sidebar({ view, onViewChange, accountCount, onAddAccount }: SidebarProps) {
  return (
    <div
      className="flex flex-col w-16 h-full border-r shrink-0"
      style={{ background: "var(--color-bg-deep)", borderColor: "var(--color-border-subtle)" }}
    >
      {/* Nav items */}
      <div className="flex flex-col items-center gap-2 pt-4 flex-1">
        {NAV.map(({ id, icon: Icon, label }) => {
          const active = view === id;
          return (
            <button
              key={id}
              onClick={() => onViewChange(id)}
              title={label}
              className="relative w-10 h-10 rounded-xl flex items-center justify-center transition-all duration-150 group cursor-pointer"
              style={{
                background: active ? "var(--color-bg-elevated)" : "transparent",
                color: active ? "var(--color-riot-red)" : "var(--color-text-muted)",
              }}
            >
              {active && (
                <motion.div
                  layoutId="sidebar-active"
                  className="absolute left-0 top-2 bottom-2 w-0.5 rounded-r-full"
                  style={{ background: "var(--color-riot-red)" }}
                />
              )}
              <Icon size={18} />
              {/* Tooltip */}
              <div
                className="absolute left-14 px-2.5 py-1 rounded-md text-xs font-medium pointer-events-none opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap z-50 shadow-lg"
                style={{ background: "var(--color-bg-elevated)", color: "var(--color-text-primary)", border: "1px solid var(--color-border)" }}
              >
                {label}
                {id === "accounts" && accountCount > 0 && (
                  <span className="ml-1.5 px-1.5 py-0.5 rounded-full text-[10px] font-bold" style={{ background: "var(--color-riot-red)", color: "#fff" }}>
                    {accountCount}
                  </span>
                )}
              </div>
            </button>
          );
        })}
      </div>

      {/* Add account button */}
      <div className="flex items-center justify-center pb-4">
        <button
          onClick={onAddAccount}
          title="Add Account"
          className="w-10 h-10 rounded-xl flex items-center justify-center transition-all duration-150 cursor-pointer"
          style={{ color: "var(--color-text-muted)", border: "1px dashed var(--color-border)" }}
          onMouseEnter={e => {
            (e.currentTarget as HTMLElement).style.borderColor = "var(--color-riot-red)";
            (e.currentTarget as HTMLElement).style.color = "var(--color-riot-red)";
          }}
          onMouseLeave={e => {
            (e.currentTarget as HTMLElement).style.borderColor = "var(--color-border)";
            (e.currentTarget as HTMLElement).style.color = "var(--color-text-muted)";
          }}
        >
          <Plus size={16} />
        </button>
      </div>
    </div>
  );
}
