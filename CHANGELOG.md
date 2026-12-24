# Changelog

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
