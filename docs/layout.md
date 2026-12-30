# Layout

Where each part is, a line a file.

```
Cargo.toml                 the workspace and the one version; the zed revision is pinned in Cargo.lock
crates/mado-core/          everything without a window
  src/action.rs              the 20 actions in four groups: key, name, group, default shortcut
  src/layout.rs              where a window goes: plan, the tilings and their way back, a size held, settle, Restore, a drag away
  src/snap.rs                the snap areas: which action a cursor at an edge or a corner asks for
  src/shortcut.rs            modifiers and a Mac key code; config text "ctrl-alt-left"; display "⌃⌥←"
  src/config.rs              ~/.alkaline/mado/config.json: shortcuts, snap areas, ignored apps, the menu bar item
  src/paths.rs process.rs    the data folder (~/.alkaline/mado, a ~/.mado moved there) and atomic writes; child processes
  src/update.rs              the newest release, its disk image, and putting it in place
  src/bin/mado-core.rs       paths | config | shortcuts | place | update | --try-update
  tests/core.rs
crates/mado-app/           the window
  src/main.rs                start-up, the hot keys' and the menu bar's channels, the menus, the probe's variables
  src/mado.rs                the app's one `Mado`: shortcuts, moves, the menu's lines, Ignore, Accessibility, login, updates, probe steps
  src/settings.rs            the settings window: General, Shortcuts (the hero and the palette, the snap areas), About, on the crate settings-panel
  src/widgets.rs             the shared drawing: the studio's lights and clocks, choice_pill, key_caps, key_text, tip, page_in, Motion
  src/menu.rs                the list a field drops (the language, the apps to ignore), with the keyboard along it
  src/scroll.rs              the studio's router of the wheel, a gesture staying in the scroller it began in
  src/look.rs fonts.rs       the appearance and the rose accent; the faces carried
  src/assets.rs i18n.rs      where a picture is found: assets/, the studio's icons, the toolkit's; the window's words in eight languages
  src/licenses.rs            the notices of what the app is made with (assets/licenses.txt), opened from About
  src/sys.rs                 every call to the system, a body for each; the Mac's in sys/
  src/sys/                   ax.rs, apps.rs (which apps may be moved, the running ones, the note of an enhanced mode), place.rs, hotkeys.rs, keys.rs, snap.rs, tiling.rs (macOS's own, on or off), footprint.rs, status_item.rs
  src/csd.rs ui_state.rs     the window's own buttons where the system draws none; what is remembered
  assets/ themes/ locales/   each action's picture and the pointer, the app icon, the menu bar image; the palette; the words
  macos/                     the Info.plist additions (LSUIElement, the languages)
crates/icons/              the studio's icons, the same crate in every product
crates/settings-panel/     what the settings are built from, the same crate in every product: the sizes, a group, a row, a list's field, the plan of the sections
vendor/                    gpui, gpui-component and block, each with an UPSTREAM.md
scripts/                   dev-app.sh, relaunch.sh, press-diff.R, corners.R, film.R and languages.R (a probe's pictures checked), make-icon.sh and icon/, make-readme-gif.sh and readme/, icons/ (actions.R draws the actions' pictures from actions.tsv), dmg/, release-*.sh, vm-clean.R (the virtual machines emptied after a release), licenses.R and licenses/ (the notices of all that is linked in), records.R (records/)
docs/                      attribution.md, design.md, placing.md, platform.md, probing.md, optimize.md, release.md
records/                   what every optimization pass timed, looked at and left, a row a thing (optimize.csv), read and written with scripts/records.R
```
