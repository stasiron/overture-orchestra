<div align="center">

<img src="src-tauri/icons/128x128.png" alt="" width="96">

# OvertureOrchestra (2O)

**Run several AI coding agents across several projects, from one Windows window.**

[![Latest release](https://img.shields.io/github/v/release/stasiron/overture-orchestra?label=release)](https://github.com/stasiron/overture-orchestra/releases/latest)
![Windows 10 and 11, x64](https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4)

### [⬇ Download the installer](https://github.com/stasiron/overture-orchestra/releases/latest)

</div>

A Windows desktop app for running several AI coding agents across several projects at once.
You plan the work with an orchestrator agent, 2O shows the plan as a board, and every step runs in its own
git worktree and terminal, started by your click.

2O runs the official, unmodified agent programs (Claude Code `claude`, Antigravity CLI `agy`) in real terminals.
It never reads, stores or forwards their sign-in data, and it never starts a session on its own.

## Download

1. Open **[Releases](https://github.com/stasiron/overture-orchestra/releases/latest)** and download
   `OvertureOrchestra_<version>_x64-setup.exe` (one file).
2. Run it. The installer is not code-signed, so Windows SmartScreen may show **"Windows protected your PC"**:
   click **More info** → **Run anyway**.
3. Start **OvertureOrchestra** from the Start menu. Closing the window hides 2O in the tray (bottom-right);
   quit it from the tray menu.

## Requirements

| What                                                                                               | Needed for                                                                  | Get it                                                             |
| -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Windows 10 or 11, x64                                                                              | everything                                                                  | —                                                                  |
| Microsoft Edge WebView2                                                                            | the app window                                                              | built into Windows 11; the installer fetches it if missing         |
| Git                                                                                                | plans, worktrees, branches                                                  | https://git-scm.com/download/win                                   |
| At least one agent, installed and signed in: Claude Code (`claude`) and/or Antigravity CLI (`agy`) | running agents                                                              | https://code.claude.com/docs · https://antigravity.google/docs/cli |
| GitHub CLI (`gh`), signed in                                                                       | optional: pull requests, CI and deployments in the Git and Deployments tabs | https://cli.github.com                                             |

Check in a terminal that `git --version` and `claude --version` (or `agy --version`) work before the first run.

## First run

1. **Projects → +**: pick a folder that is a git repository.
2. **Orchestrator**: talk with the orchestrator agent about the work. It writes a plan to
   `.tasks/<slug>.plan.json` in your repository and checks it.
3. **Board**: the plan appears as steps grouped in waves. Click **Run** on a step: 2O creates a worktree on
   branch `2o/<slug>/step-<n>` and opens a terminal with the right agent and task.
4. When a step is **Ready to merge**, ask the orchestrator to merge it. **Checks** lists the manual tests of each plan.

Press **F1** for the glossary of every term used in the app.

## Projects without AI and team work

2O also works for projects where people write the code.

- **Hide AI features** (Settings → Projects) removes the Board, History, the Orchestrator button and the agents from
  that project. Git, Map, Checks, Deployments and plain terminals stay. It only hides them: turn it off to get
  everything back. **Build map** still starts an agent.
- **Teammates' branches:** **Git → List → On the server** shows who pushed what. Click a branch to read its commits
  and changed lines without switching to it. 2O fetches when you open the project and every 5 minutes; turn off
  **Fetch automatically** to fetch only on click.
- **Git buttons:** Fetch, Pull, Push, New branch, Stage, Commit, Stash, Revert, Discard and more. Each command runs in
  a visible terminal under the branches. With **Explain Git commands** on (Settings → General), a window first shows
  the exact command, what it changes and how to undo it. Commands that can lose work always ask.
- **Clone:** **Projects → + → Clone from address…**

There is no button for `push --force`, `reset --hard`, `clean`, `rebase` or `branch -D`.

## Local model (optional)

2O can describe your work in plain words and answer questions about it with a small model that runs on your
graphics card. Nothing is sent to the network and it does not use your Claude or Antigravity limits.

1. Install [Ollama](https://ollama.com/download) or click **Install** in **Settings → Programs**.
2. In 2O open **Settings → General → Local model**. It shows your card and the Ollama version.
3. Download a model there, or in a terminal: `ollama pull gemma3:4b`.
4. Run it once, because the first answer after a download is slow: `ollama run gemma3:4b "Hello"`.
5. Click **Check again**, turn on **Branch summaries** (the switch for all summaries and the chat), pick the **Summary model** and the **Summary language**,
   then **Save local model**. Leave **Coding agent model** on **None** unless your card has much more than 8 GB.

Measured on 2026-12-22 on an RTX 3060 Ti (8 GB) with Ollama 0.40.25, on four real step branches:

| Model        | Download | One summary | First answer after download     | Polish text                                            |
| ------------ | -------- | ----------- | ------------------------------- | ------------------------------------------------------ |
| `gemma3:4b`  | 3.4 GB   | 1.5–2 s     | 49 s                            | readable, sometimes vague                              |
| `qwen2.5:7b` | 4.7 GB   | 1–2.5 s     | about 2 min (2O stops at 120 s) | grammar mistakes, one nonsense answer; English is good |

For summaries in Polish use `gemma3:4b`, even though 2O recommends the largest model that fits. A summary is a
hint: check the commits before you rely on it.

If something fails:

- **"Ollama not installed"** in 2O: restart 2O from the tray and check `ollama --version` in a new terminal.
- **"No answer in 120 s"**: run the command from step 4 once. `ollama ps` should say `100% GPU`; if not, close
  programs that use the card's memory.

### Summaries and chat

| Where                                                   | What the model reads                                                 |
| ------------------------------------------------------- | -------------------------------------------------------------------- |
| Step branches (made on their own)                       | the plan step, commit messages, the list of files                    |
| **Git** → click a commit → **Summary**                  | the commit's message, files and parts of the changed code            |
| Same, on a merge → **Summarize merged work**            | the same for all the work the merge brought in                       |
| **Summary** in a terminal card's header                 | the end of that terminal's text                                      |
| **Ask** on the project bar                              | branches, recent commits, plan steps and the newest part of the chat |
| **Ask about this** next to a commit or terminal summary | that commit or terminal text and the newest part of the chat         |

- Terminal text, terminal summaries and chats are kept in memory only: they are never saved to disk and are gone
  when you quit 2O. Summaries of branches and commits are saved on your computer.
- Nothing leaves the computer: 2O runs `ollama run`, refuses Ollama's cloud models, and never passes an answer to
  an agent. A terminal can show secrets; they reach only the local model.
- The model is small and sees only part of long material. It can be wrong and it cannot run anything.

## Educational mode (optional)

An optional learning mode for people who have never programmed. A companion robot (**Bit**) explains Git,
working with agents, terminal errors, technologies, and prompts in plain Polish (with English technical terms)
using ready-made lessons — **without using any AI model**.

- **Install with 2O:** check **Download educational mode** in the `.exe` installer. It downloads
  `learning-pack.json` for that app version from GitHub Releases; if the download fails, 2O still installs.
- **Download later:** open **Settings → Educational mode** and click **Download** (runs `curl.exe` in a visible
  terminal), then **Check again**. Turn the mode on there, and turn it off per project under **Settings → Projects**.
  **Hide AI features** does not turn it off.
- **Prompt wizard:** **Help me write it** (New terminal, Start orchestrator) and the pencil in an agent's terminal turn
  a short request into a clear prompt with a few questions. You always send it yourself.
- **Data location:** pack and progress live in `%LOCALAPPDATA%\app.overture.orchestra\learning\`
  (`learning-pack.json` and `progress.json`). Only the robot's own words and concept states are saved — never
  terminal text or your prompts.

## Code map with Understand Anything (optional)

[Understand Anything](https://github.com/KnowifyLab/Understand-Anything) is a third-party plugin that turns a project
into an interactive graph.

```powershell
claude plugin install understand-anything --marketplace KnowifyLab/Understand-Anything
```

Start Claude Code in the project **on Sonnet, level medium**, and type `/understand`, then `/understand-dashboard`.

In 2O you can install it from **Skills → Recommended** (left menu), build the graph with **Map → Build map** and look at it
with **Open map**.

- Its helper agents use the model of your session, up to five at a time, so Opus burns through the limits quickly.
- The first run reads everything. Try one folder first, for example `/understand src`. Later runs read only changes.
- A small local model is not a good fit: an 8 GB card has no room for the long context this work needs.

## What is inside

- **Board** with waves, ready/running/waiting/blocked states, per-provider parallel limits and "Needs you" alerts.
- **Not installed**: the sidebar names programs missing on this computer and offers to install them.
- **Programs** (Settings → Programs): install and update Git, Node.js, GitHub CLI, the agents, Ollama and recommended
  plugins. **Update automatically** runs the updates once a day at start, in a visible terminal; turn it off there.
- **Cost** of a Claude Code session and of the last prompt in its terminal header (an estimate at API prices).
- **Ponytail**: level (off, lite, full, ultra), Review and Audit in the header of a Claude Code terminal, when that plugin is installed.
- **Terminals** inside 2O or moved to Windows Terminal (second monitor) with the same agent conversation.
- **Git**: graph or branch tree, teammates' branches, Git buttons with explanations, conflicts found before merging,
  cleanup of merged step branches.
- **Deployments** (read-only) from GitHub, releases and tags.
- **History**: 6 months of sessions, agent statistics, tokens per project and model.
- **Checks**: manual tests from the plan, ticked off in 2O.
- **Restore sessions** after quitting or restarting Windows, one click.
- **Skills**: which skills each agent sees, install from GitHub, copy to all agents, recommended plugins (**Skills** in the left menu).
- **Map**: the code graph made by Understand Anything, opened inside 2O.
- **Model switches**: turn off models and reasoning levels you do not want 2O to offer or start (Settings → Agents).
- Sidebar: commit graph of recent branches and the plan limits left for each provider.

## Where 2O keeps its data

- Settings: `%APPDATA%\app.overture.orchestra\config.json`
- Worktrees, history, check marks, learning pack and progress: `%LOCALAPPDATA%\app.overture.orchestra\`

Settings do not move between computers: on a new computer add your projects again.
Your plans live in your repositories (`.tasks/*.plan.json`), so they come with `git clone`.

## Build from source

Needs Node.js 24+, Rust (MSVC toolchain) and the Windows SDK (Visual Studio Build Tools).

```powershell
npm ci
npm run verify          # types, format, tests (front and Rust)
npm run tauri build     # installer in src-tauri\target\release\bundle\nsis\
```

## Notes

- Not affiliated with, endorsed or sponsored by Anthropic, Google or GitHub. "Claude", "Antigravity" and "Gemini"
  are names of their owners' products and are used here only to say which programs 2O can start.
- Copyright © 2026 Stanislaw Zelasko. All rights reserved. No license is granted to use, copy, modify or distribute
  this code.
