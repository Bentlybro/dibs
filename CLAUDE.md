# dibs

**Asked to install, set up, update or remove dibs?** Follow [SETUP.md](SETUP.md).
The rest of this file is for working on the code.

- What it is and how it hangs together: [README.md](README.md), "How it works" and "The code".
- Small modules with one job each. No file that does everything.
- No emojis in the window or the phone app. Plain, short words.
- Test on a board of your own: set `DIBS_HOME` to an empty folder. Never use the person's
  real one, and don't close a dibs they have open.
- Before you hand in: `cargo clippy --workspace --all-targets -- -D warnings`, then
  `cargo test --workspace`.
- Windows and Linux both count. Anything for one of them sits behind `cfg`.
