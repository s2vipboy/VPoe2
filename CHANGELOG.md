# Changelog

## 1.4.3

2 January 2027. Install over 1.4.2, your settings stay.

**Fixed**
- **Add to stash** on a currency in the price window now adds to its count in **Gear → Stash**. It used to land in the item list below, so the stash looked empty. Currency added that way before is moved to the right place by itself; if you added the same one several times, the latest count is used
- After adding you see how many the stash holds, and one button sets it to this stack when you were re-counting

**Changed**
- One stash for every build. It used to be a separate list per build, so switching builds showed an empty stash. Your old lists are merged the first time you open the app: the newest one wins, older ones only fill in what is missing

## 1.4.2

31 December 2026. Install over 1.4.1, your settings stay.

**Changed**
- **Now** shows your whole character on one page: DPS, EHP and Life, Mana, Spirit with the target under each number, gear next to Resistances and Maximum Hit for every damage type, then skills with their supports, keystones and notables. Hover a passive icon to read it
- **Build → Overview** has the same layout for your target: its numbers with yours underneath, the items you already have ticked, and missing gems and passives marked
- Skills stand out from support gems: the skill is a white heading with its level and quality, supports hang under it in their gem color. Click any gem for its stats
- The separate **Skill** pages are gone, everything on them is now on **Now** and **Build → Overview**
- **Gear → Find by effect** is now **Gear → Currency**: a price list of everything poe.ninja tracks on the Currency Exchange, with search, groups, prices in Exalted and Divine and the change over 7 days. Searching by effect is the second tab
- The item filter is always saved as **VPoe2**. Pick it once in Options → Item Filter; after that the new **Reload in game** button is enough, whatever style or strictness you choose. The page says which filter the game is using and when your choices are not installed yet
- Installing the filter uses prices from the last hour, not the last 12 hours
- **Build → Passive tree** compares the build with your character: nodes to allocate have a white outline, nodes to refund are pink and crossed out, nodes on the wrong Weapon Set show both colors. Red, green, blue and gold still mean Weapon Set 1, 2, 3 and shared. Click a count to zoom to those nodes. Points you allocate or refund in game are picked up from the log, and **Build only** shows the build alone

**Fixed**
- Price check now looks at Augment Sockets. An item with more sockets than its class normally has, such as an Exceptional spear with two, is compared with others that have at least as many. For other items the line is there to tick
- The **Against this item** column in price check marked identical weapons as one line worse, because of rounding
- Price check failed with error 400 on items whose lines match several trade filters, such as #% more Spell Damage on a Focus. Searches now stay within what the trade site allows without logging in
- Quest rewards such as Venom Draught were drawn as passives in a corner of the tree and counted as points
- **Uncut Skill Gem from level** in the item filter never hid anything, because the game names these gems with their level. The same mistake kept valuable uncut gems from being highlighted
- Items in **Now** and **Build** showed the range a mod can roll, such as +(160-179) to maximum Life, instead of the value on your item. Catalyst quality is counted too
- **Now** put your current level next to Life, Armour and DPS measured at an older level. It shows the level they belong to, and says when the loaded character is out of date, with a button to load it again

## 1.4.1

27 December 2026. Install over 1.4.0, your settings stay.

**New**
- A refresh button next to the Divine rate at the top of the window gets every price from poe.ninja again, for all pages, in about a minute

**Fixed**
- **Settings → General → Start with Windows** could show off while it was on, after the app had restarted itself during startup, so there was no way to turn it off
- **Prices from poe.ninja**: Forgemarks and Bloodmarks (Sovereign Iron, Undying Hide, Eternal Gold…), Soul Core of Vizoma, Bat Idol and a few other new items were not found there, so the app showed no price or a guess from trade listings
- Uniques that only exist Corrupted (The Adorned, Voices, Megalomaniac…) had no price, and the item filter did not mark them
- The item filter now also marks valuable Forgemarks, Bloodmarks and Verisium items. Click **Install filter** once to get this
- **Find by effect** and **Craft**: the button for new prices did nothing for 12 hours after the last time, and gave no sign of it

## 1.4.0

26 December 2026. The first download since 1.1.0, so it also brings everything listed under 1.3.0 and 1.2.0.

**New**
- **Price check** (`Alt+E`) is redesigned. Click a stat line to search by it, hover its badge to see every tier, and read the typical price first. Each listing shows how many lines are better and worse than your item; hover it for a green and red comparison beside the window
- `Alt+E` no longer takes focus from the game: it opens beside your Inventory or Stash, sound and movement go on, and it closes when you click the game or press Esc. **Settings → General** has a switch for the old way
- **Craft step by step** (Gear → Craft): put an item on the bench and click through orbs, omens, essences, desecration, runes and instilling. Every step shows what can roll with estimated odds, adds up the cost, and pob2 measures the result against your gear. Undo, save, and send an item straight from `Alt+E`. It is only a copy: the app does nothing in the game
- **Endgame panel** (`Alt+3`) follows where you are: the Trial floor, the boss's moves, notes and your history for the map, or the next step while in your hideout
- **Upgrades** tests every slot with the build's item and with a decent Rare, and you can buy from the results
- Runes are shown in the sockets of your gear, and hovering an item shows all its stats
- The button bar has three sizes: L, M and S. Click the gear on the bar to change size, direction and labels
- **What's new** appears once after an update

**Changed**
- A calmer look, Slate and gold, with one font, three text sizes and one style for tables, meters and tabs on every page
- **Translate item** (`Alt+D`) is now part of `Alt+E`
- Market listings use the names from the game: **Instant Buyout** and **In Person**
- **Gear → Filter** is split into four tabs, the campaign guide is one table per act, and panels and hotkeys share one page
- After `Alt+E` the item stays in your clipboard, as if you had pressed Ctrl+C

**Updated for patch 1.0.1**
- Instilling recipes come from GGG's own passive tree: **Prospero's Pact** has its new recipe, and Explosives Expert, Infinite Incantation and Harmony of Elements are added
- Ring and amulet modifiers use the new values and frequencies in Craft, also while pob2 still has the old ones

**Fixed**
- Price searches returned too few listings or none for items with local stats (Attack Speed, Armour, Evasion, Energy Shield, Accuracy), "reduced" lines, and stats that exist twice on the trade site
- With larger text, item names in **Market** results were squeezed into a narrow column
- A half-downloaded game data file no longer replaces a good one
- Drop-down lists in the in-game panels (such as the branch list in Atlas) did not open while the game was in front
- Long skill gem names were broken in the middle of a word
- **Copy diagnostics** no longer contains your Windows user name, and includes the last crash if there was one

## 1.3.0

Not published on its own, included in 1.4.0.

**New**
- A new look for the whole app: warm dark theme, a clearer font (included), one gold color for what matters, item pictures everywhere
- **Now** is one screen: your stats next to the target build, your gear, and **Upgrade first**. pob2 swaps each target item into your character and ranks the slots by DPS and EHP. 1–3 seconds per slot, only when you click
- **Now** shows the character you are playing: equipped gear laid out like the in-game panel (weapon sets, sockets, jewels), stats, skills and gems, and passive tree. Load it from a poe.ninja link, a PoB2 code or an .xml file; with a link, one click reloads it
- **Build** is now your target: a Now / Target / Gap table, a Gear page that ticks the items you already have, missing gems marked, and the nodes you still need
- Click any item to compare it line by line with the target item for that slot
- **Price check** (`Alt+E`) shows a typical price: one price per seller, oddly cheap bait listings ignored, with the price range and how reliable it is
- The item you check is compared line by line with the one you wear, at once, without waiting for pob2
- Search by empty Prefix or Suffix slots, to price an item someone would craft on (needs Advanced copy)
- **Gear → Find by effect**: runes, soul cores, idols and uniques that have the effect you type, with prices, slot, budget and level filters
- **Item filter → Gets stricter by itself**: one file with a level for the campaign, map tiers 1–10 and tiers 11+, no reload needed. A preview shows how drops look at each stage, also for a style or level you have not installed yet, and you pick the style by its picture
- **Craft → Try every method**: pob2 plays normal, Greater and Perfect orbs, Alchemy and Essences on thousands of white bases and shows "1 in N", the average cost, what each step costs and where it fails. Always an estimate

**Changed**
- Your character is kept separately from builds, so changing the target no longer loses it
- The session summary and "Why you died" moved to **Now → Map journal**
- **Price check**: the price or the **Find price** button is on top, then the verdict, the listings, the filters and the comparison with your gear. P/S tier badges and a roll bar on each mod
- **Craft** shows what you want on the left and the results on the right
- The title bar shows the Divine rate and a **Quick search** button

**Fixed**
- **Now** showed the build's DPS and EHP, while **Build → Stats** showed your own gear. Each page now measures the right one

## 1.2.0

Not published on its own, included in 1.4.0.

**New**
- The **Atlas tree** is now included in the download, updated for 1.0.1, with the choices of 48 "pick one" nodes
- **Quick search** (`Alt+F`) covers 292 more game mechanics (translated in the Vietnamese interface), 64 more uniques and more fragments and keys, from [PoE2 Wiki](https://www.poe2wiki.net/wiki/Path_of_Exile_2_Wiki), with a button to the full article
- **Item filter**: only white bases worth 10 Exalted or more are shown in maps, and Uncut Skill Gems below level 19 are hidden there. Both limits can be changed in **Gear → Filter**
- Hover a currency in **Market** (`Alt+M`) to see what it does

**Changed**
- The filter option "Bases of your current build" is now off by default. Turn it on again if you use it
- Reinstall the filter once from **Gear → Filter** to get the new rules

**Fixed**
- **Market** and **price check**: searching a white base returned mostly rare items. Picking a base now searches Normal items, and Rarity and Item Level are always visible
- Many tooltips used tiny Windows text. They now follow the app's text size

## 1.1.0

For Path of Exile 2 1.0.1.

**New**
- **Vietnamese stat lines** (Vietnamese interface): more than 7,000 stat lines are translated under the original English line, with 243 keyword explanations you can click
- **Translate item** (`Alt+D`): the stats of the item under the mouse in Vietnamese, without a price check
- Click a node on the passive tree to pin its card
- Click a skill in **Build → Skill** or in the Skill & Passive panel to see the gem's stats at its level
- Currency cheaper than a Divine now also shows how many you get for 1 Divine

**Fixed**
- Currency prices could be wildly wrong because of fake listings on the trade site (Greater Regal Orb showed about 5,555 Exalted instead of 2.5). Prices now come from poe.ninja first; the trade site is only used when enough listings agree
- With a text size other than 100%, the passive tree showed the wrong node or nothing under the mouse, and tooltips appeared in the wrong place
- **Upgrades → find items** scored the cheapest listings, which were rarely an upgrade. It now scores the 10 most expensive items within your budget and counts Chaos and Divine listings too

## 1.0.0

First public release, for Path of Exile 2 1.0.1.

- Price check with build impact, crafting routes and similar listings
- Market, price watch, trade cards and chat commands (one click, one line)
- Quest, Skill & Passive, Endgame and Atlas panels; quick search
- Item filter based on NeverSink 1.0.3 that keeps valuable drops visible
- Create a build from a poe.ninja link or PoB code
- Ready-made prompts for tuning a build with Codex, Antigravity and other AI tools, with a [step-by-step guide](docs/ai-build.md)
- [Illustrated user guide](docs/guide.md)
- One-click pob2 install, and **Update everything** for pob2, game data, prices and the item filter
- English and Vietnamese
