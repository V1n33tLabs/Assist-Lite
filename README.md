# 🔑 Valet

<div align="center">
  <img src="public/valet-banner.png" alt="Valet Banner" width="600" />
  <p><strong>Your Riot accounts, ready at the door.</strong></p>
  <p>A fast, modern, and lightweight Riot Games account switcher and manager for Windows.</p>
  
  <p>
    <a href="https://github.com/vineetshah11/Assist-Lite/releases"><img src="https://img.shields.io/github/v/release/vineetshah11/Assist-Lite?style=for-the-badge&color=8b5cf6" alt="Release"></a>
    <img src="https://img.shields.io/badge/Platform-Windows-blue?style=for-the-badge" alt="Platform">
    <img src="https://img.shields.io/badge/Vanguard-100%25%20Safe-10b981?style=for-the-badge" alt="Vanguard Safe">
    <img src="https://img.shields.io/badge/Built%20with-Tauri%20v2%20%2B%20Rust-orange?style=for-the-badge" alt="Tauri">
  </p>
</div>

---

## ✨ Features

- ⚡ **Instant Account Switching**: Swap between multiple Riot / VALORANT accounts seamlessly without logging out and typing passwords manually.
- 🛡️ **100% Vanguard Safe**: Valet operates via native local Riot session persistence and official client protocols. No game hooks, memory tampering, or injection.
- 🎯 **Rich Account Cards**:
  - Live competitive rank icons, division tier, and Ranked Rating (RR).
  - Account level and real-time XP progress bar.
  - Player Card integration directly fetched from Riot servers.
  - Quick launch and account status indicator.
- 💎 **Expandable Wallet Overview**: Keep tabs on your Valorant Points (VP), Radianite (RP), and Kingdom Credits (KC) at a glance.
- 🚀 **Zero Terminal Dependency**: Compiled to a standalone, double-clickable `.exe` and setup installer.

---

## 📥 Installation

Download the latest release from the [**Releases**](https://github.com/vineetshah11/Assist-Lite/releases) page:

| File | Type | Description |
|---|---|---|
| `Valet_0.2.0_x64-setup.exe` | **Installer (Recommended)** | NSIS setup installer that adds desktop & Start Menu shortcuts |
| `Valet_0.2.0_x64_en-US.msi` | **MSI Package** | Windows Installer package |
| `Valet.exe` | **Portable** | Standalone executable, run anywhere without installation |

---

## 🎮 How It Works

1. **Importing an Account**:
   - Open Riot Client and sign into your Riot account normally (make sure **"Stay signed in"** is checked).
   - In **Valet**, click **`+` → "Import Currently Signed-In Account"**.
   - Valet instantly captures your session details and retrieves your stats, rank, and player card.
2. **Adding More Accounts**:
   - In **Valet**, click **`+` → "Sign In to New Account"**.
   - Valet will safely open Riot Client for a fresh login.
   - Enter your credentials, and Valet will automatically import the account once signed in!
3. **Switching**:
   - Click **"Switch"** on any account card to swap active credentials and launch VALORANT directly into that profile.

---

## 🛠️ Tech Stack

- **Backend**: Rust + [Tauri v2](https://tauri.app/)
- **Frontend**: React 19, TypeScript, Tailwind CSS v4, Framer Motion, Lucide Icons
- **APIs**: Local Riot Client Lockfile protocol + Riot Games Private API

---

## 👤 Credits

Created and maintained with ❤️ by **Vineet Shah** ([@vineetshah11](https://github.com/vineetshah11)).

---

## ⚖️ Disclaimer

Valet isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
