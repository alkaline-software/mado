//! Moving the window in front: the screens read from AppKit on the main
//! thread, and the window found, read and set through Accessibility off
//! it. The core decides where it goes (`layout::Memory::plan`); this
//! carries it out and says what the window took.

use std::sync::Mutex;
use std::time::Duration;

use mado_core::action::Action;
use mado_core::layout::{self, Memory, Plan, Rect, Screen};
use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;

use super::ax::{Element, API_DISABLED};
use super::{apps, Refused};

/// How many moves are being carried out now, in any thread.
static MOVING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Move;

impl Move {
    fn begin() -> Move {
        MOVING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Move
    }
}

impl Drop for Move {
    fn drop(&mut self) {
        MOVING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Waits for the moves under way, a second and a half at most: at quit, on
/// the main thread. A position and a size are two calls, and an app ended
/// between them left the window at its new place in its old size, or the
/// rest of a tiling where it was.
pub fn finish() {
    let until = std::time::Instant::now() + Duration::from_millis(1500);
    while MOVING.load(std::sync::atomic::Ordering::SeqCst) > 0 && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// An app out of its enhanced mode while its windows move (`apply`), and
/// back in it when this is let go of, by a panic too. An assistive tool put
/// it there and its person needs it, so the app is written down for as long
/// as it is out: a Mado ended meanwhile puts it back at its next launch
/// (`enhanced_given_back`).
struct Plain(Element, apps::Named);

impl Plain {
    fn hold(app: &Element) -> Option<Plain> {
        if app.bool("AXEnhancedUserInterface") != Some(true) {
            return None;
        }
        let who = apps::named(app.pid()?)?;
        apps::note_enhanced(|all| all.push(who.clone()));
        app.set_bool("AXEnhancedUserInterface", false);
        Some(Plain(app.clone(), who))
    }
}

impl Drop for Plain {
    fn drop(&mut self) {
        // One that does not answer stays written down.
        if self.0.set_bool("AXEnhancedUserInterface", true) {
            apps::note_enhanced(|all| {
                if let Some(at) = all.iter().position(|a| *a == self.1) {
                    all.remove(at);
                }
            });
        }
    }
}

/// The apps a Mado that ended in the middle of a move left out of their
/// enhanced mode, put back in it. Once, at launch, off the main thread.
pub fn enhanced_given_back() {
    // Nothing can be given back without it, and the note waits.
    if !super::ax::trusted() {
        return;
    }
    for who in apps::enhanced_noted() {
        if apps::named(who.pid).as_ref() == Some(&who) {
            if let Some(app) = Element::app(who.pid) {
                app.set_bool("AXEnhancedUserInterface", true);
                super::log(format_args!("enhanced mode given back to {}", who.id));
            }
        }
    }
    apps::note_enhanced(|all| all.clear());
}

/// Every screen, its frame and the part a window may use, in the
/// Accessibility API's points: from the main screen's top left, y going
/// down, where AppKit's go up from its bottom left. On the main thread
/// alone, where AppKit keeps its screens; it is a read of what AppKit
/// holds, and asks no other app.
pub fn screens() -> Vec<Screen> {
    let Some(mtm) = MainThreadMarker::new() else { return Vec::new() };
    let all = NSScreen::screens(mtm);
    let Some(main) = all.firstObject() else { return Vec::new() };
    let top = main.frame().size.height;
    let flip = |r: objc2_foundation::NSRect| Rect::new(r.origin.x, top - r.origin.y - r.size.height, r.size.width, r.size.height);
    all.iter().map(|s| Screen { frame: flip(s.frame()), area: flip(s.visibleFrame()) }).collect()
}

/// Where the pointer is, in the Accessibility API's points. On the main
/// thread, as `screens`.
pub fn pointer() -> (f64, f64) {
    let Some(mtm) = MainThreadMarker::new() else { return (0., 0.) };
    let p = objc2_app_kit::NSEvent::mouseLocation();
    let top = NSScreen::screens(mtm).firstObject().map_or(0., |s| s.frame().size.height);
    (p.x, top - p.y)
}

fn frame_of(window: &Element) -> Option<Rect> {
    window.frame()
}

/// A window put at `r` by its two calls, in the order that keeps covered
/// what it covers before and after (`layout::first`), so what is behind
/// it does not show between them; then again where the app held a part
/// back at a screen's edge.
fn set_frame(window: &Element, r: &Rect, screens: &[Screen]) {
    let from = frame_of(window);
    let on = from.and_then(|f| layout::screen_of(&f, screens)).or_else(|| layout::screen_of(r, screens)).and_then(|i| screens.get(i));
    let order = match (from, on) {
        (Some(f), Some(on)) => layout::first(&f, r, on),
        _ => layout::First::Size,
    };
    match order {
        layout::First::Position => {
            window.set_position(r.x, r.y);
            window.set_size(r.w, r.h);
            // A move to another screen held back at its edge, or a size
            // that moved the window: both again.
            if !frame_of(window).is_some_and(|f| f.near(r)) {
                window.set_position(r.x, r.y);
                window.set_size(r.w, r.h);
            }
        }
        layout::First::Size => {
            window.set_size(r.w, r.h);
            window.set_position(r.x, r.y);
            window.set_size(r.w, r.h);
        }
    }
}

/// macOS's own Move & Resize command for an action, in an app's Window
/// menu (macOS 15 and later): named by its key equivalent, fn ⌃ with an
/// arrow or a letter, the same in every language. Chosen there, the app
/// moves its own window over a moment, drawing every step, which no
/// window moved from outside does (`docs/platform.md`).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Command {
    Arrow(u16),
    Letter(&'static str),
}

/// A key equivalent's modifiers as Accessibility gives them: fn and ⌃,
/// no ⌘.
const FN_CONTROL: f64 = 28.;

fn command(action: Action) -> Option<Command> {
    use Action::*;
    Some(match action {
        LeftHalf => Command::Arrow(123),
        RightHalf => Command::Arrow(124),
        BottomHalf => Command::Arrow(125),
        TopHalf => Command::Arrow(126),
        Maximize => Command::Letter("F"),
        Center => Command::Letter("C"),
        Restore => Command::Letter("R"),
        _ => return None,
    })
}

/// Every command there is.
const COMMANDS: [Command; 7] = [Command::Arrow(123), Command::Arrow(124), Command::Arrow(125), Command::Arrow(126), Command::Letter("F"), Command::Letter("C"), Command::Letter("R")];

/// The menu items found for each app's commands, kept: a search walks the app's menus, a question an item. One walk finds them all, and an app whose menus have none is kept as that for a minute, or until it next comes to the front (`came_forward`): it was walked again at every press.
static ITEMS: std::sync::OnceLock<Mutex<std::collections::HashMap<i32, Found>>> = std::sync::OnceLock::new();

struct Found {
    items: Vec<(Command, Element)>,
    at: std::time::Instant,
}

impl Found {
    /// The app has none, and was asked lately: one still starting makes its menus in a moment.
    fn none(&self) -> bool {
        self.items.is_empty() && self.at.elapsed() < Duration::from_secs(60)
    }

    fn of(&self, c: Command) -> Option<Element> {
        self.items.iter().find(|(f, _)| *f == c).map(|(_, item)| item.clone())
    }
}

fn items() -> std::sync::MutexGuard<'static, std::collections::HashMap<i32, Found>> {
    ITEMS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// An app came to the front: one found with no command may have made its menus since, and what is kept of the apps that are gone goes.
pub fn came_forward(pid: i32) {
    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    // 0 sends nothing, and asks whether the process is there.
    items().retain(|&p, found| unsafe { kill(p, 0) } == 0 && !(p == pid && found.items.is_empty()));
}

/// The app's menu items for the commands, searched from its last menu back (the Window menu is near the end). They are all in the one menu. None where there is none to find and a question went unanswered: that says nothing of the app.
fn find_items(app: &Element) -> Option<Vec<(Command, Element)>> {
    fn search(items: Vec<Element>, depth: u32, found: &mut Vec<(Command, Element)>, whole: &mut bool) {
        for k in items {
            let said = k.values(["AXMenuItemCmdModifiers", "AXMenuItemCmdVirtualKey", "AXMenuItemCmdChar", "AXChildren"]);
            *whole &= said.answered();
            if said.number(0) == Some(FN_CONTROL) {
                let named = COMMANDS.into_iter().find(|c| match c {
                    Command::Arrow(key) => said.number(1) == Some(*key as f64),
                    Command::Letter(l) => said.string(2).as_deref() == Some(*l),
                });
                if let Some(c) = named.filter(|c| found.iter().all(|(f, _)| f != c)) {
                    found.push((c, k));
                }
            }
            if depth < 5 && found.len() < COMMANDS.len() {
                search(said.elements(3), depth + 1, found, whole);
            }
        }
    }
    let (mut found, mut whole) = (Vec::new(), true);
    let menus = app.element("AXMenuBar").ok()?.values(["AXChildren"]);
    whole &= menus.answered();
    for menu in menus.elements(0).into_iter().rev() {
        let items = menu.values(["AXChildren"]);
        whole &= items.answered();
        search(items.elements(0), 0, &mut found, &mut whole);
        if !found.is_empty() {
            break;
        }
    }
    (whole || !found.is_empty()).then_some(found)
}

/// The command chosen in the app's menu: the item kept from before, else
/// found and kept; one that no longer takes a press is looked for again. An item the app has off now (a window of one size, an app not in front) takes the press, does nothing and says nothing, and the window then stood a fifth of a second waiting for a motion that never came: it is asked first.
fn choose(app: &Element, pid: i32, c: Command) -> bool {
    let kept = items().get(&pid).map(|found| (found.none(), found.of(c)));
    let off = |item: &Element| item.bool("AXEnabled") == Some(false);
    match kept {
        Some((true, _)) => return false,
        Some((_, Some(item))) if off(&item) => return false,
        Some((_, Some(item))) if item.press() => return true,
        _ => {}
    }
    let Some(all) = find_items(app) else { return false };
    let found = Found { items: all, at: std::time::Instant::now() };
    let item = found.of(c);
    items().insert(pid, found);
    item.is_some_and(|item| !off(&item) && item.press())
}

/// A window moved by its app's own command for `action`, and the frame it
/// came to rest at; none where the app has no such command or it moved
/// nothing, for the caller to put it at once. Waits while the app moves
/// it, a second at most: off the main thread.
fn by_command(app: &Element, window: &Element, action: Action, before: Rect) -> Option<Rect> {
    let c = command(action)?;
    if !choose(app, app.pid()?, c) {
        return None;
    }
    let started = std::time::Instant::now();
    let mut last = before;
    let mut same = 0;
    let mut moved = false;
    while started.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(16));
        let now = frame_of(window)?;
        if now.near(&last) {
            same += 1;
        } else {
            same = 0;
            moved = true;
        }
        last = now;
        // At rest: still for three frames once it moved, or never moved
        // within a fifth of a second.
        if (moved && same >= 3) || (!moved && started.elapsed() > Duration::from_millis(200)) {
            break;
        }
    }
    moved.then_some(last)
}

/// The window of an app nobody may ask (`why`), moved by the keys of
/// macOS's own command sent to that app alone: Fill, Center and Return to
/// Previous Size take them. The halves are arrows, which an app takes only
/// from the keyboard itself, and nothing else has a key: those are refused.
/// Where it came to is the window server's word. Off the main thread, a
/// second at most.
fn by_keys(action: Action, screens: &[Screen]) -> Option<Plan> {
    extern "C" {
        fn CGEventSourceCreate(state: i32) -> *mut std::ffi::c_void;
        fn CGEventCreateKeyboardEvent(source: *mut std::ffi::c_void, key: u16, down: bool) -> *mut std::ffi::c_void;
        fn CGEventSetFlags(event: *mut std::ffi::c_void, flags: u64);
        fn CGEventPostToPid(pid: i32, event: *mut std::ffi::c_void);
        fn CFRelease(it: *mut std::ffi::c_void);
    }
    /// A source of its own: the keys the person still holds are not in it.
    const PRIVATE: i32 = -1;
    const FN_CONTROL: u64 = 0x80_0000 | 0x4_0000;
    let key = match command(action)? {
        Command::Letter("F") => 3,
        Command::Letter("C") => 8,
        Command::Letter("R") => 15,
        _ => return None,
    };
    let pid = front_app().ok()?.pid()?;
    let before = super::ax::frame_on_screen(pid)?;
    unsafe {
        let source = CGEventSourceCreate(PRIVATE);
        for down in [true, false] {
            let event = CGEventCreateKeyboardEvent(source, key, down);
            if !event.is_null() {
                CGEventSetFlags(event, FN_CONTROL);
                CGEventPostToPid(pid, event);
                CFRelease(event);
            }
        }
        if !source.is_null() {
            CFRelease(source);
        }
    }
    let started = std::time::Instant::now();
    let (mut last, mut same, mut moved) = (before, 0, false);
    while started.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(16));
        let now = super::ax::frame_on_screen(pid)?;
        same = if now.near(&last) { same + 1 } else { 0 };
        moved |= same == 0;
        last = now;
        if (moved && same >= 3) || (!moved && started.elapsed() > Duration::from_millis(300)) {
            break;
        }
    }
    super::log(format_args!("{}: by its keys, {before:?} -> {last:?}", action.key()));
    let screen = layout::screen_of(&last, screens)?;
    moved.then_some(Plan { frame: last, screen, action, crossed: false })
}

/// Mado's own window, the window `id`, carried to `to` over a moment
/// by AppKit, as macOS's own tiling carries a window: its curve and time,
/// fitted to the frames of a window the system tiled (350 ms). The
/// window draws every step, being Mado's. Any action moves it so, Restore
/// included, which the system's command does not give.
/// On the main thread, which it does not hold: the move goes on after it
/// returns.
fn own_animate(id: u64, to: &Rect) -> bool {
    use objc2_app_kit::NSApplication;
    let Some(mtm) = MainThreadMarker::new() else { return false };
    let app = NSApplication::sharedApplication(mtm);
    let Some(window) = app.keyWindow().or_else(|| app.mainWindow()) else { return false };
    if window.windowNumber() as u64 != id {
        return false;
    }
    let top = NSScreen::screens(mtm).firstObject().map_or(0., |s| s.frame().size.height);
    let r = objc2_foundation::NSRect::new(objc2_foundation::NSPoint::new(to.x, top - to.y - to.h), objc2_foundation::NSSize::new(to.w, to.h));
    super::footprint::animate_with(TILE_MS, (0.3, 1., 0.3, 1.), move || {
        use objc2_app_kit::NSAnimatablePropertyContainer as _;
        window.animator().setFrame_display(r, true);
    });
    true
}

/// How long macOS's tiling takes to carry a window, and Mado's own with it.
pub const TILE_MS: u64 = 350;


/// The app's menu titled `title` made the one AppKit keeps as its Window
/// menu, which it fills with Move & Resize. gpui marks it only when it is
/// titled "Window" in English, and Mado's is in the person's language.
/// On the main thread, after the menus are set.
pub fn mark_windows_menu(title: &str) {
    use objc2_app_kit::NSApplication;
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let Some(main) = app.mainMenu() else { return };
    for item in main.itemArray().iter() {
        if let Some(sub) = item.submenu() {
            if sub.title().to_string() == title {
                app.setWindowsMenu(Some(&sub));
                return;
            }
        }
    }
}

/// Mado's own window, carried (`own_animate`), at rest: the frame it came
/// to noted in place of the one asked for, and put at once where it did
/// not come there (a size the window refuses). On the main thread,
/// outside any update, once the move is over.
pub fn own_settled(memory: &Mutex<Memory>, plan: &Plan, screens: &[Screen]) {
    let Ok(mut memory) = memory.try_lock() else { return };
    let Some(app) = Element::app(std::process::id() as i32) else { return };
    let Ok(window) = app.element("AXFocusedWindow").or_else(|_| app.element("AXMainWindow")) else { return };
    let Some(mut took) = frame_of(&window) else { return };
    if !took.near(&plan.frame) {
        took = apply(Some(&app), &window, plan, screens);
    }
    memory.settled(window.window_id(), plan.action, took);
    super::log(format_args!("{} (own, settled): {took:?} (asked {:?})", plan.action.key(), plan.frame));
}

/// A window put at a plan's frame, at once, and the frame it took. It
/// does not glide, as Rectangle's do not: an app shows each step only
/// once it has drawn the window at that size, and most cannot in a frame
/// (`docs/platform.md`). An app that an assistive tool has put in its
/// enhanced mode animates every frame it is given, slowly and not always
/// to the end: the mode is off while it moves, and back after. A window
/// that refused its size is kept at the screen's edges the plan put it at
/// (`layout::settle`).
pub fn apply(app: Option<&Element>, window: &Element, plan: &Plan, screens: &[Screen]) -> Rect {
    let _move = Move::begin();
    let _plain = app.and_then(Plain::hold);
    set_frame(window, &plan.frame, screens);
    let mut took = frame_of(window).unwrap_or(plan.frame);
    if let Some(at) = screens.get(plan.screen).and_then(|s| layout::settle(&plan.frame, &took, &s.area)) {
        window.set_position(at.x, at.y);
        took = frame_of(window).unwrap_or(at);
    }
    took
}

/// The app in front, as the workspace has it. The system-wide element's
/// `AXFocusedApplication` is asked only where the workspace names none:
/// it asks the app in front for its focus, and an app whose focused
/// element cannot answer (Emaki, in some of its sessions) fails it with
/// `kAXErrorCannotComplete` while its windows still answer, so a
/// shortcut there did nothing until its focus moved.
///
/// A probe copy has the app `MADO_ONLY` names, in front or not, and Mado's
/// own; the person's windows are never its to move.
fn front_app() -> Result<Element, Refused> {
    if super::probe() {
        let pid = apps::only().or_else(|| objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication().map(|a| a.processIdentifier()).filter(|p| *p == std::process::id() as i32));
        return pid.and_then(Element::app).ok_or(Refused::NoWindow);
    }
    let pid = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication().map(|a| a.processIdentifier());
    if let Some(app) = pid.filter(|p| *p > 0).and_then(Element::app) {
        return Ok(app);
    }
    let system = Element::system().ok_or(Refused::NoWindow)?;
    system.element("AXFocusedApplication").map_err(why)
}

/// Why a question went unanswered. `API_DISABLED` is said both when Mado
/// has no Accessibility and when one app alone cannot be asked: a copy
/// still running after its files were deleted, as an update can leave one,
/// is no longer known to the system, and nobody may ask it anything until
/// it is opened again. The Dock tells the two apart. Taken for the first,
/// the second opened Mado's settings at every shortcut.
fn why(error: i32) -> Refused {
    match error {
        API_DISABLED if super::ax::trusted() => Refused::Unreadable,
        API_DISABLED => Refused::NotTrusted,
        _ => Refused::NoWindow,
    }
}

/// The app's window in front: the one it says has focus, else its main
/// one, else the first of its standard windows that is not minimized,
/// as an app whose focus cannot answer still lists its windows. The
/// error that ends the search comes back when there is none.
fn front_window(app: &Element) -> Result<Element, i32> {
    let focused = match app.element("AXFocusedWindow").or_else(|_| app.element("AXMainWindow")) {
        Ok(w) => return Ok(w),
        Err(e) => e,
    };
    app.windows().into_iter().find(|w| w.string("AXSubrole").as_deref() == Some("AXStandardWindow") && w.bool("AXMinimized") != Some(true)).ok_or(focused)
}

/// The window in front, its app, its number and where it is, where it is one
/// to move. `own` as for `front`.
fn in_front(action: Action, own: bool) -> Result<(Element, Element, u64, Rect), Refused> {
    let app = front_app()?;
    let ours = app.pid() == Some(std::process::id() as i32);
    if ours != own {
        return Err(if ours { Refused::Ours } else { Refused::NoWindow });
    }
    let window = front_window(&app).map_err(|e| {
        super::log(format_args!("{}: no window in {:?}: {e}", action.key(), app.pid()));
        why(e)
    })?;
    let said = window.values(["AXFullScreen", "AXRole", "AXPosition", "AXSize"]);
    if said.bool(0) == Some(true) {
        return Err(Refused::FullScreen);
    }
    // A sheet moves with its window, and is not one to place.
    if said.string(1).as_deref() == Some("AXSheet") {
        return Err(Refused::NoWindow);
    }
    let at = said.frame(2, 3).ok_or(Refused::Unreadable)?;
    let id = window.window_id();
    Ok((app, window, id, at))
}

/// The window in front moved as `action` asks. `memory` is held for the
/// whole move, so two presses in a row are carried out one after the
/// other. Off the main thread (`own` false) a window of Mado's own is
/// refused, to be moved on the main thread (`own` true), where the lock
/// is only tried: the main thread never waits on it. What it did comes
/// back: the plan, and whether the window is still being carried.
pub fn front(action: Action, screens: &[Screen], memory: &Mutex<Memory>, own: bool) -> Result<(Plan, bool), Refused> {
    let _move = Move::begin();
    let mut memory = if own {
        match memory.try_lock() {
            Ok(m) => m,
            Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Err(Refused::Busy),
        }
    } else {
        memory.lock().unwrap_or_else(|e| e.into_inner())
    };
    let found = in_front(action, own);
    if action == Action::Restore && memory.is_tiled() && !matches!(found, Err(Refused::Ours | Refused::NotTrusted)) {
        // Right after a tiling, all of it is taken back.
        if let Some(plan) = untile(&mut memory, found.as_ref().ok().map(|(_, _, id, at)| (*id, *at)), screens) {
            return Ok((plan, false));
        }
    }
    if !own && matches!(found, Err(Refused::Unreadable)) {
        if let Some(plan) = by_keys(action, screens) {
            return Ok((plan, false));
        }
    }
    let (app, window, id, before) = found?;
    let plan = memory.plan(id, action, before, screens).ok_or(Refused::NothingToDo)?;
    // A half, the whole screen, the middle or Restore: by the app's own
    // command, which moves the
    // window over a moment; Restore set again where the system's previous
    // size is not Mado's. Anything else, and an app without the command,
    // at once. Mado's own window is carried by AppKit over the same
    // moment, whatever the action, on the main thread, which never waits
    // for it to end: noted at the frame asked for, and at the one it came
    // to once it is still (`own_settled`).
    let by_system = !plan.crossed;
    if own && own_animate(id, &plan.frame) {
        memory.done(id, &plan, before, plan.frame, true);
        super::log(format_args!("{} (own, carried): {before:?} -> asked {:?}", action.key(), plan.frame));
        return Ok((plan, true));
    }
    let commanded = (!own && by_system).then(|| by_command(&app, &window, plan.action, before)).flatten();
    let took = match commanded {
        Some(t) if plan.action != Action::Restore || t.near(&plan.frame) => t,
        _ => apply(Some(&app), &window, &plan, screens),
    };
    if layout::stuck(&plan.frame, &before, &took) {
        super::log(format_args!("{}: {before:?} would not go to {:?}", action.key(), plan.frame));
        return Err(Refused::Stuck);
    }
    memory.done(id, &plan, before, took, true);
    super::log(format_args!("{}: {} {before:?} -> {took:?} (asked {:?} as {})", action.key(), window.string("AXTitle").unwrap_or_default(), plan.frame, plan.action.key()));
    Ok((plan, false))
}

/// Where the window in front is, for the sign that it was not moved
/// (`footprint::refuse`): as it says, else as the window server has it, for
/// an app that does not answer.
pub fn front_frame() -> Option<Rect> {
    let app = front_app().ok()?;
    let said = front_window(&app).ok().and_then(|w| frame_of(&w));
    said.or_else(|| app.pid().and_then(super::ax::frame_on_screen))
}

/// The window of a probe's app put with its top left at a point.
pub fn carry_front(x: f64, y: f64) {
    if let Some(w) = super::probe().then(front_app).and_then(Result::ok).and_then(|a| front_window(&a).ok()) {
        w.set_position(x, y);
    }
}

/// Every window on one screen tiled by `action` (Tile in Rows, in
/// Columns, in a Grid): the screen the window in front is on, else the
/// one under the pointer. The windows are those the window server shows
/// in the Space in front, each an app's standard window, not minimized
/// and not full screen; Mado's own are left where they are, since they
/// move on the main thread alone. All of them are noted as one move, so
/// Restore puts every one back. How many were placed comes back.
pub fn tile(action: Action, screens: &[Screen], memory: &Mutex<Memory>, pointer: (f64, f64)) -> Result<usize, Refused> {
    let _move = Move::begin();
    let mut memory = memory.lock().unwrap_or_else(|e| e.into_inner());
    let own = std::process::id() as i32;
    let front = match front_app() {
        Err(Refused::NotTrusted) => return Err(Refused::NotTrusted),
        Ok(app) if app.pid() != Some(own) => match app.element("AXFocusedWindow") {
            Err(API_DISABLED) if !super::ax::trusted() => return Err(Refused::NotTrusted),
            w => w.ok().and_then(|w| frame_of(&w)),
        },
        _ => None,
    };
    let here = front.and_then(|f| layout::screen_of(&f, screens)).or_else(|| screens.iter().position(|s| s.frame.holds(pointer.0, pointer.1))).unwrap_or(0);
    let area = screens.get(here).ok_or(Refused::NoWindow)?.area;
    let mut found = shown();
    found.retain(|w| layout::screen_of(&w.at, screens) == Some(here));
    if found.is_empty() {
        return Err(Refused::NothingToDo);
    }
    let before: Vec<Rect> = found.iter().map(|w| w.at).collect();
    let frames = layout::tile(action, &before, &area);
    let plans: Vec<(&Shown, Plan)> = found.iter().zip(frames).map(|(w, frame)| (w, Plan { frame, screen: here, action, crossed: false })).collect();
    memory.tiled(&apply_all(&plans, screens));
    super::log(format_args!("{}: {} windows on screen {here}", action.key(), found.len()));
    Ok(found.len())
}

/// A window a tiling may move, and where it is.
struct Shown {
    app: Element,
    window: Element,
    id: u64,
    at: Rect,
}

/// The windows the window server shows in the Space in front, each an app's
/// standard window, not minimized and not full screen; Mado's own apart, and
/// for a probe, those of its one app.
fn shown() -> Vec<Shown> {
    let own = std::process::id() as i32;
    let on_screen = super::ax::windows_on_screen();
    let mut apps: Vec<i32> = Vec::new();
    for (pid, _) in &on_screen {
        if *pid != own && !apps.contains(pid) && apps::may_move(*pid) {
            apps.push(*pid);
        }
    }
    let of = |pid: i32| {
        let mut found = Vec::new();
        let Some(app) = Element::app(pid) else { return found };
        for window in app.windows() {
            let said = window.values(["AXSubrole", "AXMinimized", "AXFullScreen", "AXPosition", "AXSize"]);
            if said.string(0).as_deref() != Some("AXStandardWindow") || said.bool(1) == Some(true) || said.bool(2) == Some(true) {
                continue;
            }
            let id = window.window_id();
            if !on_screen.contains(&(pid, id)) {
                continue;
            }
            let Some(at) = said.frame(3, 4) else { continue };
            found.push(Shown { app: app.clone(), window, id, at });
        }
        found
    };
    each_at_once(&apps, |pid| of(*pid)).into_iter().flatten().collect()
}

/// One thing done for each of several apps, all of them at once and each on a
/// thread of its own, at the person's priority: an app slow to answer or to
/// draw holds up its own windows and nobody else's. In the order given.
fn each_at_once<T: Sync, R: Send>(of: &[T], what: impl Fn(&T) -> R + Sync) -> Vec<R> {
    extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
    }
    const USER_INTERACTIVE: u32 = 0x21;
    let what = &what;
    std::thread::scope(|scope| {
        let begun: Vec<_> = of
            .iter()
            .map(|one| {
                scope.spawn(move || {
                    unsafe { pthread_set_qos_class_self_np(USER_INTERACTIVE, 0) };
                    what(one)
                })
            })
            .collect();
        begun.into_iter().filter_map(|t| t.join().ok()).collect()
    })
}

/// Several windows put at their plans' frames, the apps at once and an app's
/// own one after another, each app out of its enhanced mode the while
/// (`apply`): each one's number, its plan, where it was and where it is.
fn apply_all(plans: &[(&Shown, Plan)], screens: &[Screen]) -> Vec<(u64, Plan, Rect, Rect)> {
    let mut apps: Vec<(Option<i32>, Vec<&(&Shown, Plan)>)> = Vec::new();
    for one in plans {
        let pid = one.0.app.pid();
        match apps.iter_mut().find(|a| a.0 == pid) {
            Some(a) => a.1.push(one),
            None => apps.push((pid, vec![one])),
        }
    }
    let put = each_at_once(&apps, |(_, windows)| {
        let _plain = windows.first().and_then(|(w, _)| Plain::hold(&w.app));
        windows.iter().map(|(w, plan)| (w.id, *plan, w.at, apply(Some(&w.app), &w.window, plan, screens))).collect::<Vec<_>>()
    });
    put.into_iter().flatten().collect()
}

/// The last tiling taken back, every window to where it stood before it
/// (`Memory::back`): a plan of one of them, or none where there was none to
/// move, for Restore to go on with the window in front.
fn untile(memory: &mut Memory, front: Option<(u64, Rect)>, screens: &[Screen]) -> Option<Plan> {
    let found = shown();
    let now: Vec<(u64, Rect)> = found.iter().map(|w| (w.id, w.at)).collect();
    let back = memory.back(front, &now, screens);
    let plans: Vec<(&Shown, Plan)> = back.iter().filter_map(|b| Some((found.iter().find(|w| w.id == b.id)?, b.plan))).collect();
    let (_, first) = plans.first()?;
    let went = apply_all(&plans, screens);
    memory.went_back(&went.iter().map(|w| w.0).collect::<Vec<_>>());
    super::log(format_args!("restore: a tiling taken back, {} windows", went.len()));
    Some(*first)
}

/// `untile` by itself, with Mado's own window in front.
pub fn put_tiling_back(screens: &[Screen], memory: &Mutex<Memory>) -> Result<(), Refused> {
    let _move = Move::begin();
    let mut memory = memory.lock().unwrap_or_else(|e| e.into_inner());
    untile(&mut memory, None, screens).map(|_| ()).ok_or(Refused::NothingToDo)
}

/// The window in front made larger or smaller while the hold `n` of `keys`
/// lasts (`layout::held`): from where it stands, by the time gone, a step a
/// frame or as fast as its app takes them. Let go, it stays at the last step.
/// The whole of the hold is one move, which Restore goes back over as it does
/// one press. The memory is held throughout, so another shortcut, which ends
/// the hold (`HOLD`), is carried out after it. While its app hangs the window
/// waits, and so does the clock: steps sent on would all be taken as the app
/// woke, and a window nobody saw move stood over the whole screen.
pub fn go_on(action: Action, keys: Option<mado_core::shortcut::Shortcut>, n: u64, screens: &[Screen], memory: &Mutex<Memory>) -> Result<(), Refused> {
    let _move = Move::begin();
    let mut memory = memory.lock().unwrap_or_else(|e| e.into_inner());
    if !super::still_held(keys, n) {
        return Ok(());
    }
    let (app, window, id, from) = in_front(action, false)?;
    let screen = layout::screen_of(&from, screens).ok_or(Refused::NoWindow)?;
    let area = screens[screen].area;
    let _plain = Plain::hold(&app);
    let mut since = std::time::Instant::now();
    let (mut to, mut steps, mut answers) = (from, 0, true);
    while super::still_held(keys, n) {
        let (next, end) = layout::held(&from, &area, action == Action::Larger, since.elapsed());
        if next != to {
            // Never past the area's foot between the two calls (`layout::first`).
            answers = if action == Action::Larger {
                window.set_position(next.x, next.y) & window.set_size(next.w, next.h)
            } else {
                window.set_size(next.w, next.h) & window.set_position(next.x, next.y)
            };
            (to, steps) = (next, steps + 1);
            let asked = std::time::Instant::now();
            while !answers && super::still_held(keys, n) {
                answers = frame_of(&window).is_some();
            }
            since += asked.elapsed();
        }
        if end {
            break;
        }
        // To the next sixtieth of a second, by the clock the hold is told by.
        let frame = 1. / 60.;
        std::thread::sleep(Duration::from_secs_f64(frame - since.elapsed().as_secs_f64() % frame));
    }
    if steps == 0 {
        return Ok(());
    }
    let plan = Plan { frame: to, screen, action, crossed: false };
    // One that hangs still has the last step to take, and is not asked again.
    let took = if answers { apply(Some(&app), &window, &plan, screens) } else { to };
    memory.done(id, &plan, from, took, true);
    super::log(format_args!("{} held {:?}: {from:?} -> {took:?} in {steps} steps", action.key(), since.elapsed()));
    Ok(())
}

/// Whether a shortcut's keys are down still, by the system's word, beside the
/// release it tells of (`hotkeys`): that one is not heard once the shortcut is
/// given back (another app in front), and a hold went on without its key. The
/// key itself is asked only of its modifiers: the system keeps a hot key's
/// press from everyone, and may not count it as down.
pub fn down(keys: Option<mado_core::shortcut::Shortcut>) -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceFlagsState(state: i32) -> u64;
    }
    keys.is_none_or(|k| unsafe { CGEventSourceFlagsState(0) } & k.mods == k.mods)
}

/// Mado's own window put at `to` at once, by AppKit. On the main thread.
pub fn own_put(id: u64, to: &Rect) -> bool {
    let Some(mtm) = MainThreadMarker::new() else { return false };
    let Some(window) = objc2_app_kit::NSApplication::sharedApplication(mtm).windowWithWindowNumber(id as isize) else { return false };
    let top = NSScreen::screens(mtm).firstObject().map_or(0., |s| s.frame().size.height);
    window.setFrame_display(objc2_foundation::NSRect::new(objc2_foundation::NSPoint::new(to.x, top - to.y - to.h), objc2_foundation::NSSize::new(to.w, to.h)), true);
    true
}

/// Mado's own window in front: its number and its frame. On the main
/// thread, where Accessibility answers the app's own process.
pub fn own_window() -> Option<(u64, Rect)> {
    let app = Element::app(std::process::id() as i32)?;
    let window = app.element("AXFocusedWindow").or_else(|_| app.element("AXMainWindow")).ok();
    // A copy out of the person's way has no window with the keyboard.
    let window = window.or_else(|| super::behind().then(|| app.windows().into_iter().next()).flatten())?;
    Some((window.window_id(), frame_of(&window)?))
}

/// Mado's own window, dragged by the person `AWAY` from where the drag
/// began at `start`: takes back its size as another app's window does
/// (`Memory::dragged`). On the main thread, outside any update of the
/// app, as `front` with `own`; the memory's lock is only tried.
pub fn own_dragged_away(memory: &Mutex<Memory>, id: u64, start: Rect, cursor_x: f64) {
    let Ok(mut memory) = memory.try_lock() else { return };
    let Some(app) = Element::app(std::process::id() as i32) else { return };
    let Ok(window) = app.element("AXFocusedWindow").or_else(|_| app.element("AXMainWindow")) else { return };
    if window.window_id() != id {
        return;
    }
    let Some(now) = frame_of(&window) else { return };
    if let Some(r) = memory.dragged(id, start, now, cursor_x) {
        window.set_size(r.w, r.h);
        window.set_position(r.x, now.y);
        super::log(format_args!("dragged away (own): {now:?} -> {r:?}"));
    }
}

/// Mado's own window let go over a snap area: carried to the plan's
/// frame as a shortcut carries it, else put there at once. On the main
/// thread, outside any update of the app, as `own_dragged_away`. Restore
/// goes back to `before`, where the drag began. True when it is carried,
/// for `own_settled` once it is still.
pub fn own_snapped(memory: &Mutex<Memory>, id: u64, before: Rect, plan: &Plan, screens: &[Screen]) -> bool {
    let Ok(mut memory) = memory.try_lock() else { return false };
    if own_animate(id, &plan.frame) {
        memory.done(id, plan, before, plan.frame, false);
        super::log(format_args!("snap {} (own, carried): {before:?} -> asked {:?}", plan.action.key(), plan.frame));
        return true;
    }
    let Some(app) = Element::app(std::process::id() as i32) else { return false };
    let Ok(window) = app.element("AXFocusedWindow").or_else(|_| app.element("AXMainWindow")) else { return false };
    if window.window_id() != id {
        return false;
    }
    let took = apply(Some(&app), &window, plan, screens);
    memory.done(id, plan, before, took, false);
    super::log(format_args!("snap {} (own): {before:?} -> {took:?}", plan.action.key()));
    false
}

/// Whether the left button is held, as the window server has it. From any
/// thread.
pub fn left_button_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    }
    unsafe { CGEventSourceButtonState(0, 0) }
}

/// Whether Esc is held: a drag of Mado's own window is given up by it, and
/// reaches no monitor.
pub fn escape_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    }
    unsafe { CGEventSourceKeyState(0, mado_core::shortcut::ESCAPE) }
}

/// A dragged window let go over a snap area: put at the plan's frame. The
/// place Restore goes back to is the one the drag noted as it began.
///
/// False when it would not go there.
pub fn snapped(window: &Element, plan: &Plan, before: Rect, screens: &[Screen], memory: &Mutex<Memory>) -> bool {
    let _move = Move::begin();
    let app = window.pid().and_then(|pid| super::ax::Element::app(pid));
    // The release reaches Mado as the drag ends, and an app that drags its
    // own window (a title bar of its own) may move it once more after.
    // Put there before that, the window was taken off its place, and the
    // place noted was not where it stood. So: once it is still, put, and
    // put again if a late move took it off.
    still(window);
    // By the app's own command where it has one, as a shortcut's move.
    let from = frame_of(window).unwrap_or(plan.frame);
    let commanded = app.as_ref().and_then(|a| by_command(a, window, plan.action, from));
    let mut took = match commanded {
        Some(t) => t,
        None => apply(app.as_ref(), window, plan, screens),
    };
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(40));
        match frame_of(window) {
            Some(now) if !now.near(&took) => took = apply(app.as_ref(), window, plan, screens),
            _ => break,
        }
    }
    if layout::stuck(&plan.frame, &from, &took) {
        super::log(format_args!("snap {}: {from:?} would not go to {:?}", plan.action.key(), plan.frame));
        return false;
    }
    memory.lock().unwrap_or_else(|e| e.into_inner()).done(window.window_id(), plan, before, took, false);
    super::log(format_args!("snap {}: {before:?} -> {took:?}", plan.action.key()));
    true
}

/// Waits, a fifth of a second at most, until a window's frame reads the
/// same twice a frame apart.
fn still(window: &Element) {
    let mut last = frame_of(window);
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(20));
        let now = frame_of(window);
        if now == last {
            return;
        }
        last = now;
    }
}

pub fn frame(window: &Element) -> Option<Rect> {
    frame_of(window)
}
