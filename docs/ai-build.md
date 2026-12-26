# Tune a build with an AI

**English** · [Tiếng Việt](ai-build.vi.md)

The AI runs [pob2](https://github.com/Path-of-Agents/pob4agents) on your PC, reads an existing build, tries changes one at a time and measures real DPS and EHP. You then paste the result into VPoe2.

<img src="images/ai-en.webp" width="560" alt="The Get help from an AI card in VPoe2">

**Contents:** [A real example](#a-real-example) · [Pick an AI](#pick-an-ai) · [Set up once](#set-up-once) · [Make a build](#make-a-build) · [How to answer the AI](#how-to-answer-the-ai) · [Each AI](#each-ai) · [What to allow](#what-to-allow) · [Common problems](#common-problems)

Checked on 24 December 2026, Windows 11, pob2 0.2.24. The prompt was really run with the terminal versions of Codex and Antigravity on free accounts. The steps inside the apps and the other three AIs follow the official docs and were not run.

## A real example

The same sample build (Knight, level 79, *Charged Slash*), the same request "melee, fast map clear", two free accounts:

| | Before | Codex | Antigravity |
|---|---:|---:|---:|
| DPS | 17,467 | 22,561 (+29%) | **28,200 (+61%)** |
| EHP | 6,422 | 6,422 | 6,422 |
| Passive points | 123/123 | 123/123 | 123/123 |

No item was changed. This build had many passive points in branches that did nothing for it, and the AI moved them:

| Dropped (0% DPS, 0% EHP) | Taken | DPS after the step |
|---|---|---:|
| *Battle Trance* branch, 4 points | *Forces of Nature* | 22,561 |
| *Prolonged Fury* branch, 4 points | *Crystal Elixir* | 24,628 |
| *Finality* branch, 3 points | *Giantslayer* | 26,636 |
| *Authority* and *Ripping Blade*, 3 points | *Lightning Rod* | 28,200 |

Codex stopped after the first row. Both also listed what to fix in the game: missing Fire and Lightning Resistance, 3 charms active with only 2 slots, and running out of mana. VPoe2 measured the file from Antigravity again and got the same numbers.

**How to read these numbers:** this is single-target DPS calculated by pob2, without two effects it cannot simulate. A build that is already well tuned gains much less, and an AI may choose differently each time.

## Pick an AI

| AI | Free account | Notes |
|---|---|---|
| [Codex](#codex) | Yes, limited | Part of the ChatGPT app for Windows |
| [Antigravity](#antigravity) | Yes, weekly limit | By Google |
| [Grok Build](#grok-build-formerly-cursor) | Yes, limited | The new name of Cursor |
| [Claude Code](#claude-code) | No | Needs a paid plan |
| [Gemini CLI](#gemini-cli) | No | Organization accounts or an API key only. With a personal account, use Antigravity |
| ChatGPT, Gemini or Claude on the web | Yes | Can only suggest builds, see [Chat-only AI](#chat-only-ai) |

## Set up once

1. Install pob2. In VPoe2, go to Settings → Data & troubleshooting and click **Update everything**. Without VPoe2: open PowerShell, paste this command and press Enter.
   ```powershell
   irm https://raw.githubusercontent.com/Path-of-Agents/pob4agents/main/install-poe2.ps1 | iex
   ```
2. Open a **new** PowerShell window and type `pob2 --version`. A version number means it works. If you used the command, also run `pob2 update` once.
3. Create an empty folder, for example `Documents\poe2-ai`. Do not use a folder that holds private files.

## Make a build

1. **Find a starting build.** On [poe.ninja](https://poe.ninja/poe2/builds), find a character close to what you want to play and click **Copy PoB Code**. Paste it into Notepad and save it as `build-in.txt` in your new folder. If you have a `pobb.in/…` or `poe.ninja/poe2/pob/…` link, use that instead and skip the file.
2. **Get the prompt.** In VPoe2: **Build → Choose build → Get help from an AI**. Choose class, playstyle and budget, paste the link if you have one, then click **Copy prompt**.
3. **Open the folder in the AI**, paste the prompt and send it. See below for how each AI opens a folder.
4. **Answer permission requests.** When the AI asks to run `pob2` outside the sandbox, allow it. See [What to allow](#what-to-allow).
5. **Answer its question.** The AI reports the current numbers and the effects pob2 does not calculate, then asks what to keep. For example: `OK. Keep all uniques and the ascendancy, go on.`
6. **Take the result.** Open `build-out.txt`, press `Ctrl+A` and `Ctrl+C`, paste it into **Create a new build** in VPoe2 and click **Read**. VPoe2 measures DPS and EHP again, so compare them with what the AI reported.

### How to answer the AI

The AI asks once, after reading the build. Answer in one short message, for example:

| You want | Send |
|---|---|
| Let the AI choose | `OK, I accept the numbers. Keep all uniques, the ascendancy and the main skill. Go on.` |
| Tankier, no extra DPS needed | `OK. Put EHP and resistances first, DPS can stay the same.` |
| Cheap, few points to refund | `OK. Move at most 8 passive points, do not change items.` |
| More help afterwards | `Which slot is weakest and which stats does it need? Measure with pob2, do not guess.` |

Do not just say "OK" before reading the list of effects the AI shows you: that is the part of your power the numbers cannot see.

### Save your free quota
- One build takes two rounds: one to read, one to edit. The prompt already limits the number of commands and tells the AI not to read extra documents.
- Start a new chat for each build. The longer a chat gets, the more each round costs.
- Answer everything in one message: what you want and what must stay.
- Low or medium reasoning effort is enough.
- If the quota runs out halfway, open the same chat again once it resets and type `continue`.

## Each AI

### Codex
1. Install the [ChatGPT app for Windows](https://learn.chatgpt.com/docs/windows/windows-app), or run `winget install --id 9PLM9XGG6VKS -s msstore`. Sign in.
2. Choose **Codex** in the product selector, then open your folder.
3. The permissions control is below the message box. Choose **Ask for approval** to approve each command yourself, or **Approve for me** to let Codex review them. Do not choose **Full access**.

If you prefer a terminal, [install Codex CLI](https://learn.chatgpt.com/docs/codex/cli), open PowerShell in the folder and type `codex`. Change permissions with `/permissions`.

Codex's sandbox blocks the network and pob2's own folder. `pob2` has to run outside the sandbox, and Codex asks you about that.

### Antigravity
1. Install it from [antigravity.google/download](https://antigravity.google/download) and sign in with a Google account.
2. Click the **New Project** icon (a folder with a plus sign) → **Add Folder** → choose your folder → **Create**. If it asks for a mode, choose **Local mode**.
3. Keep the permission preset on **Request Review**, the default. Do not choose **Turbo**.

For the terminal version, install with `irm https://antigravity.google/cli/install.ps1 | iex`, go to the folder and type `agy`.

### Grok Build (formerly Cursor)
Cursor was renamed Grok Build at the end of November 2026.
1. Install it from [cursor.com/download](https://cursor.com/download) and sign in.
2. **File → Open Folder** and choose your folder. Open the Agent panel with `Ctrl+I`.
3. In **Settings → Agents → Approvals & Execution**, use **Auto-review** or **Allowlist**. Do not choose **Run Everything**.

### Claude Code
1. You need a Pro plan or higher. Install the [Claude app](https://code.claude.com/docs/en/desktop-quickstart) and open the **Code** tab, or install the terminal version with `irm https://claude.ai/install.ps1 | iex`.
2. In the app, choose **Local** and your folder. In a terminal, go to the folder and type `claude`.
3. Choose **Yes** each time it asks to run `pob2`. Claude Code has no sandbox on Windows, so read each command before you accept.

### Gemini CLI
Since 18 June 2026, Gemini CLI [no longer serves](https://geminicli.com/docs/) free personal and Google One accounts. Use Antigravity instead. If you have a Gemini API key or an organization account, install it with `npm install -g @google/gemini-cli` (needs Node 20 or newer), go to the folder and type `gemini`.

## Chat-only AI
An AI on the web or a phone cannot run pob2. PoB codes and DPS numbers it writes by itself are usually wrong.
1. In **Get help from an AI**, choose **Chat-only AI**, click **Copy prompt** and paste it into the chat.
2. Pick one of the suggested builds. On poe.ninja, filter by the class and skill it gave you and open a similar character.
3. Click **Copy PoB Code** and paste it into **Create a new build** in VPoe2.

## What to allow

| The AI asks to | Answer |
|---|---|
| Run `pob2 …` | Allow. Read the whole line: there must be no `;`, `&&` or other command after `pob2` |
| Create `spec.json` or `build-out.txt` in your folder | Allow |
| Read or change files outside that folder | Refuse |
| Install software, run downloaded scripts, delete files | Refuse |
| Have your account name, password or `POESESSID` | Never. pob2 does not need them for this |

Do not turn on modes that run everything without asking (Full access, Turbo, Run Everything). Do not paste account names, stash contents or in-game chat into an AI.

## Common problems

| You see | What to do |
|---|---|
| `pob2` is not found | Quit the AI app completely and reopen it, so it sees the newly installed command |
| `POE2-RUNTIME-DIR-PERMISSION`, `EPERM`, `POE2-ENGINE-NOT-FOUND` | The command ran inside the sandbox. Type: `Ask to run pob2 outside the sandbox` |
| `POE2-IMPORT-ERROR … HTTP GET` | The sandbox blocks the network, or the link is broken. Allow it outside the sandbox, or use `build-in.txt` |
| `RED-TEXT-GATE`, `RED_TEXT_GATE_REQUIRED` | The build has effects pob2 does not calculate, so real numbers may differ. pob2 only goes on after you agree: tell the AI you accept that and what to keep |
| DPS is 0 | pob2 cannot calculate the main skill. Choose another main skill in VPoe2 |
| One passive raises DPS far more than `tree plan` says | A pob2 bug, common with Master at Arms: Weapon Set 3 nodes turn into shared nodes. The prompt tells the AI to check and undo this; if it misses one, tell it to run `pob2 undo`. On Master at Arms builds the AI can often only fix gems and point out problems |
| The AI gives numbers without running a command | Do not trust them. Type: `Run pob2 and measure again` |

## Going further
pob2 ships a full guide for AIs (crafting, prices, waystones). Open PowerShell in your folder and run:
```powershell
pob2 setup
```
It copies the guide into `.agents\skills` (Codex, Antigravity, Grok Build) and `.claude\skills` (Claude Code) in that folder. The guide is long and written in Chinese, so it uses more quota. You do not need it just to tune a build.
