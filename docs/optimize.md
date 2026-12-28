# Optimization

About keeping Mado fast and light: the three aims of a pass, how one is done, and the log that makes each pass start where the last one stopped.

## Rules

- **A pass has three aims:** the best speed; the least use of the computer (CPU, memory, power, wakeups, disk, network, processes); and nothing the app does lost. The third is never traded for the other two.
- **Measured before and after,** with a stopwatch in a copy or a throwaway test, taken out when done (`docs/probing.md`, Measuring). The numbers go in the log.
- **Incremental.** A pass reads the log's last entry and looks only at what changed since the commit it names, plus anything it left for later. With no entry, the pass covers everything.
- **A row's call runs once a row a frame,** and a lookup made at every frame is answered from memory: the app's own writes go into the memory as they go to the disk, and the disk is looked at no more than every half second for another process's write.
- **A question to the system is timed as it is met,** once in a turn of the run loop. Asked again at once, AppKit answers from what it keeps for the turn: the running apps read 0.15 ms that way and cost 8 ms at each press.
- **What the person's finger waits for runs at the person's priority.** A thread of one's own starts at the default one, behind every build on the Mac.
- **A path is a name, not a look at the disk.** Whatever the path's root once did to the disk is done once a run.

## A pass

1. Read the log's last entry, or with none, take everything.
2. List what is new since its commit.
3. Find the hot paths: what `render` and each row call, clocks that wake with nothing to move, waits on the main thread, loops and what each turn costs, what grows with use.
4. Time each suspect.
5. Fix the cause where every caller goes through.
6. Time it again.
7. Check nothing is lost: `cargo test -p mado-core -p mado-app`, and a probe copy of each part changed.
8. Write the log entry: version and date, the commits covered, what was looked at, what was found with numbers before and after, what was left as it is and why, what was left for later.

## Log

Newest first.

### v0.1.6, 2026-12-29: one highlight at a time

From the entry below to the commit that adds this one: one highlight at a time and the engine. With the settings open and untouched: 0.01 s of the processor in ten seconds, 91 MB in a bare dev build, as at the entry below.

The engine: words cut short are looked at once more as they are shaped. Timed for every app at once with the Mac's own fonts and no window (forty names a page, Chinese, Latin and mixed, on one line and on two), a page of new ones, a roll and a width pulled are what they were, but for Chinese on two lines in a face of its own, 0.61 to 0.82 ms a page of twenty; two thirds of those are looked at again as they first come, and a fifth or fewer of the rest. The check for lit plates is a debug build's alone. A large SVG is drawn in pages that go back to the system, and a picture drawn larger than it is has its own color to its edge (`vendor/gpui/UPSTREAM.md`, 35 to 38).

Left for later: nothing.

### v0.1.6, 2026-12-28: round clips and the settings

From the entry below to the commit that adds this one. With the settings open and untouched: 0.01 s of the processor in ten seconds, 91 MB in a bare dev build, 32 of them the Dock picture a bundle never makes. A box cuts what it holds to its curves in the engine now (`vendor/gpui`, `scene_mask.rs`), which asks of everything drawn whether it reaches a round corner. Timed in Sekai, three builds turn about (`sekai/docs/optimize.md`): no frame is longer for it.

Left for later: nothing.

### v0.1.6, 2026-12-28: what fades stays

From the entry below to the commit that adds this one: menus, sheets and pages that fade where they stand, a box's edge drawn once, and the shared engine and toolkit. Nothing was found to make faster: each change takes something away from a frame (an offset, a second edge) and adds no call to one.

The engine's part of it (a box's round corners told to what is laid in it, a scroll bar that asks for them, a frame owed when no drawable was had) was timed in Sekai, the build before this work beside this one, turn about: a frame of six kinds of file within 0.03 ms of what it was, the launch the same, nothing taken at rest (`sekai/docs/optimize.md`). The look for what clashes is a debug build's alone.

Left for later: nothing.

### v0.1.6, 2026-12-27: the fourth pass

Covered `bec7966..592ae67` and the commit that adds this entry: gpui 0.3.0 and the toolkit 1.1.0, the sign that a window was not moved, the apps to ignore in the settings, what is put back after a crash, the menus, the studio's icons and motion. And what the first pass left, which a probe can try now that it moves the windows of an app made for it (`MADO_ONLY`).

Looked at: a shortcut from its press to the window's motion, part by part, on an app with macOS's Move & Resize and one without, behind the others and in front; a drag that moves its window and one that does not; the walk of every running app's menus; the picker of apps and what the settings ask at a frame; memory over 90 openings of the settings and at rest; the binary. Measured in dev builds with a stopwatch, old and new turn about, on a Mac busy with other builds (load 80 to 156): each figure is a median, with the 10th and 90th percentile.

| What | Before | After |
|---|---|---|
| A shortcut whose command the app has off (Restore; an app not in front), press to placed (20) | 216 ms (208 to 223) | 3 to 6 ms (1.8 to 7.8) |
| A shortcut in an app with no Move & Resize: the walk of its menus, at every press | 16 to 26 ms (Emaki, Spark, Onyx, Toki; one reading each) | once |
| A shortcut in an app with no menus at all, press to placed (42) | 4.7 ms (2.4 to 11.3) | 3.1 ms (1.7 to 8.0) |
| The first use of each of the seven commands in an app | a walk each, 11 to 32 ms | one walk for all, 12 to 24 ms |
| What a drag of words asks their app in 2.4 s (120 moves) | 120 questions of two trips | 42 of one |
| The main thread held as the picker of apps opens | 26 to 30 ms | none |
| The release's binary | 25.5 MB | 18.4 MB |

- **A command that is off takes the press and does nothing.** Mado waited 200 ms for a window that would not move, then put it itself. Restore was so every time the system had no size of its own to go back to. The item is asked first whether it is on, 0.1 ms. In front, the same 16 moves of 20 glide as before, setting off about 26 to 55 ms after the press.
- **One walk of an app's menus finds all seven commands**, an item a question where it was four, and that an app has none is kept for a minute or until it next comes to the front. A walk that a busy app left unanswered is never kept as that.
- **A drag that moves no window** asks ten times a second once it is clear that it does not. A window that sets off late is still seen and snapped, tried by a script.
- **The names of the ignored apps were asked of the system at every frame** of the settings, 0.1 ms an app and 39 ms the first time. They are kept while the settings are open.
- **Two SVG engines were linked in**, ours for the menu's pictures beside the one gpui has; and the program is linked as one (`lto = "fat"`, one codegen unit), with 4.4 GB of memory at the most.

Left as it is:

- From the press to the window known and its frame read: 0.75 ms (0.70 to 0.81), and 0.70 ms now. From there to a glide's first step is the app's own drawing.
- A shortcut pressed again on a window already in its place waits the same 200 ms, unseen; the next press waits for it.
- Memory, the release's build in a bundle: 12 MB at rest with the settings never opened, no idle wakeups, 0.0%. After 5, 30 and 90 openings of the settings, 66 MB in a bare dev build, 32 of them the Dock's icon, which a bundle does not decode.

Left for later:

- v0.1.5's binary was 16.9 MB. What has come since is the new toolkit's for the most part: gpui's image decoders and the toolkit's editor among it, used or not. It is upstream's.
- A shortcut and a drag as the system tells of them were not timed: a probe copy has neither. From the hot key to `Mado::run` is one message to the main thread.

### v0.1.5, 2026-12-09: the third pass

Covered `d3060cc` to `fb411e7`: v0.1.4, the data folder in `~/.alkaline/mado` (`paths::root`, `settle` and the other copy's `pgrep`), the notes a press leaves that pass after six seconds (`settings::passing`, `line_noted`) and the footprint ordered out once it fades (`sys/footprint.rs`).

Looked at: what `paths::root` costs at the first call and after; whether the notes' timers wake the app with nothing shown or the window closed; whether the footprint does more during a drag; whether the main thread waits. Measured in dev builds and probe copies while other builds kept the machine busy (load average 16 to 99): each figure is the median of five runs, or of the eleven calls after the first in one.

Found and fixed:

- **A note's fade out was cut to a frame or two.** The system wakes a timer of six seconds late, to gather wakeups (dispatch's leeway, up to a tenth of the wait): measured, 6 s came at 6.35 to 6.38 s and 6.4 s at 6.77 to 6.80 s. The fade out was timed from the note's first drawing, so the frame at 6.37 s began it and the note was dropped at 6.40 s. `passing` now times the fade from the frame that starts it (`Said`): 3 or 4 frames over 33 to 50 ms before, 25 frames over 400 ms after, the note gone at 6.80 s. Still two wakeups a note, and none once it has gone.
- **The other copy was looked for whenever `~/.alkaline/mado` was missing,** with nothing to move: a fresh install's first launch ran `pgrep` on the main thread. It is now asked only when `~/.mado` is there. The first call of `root` with neither folder: 42.2 ms before, 33 µs after. With `~/.mado` there and another Mado running, 41.3 ms, as before, which the move needs. `pgrep` now starts through `process::command`.

Left as it is:

- `paths::root` after the first call: 60 to 130 ns, a read of `MADO_HOME` and a copy of the path; the first call with the folder there, 22 µs. It is called at a load or a save, never at a frame.
- The footprint is shown or put away only when the area under the cursor changes, never at each drag event, on the drags' thread and in the app's own drag. Shown again from ordered out: 529 µs, against 472 µs for the v0.1.4 code, which left it ordered in at no opacity (the 60 µs is `orderFrontRegardless`, once an area); a slide 155 µs and 142 µs; put away 82 µs and 80 µs; the first show of a run 6 ms in both, the panel being made. Once it has faded, the probe has one window on the screen, not two. At rest after it, 0.3% CPU and no idle wakeups with the settings open, the same for both.
- A note at rest between its fades asks for no frame. At rest with the settings closed: 0.0% CPU and no idle wakeups; open on About, 0.2 to 0.3% (1% now and then for a second) and none, with a note shown or without.
- The main thread waits only on that one `pgrep`, once a run, at the launch that moves the folder.

Left for later: what the first pass left, unchanged. Each needs the dev bundle with Accessibility given and a person's hands, since a probe copy moves no other app's window. The window server's share of the footprint ordered in or out was not compared: the machine was too busy to see a change that small.

### v0.1.3, 2026-11-24: the second pass

Covered `16ad847` to `4420fb0`: the settings at 860 wide, every press kept in its own control (the Updates button's states, fixed widths, the mark at Open at login) and the corner masks on Actions.

Looked at: what the changes add to a frame and to the window at rest. Nothing new runs on a timer, reads the disk, waits on the main thread or grows with use; the widths are numbers, not measured at a frame. Measured in dev builds, a frame from the top of `render` to a `canvas` painted last over 300 frames, and at rest with `top`, beside the v0.1.3 code built the same way.

Found: nothing to fix.

- A frame, median and 90th percentile: General 1.15 and 1.86 ms; Actions 1.72 and 2.82 ms with the corner masks, 1.66 and 2.69 ms without; About 0.71 and 1.38 ms with its mask, 0.94 and 1.46 ms without. The masks are within the noise between two runs.
- At rest with the settings open: 0.2 to 0.4% CPU and 0 to 1 idle wakeups a second on every section, the same for the v0.1.3 code. The first pass's 0.1 to 0.3% and none were read another way (a bundle, not a probe copy); measured side by side, nothing changed.

Left for later: what the first pass left, unchanged.

### v0.1.2, 2026-11-24: the first pass

Covered everything, up to `16ad847`.

Looked at: Mado at rest, the settings closed and open; a frame of each section; a press and each event of a drag on the drags' thread; the app in front changing; a shortcut's search of the app's menus for macOS's Move & Resize; the lookups a frame makes; launch, step by step; memory over 90 openings and closings of the settings. Measured in dev builds, a bundle's figures in a copy of the dev bundle.

Found and fixed:

- **A closed window kept its view, its Metal layer and an IOSurface the window's size.** In zed before `0eda7703`, a window's state held AccessKit's adapter, the adapter held the window's content view, and the content view held gpui's view, which held the state: no closed window was freed. Physical footprint after 90 openings and closings of the settings: 2,077 MB before, 58 MB after. A bare gpui window opened and closed five times left five `GPUIView`s and 40 MB of IOSurface before, none after. Fixed upstream in `0eda7703` ("Release the accessibility adapter when a window is dropped"); the pin moved there, the nearest revision with the fix, and gpui-component's inspector was brought to its API (`vendor/gpui-component/UPSTREAM.md`, 64). With the settings open, 49 to 58 MB; 186 MB once before, the old pin's.
- **A bundle decoded the Dock icon at every launch**, though it carries it as its `.icns`: 62 ms of launch, and 32 MB held for the app's life. Physical footprint at rest, the settings never opened: 50 MB before, 11 MB after.
- **Launch listed every installed font family** to learn whether Optima and a Mincho are there: 120 ms for 296 families. Asked for by name (`sys::has_font_family`), 0.8 ms; the same faces are found.
- Launch, from `main` to About's first frame in a bundle: 337 ms before, 166 ms after. The shortcuts are held about 180 ms sooner.

Left as it is:

- At rest: 0.0% CPU and no wakeups with the settings closed, 0.1 to 0.3% and no idle wakeups with them open.
- A frame: 0.4 to 0.9 ms on General and About, 1.0 to 1.9 ms on Actions. Mado's own part is microseconds (the window's language 3.7 µs, read from the system's cache of the defaults; the shortcuts' state 3.6 µs; the screens 16 µs); the rest is gpui's layout and paint.
- The app in front changing builds the menu's lines in 6 µs.
- A press anywhere costs the drags' thread 0.6 ms (the window server's topmost window, 0.2 to 0.3 ms, then its app's windows and its frame), and each drag event 0.04 ms (the window's frame). The window server gives a window's frame without asking its app, and its frames matched Accessibility's on every window shown, but it takes 0.1 ms.

Left for later:

- A shortcut in an app without macOS's Move & Resize searches all its menus again at every press: 4 ms each, 17 ms the first time (Spark Desktop). A miss could be kept until the app next comes to the front.
- Each command's item is searched for on its first use in each app: 2 to 24 ms, and 1 to 68 ms for an app's first, while it builds its menus for Accessibility. One walk could keep all seven.
- During a drag that does not move its window (a text selection), the window's frame is still read at every event, until the button goes up.
- Resident memory rises about 9 MB over the first 15 openings of the settings and about 30 KB an opening after, in malloc; no window is kept.
