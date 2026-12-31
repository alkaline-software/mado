# AGENTS.md

## What this is

**Mado** (窓, "window") is a macOS menu bar app that moves and sizes windows, Rectangle's way: from the keyboard (⌃⌥← puts the window in front on the left half, ⌃⌥U in the top left corner, ⌃⌥↩ over the whole screen, ⌃⌥⌘→ on the next display), from its menu, and by dragging a window to an edge or a corner of the screen. Every window on a screen can be tiled in rows, columns or a grid; a window Mado placed takes back its size when dragged away; and Restore puts a window back where it was before Mado moved it. Its actions, snap areas and settings follow Rectangle's, read from its source and made smaller (`docs/placing.md`). It is an Alkaline Software product: Rust and GPUI (Zed's toolkit) with the vendored gpui-component, a core crate with no window and an app crate with the window. Only the Mac version is published; the code keeps the studio's Windows and Linux paths, and there Mado moves nothing.

The one idea: **the core decides, the app carries out.** Where every action puts a window, which screen a window is on, what Restore goes back to and what a drag away gives back are pure functions in `mado-core` (`layout.rs`), tested without a Mac. The app reads the screens and the window, asks `Memory::plan`, sets the frame, reads back what the window took and tells `Memory::done`. A change of behavior starts as a core test (`docs/placing.md`).

This file is the map: what the product is, the rules in a line each, and which doc to read before touching what. The detail is in `docs/`, each rule's whole story in `docs/principles.md`.

## The standard

Mado's design is held to the studio's bar:

- Nothing jumps.
- A press moves nothing.
- No sharp corners.
- Words are few.
- Look before saying it is done: at all the change shows, hides or moves, in both appearances and in French or German, and at each state a press leads to beside the state before it (`scripts/press-diff.R`), and at every rounded box's corners enlarged (`scripts/corners.R`, `docs/probing.md`).

(`docs/principles.md`, The standard, has each in full.)

## Rules that hold everywhere

- **The person first.** Someone opens, presses, scrolls or closes a thing expecting something, and the product does that. Before building, write the expectation in one sentence; what was done for a moment (a zoom, a find) is not remembered; a fault reported is an expectation broken, looked for everywhere. (`docs/principles.md`, The person first)
Each is here because breaking it crashed the app or brought back a fixed bug. The doc in brackets has the story.

- The main thread never waits on another app. (`docs/platform.md`)
- Mado's own window is moved on the main thread, outside any update (`sys::place_own`). (`docs/platform.md`)
- The shortcuts are the system's hot keys, never an event tap. (`docs/platform.md`)
- Whether Accessibility is given is whether a question can be asked (`sys::trusted`), never `AXIsProcessTrusted` alone, and Allow first forgets the system's old entry. (`docs/platform.md`)
- One Mado runs at a time; a probe copy with its own `MADO_HOME` ends none and holds no shortcut. (`docs/platform.md`)
- What Mado changes in another app or a window is put back whatever ends it: an app's enhanced mode, a move half made, the footprint. (`docs/platform.md`)
- Settings close by `on_window_closed`, never `on_window_should_close`, which ⌘W never asks. (`docs/platform.md`)
- One shortcut does one thing. (`docs/placing.md`)
- Every word a person sees goes through `i18n::t` (or `tf`) and is in `locales/words.json` in every language, the core's action names and refusals included; `cargo test -p mado-app` fails otherwise. (`docs/design.md`, Languages)
- Every button is a pill with an icon (`widgets::choice_pill`, `small_pill`), and every key shown is on caps (`widgets::key_caps`, `key_text`, `tip`).
- Every icon the code names is carried, by `crates/icons` or, for the actions' pictures and the pointer, `assets/icons/`; `cargo test -p mado-app` fails otherwise.
- Every child process starts through `mado_core::process::command`, never `Command::new`, and every call to the system lives in `sys.rs` or its modules, each with a body for every system.
- One copy of gpui.
- Nothing personal is in the repository: no signing identity, no credential, no path under one person's home.

(`docs/principles.md`, Rules that hold everywhere, has each in full.)

## Beginning and ending a piece of work

Work on the app begins on a new branch named for the version it will be, and ends on `main` once that version is out. The steps are the same in every product of the studio's: `docs/git.md` in the standards (`../standards/docs/git.md` where that repository is beside this one, else https://github.com/alkaline-software/standards/blob/main/docs/git.md). Read it before the first git command. In short:

- Where the person has not said whether they want a plan or the work begun, ask. A plan makes no branch.
- To begin: nothing uncommitted or unpushed is left on the branch at hand, `main` is switched to and level with GitHub (`git pull --ff-only`), and a new branch from it is pushed, `vX.Y.Z-<what it is about>`, one word or two in kebab case. A small version (小版本) adds one to the last number; a big one (大版本) adds one to the middle number and sets the last to 0.
- To end, after the release (`docs/release.md`, its last step): the branch is committed and pushed, merged into `main`, and `main` is switched to.

## Before you edit, read

| You are about to touch | Read first |
|---|---|
| Anything a person sees: a row, a control, a color, the settings, the icon, the menu bar item, motion, a language | `docs/design.md` |
| What an action does, where a window goes, a second press, Restore, a snap area, the shortcuts and their config (`mado-core`, `mado.rs`) | `docs/placing.md` |
| A call to macOS: Accessibility, the hot keys, the key recorder, the screens, the drags and the footprint, the menu bar item, the app in front, the Dock, login (`sys.rs`, `sys/`) | `docs/platform.md` |
| Looking at a state from a script, measuring a speed | `docs/probing.md` |
| Making something faster or lighter | `docs/optimize.md` |
| A release, a script under `scripts/release-*`, CI | `docs/release.md` |
| Where a file is, what a script does | `docs/layout.md` |
| Running the dev build, relaunching, cleaning up after a release | `docs/running.md` |

A subagent handed work on a file is told to read its doc too.

## Layout

The tree of the repository, a line a file: `docs/layout.md`.

`crates/icons` is the studio's, the same byte for byte in every product, and so are `crates/settings-panel`, `vendor/` and what `widgets.rs` and `scroll.rs` take from the standards' template: a change goes back there (`Rscript scripts/shared.R ../mado`, run in `standards`, says where a copy differs).

## Running it

`docs/running.md` has the whole of it. In short:

- `cargo build -p mado-app && scripts/relaunch.sh` after a change to the app, as the last command; documents alone need no relaunch.
- One dev build at a time, a bundle of its own so Accessibility outlives a rebuild.
- A release ends with `scripts/release-clean.sh` (`docs/release.md`).

## Writing things down

- Each document has one job. This file: what Mado is, the rules every session follows, where to read next. `docs/<part>.md`: how one part works and why, with its traps. `docs/release.md`: how to cut a release. `CHANGELOG.md`: what each release changed, for the person installing it. `docs/probing.md`: how to look at the window from a script. `docs/optimize.md`: how Mado is kept fast and light, and `records/optimize.csv` what every pass timed (`Rscript scripts/records.R optimize`). `README.md`: a short introduction for GitHub. Nothing else is kept as a file: a plan or a list of tasks goes stale within weeks.
- A fact goes where its code is: how a part works and its traps in that part's doc, under `## Rules` when breaking it crashes the app or brings back a bug. This file gets a line only for a rule every session follows, or a row in its table. That line is one sentence and the doc to read; the story goes in the doc (`docs/principles.md` for the rules). Codex reads at most 32 KB of instruction files and Claude Code reads this one at every session, so it stays short.
- What is so now and why, not how it got there. An approach tried and dropped gets one sentence, only where someone might try it again.
- Plain words, short declarative sentences, the reason after the rule. No hard wraps: a paragraph or a list item is one line. American spelling. No em dashes. Name the place, not a line number (`docs/design.md`, Motion; `widgets::key_caps`).
- A lesson learned goes in these docs, never in an agent's private memory.

## Testing

```
cargo test -p mado-core -p mado-app
```

The core's tests need no Mac and no window: the layout's are frames in and frames out. `tests/core.rs` points `MADO_HOME` at a temp folder (`isolated()`), so no test reads or writes the person's settings. The app's tests hold the languages' table to the phrases the code and the core ask for, and the icons to the ones the code names. `scripts/release-check.sh` runs every one before a tag.
