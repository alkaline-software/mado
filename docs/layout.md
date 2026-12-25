# Layout

Where each part is, a line a file.

```
Cargo.toml                 the workspace and the one version; the zed revision is pinned in Cargo.lock
crates/mado-core/          everything without a window
  src/action.rs              the 20 actions in four groups: key, name, group, default shortcut
  src/layout.rs              where a window goes: plan, the tilings, settle, Restore, a drag away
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
  src/settings.rs            the settings window: General, Actions (the shortcuts' hero and palette, the snap areas), About
  src/widgets.rs             the shared drawing: choice_pill, key_caps, key_text, tip, page_in, Motion
  src/menu.rs                the app's own list (the language), in and out in motion
  src/look.rs fonts.rs       the appearance and the rose accent; the faces carried
  src/assets.rs i18n.rs      the icons built in; the window's words in eight languages
  src/licenses.rs            the notices of what the app is made with (assets/licenses.txt), opened from About
  src/sys.rs                 every call to the system, a body for each; the Mac's in sys/
  src/sys/                   ax.rs, place.rs, hotkeys.rs, keys.rs, snap.rs, footprint.rs, status_item.rs
  src/csd.rs ui_state.rs     the window's own buttons where the system draws none; what is remembered
  assets/ themes/ locales/   icons, each action's picture, the app icon, the menu bar image; the palette; the words
  macos/                     the Info.plist additions (LSUIElement, the languages)
vendor/                    gpui-component and block, each with an UPSTREAM.md
scripts/                   dev-app.sh, relaunch.sh, press-diff.R, corners.R, make-icon.sh and icon/, make-readme-gif.sh and readme/, actions/icons.py, dmg/, release-*.sh, licenses.R and licenses/ (the notices of all that is linked in)
docs/                      attribution.md, design.md, placing.md, platform.md, probing.md, optimize.md, release.md
```
