<img src="docs/images/icon.png" width="72" alt="">

# dibs

**A kanban board that Claude Code workers pick cards from.**

You throw ideas at one planner Claude, in any order and as messy as you like. It
turns them into cards. Separate Claudes build each card, another Claude checks
it, and you only look when something needs you.

dibs is a native app for Windows and Linux, written in Rust, with an Android companion. It uses
your normal `claude` login. There is no server and no account: the board is one
SQLite file on your PC.

![The board: ideas and jobs on the left, a worker busy in the middle, a question and a finished card under Needs you, and the planner chat on the right](docs/images/board.png)

*The pictures show a made-up project.*

**Contents:** [Why](#why) · [A card's life](#a-cards-life) · [Install](#install) · [Your first ten minutes](#your-first-ten-minutes) · [Features](#features) · [Your phone](#your-phone) · [Command line](#command-line) · [How it works](#how-it-works) · [Safety](#safety) · [Settings](#settings) · [The code](#the-code) · [Limits](#limits) · [Licence](#licence)

## Why

Ideas don't wait for the current job to finish. Type them all into one Claude
session and they derail it: it loses the thread, and so do you.

dibs splits that up:

- **The planner** listens. It never writes code, so you can interrupt it whenever.
- **Workers** build. Each gets one card and a fresh memory, and never sees your chat.
- **Checkers** test. They didn't build it, and are told not to trust the builder.
- **You** decide. Everything that waits for you is in one column, **Needs you**.

## A card's life

```mermaid
flowchart LR
    You([You]) -->|say anything| Planner
    Planner -->|maybe| Ideas
    Planner -->|clear job| Todo
    Ideas -->|you move it| Todo
    Todo --> Work[Doing: a worker builds]
    Work --> Check[Doing: a checker tests]
    Check -->|failed| Work
    Check -->|passed| Needs[Needs you]
    Work -->|has a question| Needs
    Needs -->|answer or send back| Work
    Needs -->|Accept| Done
    Planner -->|only you can judge it| Needs
```

| Column | What is in it |
|---|---|
| **Ideas** | Loose thoughts. Workers never touch these. |
| **Todo** | Written up and ready. Workers take cards from here, in order. |
| **Doing** | Being built or checked right now, with what the Claude is doing this moment. |
| **Needs you** | Finished work to accept, questions, things to try out, and anything stuck. |
| **Done** | Accepted. For code projects that means merged. |

## Install

You need Windows 10 or 11, or a Linux desktop, and
[Claude Code](https://code.claude.com/docs) with your own account. Git is worth having.

**Let your Claude do it.** Open Claude Code and paste this:

> Set up dibs for me from https://github.com/Bentlybro/dibs. Clone it,
> then follow SETUP.md.

**Or do it yourself.** Get the setup file (Windows) or the `.tar.gz` (Linux) from
[Releases](https://github.com/Bentlybro/dibs/releases). Run the setup file, or unpack the
other one and run `./install.sh` in it.

**Or build it.** With [Rust](https://rustup.rs), and the Visual Studio C++ build tools on
Windows or `gcc` on Linux:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install.ps1    # Windows
./scripts/install.sh                                            # Linux
```

None of these needs an administrator. dibs goes in `%LOCALAPPDATA%\Programs\dibs` or
`~/.local/bin`, and in your Start or apps menu. To update, close dibs and do it again; your
board stays. `dibs check` tells you if anything is missing.

## Your first ten minutes

1. Open **dibs** and press **Add a project**. It lists the folders you already use
   Claude Code in.
2. Tell the planner what you want in the box along the bottom. Paste or drop
   screenshots in too. Clear jobs go to **Todo**, maybes to **Ideas**.
3. Press **Start workers**. Nothing is built before that.
4. Got another idea meanwhile? Type it and press **Ctrl+Enter**. It goes straight to
   **Ideas** and interrupts nobody.
5. When a card turns up under **Needs you**, open it, read the few lines, look at
   **Changes** if you like, and press **Accept**. Or say what is wrong and send it back.

![A finished card: what was done, what the checker tested, Accept, and the exact changes](docs/images/changes.png)

## Features

### Cards that a stranger can build from

A worker sees only its card, so the planner has to write everything down:

- **The task** in clear words, with file names and decisions already made.
- **What you said:** your own words, copied exactly. If the two disagree, yours win.
- **Background:** where things stand, what was decided and what already failed. The
  planner can't put a card in Todo without it.
- **Done when:** what the checker will test.

A thought you saved yourself can be turned into a proper card with **Write it up**.

### Questions you can't miss

The planner's questions don't drown in the chat. They wait under **Needs you** with a
button for each answer, plus **Something else** for your own words. The planner writes
its best guess on the card in the meantime, so nothing waits for you. **Skip** keeps
that guess.

### Things only you can test

How something feels in a headset is not for a worker to say. The planner puts that on a
**Try it out** card. It turns up under **Needs you** once the work is finished, with
what to do and what to look at. No worker is spent on it and **no other card ever waits
for it**, so it can sit there all night.

Press **It works**, or write what went wrong. The planner turns that into cards, and
yours stays open so you can go on trying.

### Receipts

In the planner chat, dibs itself writes down every card that was added, changed,
moved or refused. That is what really happened on the board, not what a Claude says
it did. Press a line to open the card.

### While you were away

Come back after 15 minutes or more and one box sums it up. It stays away if nothing
happened.

![4 done, 1 question, 1 ready to accept, nothing stuck](docs/images/away.png)

### All your projects at once

Every project has its own board, planner and workers, all in one window. **All
projects** shows what needs you and what is being worked on everywhere.

![All projects, with one that needs an answer](docs/images/all-projects.png)

### Your other PCs, in the same window

Is dibs on a second PC, or on a server with a desktop? Its projects can sit in the same
sidebar, and you use them as if they were here: cards, chat, answers, changes, settings.

1. On the other PC, open dibs, press **Phone**, pick **On**, then **Copy it for another PC**.
2. On this one, press **Other PCs** at the bottom left and paste it.

The workers keep running over there. This uses the same encrypted link as the phone, so it
works on the same network or over Tailscale. Your phone can be paired with several PCs too.

### Bring in chats you already had

Press **Earlier chats**:

- **Claude in this folder:** carry on a Claude Code session. **Here** makes a copy of it
  the planner. **Terminal** resumes the session itself, with the board added.
- **Codex and others:** tick chats from Codex (command line or app), or from Claude in
  your docs folder. dibs writes out what was said, and the planner reads it and tells
  you what was left over. The old chats are never changed.

### Docs they have to follow

Pick a folder with guides in Settings. The planner names the ones that matter on each
card, and the worker and checker are told to read those.

### Dreamports

For Somnium Space worlds that read a game the player owns. **Start a new one**: pick an
installed Steam game, a folder or an `.exe`, and the planner reads
[Somnium's official guide](https://somniumspace.com/en/documentation/sdk-porting/community-dreamport/ai-md-file)
and looks through the game, then fills the board. Got notes of your own? Pick their folder
and they are used too. **Bring in one I have** does that for a Unity project
you already work on.

### Small things

- Drag cards between Ideas and Todo. **Ctrl+click** or **Shift+click** picks several.
- **Ctrl+B** hides the sidebar. Click a column's name to fold it away.
- "after #64" on a card says what it waits for.
- Your Claude limit is in the top bar, and workers stop taking cards before it runs out.

## Your phone

The Android app does nearly everything the PC does: the whole board, every project, the
planner chat, a card's log and its exact changes, questions with buttons, project
settings, Dreamports, and moving several cards at once (press and hold to pick them). You
can also talk, or take a photo. The PC does all the work, so dibs has to be open there.

![A foldable, open: the five columns side by side, with a question to answer](docs/images/phone-open.png)

It is made for a foldable. Open, a card or the planner takes the right half, up to the
fold. Closed, or on any other phone, you see one thing at a time.

<img src="docs/images/phone-card.png" width="66%" alt="Open: the board on the left half, a card and its changes on the right"> <img src="docs/images/phone-cover.png" width="31%" alt="Closed: the same project as one list">

1. In dibs, press **Phone** at the bottom left and pick **On**. If Windows asks, press **Allow**.
   On Linux, let port 8757 through if you have a firewall.
2. Build the app with `scripts/phone-app.ps1`, or `scripts/phone-app.sh` on Linux (this needs
   the Android SDK and Java 17 or newer). Install
   `android/app/build/outputs/apk/release/app-release.apk` on your phone (Android 12 or newer).
3. Open it and scan the code.

It connects over your home network, or from anywhere over
[Tailscale](https://tailscale.com). Nothing has to be open to the internet. The code
tells the phone which certificate is yours, works once, and gives that phone its own
key; **Forget** takes it away. What you write while the PC is out of reach is kept and
sent later, once.

**Updates come from your PC.** Run `scripts/phone-app` again and the phone shows **Update**.
It gets the new version over the same encrypted link, and Android checks that it was signed
with the same key. The install script does this too, if `JAVA_HOME` and `ANDROID_HOME` are
set. The first time, Android asks you to allow updates from dibs, and it may want your
fingerprint. On a Samsung, Auto Blocker can stop it.

## Command line

```
dibs              open this folder as a project, and pick a session to carry on
dibs open         the same, even for your user folder
dibs plan         talk to the planner in this terminal
dibs resume [id]  resume one of your own Claude sessions with the board added
dibs add <idea>   save a thought without opening anything
dibs list         print the board
dibs check        see whether everything dibs needs is here
```

## How it works

- **Every agent is a real Claude Code process**, started with your login and your usual
  MCP servers, plus a small set of dibs tools for its role. A worker can hand in its
  card; it can't accept it.
- **Code projects:** each card gets its own git branch and worktree in
  `my-project.dibs/card-N`, so up to four workers don't get in each other's way.
  **Accept** merges the exact commit that was checked, then removes the worktree.
- **Unity, Blender and plain folders:** one card at a time, in the folder itself.
- **Programs there is only one of:** cards that need Unity, for example, never run
  together, even across projects.
- **Closing or crashing:** workers stop with the app and pick up their session the next
  time.

The board is `%LOCALAPPDATA%\dibs\board.db`, or `~/.local/share/dibs/board.db` on Linux,
in a folder only you can open. Set `DIBS_HOME` to keep it somewhere else.

## Safety

- **Nothing is ever pushed.** dibs only merges on your PC.
- **Nothing starts by itself.** Each project waits for **Start workers**, and the very first
  time dibs says what workers can do.
- **Your uncommitted work is left alone.** Agents are told never to stash, reset or
  check out over it, and dibs doesn't force git to delete a worktree with unsaved work.
- Workers run in Claude Code's `auto` permission mode, so they can run commands on your
  PC. The instructions keep them on their card, but they are not a sandbox.
- **Only add projects you trust.** Workers use a project's own tools (`.mcp.json`) and notes
  (`CLAUDE.md`) without asking.
- The phone link is off until you turn it on. A phone or PC you pair can do all you can do in
  dibs, workers included.
- What you write, and any older chat you hand over, goes to Claude like anything else
  you type into Claude Code.

## Settings

![Project settings](docs/images/settings.png)

**More options** has the Claude model, how hard it thinks, rules that every worker must
know, how much of your Claude limit to keep for yourself, and the branch that finished
work goes into.

## The code

| Where | What |
|---|---|
| `crates/core` | Types, the SQLite store, git, sessions, older chats. `store/flow.rs` is every way a card can move. |
| `crates/mcp` | The tools that the planner, workers and checkers get. |
| `crates/runner` | The scheduler, and one thread per running Claude. `outcome.rs` decides where a card goes when its run ends. |
| `crates/runner/src/prompts` | What each agent is told, as plain Markdown. |
| `crates/app` | The window, made with [egui](https://github.com/emilk/egui). `ui` draws, `app` does. |
| `crates/remote` | The encrypted link for the phone and for your other PCs. |
| `crates/link` | The other end of that link: following and using a board on another PC. |
| `crates/cli` | The `dibs` command. |
| `android` | The phone app, in Kotlin. |

```
cargo test                      runs without Claude; a stand-in plays its part
cargo run -p dibs-app           the window, from source
python scripts/icon.py          draws the icon again
```

Every push and pull request is checked by GitHub: lint and tests on Windows and Linux, a
real window on Linux, the phone app, leaked keys, and known holes or odd licences in the
packages. Dependabot suggests updates once they are a week old.

**Downloads** (`.github/workflows/release.yml`) builds the Windows setup file and the Linux
download, then installs, opens and removes them on clean Windows, Ubuntu, Debian, Fedora and
Arch machines. A tag such as `v0.2.0` also puts them in a draft release.

For trying things out, `DIBS_HOME` points dibs at another board, and
`DIBS_LISTEN=127.0.0.1:8757` keeps the phone link to this PC.

## Limits

- On another PC's board, starting a Dreamport, adding a project and picking a folder still
  have to be done on that PC.
- Linux is new. The tests and a real window run on Ubuntu for every change, but it has had
  far less daily use than Windows. There is no Mac version.
- Three things need the PC: carrying on a session in a terminal, dragging cards, and typing in
  a git branch or a path that isn't there yet.
- Several workers use up your Claude limit several times as fast.
- A checker is another Claude. It catches a lot, not everything, so **Accept** is yours
  by default.

## Licence

[MIT](LICENSE). The packages dibs is built from have their own licences, which come with each
download in `THIRD-PARTY.txt`.

dibs is a hobby project. It is not made, endorsed or supported by Anthropic or Somnium Space.
