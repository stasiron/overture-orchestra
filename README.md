# OvertureOrchestra (2O)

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

## What is inside

- **Board** with waves, ready/running/waiting/blocked states, per-provider parallel limits and "Needs you" alerts.
- **Terminals** inside 2O or moved to Windows Terminal (second monitor) with the same agent conversation.
- **Git**: branch tree by base, commits, conflicts found before merging, cleanup of merged step branches.
- **Deployments** (read-only) from GitHub, releases and tags.
- **History**: 6 months of sessions, agent statistics, tokens per project and model.
- **Checks**: manual tests from the plan, ticked off in 2O.
- **Restore sessions** after quitting or restarting Windows, one click.
- Sidebar: visual branch summary and the plan limits left for each provider.

## Where 2O keeps its data

- Settings: `%APPDATA%\app.overture.orchestra\config.json`
- Worktrees, history, check marks: `%LOCALAPPDATA%\app.overture.orchestra\`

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
