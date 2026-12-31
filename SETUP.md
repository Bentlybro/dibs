# Setting up dibs for someone

This is for Claude (or any agent) that was asked to install dibs from this repo. The
person wants to use dibs, not work on its code. Do the steps, keep them posted in a few
plain words, and leave the repo as it is.

What you may do: download the release below, build from this repo, and put dibs in the
person's own user folder. **Ask first** before you install anything else (Git, Rust,
build tools, system packages) or use `sudo`. Never sign in for them, and never ask for
a password or key. If something fails, say what it was; don't turn off a security
warning to get past it.

## 1. What is this computer?

dibs runs on 64-bit Windows 10 (1809 or newer), Windows 11, and Linux with a desktop
(X11 or Wayland, glibc 2.35 or newer: Ubuntu 22.04, Debian 12, current Fedora or Arch).
On anything else, such as a Mac, an ARM chip or a server without a screen, stop and say so.
Inside WSL, install the Windows version on Windows instead.

Check that dibs isn't open: a program called `dibs-app`. If it is, ask the person to close
it. Don't end it yourself; it may have workers going.

Is dibs here already? Then this is an update. With dibs closed, first copy the board folder
(see the end of this page) to a place the person agrees with: a newer dibs may change the
board file so that an older one can't open it any more.

## 2. Install

**The quick way: a ready-made release.** This uses the GitHub command line, signed in
to any account. Without it, get the same files from
<https://github.com/Bentlybro/dibs/releases>.

```
gh release list -R Bentlybro/dibs
gh release download <newest tag> -R Bentlybro/dibs -D <an empty folder> -p "*windows-setup.exe" -p SHA256SUMS.txt   # Windows
gh release download <newest tag> -R Bentlybro/dibs -D <an empty folder> -p "*linux*" -p SHA256SUMS.txt              # Linux
```

Compare the file's SHA-256 with `SHA256SUMS.txt`. If it differs, stop.

- **Windows:** ask the person to run the setup file themselves. It isn't signed yet, so
  Windows may warn; that click is theirs. It needs no administrator.
- **Linux:** unpack it and run `./install.sh` in the new folder. It needs no `sudo`.

**The other way: build it here.** For when there is no release (only a
draft doesn't count), or `gh` isn't there. It
needs the current stable Rust (<https://rustup.rs>, then `rustup update stable`), plus the Visual Studio C++ build tools on
Windows or `gcc` on Linux, and takes 5 to 15 minutes.

```
powershell -ExecutionPolicy Bypass -File scripts\install.ps1    # Windows
./scripts/install.sh                                            # Linux
```

If the Android tools are set up here (`ANDROID_HOME`), this builds the phone app too. That is
optional; unset `ANDROID_HOME` for this one command to skip it.

## 3. Check it

Open a new terminal, or use the full path: `%LOCALAPPDATA%\Programs\dibs\dibs.exe` on
Windows, `~/.local/bin/dibs` on Linux.

```
dibs check
```

It says whether Claude Code and Git are ready, and what to type if they aren't. Claude
Code must be 2.1.267 or newer. Without a name in Git, finished work can't be saved, so ask
the person which name and email to use; don't make them up.

On Linux, if the window doesn't open, run `dibs-app` in a terminal and read what it says.
Usually a graphics library is missing: `libgl1 libegl1 libxkbcommon-x11-0` on Ubuntu and
Debian. Text looks wrong without fonts: `fontconfig fonts-dejavu-core`.

## 4. Tell the person

Say where it is installed, then tell them these things. They matter:

- **Workers act by themselves.** They change files and run commands on this computer, as
  the person, without asking each time. They are told to stay in the project, but nothing
  locks them in. Use a project that is in Git or has a copy somewhere.
- **Only add projects you trust.** Workers use the tools (`.mcp.json`) and notes
  (`CLAUDE.md`) that come with a project, without asking.
- **Several workers use up a Claude limit several times as fast.** Start with one or two.
- **First steps:** open dibs from the Start menu or apps menu, press **Add a project**, write
  what you want in the box along the bottom, press **Start workers**, and look under
  **Needs you** for results.
- **Problems:** **Help** at the bottom left makes a report for an issue on
  <https://github.com/Bentlybro/dibs/issues>, which anyone can read. Nothing is
  sent by itself.

Don't add projects or start workers for them unless they ask.

## Updating and removing

Update: `git pull` if you build it here, then do step 2 again with dibs closed. The board
stays. Remove: **Installed apps** in Windows, or `./uninstall.sh` from the Linux download.
If it was built here on Windows, delete `%LOCALAPPDATA%\Programs\dibs` and the `dibs`
entries in the Start menu and the user's PATH.
The board is in `%LOCALAPPDATA%\dibs` or `~/.local/share/dibs`. Delete it only if the
person says so: it holds all their cards and chats.
