# VPoe2 user guide

**English** · [Tiếng Việt](guide.vi.md) · [Back to the main page](../README.md)

**Contents:** [Your first 10 minutes](#your-first-10-minutes) · [Build with an AI](#build-with-an-ai) · [Check an item](#check-an-item-alte) · [Craft an item](#craft-an-item) · [Which slot to upgrade first](#which-slot-to-upgrade-first) · [Market](#market-altm) · [Trade with buyers](#trade-with-buyers-altt) · [In-game guide panels](#in-game-guide-panels-alt1-to-alt4) · [Quick search](#quick-search-altf) · [Item filter and stash search](#item-filter-and-stash-search) · [After a game patch](#after-a-game-patch) · [Hotkeys](#hotkeys) · [Troubleshooting](#troubleshooting)

Pictures show sample data, not real prices.

## Your first 10 minutes

1. In the game, open **Options → Graphics** and choose **Windowed Fullscreen**. An overlay cannot appear on top of exclusive fullscreen.
2. Start VPoe2, read the first screen and click **I understand**.
3. **Check your PC:** click **Install pob2** (about 60 MB). pob2 is the engine that calculates DPS and EHP. The app looks for `Client.txt`; if it finds nothing, point it to the file in the `logs` folder of your game.
4. **Load your character:** open your character page on [poe.ninja](https://poe.ninja/poe2/builds), click **Copy PoB Code**, paste it into **Create a new build** and click **Read**. Check the **Main skill**, tick **This is the character I'm playing**, then click **Create build**.
5. **Test the hotkey** as the screen asks.
6. In the game, hover an item and press `Alt+E`.

The first time you compare an item, the app may list effects of your build that pob2 cannot calculate. Read them and click **I understand, calculate**. The app remembers your answer.

## Build with an AI

<img src="images/ai-en.png" width="560" alt="The Get help from an AI card in the app">

Codex, Antigravity and some other AIs can run pob2 right on your PC: drop wasted passive points, take stronger nodes, and measure after each step. VPoe2 writes the prompt, so the AI does the right job and uses less of your quota.

Go to **Build → Choose build** and open the **Get help from an AI** card. All steps, a real example and common errors: **[Let an AI tune your build](ai-build.md)**.

## Check an item (`Alt+E`)

<img src="images/price-en.png" width="330" alt="Price check window">

Hover an item and press `Alt+E`. No click needed.

| You see | Meaning |
|---|---|
| The verdict at the top | Wear it, keep it to craft, sell it or skip it, with the reasons |
| Change in DPS, EHP and Life | Compared with what you wear in that slot, calculated by pob2 |
| **Find price** | Finds similar items on the official market. Each click is one search |
| **Filters** | Tick the stats to search by, edit min and max |
| **Buy** / **Ask to buy** | Buy-now listings open the trade site, where you click buy yourself. In-person listings send one message to the seller |
| **I'm wearing this item** | Replaces that one slot in the gear you compare with. **Undo** if you clicked by mistake |
| **Useful for other builds** | Whether the item fits another build you saved |

The same key works for other things:
- **Currency, runes, essences:** shows the poe.ninja price and how many you get for 1 Divine, with a button to add them to your stash list.
- **Uniques:** shows the poe.ninja price at once. If unidentified, it lists the uniques it could be.
- **Waystones:** **Runnable**, **Careful** or **Skip**, with the mods that are dangerous for your build.

**Tip:** go through many items quickly. The app drops the earlier ones and only calculates the last.

## Craft an item

1. Press `Alt+E` on a white (Normal) or Magic base.
2. The app ranks the mods worth chasing for your build and shows how much DPS and EHP each one adds. Tick the ones you want, at most 3 prefixes and 3 suffixes.
3. Click **How to craft it**. After about 10 seconds you get routes: which currency, in which order, the chance of each step and the usual cost.
4. Click **Ready-made price** to compare with simply buying one.
5. For a base worth keeping, click **Always show this base**, and the item filter stops hiding it (from the next filter install).

Chances are **estimates**: GGG has not published the 1.0 mod weights.

## Which slot to upgrade first

<img src="images/upgrade-en.png" width="560" alt="Slots ranked by how much they would gain">

1. **Build → Upgrades → Which slot should I upgrade first?** The app tests each slot on your PC, about 10 seconds each, and ranks them by gain.
2. Click a slot to calculate weights: which stats are worth the most there.
3. Set a budget and search. The app scores the 10 most expensive items within it. Results are sorted by gain, or by gain per Exalted.

## Market (`Alt+M`)

<img src="images/shop-en.png" width="380" alt="Market panel with listings">

- **Find items:** type an item, base or item type, add stats, set a maximum price and click **Search**.
- **Exchange currency:** see rates and sellers.
- **Watch price:** click **Save search** on a result. Next time one click tells you whether the price went up or down. The app never scans in the background.

You do not need to log in, and the app never asks for a password.

## Trade with buyers (`Alt+T`)

<img src="images/trade-en.png" width="360" alt="Trade panel, one card per buyer">

Turn on **Auto-follow Client.txt** first (Settings → Game). When someone wants to buy, a card appears: which item, what price, where it is in your stash.

**Sell an item in four clicks:**
1. **Invite** the buyer to your party.
2. **Trade** when they arrive, to open the trade window.
3. **Done** sends a thank-you and saves the sale to your history.
4. The same button becomes **Leave party**. Click it to leave, and the card closes.

The hourglass asks the buyer to wait. The three dots hold more: already sold, kick, and done without a message.

**When you are buying**, the card has a **Hideout** button to visit the seller. Messages are written in the other player's language (Korean, Russian, Portuguese and more); hover a button to preview the line.

Each click sends exactly **one** chat line. The app never sends anything by itself. `Alt+T` turns the panel on or off, and your history is in **Gear → Trades**.

## In-game guide panels (`Alt+1` to `Alt+4`)

<img src="images/endgame-en.png" width="400" alt="Endgame panel">

| Key | Panel | What is in it |
|---|---|---|
| `Alt+1` | Quests | What to do in the current area, permanent rewards, the way to the next area, map layout |
| `Alt+2` | Skill & Passive | Gems to have and nodes to take next for your level |
| `Alt+3` | Endgame | Progress, farming, Trials, bosses |
| `Alt+4` | Atlas | Which nodes to take for each way of farming |

- Panels never take control away from the game: you can open one while running.
- **Pin** keeps a panel visible while you play. **Lock mouse** lets clicks go through to the game; only the title bar still reacts.
- `Ctrl+Shift+H` hides everything, press again to bring it back.
- Prefer buttons to keys? Turn on the **Button bar** in Settings → Panels & hotkeys.

## Quick search (`Alt+F`)

<img src="images/search-en.png" width="420" alt="Quick search">

Type a boss, currency, gem, node, mod or a question about a mechanic. It works offline. `Esc` closes it.

## Item filter and stash search

**Item filter:** open **Gear → Filter & stash search**, choose how strict it should be and click **Install filter**. In the game, open **Options → Item Filter** and choose the file name the app shows. The app takes NeverSink's filter and adds a part that keeps valuable drops visible at today's prices.

**Stash search:** choose the mods to avoid, open the stash tab with your waystones and click **Paste into search box**. Waystones without those mods light up.

## After a game patch

<img src="images/update-en.png" width="520" alt="The Update everything section">

**Settings → Data & troubleshooting → Update everything.** One button for pob2, game data, prices and the item filter. If one part fails, it says so and the rest continues. When there is a new VPoe2 version the app tells you, and you download it yourself.

In the first days after a patch, Path of Building and ExileDB may lag behind, so numbers can be off. **Waiting for source** on the **Game data** line means ExileDB does not have the new patch yet; the app is fine, try again in a few days.

## Hotkeys

| Key | Action |
|---|---|
| `Alt+E` | Check the item under the mouse |
| `Alt+D` | Show the item's stats in Vietnamese (Vietnamese interface only) |
| `Alt+M` | Market |
| `Alt+T` | Trade panel on or off |
| `Alt+F` | Quick search |
| `Alt+1` `Alt+2` `Alt+3` `Alt+4` | Quests, Skill & Passive, Endgame, Atlas |
| `Ctrl+Shift+O` | Main window |
| `Ctrl+Shift+M` | Official trade site |
| `Ctrl+Shift+L` | Read `Client.txt` again |
| `Ctrl+Shift+H` | Hide or show everything |

Change any of them in **Settings → Panels & hotkeys**: click a key, then press the new combination. You can also assign keys to chat commands there: go to hideout, exit to character selection, reply to the last whisper.

## Troubleshooting

| You see | What to do |
|---|---|
| Nothing happens when you press a key | Set the game to Windowed Fullscreen. Check in Settings → Panels & hotkeys whether another program uses the key |
| "Nothing copied" on `Alt+E` | Hover exactly over the item and press again |
| No DPS or EHP | pob2 is missing: Settings → Data & troubleshooting → **Update everything** |
| A buyer whispers but no card appears | Turn on **Auto-follow Client.txt** and check the file path in Settings → Game |
| No **Leave party** button | The app does not know your character's name yet. It reads it from the level-up line in `Client.txt` |
| The app runs but no window appears | RivaTuner Statistics Server can crash WebView2. In RivaTuner, add `msedgewebview2.exe` and set Application detection level to None |

Still stuck? Open an [issue](../../../issues) and paste what **Copy diagnostics** gives you (Settings → Data & troubleshooting). Remove your character name first.
