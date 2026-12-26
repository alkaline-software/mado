# Design

About `settings.rs`, `widgets.rs`, `menu.rs`, `look.rs`, `fonts.rs`, `assets.rs`, `i18n.rs`, `themes/mado.json`, `locales/words.json`, `assets/` and `scripts/icon/`: everything a person sees of Mado. The bar is the work that wins Awwwards, the Webbys and the FWA: minimal, calm, intuitive, finished in every state. Every change meets it unasked.

Mado has one window, the settings, and an item in the menu bar. What it does happens in other apps' windows, so most of what a person sees of it is a window going where they asked.

## Rules

- **Calm.** One accent, rose, for what is on, chosen, or the one thing a page waits on (Allow, Update to x). A page of many of the same control (a field a shortcut) draws them quiet.
- **Everything fits.** Every section shows all it has without scrolling at the window's size; the page scrolls only for a window made shorter. A section that would not fit is drawn another way: the 20 actions are a palette of tiles under one hero, not 20 rows, and the snap areas stand side by side, not a row each.
- **Nothing jumps.** What appears, goes, opens, closes, grows, moves, fills or turns does so over a moment, with the pattern its neighbors use (Motion). A jump is a bug. A window Mado moves is the one exception: macOS moves it over a moment where its app has the command, Mado's own settings window is carried over the same moment, and elsewhere a window goes to its place at once (`docs/platform.md`).
- **A press moves nothing.** A press on a button, a switch, a choice or a tile changes what is in its own place and nothing else: no row, card, panel, pill or the page under it grows, shrinks or moves, by any amount, in any direction. What a press has to say goes into room that is there in every state: the button's own words ("Checking…" on Updates' button), the empty room beside a row's name on the name's own line (`line_noted` in `settings.rs`), a line that is under its row in every state, a mark in the empty space before a switch, a tooltip. Such a note goes after a while, fading where it stands (`passing`): Updates' "Up to date." and its link to the release's notes stand beside the name for six seconds (`NOTE_FOR`), faded in and out over 400 ms, and so do what a shortcut's press says under the hero's field and the mark of a refused Open at login. The fade out runs its whole 400 ms from the frame that starts it: the system wakes a timer up to a tenth of its wait late, to gather wakeups, and a fade timed from the note's first drawing was cut to a frame or two. A note of something still going on, a download's progress, stays while it goes on, and so does one of a state that is still so, a shortcut the system would not hold. A control whose words change with its state is one width in every state and every language (Every language). A line that came under a row after a press, and a pill that took the width of its new words, moved the card and everything under it; at a press that reads as unfinished. Checked by a picture before the press and after it (`docs/probing.md`, A press, checked).
- **No sharp corners.** A rounded box is round at every corner, whatever is drawn in it, in every state and at every scroll. gpui clips a box's content to its rectangle and never to its rounded corners (`ContentMask` is a rectangle), so anything that reaches a corner (a strip along an edge, a lit edge, a row's ground, a fade, a line) is drawn square over the curve, and `overflow_hidden` does not help. Such a box lays `widgets::round_corners` last: a ring in the color seen around the box, opaque (a thinned card ground is composited over the page first, `card_ground_seen`), whose inside edge is the box's rounded edge, and its border drawn again over what reached it. Something inside a rounded box near its corner is rounded at least to the box's radius less its inset, so its corner stays inside the box's curve: the menu's rows (6, inset 6 in 10), the snap areas' plates (4, inset 5 in 8), the hero's plate (5, inset 6 in 10). The hero's screen and each snap area's picture use it, for their menu bar's strip and a lit edge. Looked at enlarged, every corner, both appearances (`docs/probing.md`, A corner, checked).
- **No pause at the end of a motion.** It runs into its place and stops.
- **Words are few.** A row's name says what it is. A line under it only where the name does not say it all ("When a window goes to another display."), and never repeats what the control shows.
- **One way to draw each thing.** A setting is a row on a card; on or off is a switch; a choice among a few is a segmented control; a list of many drops down from a pill as wide as the widest controls; a few of many on or off are ticks; a button is a pill with an icon before its word; a key is a cap; a shortcut is a field of caps.
- **Things line up.** Names start on one line, controls end on another; every field, button and choice in a row is 28 tall.
- **Every language.** A label never depends on English being short. A control whose words change with its state takes the width of its longest words in every language, measured with the text system and fixed (`ACCESS_W`, `UPDATE_W`, `BADGE_W`, `LANG_W` in `settings.rs`): one that grew to its words moved its edge at every press. A line that changes its words holds one line, or the same number in every state. Check a change in French, German and Chinese, and a section in every language on one sheet with `scripts/languages.R` (`docs/probing.md`).
- **Both appearances, every state.** Light and dark are designed together. A change is looked at in both, and in every state it has: allowed and not, asked, recording, refused, at defaults and not, checking, up to date, a check or an install failed, an update waiting, downloading, installing, and each note after it has gone. Each state a press leads to is compared with the state before it, for what it moved.
- **Readable.** Words read on their ground at 4.5 to 1 or better. A key is drawn as a key. Every control is reached by the keyboard.
- **Look before saying it is done** (`docs/probing.md`).

## The palette

The studio's neutrals, in `themes/mado.json`, one config per appearance:

| Role | Light | Dark |
|---|---|---|
| The page | `#FBFBFA` | `#1A1918` |
| Words | `#1F1E1D` | `#F3F1EA` |
| Muted | `#77746B` | `#A09D94` |
| Panel | `#F0EFED` | `#222120` |
| Border | `#DFDFDC` | `#32312E` |

A card is a shade off the page: the muted color at 40% in the light appearance, the sidebar's in the dark. The rail stands on the muted shade at half in the light appearance and the sidebar's in the dark. A color not in the theme file is a mistake.

### The accent

Mado wears **rose** and has no setting for it: a menu bar app with one window wears one (`look::ACCENT`). Rose is the studio's hue at 0 in OKLCH, at the studio's lightness for an accent:

| | Base | Hover | Active |
|---|---|---|---|
| Light | `#9C4A66` | `#954360` | `#893856` |
| Dark | `#DA93A9` | `#E79FB5` | `#CC879C` |

White is drawn on the light shade, the ink on the dark one. A link is the hover shade in the light appearance and the base in the dark. The icon's filled pane is the same hue, clearer (`#f999ba`).

## The type

The chrome is the system's face. The name, on About, is Optima where the system has it, else Belleza (carried, with its license in `assets/fonts/`), the regular drawn twice half a pixel apart for a weight between (`widgets::wordmark`). Its kanji, 窓, stands after it in the system's Mincho at 0.78 of its size, in the accent (`KANJI` in `settings.rs`, `widgets::kanji`); it is on About alone.

Sizes, in points: a section's name 15 semibold; a row's name 13; text in a control 12.5; a group's name 12 semibold in the muted ink; a row's line 11.5 on 15 in the muted ink. Bold is 600.

## Icons in the window

- **The studio's set**, `crates/icons`, the same crate in every product: Kubai's icons, and in its hand the ones it has none of. Mado takes it without what files and folders wear. `assets.rs` asks it before the toolkit, so what the toolkit draws by itself is of the set too, and tests hold every name the code asks for to it. The rail: `settings` for General, `keyboard` for Actions, `info` for About. A language wears its flag, a picture of the set. A button's icon moves once as the pointer comes to it (`widgets::lively`); a row of the rail and of a list stays still. The snap areas' pointer (`mac-pointer`, `mac-pointer-halo`) is Mado's own, the Mac's arrow.
- **Each action has its picture** (`scripts/icons/actions.R` from `actions.tsv`, `assets/icons/actions/`): a small screen 24 by 16, its frame a 1.5 line with the set's corners, and the part the action puts a window in filled to the frame's inside, a hair apart from its neighbors (a tiling fills each window's part, a little further apart, so each reads as one); Larger, Smaller, Restore and the displays draw a sign in the middle instead; Restore's is the set's circular arrow, `rotate`, the one its plate on the hero and Restore Defaults show, so the three read as one. One color, tinted by the window and by the menu. Rectangle's thumbnails are the model: a person who knows them reads these at once. A tile on Shortcuts and a line of the menu show it.
- **A key is drawn on a cap** (`widgets::key_caps` for a shortcut's keys, `key_text` for a line that names keys, `tip` for a hover's label): plates of one height, a sign (⌘ ⌥ ⇧ ⌃ ↩ ⇥ ← → ↑ ↓ ⌫) as an icon and a letter as a letter. A string with a sign in it is never handed to the window as it is: a row's line that names keys draws them on caps (`line` in `settings.rs`).

## The app icon

The studio's manner (the cream ground with a clear pink in it, `#f9c6d3` to `#f1a8b8`, navy lines, one amber stroke), drawn in `scripts/icon/icon.html` and rendered by `scripts/make-icon.sh --menubar`. No violet spark: the spark is the mark of a model at work, and Mado has none.

- **The subject is a window shrunk to its left half**: a white sheet in a navy frame, its title bar with three navy dots, the pink under the title bar to the frame, standing on the left half of where it was. The whole window it was stays as a faint navy outline (28%), and one amber arrow points back from there to the half: a window Mado placed, and the size it changed. The frame and the arrow have the weights of the icon before it (2.8 and 4.2 in the 100-unit box). Below 32 pixels the dots go, the arrow is navy, and the frame thickens.
- **The menu bar's image is the same drawing in one color**: the half solid, the outline of where it was at 40% (a template image keeps its alpha, and the system tints it), and the arrow. The candidate draws it whole (`template`), where the earlier ones were a silhouette with one feature cut out.
- **Tried and dropped**: the window with its left pane in orchid and the spark in its title bar, the icon before this one (the spark says a model is at work, and a filled pane says less of a window that changed its size); the window in thirds (at 32 pixels the three panes read as a table); and, without the spark, a window in quarters with an arrow into the top left, a double arrow for resizing, a hooked arrow for Restore, a round window (丸窓) and two panes sliding over each other. The candidates before this one are in the page's `CANDIDATES`.

## The README's picture

The GIF at the head of the README (`.github/readme.gif`) is drawn in emaki.lol's hand, so the studio's pages read as one: hairlines on warm paper (`#F3F1EA`), each window a pale wash of its color with an edge of it (the browser slate, the notes sage), Source Serif 4 for the name and the title, its italic beside JetBrains Mono for the list of moves. A screen with its menu bar and Mado's image in it stands at the left; at the right, the moves, each lit in orchid while it plays: ⌃⌥← and ⌃⌥→ on caps, then a drag away (its own size back), a drag to a corner and a drag to the top, each with the footprint before it is let go. The windows move on Mado's own curves (350 ms, cubic-bezier 0.3, 1, 0.3, 1; the footprint's 280 ms grow), and for the loop they dip out where they ended and come back where they began, so neither crosses the other.

`scripts/readme/readme.html` is the drawing, a canvas that plays in a browser and draws any frame on its own (`frame(i)`; nothing else in the page is named `frame`, or the two call each other); `scripts/make-readme-gif.sh` renders the twelve seconds at 30 frames a second through WebKit (`scripts/readme/render.swift`, which hands the icon in as data, `README_ICON`: drawn from a file it taints the canvas) and makes the GIF with one palette for the loop. `scripts/make-readme-gif.sh <dir> <first> <last>` writes frames as PNGs to look at first: a sheet of every 45th frame, each move's middle, and the loop's last and first frames side by side. A release that changes what the picture shows (a move, its keys, where a window goes) changes the drawing in the same pass, and the GIF is rendered again and committed with it.

## The window

The settings are Mado's one window, laid out as the studio's settings are: 860 by 600 as it opens, the studio's size, never narrower, down to 460 tall where the page scrolls. The rail of sections at the left under the traffic lights, 190 wide, a row a section 30 tall with an icon and a name, the chosen one on a plate; the section's name 15 semibold in the top band, level with the traffic lights. Opened by the menu bar item, ⌘, and opening Mado again; opened again, it comes forward on the section asked for.

| Section | What it holds |
|---|---|
| General | Accessibility; Mado (Open at login, Show in menu bar, Swap clicks, Appearance); Apps (Ignore). The language's list at the right of its name. |
| Actions | the two ways Mado moves a window, on one page that fits 860 by 600 whole in every language. Shortcuts: Clear All and Restore Defaults at the right of its name, then the hero (the chosen action on a small screen, its name and its shortcut) over the palette (a row a group of actions, a tile an action). Snap Areas under it: its switch at the right of its name, and one card. Second in the rail, next to General: it is what Mado is used by. A section of its own for Snap Areas was tried, and split what reads as one. |
| Snap Areas (on Actions) | the one switch at the right of its name, whether a drag snaps; one card, the areas and macOS tiling: macOS's own tiling of a window dragged to an edge. Its state is a badge at the row's right, before Open System Settings (it opens Desktop & Dock), both 24 tall: Off, as Mado asks, in the success color with a tick, the pill quiet; still on while Mado snaps, "Still on" in the warning color with `triangle-alert`, and the pill primary; on with snapping off, a plain "On". The badge is 128 wide in every state and language, its words in its middle: the Snap Areas switch turns "Still on" into "On", and a badge as wide as its words moved its edge at that press. Under the name, in every state, a line says to turn it off to avoid conflicts: off, it says why it should stay off. The warning is amber, not red: Mado still works, a drag is only handled twice. It says "Still on", not "On", since "On" reads as a state that is well. Read again each time the window comes in front; no row before macOS 15. The areas stand side by side, each its picture over its name and what it does (the top edge, the sides, the corners): a small screen, 68 by 42, with its menu bar, the edge or the corner lit in the accent, the Mac's pointer just inside it (black on a white halo in both appearances), and where the window goes as the footprint shows it, a pale plate of the accent inset 4 from the screen's edges. A legend with the area drawn as a bar of the accent over a filled plate was tried, and the sides' and corners' read as a grid. Off, the areas fade to 40% over 200 ms |
| About | the title card (its icon and name open the source, as GitHub does), GitHub, Release Notes and Licenses (`licenses.rs`), Updates and Check automatically |

- **A dot in the accent** on a rail row says something waits there: General while Accessibility is not given, About while a newer version waits. It comes and goes in motion (`Motion::amount`).
- **Accessibility** (Device Control and Data Access from macOS 27, the name the system's settings give the list): given, a quiet "Allowed" with a tick in the success color; not given, Allow, primary; after one press, Open System Settings in its place. The three are one width, 216, and the line "Lets Mado move and size other apps' windows." is under the name in every state, so neither the press nor the grant moves the row.
- **Ignore** names the apps Mado leaves alone, or None, in a field 336 wide that drops a list of the apps running and those ignored already, each on or off at a press, the list staying open. It is the whole of what the menu's Ignore says of the app in front.
- **What went wrong** (the settings could not be written, nothing opens a link) is said in the top band between the section's name and the window's right, in room that is there in every state, for eight seconds, two lines at most and the whole of it in its label (`Mado::say`).
- **A list** (`menu.rs`) hangs off its field's right edge, or goes up where there is more room, at least 160 wide; nine rows at most, then it scrolls, with a fade at the end there is more past. It has the keyboard while it is open: the arrows, a letter for the next row that begins with it, Return or Space for the one lit, Escape to put it away. A second press on the field closes it.
- **Escape** puts away a list that is open, and with none open closes the window, as ⌘W does.
- **Open at login** refused by the system shows a mark, `triangle-alert` in the warning color, in the empty room before the switch, with the system's words in its tooltip. It stands six seconds and fades, as a note does. **Show in menu bar** has one line in both states, "When hidden, open Mado again to see the settings.": a line shown only once hidden grew the row at the switch's press.
- **A shortcut's field** shows its keys on caps at its left and a small × at its right that leaves the action with none, with "Clear" as its hover label. Pressed, its edge takes the accent over a wash of it and it says "Press keys…". What a press says (why it cannot be a shortcut, which action it was taken from, that the system would not hold it) is the line under it: one line, 15 tall in every state, cut with an ellipsis rather than wrapped, so a press never grows the hero. It stands six seconds and fades, as a note does; "The system did not take this shortcut." stays while it is so.
- **Shortcuts** is every action on one page, so the person sees them together, as the screen positions they are. At the top, the hero: a small screen with its menu bar's strip, and on it a plate in the accent (a wash of it with an edge of it) where the chosen action puts a window, sliding there from the last choice's place over 220 ms; beside it, its name at 15 semibold (it changes where it stands, and the plate's slide is the change's motion: a name faded in from nothing blinked at every choice, and one eased in from below moved the palette under the hero), and its shortcut's field, 220 wide, with what a press says under it. Larger, Smaller, Restore and the displays draw their sign on the plate, and a tiling draws its windows' seams across it in the accent, placed in fractions so they scale as it slides. Under it, the palette, on one card: four rows (Edges, Corners, Size, Displays), each its name at the left, and a tile an action, 50 by 34, with the action's picture. A tile with no shortcut is drawn faint, so what is set reads at a glance; the chosen tile stands on a wash of the accent that comes and goes over 200 ms; a hover names the action with its keys on caps. A press on a tile chooses it, a press on the chosen one records; the arrows move from tile to tile (left and right along the actions, up and down between rows at the same place), and Return records. The hero's screen is 120 by 75; the action's group over its name was dropped, since the palette's row says it. Tried and dropped: a 46-point row an action, which took three pages and a switch to show what one page shows whole; and eight rows with the thirds, fourths, sixths and moves to an edge.
- **Clear All and Restore Defaults** stand at the right of the Shortcuts group's name in that order, small quiet pills: Clear All (`eraser`) leaves every action with no shortcut and is pale with no press while none has one; Restore Defaults (`rotate`) is pale with no press while every shortcut is its default.
- **About** is the studio's: "Alkaline Software presents" at 14, the icon at 88, "Mado 窓" at 42 in the name's face and the accent, the version at 12.5 in the muted ink; under the card the pills, then the updates' card.
- **Updates** is one button, 224 wide, and a note beside the row's name (`line_noted`). The button says "Check for updates" (`refresh`); "Checking…", pale and with no press, while it runs; "Update to x" (`download`, primary) once a newer version waits; and "Updating…" (`download`), pale and with no press, while it downloads and installs. After a check it says "Check for updates" again. The note says "Up to date." after a check the person asked for, "Could not reach GitHub." when one failed (the reason in its tooltip), "The update did not go through: …" when an install failed, and "Release notes", a link to the new release's page in the muted ink, underlined, the accent under the pointer, when a version waits and nothing else is said. Each stands six seconds from when it is first drawn and fades. "Downloading… n%" and then "Installing… Mado restarts by itself." stay while the update runs. A note cut to the room there is has its whole words in its tooltip. The daily check says only that GitHub could not be reached, so a failure is known without a press; a version it finds is on the button and About's dot. A line under the name grew the card at every press, and a result left on the button stayed until the next.
- **The language** is chosen from a list at the right of General's name: System first, then each by its flag and letters. The pill is 128 wide whatever it names, so a choice changes its words and none of its edges. A choice takes at once: the menus and the menu bar item's lines are named again, and the window fades into the new language.

## The menu bar

- **The item** is at the menu bar's right: the icon's window as a template image, 18 points at 1x and 2x, which the system tints.
- **A click opens the settings** where they were left; a right click, or Control and a click, shows the menu. Swap clicks turns the two around, for a person used to Rectangle, whose click shows the menu; Show in menu bar hides the item. With the item hidden, opening Mado again shows the settings.
- **The menu is Rectangle's, in the system's own menu**: every action with its picture and its shortcut, in the palette's four groups with a line between them; then Ignore and the app in front's name, with a tick while it is ignored; then Settings…, About Mado, the updates and Quit Mado. The updates' line says Check for Updates…, and while a newer version waits, Update to it: either opens About, where the button is. The studio's standard menu (the settings' sections) gives way here: a window manager's menu is where a window is moved by the pointer, and its people know Rectangle's.
- **The menus at the screen's top**, there while the settings are open, are the Mac's own: Mado (About, Check for Updates…, Settings…, the hiding, Quit), File, Edit, Window and Help (`app_menus`).

## The footprint

Dragged over a snap area, a window's footprint shows where it will go: a veil over every app, nearly clear. The system's blur of what is behind it at part strength (FullScreenUI at 50% in the light appearance, HUDWindow at 35% in the dark, the panel drawn in the system's), a breath of the accent's pale lilac (8% light, 6% dark) and a hairline of the lilac at 1 point (75% light, 45% dark), rounded 12 as a card is. A plate of the accent and then a full frosted glass with a wash of the accent at 14% and an edge in the deep accent were tried, and read heavy and too purple over other apps. First shown it grows from the dragged window's frame to the area's as it fades in, as macOS's own tiling shows where a window will go; it slides to the next area, and fades out when the window is let go or leaves the areas (Motion). It ignores the pointer, so the drag goes on under it.

**A window that cannot be moved** says so with the same footprint: laid over the window where it stands, it shakes from side to side and fades, as a wrong password's field does. It shows for a window its app holds to its size, one in full screen, and an action with nothing to do (Next Display with one display, Restore with nothing to go back to). With Reduce motion on it fades in and out where it is. With no window in front there is nothing to show it on, and nothing is shown.

## Motion

Every motion in the window is drawn off a clock of its own in `widgets.rs`, the studio's (`Glide`, `run`, `Motion::amount`), where it stands now, with a frame asked for while it moves. A `Glide` turned round part way sets off from where it is seen: the hero's plate, sent on before it has arrived, goes from there. gpui's `with_animation` is kept for a page coming in and a note, which have no way back; its `hover` style is not used, since it is there or not from one frame to the next (`nothing_blinks_by_the_way_it_is_written` in `widgets.rs` reads the sources for it). Everything eases with `ease_out_quint` but a color and a plate's slide, which take a cubic.

| What | ms |
|---|---|
| The language's list and every list coming in, going out | 140, 110 |
| The footprint growing from the window and fading in, fading out | 280, 160 |
| The footprint sliding to the next area | 220 |
| Mado's own window carried to its place, on macOS tiling's curve (cubic-bezier 0.3, 1, 0.3, 1) | 350 |
| A switch, a dot that comes or goes | 200 |
| A hover's ground, what a press lights | 180 |
| The sign that a window was not moved | 275 |
| A note a press left coming, and going after six seconds (`passing`) | 400, 400 |
| A segmented control's plate | 220 |
| A page's content and the section's name fading and rising in | 240 |
| The window fading into a new language | 240 |

- **The first sight plays nothing.** A change is played once, keyed on what changed.
- **Going is drawn from what it last showed.** The list is drawn a moment more as it fades.
- **Left as they are, on purpose**: the hero's name changing with the choice (the plate's slide is the motion), a shortcut's field changing to "Press keys…" and back (the field is the thing being typed into, and a fade would hide the first keys).

## Languages

The window speaks English, Chinese (Simplified and Traditional), Japanese, Korean, French, German and Spanish, and follows the system by default. Only the window's own words change; Mado's name, the keys and what the system says stay as they are. Each action's name and each refusal comes from the core in English and is drawn through `t`; the test reads both lists. The action names follow the Mac's own words for its window tiling where it has them (Fill, Center).

## Checking

Shoot every state a change touches, in both appearances and in French or German, and look at it whole and close up (`docs/probing.md`). Then go round again until nothing is left to change.
