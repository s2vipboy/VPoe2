# VPoe2 user guide

**English** · [Tiếng Việt](guide.vi.md) · [Back to the main page](../README.md)

**Contents:** [Your first 10 minutes](#your-first-10-minutes) · [Build with an AI](#build-with-an-ai) · [Check an item](#check-an-item-alte) · [Craft an item](#craft-an-item) · [Look up a currency price](#look-up-a-currency-price) · [Which slot to upgrade first](#which-slot-to-upgrade-first) · [Market](#market-altm) · [Trade with buyers](#trade-with-buyers-altt) · [In-game guide panels](#in-game-guide-panels-alt1-to-alt4) · [Quick search](#quick-search-altf) · [Item filter and stash search](#item-filter-and-stash-search) · [After a game patch](#after-a-game-patch) · [Hotkeys](#hotkeys) · [Troubleshooting](#troubleshooting)

Pictures show sample data, not real prices.

## Your first 10 minutes

1. In the game, open **Options → Graphics** and choose **Windowed Fullscreen**. An overlay cannot appear on top of exclusive fullscreen.
2. Start VPoe2, read the first screen and click **I understand**.
3. **Check your PC:** click **Install pob2** (about 60 MB). pob2 is the engine that calculates DPS and EHP. The app looks for `Client.txt`; if it finds nothing, point it to the file in the `logs` folder of your game.
4. **Load your character:** open your character page on [poe.ninja](https://poe.ninja/poe2/builds), click **Copy PoB Code**, paste it into **Create a new build** and click **Read**. Check the **Main skill**, tick **This is the character I'm playing**, then click **Create build**.
5. **Test the hotkey** as the screen asks.
6. In the game, hover an item and press `Alt+E`.

The first time you compare an item, the app may list effects of your build that pob2 cannot calculate. Read them and click **I understand, calculate**. The app remembers your answer.

**Now and Build:** **Now** is the character you are playing: DPS, EHP and your pools, equipped gear with the runes in its sockets, resistances, skills with their supports, keystones and notables, all on one page. Paste your poe.ninja link there; next time just click **Reload**. **Build** is your target: **Overview** has the same layout, ticks the items you already have and marks missing gems and notables. Hover an item to read it, click it to compare with the item in the same slot.

<img src="images/now-en.webp" width="560" alt="The Now page: equipped gear and stats next to the target">

On **Now**, the number of the target build is under each of yours, with how much is missing. **Build** is the other way round: the large number is the target, yours is underneath. Under Skill, the shaded line is the skill and the gems below it are its supports; click a gem to read its stats. Resistances below 75% and negative Spirit are shown in red.

**Is your tree right?** **Build → Passive tree** compares the build with your character. Colors mean Weapon Sets, as in the game. Nodes to **allocate** have a white outline, nodes to **refund** are pink and crossed out, and nodes on the wrong Weapon Set show both colors. Click a count to zoom to those nodes; **Build only** shows the build alone. If it does not match the game, load your character again.

## Build with an AI

<img src="images/ai-en.webp" width="560" alt="The Get help from an AI card in the app">

Codex, Antigravity and some other AIs can run pob2 right on your PC: drop wasted passive points, take stronger nodes, and measure after each step. VPoe2 writes the prompt, so the AI does the right job and uses less of your quota.

Go to **Build → Choose build** and open the **Get help from an AI** card. All steps, a real example and common errors: **[Let an AI tune your build](ai-build.md)**.

## Check an item (`Alt+E`)

<img src="images/price-en.webp" width="330" alt="Price check window">

Hover an item and press `Alt+E`. No click needed.

1. **Read the item.** **P1** means Prefix tier 1, **S2** means Suffix tier 2. Hover the badge to see every tier.
2. **Choose the lines to search by.** Click a line to search by it (it turns blue) and edit min and max on the right. The app already picks the lines that usually set the price. Weapons are searched by DPS, armour by Armour, Evasion and Energy Shield. Items with more sockets than usual (Exceptional items) are also searched by their number of sockets.
3. **Click Find price.** Each click is one search on the official market.

| You see | Meaning |
|---|---|
| The big number | The **typical price**: the middle of the 5 cheapest, one per seller, bait ignored |
| **Against this item** | How many lines that listing is better (▲) and worse (▼) than yours. Hover it for a line-by-line table beside the window, green is better, red is worse |
| **Buy now** | Instant Buyout listings: opens the trade site, where you click buy yourself |
| **Whisper** | In Person listings: sends one message to the seller |
| The last line | What replacing your equipped item does to DPS, EHP and Life, calculated by pob2 |
| The ⋯ button | I'm wearing this item, add to stash, watch the price, always show this base in the filter, craft this item |

<img src="images/compare-en.webp" width="360" alt="Line-by-line comparison of a listing with your item">

While you play, the window opens beside your Inventory or Stash and the game keeps focus, so your sound and movement are not interrupted. Click the game or press Esc and it closes; pin it to keep it open. The window borrows the keyboard only while you type in a box. To go back to the old way, turn off **Price check keeps the game in focus** in **Settings → General**.

The same key works for other things:
- **Currency, runes, essences:** what it does and its poe.ninja price, with a button to add it to your stash list (**Gear → Stash**, shared by all your builds).
- **Uniques:** shows the poe.ninja price at once. If unidentified, it lists the uniques it could be.
- **Waystones:** **Runnable**, **Careful** or **Skip**, with the mods that are dangerous for your build.

**Tip:** go through many items quickly. The app drops the earlier ones and only calculates the last. The item stays in your clipboard, as if you had pressed Ctrl+C yourself.

## Craft an item

<img src="images/craft-en.webp" width="560" alt="The crafting bench: item and steps on the left, currency on the right">

**Step by step (Gear → Craft).** You work on a copy of the item. The app does nothing in the game.

1. Press Ctrl+C on the item in the game, then click **Use the copied item**. Or press `Alt+E`, then ⋯ → **Craft this item**. You can also start from a white base.
2. Pick a method on the right: Orb, Omen, Essence, Desecrate, Socket, or Instill for amulets. Methods you cannot use yet are dimmed and say why.
3. The app lists the modifiers you can get, with the odds of every tier. Click the tier you want to try. With a Chaos Orb or Orb of Annulment, click the modifier you lose first.
4. The left side adds up the cost. Pause for a second and pob2 measures the item against the one you wear.

**Undo step** takes back a mistake. **Save** keeps the craft under **Saved**.

**Let pob2 find a way.** Click **Find routes**, then pick a base and the modifiers you need. pob2 returns routes with their cost; **Try every method** plays each one on thousands of white bases and takes up to a minute.

**Is this base worth crafting?** Press `Alt+E` on a white or Magic base: the app ranks the modifiers worth chasing for your build and shows how much DPS and EHP each one adds.

Odds are always **estimates**: GGG has not published the modifier weights. pob2 cannot simulate a few things yet: Desecrating an item that is already full, Quality from Catalysts, and the Essences of the Abyss, Hysteria, Delirium, Horror and Insanity.

## Look up a currency price

Open **Gear → Currency** and type a name. The list has everything poe.ninja tracks on the Currency Exchange: currency, runes, essences, omens, uncut gems, Lineage Support Gems and more, with the price in Exalted and Divine and the change over 7 days. **Get new prices** updates the whole list in about a minute.

To search by what something does, open **Find by effect** there and type what you want, for example `fire resistance`. You get every rune, soul core, idol or unique with that effect and its poe.ninja price. Narrow it down by slot, budget and level. For a unique, **See cheapest listings** does one market search.

Prices look old? Click the round arrow next to the Divine rate at the top of the window. It gets every poe.ninja price again for all pages, in about a minute, and you can switch pages meanwhile.

## Which slot to upgrade first

<img src="images/upgrade-en.webp" width="560" alt="Slots ranked by how much they would gain">

1. **Build → Upgrades → Which slot should I upgrade first?** pob2 tests each slot on your PC, about 10 seconds each: once with the build's item and once with a decent Rare. The numbers do not add up, because only one item is swapped at a time.
2. Click **Find items** on a slot to see which stats are worth the most there.
3. Set a budget and search. The app scores the 10 most expensive items within it. Results are sorted by gain, or by gain per Exalted, and you can buy from the list.

Two more tabs: **Compare an item** (paste any item) and **Instill Amulet** (which passive is worth instilling, and the three emotions it needs).

## Market (`Alt+M`)

<img src="images/shop-en.webp" width="380" alt="Market panel with listings">

- **Find items:** type an item, base or item type, add stats, set a maximum price and click **Search**.
- **Exchange currency:** see rates and sellers.
- **Watch price:** click **Save search** on a result. Next time one click tells you whether the price went up or down. The app never scans in the background.

You do not need to log in, and the app never asks for a password.

## Trade with buyers (`Alt+T`)

<img src="images/trade-en.webp" width="360" alt="Trade panel, one card per buyer">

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

<img src="images/endgame-en.webp" width="400" alt="Endgame panel">

| Key | Panel | What is in it |
|---|---|---|
| `Alt+1` | Quests | What to do in the current area, permanent rewards, the way to the next area, map layout |
| `Alt+2` | Skill & Passive | Gems to have and nodes to take next for your level |
| `Alt+3` | Endgame | Follows where you are: the Trial floor, the boss's moves, notes and history of the map, the next step in your hideout |
| `Alt+4` | Atlas | Which nodes to take for each way of farming |

- In the Endgame panel, **More** opens any section you want; it follows you again when you change area.
- Panels never take control away from the game: you can open one while running.
- **Pin** keeps a panel visible while you play. **Lock mouse** lets clicks go through to the game; only the title bar still reacts.
- `Ctrl+Shift+H` hides everything, press again to bring it back.
- Prefer buttons to keys? Turn on the **Button bar** in Settings → Panels & hotkeys. The gear on the bar changes its size (L, M, S), direction and labels.

## Quick search (`Alt+F`)

<img src="images/search-en.webp" width="420" alt="Quick search">

Type a boss, currency, gem, node, mod or a question about a mechanic. It works offline. `Esc` closes it.

## Item filter and stash search

**Item filter:** open **Gear → Filter & search → Style and strictness**, pick a style by its picture, choose how strict it should be and click **Install filter** in the top corner. **Items to keep** is the part the app adds, **White base prices** lists the bases that sell. The app takes NeverSink's filter and adds a part that keeps valuable drops visible at today's prices.

The first time, open **Options → Item Filter** in the game and pick **VPoe2**. After that, whatever you change, click **Reinstall**, then **Reload in game**. The game does not read a new file by itself, so without the reload drops look the same as before.

Choose **Gets stricter by itself** to use one file for the whole league: it changes level when you enter maps and again at tier 11, with no reload. The preview shows how common drops will look, even for a style you have not installed.

**Stash search** (the last tab of that page): choose the mods to avoid, open the stash tab with your waystones and click **Paste into search box**. Waystones without those mods light up.

## After a game patch

<img src="images/update-en.webp" width="520" alt="The Update everything section">

**Settings → Data & troubleshooting → Update everything.** One button for pob2, game data, prices and the item filter. If one part fails, it says so and the rest continues. When there is a new VPoe2 version the app tells you, and you download it yourself.

In the first days after a patch, Path of Building and ExileDB may lag behind, so numbers can be off. While pob2 still has the old numbers, the app corrects the Ring and Amulet modifiers that 1.0.1 changed. **Waiting for source** on the **Game data** line means ExileDB does not have the new patch yet; the app is fine, try again in a few days.

## Hotkeys

| Key | Action |
|---|---|
| `Alt+E` | Check the item under the mouse |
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
