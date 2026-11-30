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
      className="flex flex-col w-18 h-full border-r shrink-0 glass-panel"
      style={{ borderColor: "rgba(255, 255, 255, 0.06)" }}
    >
      {/* Nav items */}
      <div className="flex flex-col items-center gap-3 pt-5 flex-1">
        {NAV.map(({ id, icon: Icon, label }) => {
          const active = view === id;
          return (
            <button
              key={id}
              onClick={() => onViewChange(id)}
              title={label}
              className="relative w-11 h-11 rounded-2xl flex items-center justify-center transition-all duration-200 group cursor-pointer"
              style={{
                background: active ? "rgba(255, 70, 85, 0.15)" : "transparent",
                color: active ? "#ff4655" : "#72748b",
                border: active ? "1px solid rgba(255, 70, 85, 0.3)" : "1px solid transparent",
              }}
            >
              {active && (
                <motion.div
                  layoutId="sidebar-active"
                  className="absolute left-0 top-2.5 bottom-2.5 w-1 rounded-r-full shadow-[0_0_8px_#ff4655]"
                  style={{ background: "#ff4655" }}
                />
              )}
              <Icon size={19} className="transition-transform group-hover:scale-110" />
              {/* Tooltip */}
              <div
                className="absolute left-16 px-3 py-1.5 rounded-xl text-xs font-bold pointer-events-none opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap z-50 shadow-xl border border-white/10"
                style={{ background: "#161722", color: "#fff" }}
              >
                {label}
                {id === "accounts" && accountCount > 0 && (
                  <span className="ml-2 px-1.5 py-0.5 rounded-full text-[10px] font-black bg-[#ff4655] text-white">
                    {accountCount}
                  </span>
                )}
              </div>
            </button>
          );
        })}
      </div>

      {/* Add account button */}
      <div className="flex items-center justify-center pb-5">
        <button
          onClick={onAddAccount}
          title="Add Account"
          className="w-11 h-11 rounded-2xl flex items-center justify-center transition-all duration-200 cursor-pointer text-gray-400 hover:text-[#ff4655] hover:border-[#ff4655]/40 hover:bg-[#ff4655]/10 border border-dashed border-white/10"
        >
          <Plus size={18} />
        </button>
      </div>
    </div>
  );
}
