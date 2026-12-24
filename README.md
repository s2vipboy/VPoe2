# VPoe2

**English** · [Tiếng Việt](README.vi.md)

An in-game overlay for **Path of Exile 2**. It checks items against your own build, prices them, handles trade whispers, and shows quest, passive and endgame guides without leaving the game.

[**Download the latest version**](../../releases/latest) · Windows 10/11 · free and open source

<p>
  <img src="docs/images/price-en.png" width="300" alt="Price check window: verdict, mods worth crafting and the effect on your build">
  <img src="docs/images/trade-en.png" width="340" alt="Trade panel with one card per buyer">
</p>
<p><img src="docs/images/main-en.png" width="640" alt="Main window with build DPS, EHP and resistances"></p>

## What it does

| | |
|---|---|
| **Price check** (`Alt+E`) | Hover an item and press the key: verdict (wear, sell, craft, vendor), DPS and EHP change on your build, similar listings, crafting routes with estimated odds |
| **Market** (`Alt+M`) | Search items and exchange currency on the official trade site, watch prices |
| **Trade** (`Alt+T`) | One card per buyer, with buttons for invite, trade, done (says thanks, then leaves the party) and more |
| **Quests, Skill & Passive, Endgame, Atlas** (`Alt+1` to `Alt+4`) | Current area, rewards, next points to take, bosses, trials, farming |
| **Quick search** (`Alt+F`) | Bosses, currency, gems, nodes and mechanics, offline |
| **Item filter** | NeverSink's filter plus a section that keeps valuable drops visible |
| **Build** | Paste a poe.ninja link or PoB code to load any build; find which slot to upgrade first; [get a ready-made prompt for Codex, Antigravity and other AIs](docs/ai-build.md) |

Every hotkey can be changed in Settings → Panels & hotkeys. The interface is available in English and Vietnamese.

## Install

1. Download `VPoe2_1.0.0_x64-setup.exe` from [Releases](../../releases/latest) and run it.
2. The installer is not code-signed, so Windows SmartScreen may show "Windows protected your PC". Click **More info → Run anyway**. You can compare the file with the published SHA-256 first:
   ```powershell
   Get-FileHash .\VPoe2_1.0.0_x64-setup.exe
   ```
3. Set the game to **Windowed Fullscreen** and follow the 3-step setup.
4. Recommended: click **Install pob2** on the setup screen (about 60 MB). [pob2](https://github.com/Path-of-Agents/pob4agents) calculates DPS and EHP; without it, everything except build comparisons still works.
5. After a game patch, click **Update everything** in Settings → Data & troubleshooting. It updates pob2, game data, prices and your item filter.

To load your character, open your page on poe.ninja, click **Copy PoB Code**, then paste it in Build → Choose build → Create a new build.

## Build with an AI

An AI such as Codex or Antigravity (free accounts work) can run pob2 on your PC, try changes to a build and measure real DPS and EHP. VPoe2 writes the prompt for you; it does not call any AI itself.

1. Find a character close to what you want on [poe.ninja](https://poe.ninja/poe2/builds), click **Copy PoB Code** and save it as `build-in.txt` in an empty folder.
2. In VPoe2: **Build → Choose build → Get help from an AI**. Choose class, playstyle and budget, then click **Copy prompt**.
3. Open that folder in the AI, paste the prompt and answer its questions.
4. Paste the AI's `build-out.txt` into **Create a new build**. VPoe2 measures it again.

**[Full guide](docs/ai-build.md)**: setup for Codex, Antigravity, Grok Build, Claude Code and Gemini CLI, which permissions to allow, and common errors.

## Is it allowed?

VPoe2 is designed around [GGG's third-party policy](https://www.pathofexile.com/developer/docs), but GGG has not reviewed or approved it. Use it at your own risk.

- It does not read game memory, inject code, capture network traffic or write to the game's install folder. Item filters go to its Documents folder, only when you install one or turn on auto-update.
- One key press copies one item. One button click sends at most one chat line. Nothing is sent automatically.
- `Client.txt` is only read, and followed continuously only if you turn that on.
- It never asks for your account, password or `POESESSID`.
- Your data stays on your PC. The first screen of the app lists every network request it can make.

## Known limits

- Path of Building 2 may lag behind new patches. Effects it does not simulate are marked, and numbers are then estimates.
- Crafting odds are approximate: GGG has not published 1.0 mod weights.
- The Atlas tree picture is not included in the download. The recommended steps are.

## Build from source

Needs Rust (`stable-x86_64-pc-windows-gnu`) with [WinLibs](https://winlibs.com/), Node 22.18 or newer, and the WebView2 runtime.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\doctor.ps1
cd apps\overlay
npm ci
node scripts\fetch-tree.mjs
cd ..\..
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Exe
```

The program ends up in `target\release\poe2-overlay.exe`.

| Folder | Contents |
|---|---|
| `apps/overlay/src` | Interface (Vue 3). Source strings are Vietnamese, translations are in `src/i18n` |
| `apps/overlay/src-tauri` | Windows, hotkeys, log, trade site and prices (Rust, Tauri 2) |
| `crates/` | Item parser, pob2 client, build scoring |

After changing text, run `node scripts/i18n-keys.mjs` in `apps/overlay` to find missing translations.

## Reporting a problem

Open an [issue](../../issues) with your Windows version, what you pressed and what happened. Settings → Data & troubleshooting → Copy diagnostics gives useful details. Please remove character and account names from logs and screenshots.

## Credits and license

VPoe2 is free software under [GPL-3.0-or-later](LICENSE). It builds on [pob2](https://github.com/Path-of-Agents/pob4agents), [Path of Building](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), [Exile-UI](https://github.com/Lailloken/Exile-UI), [NeverSink's filter](https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2), [poe2brain](https://github.com/lifan-builds/poe2brain), [RePoE](https://github.com/repoe-fork/poe2) and others. The full list is in Settings → Credits and in [`third-party.txt`](apps/overlay/public/third-party.txt).

This is a fan project. It is not affiliated with or endorsed by Grinding Gear Games. Path of Exile 2 names, images and data belong to Grinding Gear Games.
