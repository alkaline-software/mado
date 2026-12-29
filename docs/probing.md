# Probing

How to look at a state of the window from a script, without the person's hands.

## Rules

- Probe with a second copy, never the copy the person is using: `MADO_HOME` at a scratch folder. Such a copy leaves the Mac alone: it holds no shortcut, watches no drag, has no menu bar item, ends no other Mado, and moves no window but its own and those of the app `MADO_ONLY` names. It opens no link and asks for no permission.
- **While the person is at the Mac, `MADO_BEHIND=1`** with `MADO_GO` keeps a copy out of their way: its settings and the footprint past the right edge of the screen farthest right but for a strip a point wide, since a window wholly out of sight is not drawn; no icon in the Dock; the keyboard and the front left where they are. A window goes there clear, and shows once it is past the edge: ordered in, one that is past its screen's edge is brought back whole into it by the system. The copy is of the kind the system never brings to the front (`NSApplicationActivationPolicyProhibited`), and gpui's own calls that put a window on the screen, into the Dock or over the whole screen do nothing in it (`sys::stay_behind`), so a window shows only by way of `sys::out_of_sight`: a new kind of window goes through it, or is never seen. It is a probe whatever else is set. The footprint is drawn at the size it would have, and does not shake (`refuse`), which would bring it into sight. A move of Mado's own window (`run:` with no `MADO_ONLY`) finds none in front and does nothing.
- An app to try moves on is a small one made for it, started and stopped by its process id. The terminal the probe runs from needs Accessibility, which the probe goes by.
- Say what was checked and what was not. A synthetic click does not reach a click handler in a background window, so a picture of the state a click leads to does not show the click works.

## A copy

```
cargo build -p mado-app
MADO_HOME=<scratch>/home MADO_SETTINGS=shortcuts MADO_SHOT=<file.png> ./target/debug/Mado
```

| Variable | What it does |
|---|---|
| `MADO_HOME` | the copy's own settings and state; it also makes the copy a probe's: it holds no shortcut, has no menu bar item and ends no other Mado |
| `MADO_APPEARANCE` | `light` or `dark`, for this launch only; never written back |
| `MADO_LANG` | a language's code (`de`, `zh-Hans`), over the system's |
| `MADO_SETTINGS` | open the settings on that section (`general`, `shortcuts`, `about`; `snap` is `shortcuts`, where the snap areas are) |
| `MADO_ONLY` | the one app whose windows this copy may move, by bundle id; with no `MADO_SETTINGS` and no `MADO_SHOT`, no window of Mado's opens and the copy quits after its steps |
| `MADO_GO` | steps, `;` between, 400 ms apart where no `wait=<ms>` follows one (below) |
| `MADO_WINDOW_MANAGER` | a defaults domain read in place of the window manager's, so macOS's tiling is turned on and off (`defaults write <domain> EnableTilingByEdgeDrag -bool YES`, and `EnableTopTilingByEdgeDrag`) without the person's being touched |
| `MADO_BEHIND` | with `MADO_GO`, the copy out of the person's way while they work (above) |
| `MADO_SHOT` | a picture of the settings after the steps, then quit; `MADO_SHOT_FRAME=1` keeps the system's shadow and rim; `MADO_SHOT_WAIT=<ms>` takes it that long after the steps instead of 700 (7000 shows a note gone after its six seconds) |

The steps of `MADO_GO`:

- **The settings' states**: `tall:<points>` (the window that tall, 460 at the least), `size:<w>,<h>` (that wide and that tall, as a hand on its edge makes it: with a list open, the list is seen to go where its field goes), `pick:<action>` (chosen on Shortcuts), `record`, `wrong` (why a press cannot be a shortcut), `ignore:<bundle id>`, `untrusted` and `asked` (Accessibility drawn as not given, and as after one Allow), `tiling` and `tilingoff` (macOS's own drawn as on or off), `clearall`, `defaults` and `undo` (the pills on Shortcuts), `section:<key>`, `close` and `open` (the settings, as the menu bar's item opens them), `trouble` (what went wrong said over the page), `loginrefused`, `updatefound`, `checking`, `uptodate`, `checkfailed`, `downloading`, `installing`, `installfailed` (nothing is fetched), `check` (a real check, fetched).
- **The pointer and the keys**, as events of the window's own: `move:<x>,<y>`, `down:`, `up:`, `click:`, `wheel:<x>,<y>,<dy>`, `key:<key>` (`key:down`, `key:escape`). `fresh` draws the window anew: a picture after it that differs from the one before shows a change that asked for no draw.
- **Moves**: `run:<action>`, on the window of `MADO_ONLY`'s app, else on the settings; `hold:<action>,<ms>`, its key held that long (Larger, Smaller); `carry:<x>,<y>` puts that window somewhere; `drag:down,<x>,<y>`, `drag:to,…`, `drag:up,…`, `drag:lost,…` (let go with nobody told) and `drag:esc,…` are a hand on it; `print` says where it is and whether a footprint shows.
- **Pictures there and then**: `shot=<path>` of the settings, `footprint=<path>` of the footprint, which `footprint`, `refuse` (the sign that a window was not moved) and `footprintgone` show and put away over the settings.

A process may take a picture of its own windows without Screen Recording access, which a terminal running a probe usually lacks.

## A press, checked

A press moves nothing but what it changes (`docs/design.md`, A press moves nothing), and a picture of each state alone does not show that: a row that grew by one line looks finished on its own. Each state a press leads to is shot beside the state before it, at the same section, language and appearance, and compared:

```
MADO_HOME=<scratch>/home MADO_SETTINGS=about MADO_GO=x MADO_SHOT=<dir>/rest.png ./target/debug/Mado
MADO_HOME=<scratch>/home MADO_SETTINGS=about MADO_GO=uptodate MADO_SHOT=<dir>/uptodate.png ./target/debug/Mado
Rscript scripts/press-diff.R <dir>/rest.png <dir>/uptodate.png
```

It prints, for the rail and the page apart, the box in points that holds every pixel that differs. The box must sit inside the control pressed (the Updates button is 224 by 28 at the right of its row), in the room beside the row's name on its own line for a note (`line_noted`), or in the rail for a dot. A box that reaches a row's or a card's edge, or anything under the control, is a press that moved the layout. A state a setting draws (Show in menu bar off, Swap clicks on, Snap Areas off) is shot from a home whose `config.json` says so. Done in English and in German and Japanese, whose words are longest; the widths that hold them were measured with the text system (`window.text_system().shape_line`) over every label each control can show, in every language.

## A corner, checked

A sharp corner is a few pixels at a box's corner and does not show in a picture of the whole window. Each rounded box's corners are cut from the probe's picture and enlarged eight times with no smoothing, in both appearances:

```
Rscript scripts/corners.R <dir>/actions.png <dir>/corners.png hero-tl=239,101 side-bl=489,429
```

Each `name=x,y` is a 20-point square from its top left, in points. A corner is round in the strip: nothing of what is inside the box (a strip, a lit edge, a row) shows square past the curve. Where something draws over every app (the footprint), the screen is pictured with `screencapture -x` while a probe shows it (`MADO_GO=footprint`), and its corners cut out the same way.

## A motion, checked

Pictures a few milliseconds apart, laid one under another, show that a motion sets off from where the last one stood:

```
MADO_GO="down:558,224;wait=60;up:558,224;wait=1;shot=<dir>/1.png;wait=5;shot=<dir>/2.png;wait=5;shot=<dir>/3.png"
Rscript scripts/film.R <out.png> 210,85,390,160 <dir>/1.png <dir>/2.png <dir>/3.png
```

A section in every language, on one sheet: `Rscript scripts/languages.R <out.png> <section> "<steps>"`.

## A move, checked

```
MADO_HOME=<scratch>/home MADO_ONLY=<bundle id> MADO_GO="run:left-half;wait=900;print;run:restore;wait=900;print" ./target/debug/Mado
```

Each move is in the copy's own log, `<home>/dev.log`: the action, the window, its frame before and after, and the frame asked for. This goes through Accessibility, the layout and the memory as a shortcut does. A drag: `drag:down,300,735;wait=80;carry:100,700;drag:to,200,730;wait=80;carry:0,700;drag:to,0,500;wait=350;print;drag:up,0,500;wait=900;print` on a window at 160,720. The hot keys, the drags as the system reports them and the menu bar item's menu need the dev bundle with Accessibility given (`scripts/dev-app.sh`) and a person's hands. Say which was checked.

A test app's windows need not be seen: at an opacity of 0.004, clear, letting the pointer through and never key, they are moved, tiled and restored as any others while the person works.

The settings window is at least 860 wide, so a half on a narrow screen shows the app refusing its size and `settle` keeping it at the screen's edge.

## Measuring

A speed-up starts from a number and ends with another. The stopwatch goes in a copy and comes out when it is done; none is kept.

- **At rest:** `top -pid <pid> -stats cpu,idlew,mem`, with the window closed and open. A product at rest is at about 0% with a few wakeups a second. What is left to find is in what it does at work: go through each path, and read what runs on a timer.
- **A frame:** the time from the top of `render` to a `canvas` painted last. A hover draws the window whole, so a frame asked for by a timer costs what a hover costs. A frame has about 16 ms.
- **A wait outside a frame:** a timer of 5 ms on the main thread that prints any gap over 30 ms. It finds a lock, a sound or a file that no frame shows.
- **A pointer with no hands:** a sweep through `window.dispatch_event` (`PlatformInput::MouseMove`, and a press and a release on each section), so the person's cursor stays where it is.
- **A wait that comes and goes:** the same thing done twice running, and done after a pause of several seconds. A system that has gone quiet takes a moment to wake.
- **A rate:** the app's CPU time and the window server's over the same seconds, doing nothing, as it was, and as it is. Frames cost the window server too, and with no baseline to take off, a saving does not show.
- **Work on the GPU:** a call that hands it work returns before the work is done, and the wait shows up under whatever comes next. Wait for it (`llama_synchronize`) before the clock stops.
- **What grows with use:** rows made up for the purpose at a size the person has and at several times it, never the person's own words.
- **Memory:** the physical footprint (`footprint <pid>`), never the resident size `top` and `ps` give. A window's drawing surfaces are IOSurfaces, which those leave out: a leak of 2 GB read there as 207 MB. `heap <pid>` counts the live objects of each Objective-C class (`GPUIView`, `CAMetalLayer`).
- **A window opened and closed** many times by a task in the copy (`remove_window`, then the settings opened again), the footprint read before and after. A closed window that keeps its surfaces shows only so.
- **Launch:** the time from `main` to the first frame painted, and to each step of start-up between. A bundle's launch differs from a bare binary's (the Dock icon, the app's own defaults), so it is timed in a copy of the dev bundle with the build put in it and signed ad hoc (`codesign -s - --force --deep`).
- **Nothing lost:** what the product gives is compared with the old build's, word for word, kept beside the new one.

## The core from a terminal

```
cargo run -p mado-core -- paths | config | shortcuts | update
cargo run -p mado-core -- place <action> <x,y,w,h> <area x,y,w,h>…
cargo run -p mado-core -- --try-update <version> <copy of Mado.app>
```
