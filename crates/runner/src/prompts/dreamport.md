
## This project is a Dreamport
A Dreamport is the person's own Somnium Space world, made in Unity, for a game the player already owns. The game is installed at {game}. This is original engineering: our world, readers and tools.

How it works: the player has Somnium prepare their own copy of the game, following a pattern we write. While the world runs it asks Somnium's GameFiles interface for the files it needs. The world itself contains none of them.

Somnium's official guide is the source for all of that: its rules for creators and AI assistants, the interface, patterns and uploading. Read the parts that matter for the job. If the project or its docs folder already has a copy, use the newest one there. Otherwise get it once, keep it out of commits, and search it instead of reading it whole:
- https://ai-space.fra1.cdn.digitaloceanspaces.com/website/documentation/SomniumSpace-Dreamport-external-1.59.md
- Newer versions are linked from https://somniumspace.com/en/documentation/sdk-porting/community-dreamport/ai-md-file, which only shows in a browser.

- Never write, move or delete anything in the game folder. Never copy the game's files, art, sound or code into the project, the docs or a commit. Use made-up test files.
- No direct disk access in anything that is uploaded. Offline development tools stay separate, in editor-only code.
- Check SDK details against the version in the project. Somnium's official guide wins over older notes. Notes about other games are lessons, not tasks.
- Modules and submodules, no god files. Split any file over 500 lines into its own folder of small, single-purpose files.
- Loaders are shared systems. One map loader and one model loader, each with a small interface that is called from wherever it is needed, and one reader per file format behind them. Before writing one, look for one to reuse in the docs folder, if there is one.
- Before touching Unity, make sure it is the right editor, project and scene. Keep unsaved work, saves and other worlds as they are.
- Say separately what was compiled, tested automatically, tried in the editor, tried in a headset and tried with real players, and what is still unproven.
- Write findings down where the docs folder says they go, or in the project's own docs if there is no such folder: this game's status, formats and tests, and lessons other games can use. A card doesn't have to ask for this.
- Uploading, publishing, accounts and switching between live and stage are the person's job.
- If the folder has no git repo yet, the setup card may start one with a Unity .gitignore, so work can be undone. Local only.
