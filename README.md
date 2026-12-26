# VPoe2

**English** · [Tiếng Việt](README.vi.md)

An in-game overlay for **Path of Exile 2** that knows your build: check an item and see whether to wear it or sell it, trade in a few clicks, and **let an AI tune your build on your own PC, measured with real numbers**.

[**Download the latest version**](../../releases/latest) · [Guide website](https://s2vipboy.github.io/VPoe2/#en) · [Build with an AI](docs/ai-build.md) · Windows 10/11 · free and open source

<p>
  <img src="docs/images/price-en.webp" width="300" alt="Price check window: verdict, mods to chase and the effect on your build">
  <img src="docs/images/trade-en.webp" width="340" alt="Trade panel, one card per buyer">
</p>

## Build with an AI

Codex, Antigravity and some other AIs can run Path of Building on your PC, try changes and measure each one. VPoe2 writes the prompt, you just paste it. **Free accounts work.**

Real results on a sample level 79 Knight, without changing a single item:

| | Before | Codex | Antigravity |
|---|---:|---:|---:|
| DPS | 17,467 | 22,561 (+29%) | **28,200 (+61%)** |
| EHP | 6,422 | 6,422 | 6,422 |
| Passive points | 123/123 | 123/123 | 123/123 |

The AI found 14 passive points that did nothing for the build and moved them to strong nodes. This is single-target DPS calculated by pob2; a build that is already well tuned gains less.

<img src="docs/images/ai-en.webp" width="560" alt="The Get help from an AI card in the app">

1. On [poe.ninja](https://poe.ninja/poe2/builds), open your character or one you like, click **Copy PoB Code** and save it as `build-in.txt` in an empty folder.
2. In VPoe2: **Build → Choose build → Get help from an AI**. Choose class, playstyle and budget, then click **Copy prompt**.
3. Open that folder in the AI and paste the prompt. The AI reads the build, reports its problems and asks what you want to keep.
4. Paste the content of `build-out.txt` into **Create a new build**. VPoe2 measures it again, so you see at once whether the numbers are right.

The app does not call any AI and sends it nothing. **[Full guide](docs/ai-build.md)**: setting up each AI, how to answer it, which permissions to give, common errors.

## Check an item: `Alt+E`

Hover an item and press `Alt+E`. A few seconds later you know:
- What similar items **usually sell for**, and where each listing is better or worse than yours.
- Which tier every modifier is.
- How much DPS and EHP it changes on **the build you are playing** if you wear it.

It also works on currency, uniques and waystones (which waystones are safe to run and which to skip).

## Try a craft before you pay for it

<img src="docs/images/craft-en.webp" width="560" alt="Step-by-step crafting bench: item, steps, total cost and currency">

Send an item to **Gear → Craft** and click through orbs, omens and essences. Each step shows which modifiers you can get, the estimated odds of every tier, what it costs, and how much stronger the item makes your build. It is only a copy: the app does nothing in the game.

## Trade in a few clicks: `Alt+T`

When someone wants to buy, a card appears: which item, what price, where it is in your stash. Click **Invite → Trade → Done → Leave party**. Messages are written in the other player's language, and each click sends exactly one line.

## Know which slot to upgrade first

<img src="docs/images/upgrade-en.webp" width="560" alt="Slots ranked by DPS and EHP gain">

The app tests every slot on your build, ranks them, then finds the best value items on the market for your budget.

## And more

| | |
|---|---|
| **Market** (`Alt+M`) | Find items, exchange currency on the official market, watch prices. No login |
| **Guide panels** (`Alt+1` to `Alt+4`) | Quests and rewards in your current area, the next nodes to take. The Endgame panel follows the Trial, boss or map you are in |
| **Quick search** (`Alt+F`) | Look up bosses, currency, gems, nodes and mechanics, offline |
| **Item filter** | NeverSink's filter plus a part that keeps valuable drops visible at today's prices |
| **Update everything** | After a patch, one button updates pob2, game data, prices and the item filter |

Every hotkey can be changed. The interface comes in English and Vietnamese. **[Illustrated guide to every feature](https://s2vipboy.github.io/VPoe2/#en)** (or [read it on GitHub](docs/guide.md)).

## Install

1. Download `VPoe2_1.4.0_x64-setup.exe` from [Releases](../../releases/latest) and run it.
2. The installer is not code-signed, so Windows SmartScreen may show "Windows protected your PC". Click **More info → Run anyway**. You can compare the file with the published SHA-256 first:
   ```powershell
   Get-FileHash .\VPoe2_1.4.0_x64-setup.exe
   ```
3. Set the game to **Windowed Fullscreen** and follow the 3-step setup.
4. Recommended: click **Install pob2** on the setup screen (about 60 MB). [pob2](https://github.com/Path-of-Agents/pob4agents) calculates DPS and EHP; without it, everything except build comparisons still works.
5. After a game patch, click **Update everything** in Settings → Data & troubleshooting. It updates pob2, game data, prices and your item filter.

To load your character, copy the link of your page on poe.ninja (or click **Copy PoB Code**) and paste it in **Now → Character**. Create the build you are aiming for in Build → Choose build.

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

VPoe2 is free software under [GPL-3.0-or-later](LICENSE). Data files taken from [PoE2 Wiki](https://www.poe2wiki.net/wiki/Path_of_Exile_2_Wiki) stay under CC BY-NC-SA 3.0 (non-commercial). It builds on [pob2](https://github.com/Path-of-Agents/pob4agents), [Path of Building](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), [Exile-UI](https://github.com/Lailloken/Exile-UI), [NeverSink's filter](https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2), [poe2brain](https://github.com/lifan-builds/poe2brain), [RePoE](https://github.com/repoe-fork/poe2) and others. The full list is in Settings → Credits and in [`third-party.txt`](apps/overlay/public/third-party.txt).

This is a fan project. It is not affiliated with or endorsed by Grinding Gear Games. Path of Exile 2 names, images and data belong to Grinding Gear Games.
