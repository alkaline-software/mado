//! Dragging a window: to a snap area, and away from where Mado put it.
//! AppKit's global monitor reports the
//! left button's presses, drags and releases and the keys, on the main
//! thread, where they are only read and handed on; a thread of its own
//! asks Accessibility which window was pressed on and where it is at each
//! drag, since each is a question to another app. What the footprint
//! should show comes back to the app down a channel (`Footprint`).
//!
//! A drag moves its window when the window's place changes and its size
//! does not, or changes with fewer than two edges still where they were:
//! a window resized by an edge keeps two. Once the cursor is `AWAY` from
//! where it pressed, a window Mado placed takes back its size
//! (`Memory::dragged`), so a nudge leaves it placed. Let go over an area,
//! the window is placed as the area asks; Esc during a drag gives it up.
//!
//! A release may never come: the screen locked or the person changed
//! during the drag, the app dragged from gone. The footprint, over every app
//! as it is, would stand there for good, so while one shows and nothing is
//! heard the button itself is asked about, and a drag nobody holds is over.

use std::ptr::NonNull;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender};
use mado_core::action::Action;
use mado_core::layout::{Memory, Rect, Screen, AWAY};

use super::{Footprint, SnapState};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventType, NSScreen};

use super::ax::Element;
use super::place;

enum Ev {
    Down { x: f64, y: f64, screens: Vec<Screen> },
    Drag { x: f64, y: f64 },
    Up { x: f64, y: f64 },
    Escape,
}

struct Drag {
    /// Where the press was.
    from: (f64, f64),
    window: Option<Element>,
    id: u64,
    start: Rect,
    /// The window's frame at the last drag event: where the footprint
    /// grows from.
    at: Rect,
    tries: u32,
    tried: Instant,
    /// When the cursor had first gone `AWAY` with the window where it was, and when the window was last asked.
    far: Option<Instant>,
    asked: Instant,
    moving: bool,
    /// The cursor has gone `AWAY` from the press, and the window was given
    /// back its size if it was Mado's to give.
    away: bool,
    /// No snap for the rest of this drag: it resizes, or Esc gave it up.
    still: bool,
    area: Option<(usize, Action)>,
    screens: Vec<Screen>,
}

/// The watch installed, once, and the footprint's news.
pub fn install(state: Arc<SnapState>) -> UnboundedReceiver<Footprint> {
    let (news, rx) = unbounded();
    let (tx, events) = mpsc::channel::<Ev>();
    let worker = state.clone();
    std::thread::Builder::new()
        .name("mado-snap".into())
        .spawn(move || loop {
            // A fault in one drag ends that drag, and leaves no footprint.
            let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&events, &worker, &news)));
            let _ = news.unbounded_send(Footprint::Hide);
            if ended.is_ok() {
                return;
            }
        })
        .ok();
    if super::probe() {
        let _ = PROBE.set(tx);
        return rx;
    }
    let mask = NSEventMask::LeftMouseDown | NSEventMask::LeftMouseDragged | NSEventMask::LeftMouseUp | NSEventMask::KeyDown;
    let block = block2::RcBlock::new(move |event: NonNull<NSEvent>| {
        let e = unsafe { event.as_ref() };
        let kind = e.r#type();
        if kind == NSEventType::KeyDown {
            if e.keyCode() == mado_core::shortcut::ESCAPE {
                let _ = tx.send(Ev::Escape);
            }
            return;
        }
        // In the Accessibility API's points: down from the main screen's top.
        // Where the event happened, not where the cursor is as it is read:
        // handed on a beat late, a press read where the cursor had gone
        // was taken for a press on the window under it then, and the drag
        // of the window pressed went unseen. A global event has no window,
        // so its place in one is its place on the screens.
        let Some(mtm) = MainThreadMarker::new() else { return };
        let p = e.locationInWindow();
        let top = NSScreen::screens(mtm).firstObject().map_or(0., |s| s.frame().size.height);
        let (x, y) = (p.x, top - p.y);
        let ev = match kind {
            NSEventType::LeftMouseDown => {
                if !state.on.load(Ordering::Relaxed) {
                    return;
                }
                Ev::Down { x, y, screens: place::screens() }
            }
            NSEventType::LeftMouseDragged => Ev::Drag { x, y },
            _ => Ev::Up { x, y },
        };
        let _ = tx.send(ev);
    });
    let monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block);
    // Kept for the app's life.
    std::mem::forget(monitor);
    rx
}

/// The window a press at a point holds: the window server's topmost
/// there, found among its app's windows by its number. Accessibility's
/// hit test, asked first, named the window under a test window that did
/// not answer for its title bar, and the drag of the window pressed went
/// unwatched; it stands in only where the number cannot be had. Mado's
/// own windows are left alone.
fn find(x: f64, y: f64) -> Option<(Element, u64, Rect)> {
    let own = std::process::id() as i32;
    let w = match super::ax::window_under(x, y) {
        Some((pid, _)) if pid == own || !super::apps::may_move(pid) => return None,
        Some((pid, id)) => Element::app(pid)?.windows().into_iter().find(|w| w.window_id() == id),
        None => None,
    };
    let w = match w {
        Some(w) => w,
        None => Element::window_at(x, y).filter(|w| w.pid().is_some_and(|pid| pid != own && super::apps::may_move(pid)))?,
    };
    let frame = place::frame(&w)?;
    Some((w.clone(), w.window_id(), frame))
}

/// How long after the cursor went `AWAY` a window that moves with it surely has moved, and how often one that has not is asked after that.
const STARTING: Duration = Duration::from_millis(300);
const NOW_AND_THEN: Duration = Duration::from_millis(100);

/// How long nothing is heard of a drag over an area before the button is
/// asked about.
const QUIET: Duration = Duration::from_millis(400);

/// A probe's drag, and whether its button is held: no monitor is installed
/// for one, and its script says what the hand does.
static PROBE: std::sync::OnceLock<mpsc::Sender<Ev>> = std::sync::OnceLock::new();
static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `down`, `to`, `up`, `lost` (the button let go and nobody told) or `esc`.
pub fn pretend(what: &str, x: f64, y: f64) {
    let Some(tx) = PROBE.get() else { return };
    if matches!(what, "down" | "up" | "lost") {
        HELD.store(what == "down", Ordering::Relaxed);
    }
    let _ = match what {
        "down" => tx.send(Ev::Down { x, y, screens: place::screens() }),
        "to" => tx.send(Ev::Drag { x, y }),
        "up" => tx.send(Ev::Up { x, y }),
        "esc" => tx.send(Ev::Escape),
        _ => Ok(()),
    };
}

fn held() -> bool {
    if super::probe() { HELD.load(Ordering::Relaxed) } else { place::left_button_down() }
}

fn run(events: &mpsc::Receiver<Ev>, state: &Arc<SnapState>, news: &UnboundedSender<Footprint>) {
    let mut drag: Option<Drag> = None;
    let show = |d: &mut Drag, hit: Option<(usize, Action)>| {
        if hit == d.area {
            return;
        }
        d.area = hit;
        let frame = hit.and_then(|(s, a)| Memory::snap_plan(a, &d.screens, s)).map(|p| p.frame);
        let _ = news.unbounded_send(match frame {
            Some(f) => Footprint::Show(f, Some(d.at)),
            None => Footprint::Hide,
        });
    };
    loop {
        let shows = drag.as_ref().is_some_and(|d| d.area.is_some());
        let ev = if shows { events.recv_timeout(QUIET) } else { events.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected) };
        let ev = match ev {
            Ok(ev) => ev,
            Err(mpsc::RecvTimeoutError::Timeout) if held() => continue,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                super::log(format_args!("drag over with no release heard"));
                let _ = news.unbounded_send(Footprint::Hide);
                drag = None;
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        };
        match ev {
            Ev::Down { x, y, screens } => {
                if shows {
                    let _ = news.unbounded_send(Footprint::Hide);
                }
                let found = find(x, y);
                let (window, id, start) = match found {
                    Some((w, id, f)) => (Some(w), id, f),
                    None => (None, 0, Rect::default()),
                };
                drag = Some(Drag { from: (x, y), window, id, start, at: start, tries: 1, tried: Instant::now(), far: None, asked: Instant::now(), moving: false, away: false, still: false, area: None, screens });
            }
            Ev::Drag { x, y } => {
                let Some(d) = drag.as_mut() else { continue };
                // The window under a press is not always known at once (an
                // app slow to answer): asked again, now and then.
                if d.window.is_none() {
                    if d.tries >= 20 || d.tried.elapsed() < Duration::from_millis(100) {
                        continue;
                    }
                    d.tries += 1;
                    d.tried = Instant::now();
                    if let Some((w, id, f)) = find(x, y) {
                        (d.window, d.id, d.start, d.at) = (Some(w), id, f, f);
                    }
                    continue;
                }
                if d.still {
                    continue;
                }
                // A drag that has gone a way and moved no window is one of something in it (words chosen, a file carried): the app is asked now and then, where each move of the pointer asked it.
                if !d.moving && (x - d.from.0).hypot(y - d.from.1) >= AWAY {
                    let far = d.far.get_or_insert_with(Instant::now).elapsed();
                    if far > STARTING && d.asked.elapsed() < NOW_AND_THEN {
                        continue;
                    }
                }
                d.asked = Instant::now();
                let Some(now) = d.window.as_ref().and_then(place::frame) else { continue };
                d.at = now;
                let snapping = state.how.lock().map(|h| h.clone()).unwrap_or_default();
                if !d.moving {
                    let s = d.start;
                    let sized = (now.w - s.w).abs() > 0.5 || (now.h - s.h).abs() > 0.5;
                    let kept = [(now.x - s.x).abs() < 0.5, (now.right() - s.right()).abs() < 0.5, (now.y - s.y).abs() < 0.5, (now.bottom() - s.bottom()).abs() < 0.5].iter().filter(|k| **k).count();
                    if sized && kept >= 2 {
                        d.still = true;
                        continue;
                    }
                    if (now.x - s.x).abs() < 0.5 && (now.y - s.y).abs() < 0.5 {
                        continue;
                    }
                    d.moving = true;
                }
                if !d.away && (x - d.from.0).hypot(y - d.from.1) >= AWAY {
                    d.away = true;
                    let back = state.memory.lock().unwrap_or_else(|e| e.into_inner()).dragged(d.id, d.start, now, x);
                    match (back, d.window.as_ref()) {
                        (Some(r), Some(w)) => {
                            w.set_size(r.w, r.h);
                            w.set_position(r.x, now.y);
                            d.at = Rect { y: now.y, ..r };
                            super::log(format_args!("dragged away: {now:?} -> {r:?}"));
                        }
                        _ => super::log(format_args!("dragged away: {now:?}, not where Mado put it")),
                    }
                }
                if !snapping.on {
                    show(d, None);
                    continue;
                }
                let hit = mado_core::snap::at(x, y, &d.screens);
                show(d, hit);
            }
            Ev::Up { x, y } => {
                let Some(mut d) = drag.take() else { continue };
                if d.moving {
                    let area = d.area.and(mado_core::snap::at(x, y, &d.screens)).map(|(_, a)| a.key());
                    super::log(format_args!("drag let go at {x:.0},{y:.0}: {area:?}"));
                } else if d.window.is_none() && (x - d.from.0).hypot(y - d.from.1) >= AWAY {
                    super::log(format_args!("drag let go at {x:.0},{y:.0}: no window found under the press"));
                }
                if !d.moving || d.area.is_none() {
                    continue;
                }
                // The last drag event may be behind the release: asked again
                // where it was let go.
                let hit = mado_core::snap::at(x, y, &d.screens);
                let _ = news.unbounded_send(Footprint::Hide);
                d.area = None;
                let (Some((s, action)), Some(w)) = (hit, d.window.as_ref()) else { continue };
                if let Some(plan) = Memory::snap_plan(action, &d.screens, s) {
                    // On a thread of its own: it waits for the window to be
                    // still, and the next drag's events are not held.
                    let (w, start, screens, state, news) = (w.clone(), d.start, d.screens.clone(), state.clone(), news.clone());
                    std::thread::spawn(move || {
                        if !place::snapped(&w, &plan, start, &screens, &state.memory) {
                            if let Some(at) = place::frame(&w) {
                                let _ = news.unbounded_send(Footprint::Refuse(at));
                            }
                        }
                    });
                }
            }
            Ev::Escape => {
                if let Some(d) = drag.as_mut() {
                    if d.area.is_some() {
                        let _ = news.unbounded_send(Footprint::Hide);
                    }
                    d.area = None;
                    d.still = true;
                }
            }
        }
    }
}
