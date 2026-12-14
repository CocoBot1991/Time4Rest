<div align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Time4Rest" width="72" />
  <h1>Time4Rest</h1>
  <p><strong>Zero Popups · Zero Sound · 100% Local</strong> — A silent desktop rhythm bar for macOS &amp; Windows</p>
  <p>A razor-thin gradient bar along your screen edge with gentle overtime particles that nudge you to stretch, hydrate, and rest your eyes—without ever breaking your flow.</p>
  <p>
    <a href="README.md">简体中文</a>
    &nbsp;·&nbsp;
    <strong>English</strong>
  </p>
  <p>
    <a href="https://github.com/CocoBot1991/Time4Rest/releases/latest"><strong>Download Latest (macOS / Windows)</strong></a>
    &nbsp;·&nbsp;
    <a href="#3-step-quick-start">Quick Start</a>
    &nbsp;·&nbsp;
    <a href="#screenshots">Screenshots</a>
    &nbsp;·&nbsp;
    <a href="#download--install">Install</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/hero-overtime.png" alt="Time4Rest screen-edge rhythm bar and overtime particles" width="100%" />
  <br />
  <sub>Screen-edge rhythm bar + overtime particles (Glow / Snow / Rain) — always on top, 100% click-through, never steals focus</sub>
</p>

## 3-Step Quick Start

1. **Install & launch**: Time4Rest stays out of your Dock and taskbar, living quietly in the **macOS menu bar** or **Windows system tray**.
2. **Stay in flow**: A click-through gradient bar along the top or bottom edge shifts smoothly from **mint green → warm amber → coral red**. Once overtime begins, subtle ambient particles appear at the edge so you notice without being startled.
3. **Take a break**: Stretch, drink water, and look away, then press **`⌘⇧R`** (Windows: **`Ctrl+Shift+R`**) to reset and log today's rest count. Presenting or sharing your screen? Press **`⌘⇧H`** (Windows: **`Ctrl+Shift+H`**) to hide instantly.

## Screenshots

### Menu Bar / System Tray

<p align="center">
  <img src="docs/screenshots/tray-menu.png" alt="Time4Rest tray menu" width="100%" />
  <br />
  <sub>Check elapsed time and daily rest count, reset, pause, or enable Screen-Share Do Not Disturb</sub>
</p>

### Preferences

<p align="center">
  <img src="docs/screenshots/settings.png" alt="Time4Rest preferences window" width="380" />
  <br />
  <sub>Customize cycle duration, screen edge, Glow/Snow/Rain overtime effects, and record global shortcuts directly from your keyboard</sub>
</p>

## Download & Install

Grab the latest release from the [**Releases page**](https://github.com/CocoBot1991/Time4Rest/releases/latest):

- **macOS (Universal — Apple Silicon & Intel)**: Download the `.dmg` and drag **Time4Rest** into `Applications`. Because this open-source app is currently unsigned, if macOS warns about an unidentified developer on first launch, open **System Settings → Privacy & Security → Open Anyway** (if it says the app is "damaged", run `xattr -cr /Applications/Time4Rest.app` in Terminal).
- **Windows 10 / 11 (64-bit)**: Download and run the `.msi` or `.exe` installer (bundles the offline WebView2 installer—no internet required).

## Default Shortcuts (Customizable via Key Recorder)

| Action | macOS | Windows |
| :--- | :--- | :--- |
| Rest & reset timer | `⌘ + Shift + R` | `Ctrl + Shift + R` |
| Hide / show rhythm bar | `⌘ + Shift + H` | `Ctrl + Shift + H` |

> **Privacy Guarantee**: No accounts, no network requests, no telemetry, no popups, no screen locking. Config and daily counts stay strictly on your machine.

## AI Model Collaboration & Credits

| Model | Role |
| :--- | :--- |
| **Gemini 4 Neon** | Project planning & coordination |
| **DeepSeek-V4.1-Flash** | Code implementation |
| **Claude Sonnet 5.5** | UI & visual polish |
| **Codex GPT-6.2 Sol** | Adversarial testing & audit |

<details>
<summary>Developers: Build from Source</summary>

```bash
pnpm install
npm run tauri dev
npm test && node --test tests/effects.test.mjs
npm run tauri build
```

</details>
