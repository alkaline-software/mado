# Principles

What the product stands on, the bar every change meets, and the rules that hold in every session, each with why. `AGENTS.md` names them in a line each; this is where they are whole.

## The person first

A person opens a page, presses a button, scrolls, closes a window, and each time they expect something. The product does what they expect. This comes ahead of how a thing looks and of what is easy to build, and a rule here that gives people something they did not expect is mended. It is a standard of judgment, with no number to check it by, so of everything that opens, answers a press or follows a gesture, ask:

- **What did they come to do?** It is in front of them at once, at a size they can read, with nothing to set first.
- **How is this kind of thing used?** A document is read down its lines and opens at a comfortable width; a table is larger than any window and opens at 100%. Each kind gets the behavior its use asks for.
- **What will they want the next time?** What was done for a moment (a zoom, a find, a selection) ends with it. How they like to work (a language, an accent, a list or a grid) is kept.
- **What does their hand already know?** A key, a gesture and a press do what the system and the apps used every day have taught.
- **What stands in their way?** A step, a question, a setting, a movement they did not ask for: taken out, or there for a reason that serves them.
- **Would it have to be explained?** Then it is drawn again until it need not be.

Before building, the expectation is written in one sentence ("Someone who opens a table expects…"), and the result is tried as that person, from opening to closing and opening again. A fault someone reports is an expectation that was broken: name it, and look for every other place that breaks it.

## The standard

Mado's design is held to the studio's bar: minimal, calm, intuitive, finished in every state. `docs/design.md` is that standard in Mado's terms (its rose accent, its icon, its one window, the menu bar item, motion, languages), and every change a person can see meets it unasked. Five of its rules hold in every session:

- **Nothing jumps.** What appears, goes, opens, closes, grows or moves does so over a moment, with the pattern its neighbors use (`widgets.rs`, `menu.rs`).
- **A press moves nothing.** A press changes what is in its own place and nothing else: no row, card, pill or page grows, shrinks or moves by a pixel, in any direction. What it has to say goes in room that is there in every state (the button's own words, beside the row's name with `line_noted`, a line under the row in every state, a tooltip) and passes after six seconds, faded in and out, unless what it says is still going on; a control whose words change is one width in every language.
- **No sharp corners.** A rounded box is round at every corner whatever is drawn in it and however it is scrolled. One that anything can reach a corner of has `overflow_hidden`, and on an Apple system the vendored gpui cuts what is in it to its curves; nothing is covered in the color round it. A box flush in another's corner is as round there as the other less its border. Checked enlarged, every corner, both appearances.
- **Words are few.** A row's name says what it is; a line under it only where the name does not say it all.
- **Look before saying it is done:** at all the change shows, hides or moves, in both appearances and in French or German, and at each state a press leads to beside the state before it (`scripts/press-diff.R`), and at every rounded box's corners enlarged (`scripts/corners.R`, `docs/probing.md`).

## Rules that hold everywhere

Each is here because breaking it crashed the app or brought back a fixed bug. The doc in brackets has the story.

- **The main thread never waits on another app.** Every Accessibility question about another app's window runs on the background executor or the drags' own thread, each with a 0.25 s timeout (`sys::limit_waits`); the global mouse monitor only hands events on. (`docs/platform.md`)
- **Mado's own window is moved on the main thread, outside any update** (`sys::place_own`): Accessibility answers the app's own process in that process and sets the frame through AppKit, which off the main thread stops the app, and inside `this.update` leaves the window's old drawing stretched over its new frame. (`docs/platform.md`)
- **The shortcuts are the system's hot keys**, never an event tap: no permission, and no key but the shortcuts is ever seen. They are given back while a shortcut is recorded, so the keys reach the window. (`docs/platform.md`)
- **Whether Accessibility is given is whether a question can be asked** (`sys::trusted`), never `AXIsProcessTrusted` alone, and Allow first forgets the system's old entry. It is asked when the settings open or come back, after Allow and at the system's notices; never on a timer. (`docs/platform.md`)
- **One Mado runs at a time**; a probe copy with its own `MADO_HOME` ends none and holds no shortcut. (`docs/platform.md`)
- **Settings close by `on_window_closed`**, never `on_window_should_close`, which ⌘W never asks. (`docs/platform.md`)
- **One shortcut does one thing.** Given to an action, it is taken from the one that had it, and the row says so (`Config::set_shortcut`). (`docs/placing.md`)
- **Every word a person sees goes through `i18n::t`** (or `tf`) and is in `locales/words.json` in every language, the core's action names and refusals included; `cargo test -p mado-app` fails otherwise. (`docs/design.md`, Languages)
- **Every button is a pill with an icon** (`widgets::choice_pill`, `small_pill`), and every key shown is on caps (`widgets::key_caps`, `key_text`, `tip`).
- **Every icon the code names is carried**, by `crates/icons` or, for the actions' pictures and the pointer, `assets/icons/`; `cargo test -p mado-app` fails otherwise.
- **Every child process starts through `mado_core::process::command`**, never `Command::new`, and every call to the system lives in `sys.rs` or its modules, each with a body for every system.
- **One copy of gpui.** It is 0.3.0 from crates.io, with what the studio changed in `vendor/gpui/` patched in by the root's `[patch.crates-io]`; every manifest says `gpui = "0.3.0"`, and another version or a git source makes a second copy nothing is built against. Changes go in `vendor/gpui/` or `vendor/gpui-component/`, marked `(Studio addition.)`, listed in the folder's `UPSTREAM.md` and taken back to the standards, whose copies these are, byte for byte. Rust is the version in `rust-toolchain.toml`. Build from the root, never inside `vendor/`.
- **Nothing personal is in the repository**: no signing identity, no credential, no path under one person's home.
