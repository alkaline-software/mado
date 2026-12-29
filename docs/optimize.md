# Optimization

About keeping Mado fast and light: the three aims of a pass, how one is done, and the record that makes each pass start where the last one stopped: `records/optimize.csv`, read and written with `scripts/records.R` (the standards' `docs/optimize.md`, The record). What the engine, the toolkit and the shared crates cost is in the standards' own record.

## Rules

- **A pass has three aims:** the best speed; the least use of the computer (CPU, memory, power, wakeups, disk, network, processes); and nothing the app does lost. The third is never traded for the other two.
- **Measured before and after,** with a stopwatch in a copy or a throwaway test, taken out when done (`docs/probing.md`, Measuring). The numbers go in the record.
- **Incremental.** A pass asks the record for the last one and looks only at what changed since its commit, plus what is `left`. With no row, the pass covers everything.
- **A row's call runs once a row a frame,** and a lookup made at every frame is answered from memory: the app's own writes go into the memory as they go to the disk, and the disk is looked at no more than every half second for another process's write.
- **A question to the system is timed as it is met,** once in a turn of the run loop. Asked again at once, AppKit answers from what it keeps for the turn: the running apps read 0.15 ms that way and cost 8 ms at each press.
- **What the person's finger waits for runs at the person's priority.** A thread of one's own starts at the default one, behind every build on the Mac.
- **A path is a name, not a look at the disk.** Whatever the path's root once did to the disk is done once a run.
- **A question to another app is a trip to it,** answered when that app is free. What a shortcut or a drag asks is asked in one question where it was four, an app's menus are walked once and what they hold is kept (`docs/platform.md`, Snap areas), and a drag that moves no window asks ten times a second.
- **Several apps are asked at once,** each on a thread of its own at the person's priority (`place::each_at_once`), and an app's own windows one after another. One app after another, a tiling took the sum of what every app needs to draw; at once, it takes the slowest one's.
- **What goes on while a key is held waits with its app.** A question that times out is answered later all the same, so steps sent on to an app that hangs are all taken as it wakes. The next step is told only once the app answers, and the time it did not is not counted (`place::go_on`).

## A pass

1. `Rscript scripts/records.R optimize`: the last pass's commit and what is left. With none, take everything.
2. List what is new since its commit.
3. Find the hot paths: what `render` and each row call, clocks that wake with nothing to move, waits on the main thread, loops and what each turn costs, what grows with use.
4. Time each suspect.
5. Fix the cause where every caller goes through.
6. Time it again.
7. Check nothing is lost: `cargo test -p mado-core -p mado-app`, and a probe copy of each part changed.
8. Write the rows (`Rscript scripts/records.R optimize --add …`), and what was learned as a rule above.
