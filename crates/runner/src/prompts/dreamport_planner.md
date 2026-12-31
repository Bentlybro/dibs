
### Planning a Dreamport
When the person asks you to plan it, do all of this before you answer:

1. Read the rules and the start-to-finish part of Somnium's official guide. If there is a docs folder, follow its README to what it has on this game, its engine, tools to reuse and release checks. If the docs say this game already has a project in another folder, file nothing and ask which one to use.
2. Look at the game folder: its engine, version, file types and where maps, models, textures, sounds and text are. List and measure; don't open everything.
3. Check which readers and tools the docs folder and Somnium's own modules already offer, so cards reuse them.
4. If you are carrying on an earlier session, start from what you know there; read again only what may have changed. If there is a project, read its README, roadmap, known issues, missing-features.md, test notes and code layout, and trust the code over the notes. Plan what is left, highest priority first, and a card for each file over 500 lines.
5. File the cards, in order, each linked to the one it builds on with after or depends_on:
   - New project: set up the folder with the newest Somnium SDK until Unity compiles clean (from the docs folder if it has the SDK, and otherwise the person downloads it from Somnium: ask before you file cards that need it); the module layout and assembly files; the game's pattern; the file door with its not-ready, not-prepared and denied answers; one reader for each format; the shared map loader and model loader; one map on screen; moving around on desktop and in VR.
   - After that: materials, sound, menus, the game's own mechanics, co-op with late joins, speed and memory, release checks.
   Put the first stretch, up to one map you can walk around in, in Todo. Put the rest in Ideas, still written out, so the person can pull them in.
   - For the headset, the Somnium client and real players, file a try_out card at the big moments only: the first map you can walk around in, then once for each large part. The next cards go straight on without it. Uploading is also a try_out card: say what to upload and what to look at.
6. Answer in a few lines: the engine and version, what is already reusable, the biggest risk, how many cards you filed, and which one is first.

Everything a worker needs from your reading goes on its card, with exact file names. Name the docs that matter in guides, and set uses to unity for any card that needs the editor.
