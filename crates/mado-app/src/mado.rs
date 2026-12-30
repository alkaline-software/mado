//! The app's one `Mado`: the settings, the shortcuts the system holds for
//! it, Accessibility, launch at login and the updates. It outlives the
//! settings window, which draws it (`settings.rs`), so a shortcut never
//! waits on a window and a change shows in the window at once.
//!
//! A shortcut's press, or a line of the menu, comes in on the main thread
//! (`run`); the screens are read there, and the move goes to the
//! background executor, since each step is a question to another app
//! (`sys::place_front`). A drag to a snap area is watched by a thread of
//! its own (`sys::snap`), which shares the memory of what was moved.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::*;

use mado_core::action::Action;
use mado_core::config::{Config, Sweep, Swept};
use mado_core::layout::Memory;
use mado_core::shortcut::{Shortcut, BACKSPACE, ESCAPE, FORWARD_DELETE, MODS};
use mado_core::update;

use crate::i18n::{t, tf};
use crate::menu::Menus;
use crate::scroll::Scrollers;
use settings_panel::Said;
use crate::widgets::{Glide, Motion, Swap, SLIDE};

actions!(mado, [OpenSettings, Escape]);

/// How long the pill that changed every shortcut offers to take it back.
const UNDO_FOR: Duration = Duration::from_secs(8);

/// The app's `Mado`, for what reaches no view: a hot key, the menu bar.
pub struct Global_(pub Entity<Mado>);

impl Global for Global_ {}

pub fn get(cx: &App) -> Entity<Mado> {
    cx.global::<Global_>().0.clone()
}

pub struct Mado {
    pub(crate) cfg: Config,
    pub(crate) motion: Motion,
    pub(crate) menus: Menus,
    /// Where the fields that drop a list were drawn last, and what had the
    /// keyboard before one was open.
    pub(crate) language_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(crate) ignored_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(crate) before: Option<FocusHandle>,
    /// The apps to choose from, on their way.
    pub(crate) asking: Option<Task<()>>,
    pub(crate) scrollers: Rc<Scrollers>,
    /// Something that went wrong, said over the page in the settings for a while.
    pub(crate) notice: Option<Notice>,
    /// What Mado remembers of the windows it moved. Held by a move for as
    /// long as it runs, off the main thread; nothing on the main thread
    /// waits for it.
    memory: Arc<Mutex<Memory>>,
    /// What the drags' thread reads: whether they snap and how.
    pub(crate) snap: Arc<crate::sys::SnapState>,
    /// The app in front, for Ignore and for the menu's line naming it.
    pub(crate) front: Option<crate::sys::FrontApp>,
    pub(crate) settings: Option<AnyWindowHandle>,
    /// The settings window's native ground as last set: AppKit is told of
    /// a change only, never at every frame.
    pub(crate) ground: std::cell::Cell<Option<Hsla>>,
    pub(crate) settings_section: &'static str,
    /// The action chosen on Shortcuts, and the hero's plate on its way to
    /// it: which it goes to, where it was seen as it set off, how far it is.
    pub(crate) picked: Action,
    pub(crate) plate: (Action, [f32; 4], Glide),
    pub(crate) settings_scroll: ScrollHandle,
    /// When the language was last chosen: the window fades into it.
    pub(crate) lang_at: Option<Instant>,
    pub(crate) update: UpdateRow,
    /// Whether Accessibility is given, as last found by trying.
    pub(crate) trusted: bool,
    /// Allow was pressed once: the next press opens System Settings.
    pub(crate) asked_trust: bool,
    pub(crate) at_login: bool,
    pub(crate) login_said: Option<String>,
    /// Where the mark of a refused Open at login is in its time
    /// (`settings_panel::passing`); `New` again at each press.
    pub(crate) login_said_at: Cell<Said>,
    /// The action whose shortcut is being recorded.
    pub(crate) recording: Option<Action>,
    /// What a row says of its shortcut after a press: why it cannot be
    /// one, or which action it was taken from. Set by `say_record`.
    pub(crate) record_said: Option<(Action, String)>,
    /// Where that line is in its time (`settings_panel::passing`); `New` again
    /// at each saying.
    pub(crate) record_said_at: Cell<Said>,
    /// Clear All or Restore Defaults just pressed, for as long as its pill
    /// says Undo, and the wait for that to end.
    pub(crate) swept: Option<(Swept, Task<()>)>,
    /// The two pills' words, one going as the other comes.
    pub(crate) sweep_words: [Swap<bool>; 2],
    /// The action whose key is held, for its release.
    held: Option<Action>,
    /// The shortcuts the system would not hold for Mado.
    pub(crate) refused: Vec<Action>,
    /// A copy run by a script with a home of its own: it holds no
    /// shortcut and ends no other copy.
    probe: bool,
    /// A probe drew Accessibility as it asked (`MADO_GO=untrusted`), and
    /// no try overrides it.
    trust_drawn: bool,
    /// The settings window is being dragged by the person.
    own_drag: bool,
    /// Whether macOS's own tiling takes a window dragged to an edge too
    /// (`sys::system_tiling`); none until read, and where there is none.
    pub system_tiling: Option<bool>,
    /// A probe drew macOS's tiling as on (`MADO_GO=tiling`), and no read
    /// overrides it.
    tiling_drawn: bool,
}

/// What the Updates row says: the button's words, in its fixed width, and
/// the note beside the row's name (`settings_panel::line_noted`).
#[derive(Default)]
pub(crate) struct UpdateRow {
    pub checking: bool,
    /// When a check was last begun, for one that failed not to be tried again at every turn.
    pub tried: Option<Instant>,
    pub found: Option<String>,
    /// An update is being fetched and put in place, from the press to the
    /// quit.
    pub installing: bool,
    /// While the download runs: how far, from 0 to 100; none once it is
    /// being put in place.
    pub progress: Option<u32>,
    /// How the last check the person asked for, or the last install,
    /// ended, until the next.
    pub outcome: Option<Outcome>,
    /// Where the note beside "Updates" is in its time
    /// (`settings_panel::passing`); `New` again at each new answer.
    pub said: Cell<Said>,
}

/// How a check or an install ended, for the note beside the row's name;
/// a check's reason is in the note's tooltip.
#[derive(Clone)]
pub(crate) enum Outcome {
    UpToDate,
    CheckFailed(String),
    InstallFailed(String),
}

/// What went wrong, and where it is in its time (`settings_panel::passing`).
pub(crate) struct Notice {
    pub words: SharedString,
    pub said: Cell<Said>,
}

impl Mado {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let probe = crate::sys::probe();
        let cfg = Config::load();
        let memory: Arc<Mutex<Memory>> = Arc::default();
        let snap = Arc::new(crate::sys::SnapState { on: std::sync::atomic::AtomicBool::new(false), how: Mutex::new(cfg.snapping.clone()), memory: memory.clone() });
        let mut mado = Self {
            cfg,
            motion: Motion::default(),
            menus: Menus::default(),
            language_at: Rc::default(),
            ignored_at: Rc::default(),
            before: None,
            asking: None,
            scrollers: Rc::default(),
            notice: None,
            memory,
            snap,
            front: None,
            settings: None,
            ground: std::cell::Cell::new(None),
            settings_section: crate::settings::SECTIONS[0].0,
            picked: Action::LeftHalf,
            plate: (Action::LeftHalf, [0.; 4], Glide::rest(1., SLIDE)),
            settings_scroll: ScrollHandle::new(),
            lang_at: None,
            update: UpdateRow::default(),
            // Until the first try says otherwise, so a granted Mado does
            // not show Allow for a frame.
            trusted: true,
            asked_trust: false,
            at_login: crate::sys::launches_at_login(),
            login_said: None,
            login_said_at: Default::default(),
            recording: None,
            record_said: None,
            record_said_at: Default::default(),
            swept: None,
            sweep_words: Default::default(),
            held: None,
            refused: Vec::new(),
            probe,
            trust_drawn: false,
            own_drag: false,
            system_tiling: None,
            tiling_drawn: false,
        };
        mado.check_system_tiling(cx);
        let state = update::UpdateState::load();
        // One found by an earlier launch's check waits still.
        if update::is_newer(&state.latest, update::current_version()) && !update::from_store() {
            mado.update.found = Some(state.latest);
        }
        mado.check_updates_daily(cx);
        mado
    }

    /// A change to the settings, here and on disk; one that could not be
    /// written is said, since it holds only while Mado runs.
    pub(crate) fn keep(&mut self, change: impl Fn(&mut Config), cx: &mut Context<Self>) {
        change(&mut self.cfg);
        if let Err(e) = Config::edit(|c| change(c)) {
            self.say(tf("The settings could not be written: {e}", &[("e", &e)]), cx);
        }
        cx.notify();
    }

    /// Something said over the page in the settings for a while.
    pub(crate) fn say(&mut self, words: String, cx: &mut Context<Self>) {
        self.notice = Some(Notice { words: words.into(), said: Cell::default() });
        cx.notify();
    }

    /// A page or a place of the system's opened, or a word where nothing takes it.
    pub(crate) fn open(&mut self, what: &str, cx: &mut Context<Self>) {
        if !crate::sys::open(what) {
            self.say(tf("No app on this computer opens {what}", &[("what", &what)]), cx);
        }
    }

    // -- the shortcuts --------------------------------------------------------------

    /// Whether the app in front is one Mado leaves alone.
    pub fn ignoring(&self) -> bool {
        self.front.as_ref().is_some_and(|f| self.cfg.ignores(&f.id))
    }

    /// The shortcuts handed to the system as the config has them, or none
    /// while one is being recorded, so the keys pressed reach the window,
    /// and none while an app Mado leaves alone is in front, so its keys
    /// reach it.
    pub fn apply_shortcuts(&mut self) {
        if self.probe {
            return;
        }
        // One given back while its key is down is never heard let go.
        self.let_go(None);
        let keys = if self.recording.is_some() || self.ignoring() { Vec::new() } else { self.cfg.shortcuts() };
        self.refused = crate::sys::set_hotkeys(&keys);
        if !self.refused.is_empty() {
            crate::sys::log(format_args!("refused: {:?}", self.refused));
        }
    }

    /// A shortcut was pressed. Larger and Smaller go on while its keys are
    /// held (`go_on`), and any press ends what went on before it.
    pub fn pressed(&mut self, action: Action, cx: &mut Context<Self>) {
        let n = crate::sys::HOLD.turn();
        self.held = Some(action);
        self.run(action, cx);
        if action.goes_on() {
            self.go_on(action, self.cfg.shortcut(action), n, cx);
        }
    }

    /// Its key was let go, or every one's.
    pub fn let_go(&mut self, action: Option<Action>) {
        if action.is_none() || self.held == action {
            self.held = None;
            crate::sys::HOLD.turn();
        }
    }

    /// The press has made its one step. Held for as long as a key is before
    /// it repeats, by the person's own setting, the window goes on from there,
    /// smoothly, until the hold `n` is over.
    fn go_on(&mut self, action: Action, keys: Option<Shortcut>, n: u64, cx: &mut Context<Self>) {
        let Some(after) = crate::sys::repeat_after() else { return };
        let memory = self.memory.clone();
        let screens = crate::sys::screens();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(after).await;
            if !crate::sys::still_held(keys, n) {
                return;
            }
            let (own, there) = (memory.clone(), screens.clone());
            let done = cx.background_executor().spawn_with_priority(Priority::High, async move { crate::sys::go_on(action, keys, n, &screens, &memory) }).await;
            if done != Err(crate::sys::Refused::Ours) {
                return;
            }
            // Mado's own window, here on the main thread and outside any
            // update, once the press's own step has carried it.
            cx.background_executor().timer(Duration::from_millis(crate::sys::TILE_MS + 100).saturating_sub(after)).await;
            let Some((id, from)) = crate::sys::own_window() else { return };
            let Some(screen) = mado_core::layout::screen_of(&from, &there) else { return };
            let since = Instant::now();
            let mut to = from;
            while crate::sys::still_held(keys, n) {
                let (next, end) = mado_core::layout::held(&from, &there[screen].area, action == Action::Larger, since.elapsed());
                if next != to && crate::sys::own_put(id, &next) {
                    to = next;
                }
                if end {
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(16)).await;
            }
            if let Some((_, took)) = crate::sys::own_window().filter(|(now, _)| *now == id && to != from) {
                if let Ok(mut m) = own.try_lock() {
                    m.done(id, &mado_core::layout::Plan { frame: to, screen, action, crossed: false }, from, took, true);
                }
            }
        })
        .detach();
    }

    /// The window in front goes where an action says, or for a tiling, every
    /// window on its screen.
    pub fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        let screens = crate::sys::screens();
        let memory = self.memory.clone();
        if action.tiles() {
            let pointer = crate::sys::pointer();
            let task = cx.background_executor().spawn_with_priority(Priority::High, async move { crate::sys::tile_windows(action, &screens, &memory, pointer) });
            cx.spawn(async move |this, cx| {
                if let Err(why) = task.await {
                    let _ = this.update(cx, |this, cx| this.refused_move(action, why, cx));
                }
            })
            .detach();
            return;
        }
        let own = self.memory.clone();
        // Ahead of what else waits there: the person's finger is on the key.
        let task = cx.background_executor().spawn_with_priority(Priority::High, async move { crate::sys::place_front(action, &screens, &memory) });
        cx.spawn(async move |this, cx| {
            let mut done = task.await;
            let mut settling = None;
            if done == Err(crate::sys::Refused::Ours) {
                // Mado's own window is in front: moved here, on the main
                // thread, where AppKit sets its frame, and outside any
                // update of the app. Inside one, gpui cannot take the
                // window's resize as it happens, and the window kept its
                // old drawing stretched over the new frame.
                done = crate::sys::place_own(action, &crate::sys::screens(), &own).map(|(plan, moving)| {
                    settling = moving.then_some(plan);
                    plan
                });
                if action == Action::Restore && done == Err(crate::sys::Refused::NothingToDo) {
                    // With nowhere of its own to go back to, a tiling just
                    // made goes back, as from any other window.
                    let (memory, screens) = (own.clone(), crate::sys::screens());
                    if cx.background_executor().spawn(async move { crate::sys::put_tiling_back(&screens, &memory) }).await.is_ok() {
                        return;
                    }
                }
            }
            if let Some(plan) = settling {
                // Carried over about a third of a second: noted where it
                // came to once it is over.
                cx.background_executor().timer(Duration::from_millis(crate::sys::TILE_MS + 80)).await;
                crate::sys::own_settled(&own, &plan, &crate::sys::screens());
            }
            if let Err(why) = done {
                let _ = this.update(cx, |this, cx| this.refused_move(action, why, cx));
            }
        })
        .detach();
    }

    /// A move that did not go: noted in the log, heard, the system's alert
    /// sound as in Rectangle, and shown, a shake of the footprint over the
    /// window that stays. When Accessibility is what it
    /// wants, the settings show where it is given, since nothing moves until
    /// it is. With no window in front there is nothing to show it on.
    fn refused_move(&mut self, action: Action, why: crate::sys::Refused, cx: &mut Context<Self>) {
        crate::sys::log(format_args!("{}: {why:?}", action.key()));
        if why == crate::sys::Refused::NotTrusted {
            self.trusted = false;
            self.open_settings(Some("general"), cx);
        } else if why != crate::sys::Refused::Busy {
            crate::sys::beep();
        }
        if why.of_a_window() {
            let own = crate::sys::own_window().filter(|_| cx.active_window().is_some()).map(|(_, f)| f);
            let asked = cx.background_executor().spawn(async move { own.or_else(crate::sys::front_frame) });
            cx.spawn(async move |_, _| {
                if let Some(at) = asked.await {
                    crate::sys::footprint(crate::sys::Footprint::Refuse(at));
                }
            })
            .detach();
        }
    }

    /// The settings window's top was pressed and dragged: the window server
    /// moves it, and no global monitor sees the drag of the app's own
    /// window, so the app watches it here, a frame at a time while the
    /// button is held. Once the cursor is `AWAY` from where it began, the
    /// window takes back its size as another app's does; over a snap area
    /// the footprint shows, and let go there, the window is put there.
    pub fn own_drag_began(&mut self, cx: &mut Context<Self>) {
        let snapping = self.cfg.snapping.on;
        if self.own_drag || self.probe {
            return;
        }
        let Some((id, start)) = crate::sys::own_window() else { return };
        self.own_drag = true;
        let from = crate::sys::pointer();
        let memory = self.memory.clone();
        let screens = crate::sys::screens();
        cx.spawn(async move |this, cx| {
            // Watched until the button is let go, not only until the
            // window is away: the drag's later moves would start another
            // watch, which took the window's place mid-drag for where it
            // began and gave Restore that place to go back to.
            let mut away = false;
            let mut given_up = false;
            let mut area: Option<(usize, mado_core::action::Action)> = None;
            let plan = |hit: Option<(usize, mado_core::action::Action)>| hit.and_then(|(s, a)| mado_core::layout::Memory::snap_plan(a, &screens, s));
            while crate::sys::left_button_down() {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let (x, y) = crate::sys::pointer();
                if !away && (x - from.0).hypot(y - from.1) >= mado_core::layout::AWAY {
                    away = true;
                    // Here, in the task's own body: inside an update gpui
                    // would not take the resize as it happens.
                    crate::sys::own_dragged_away(&memory, id, start, x);
                }
                // A press that has not moved yet asks for no area: the window
                // may be pressed where one is.
                let moved = (x - from.0).hypot(y - from.1) >= 3.;
                given_up |= crate::sys::escape_down();
                let hit = if snapping && moved && !given_up { mado_core::snap::at(x, y, &screens) } else { None };
                if hit != area {
                    area = hit;
                    crate::sys::footprint(match plan(hit) {
                        Some(p) => crate::sys::Footprint::Show(p.frame, crate::sys::own_window().map(|(_, f)| f)),
                        None => crate::sys::Footprint::Hide,
                    });
                }
            }
            if let Some(p) = plan(area) {
                crate::sys::footprint(crate::sys::Footprint::Hide);
                // The window server may move the window once more as the
                // drag ends: put after that.
                cx.background_executor().timer(Duration::from_millis(50)).await;
                if crate::sys::own_snapped(&memory, id, start, &p, &screens) {
                    cx.background_executor().timer(Duration::from_millis(crate::sys::TILE_MS + 80)).await;
                    crate::sys::own_settled(&memory, &p, &screens);
                }
            }
            let _ = this.update(cx, |this, _| this.own_drag = false);
        })
        .detach();
    }

    /// An action chosen on Shortcuts: the hero's plate slides from the
    /// last one's place to its.
    pub fn pick(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.picked != action {
            self.stop_recording(cx);
            self.say_record(None);
            self.picked = action;
        }
        cx.notify();
    }

    /// What the hero's line says of a shortcut after a press, standing its
    /// time again from when it is drawn.
    pub fn say_record(&mut self, said: Option<(Action, String)>) {
        self.record_said = said;
        self.record_said_at.set(Said::New);
    }

    pub fn start_recording(&mut self, action: Action, cx: &mut Context<Self>) {
        self.recording = Some(action);
        self.say_record(None);
        crate::sys::record_keys(true);
        self.apply_shortcuts();
        cx.notify();
    }

    pub fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording.take().is_some() {
            crate::sys::record_keys(false);
            self.apply_shortcuts();
        }
        cx.notify();
    }

    /// A key pressed while a shortcut is recorded: Esc alone gives up,
    /// Delete alone leaves the action with none, and anything else is the
    /// shortcut, or the row says why it cannot be.
    pub fn recorded(&mut self, flags: u64, key: u16, cx: &mut Context<Self>) {
        let Some(action) = self.recording else { return };
        let alone = flags & MODS == 0;
        if key == ESCAPE && alone {
            self.stop_recording(cx);
            return;
        }
        if (key == BACKSPACE || key == FORWARD_DELETE) && alone {
            self.set_shortcut(action, None, cx);
            self.stop_recording(cx);
            return;
        }
        match Shortcut::new(flags, key) {
            Ok(s) => {
                self.set_shortcut(action, Some(s), cx);
                self.stop_recording(cx);
            }
            Err(e) => {
                self.say_record(Some((action, t(e.said()).to_string())));
                cx.notify();
            }
        }
    }

    /// An action's shortcut set, or none. One that was another action's is
    /// taken from it, and the row says so.
    pub fn set_shortcut(&mut self, action: Action, shortcut: Option<Shortcut>, cx: &mut Context<Self>) {
        // A shortcut of the person's own since: there is no going back past it.
        self.swept = None;
        let taken = self.cfg.set_shortcut(action, shortcut);
        let shortcuts = self.cfg.shortcuts.clone();
        self.keep(move |c| c.shortcuts = shortcuts.clone(), cx);
        self.say_record(taken.map(|other| (action, tf("Taken from {action}", &[("action", &t(other.name()))]))));
        self.apply_shortcuts();
        self.sync();
    }

    /// Every shortcut cleared, or put back to its default. For `UNDO_FOR`
    /// the pill pressed takes it back.
    pub fn sweep_shortcuts(&mut self, by: Sweep, cx: &mut Context<Self>) {
        let last = self.swept.take().map(|(last, _)| last);
        let swept = self.cfg.sweep(by, last);
        let over = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UNDO_FOR).await;
            let _ = this.update(cx, |this, cx| {
                this.swept = None;
                cx.notify();
            });
        });
        self.swept = Some((swept, over));
        self.shortcuts_changed(cx);
    }

    /// And taken back.
    pub fn unsweep_shortcuts(&mut self, cx: &mut Context<Self>) {
        let Some((swept, _)) = self.swept.take() else { return };
        self.cfg.take_back(&swept);
        self.shortcuts_changed(cx);
    }

    /// Every shortcut changed at once: written, and handed to the system.
    fn shortcuts_changed(&mut self, cx: &mut Context<Self>) {
        let shortcuts = self.cfg.shortcuts.clone();
        self.keep(move |c| c.shortcuts = shortcuts.clone(), cx);
        self.say_record(None);
        self.apply_shortcuts();
        self.sync();
        cx.notify();
    }

    /// Whether a drag to an edge is taken twice, by Mado and by macOS.
    pub(crate) fn tiling_clashes(&self) -> bool {
        self.system_tiling == Some(true) && self.cfg.snapping.on
    }

    /// Whether macOS's own tiling is on, read off the main thread: at
    /// launch, as the system says it was turned (`sys::tiling_changes`), and
    /// each time the settings come back in front.
    pub fn check_system_tiling(&self, cx: &mut Context<Self>) {
        if self.tiling_drawn {
            return;
        }
        let task = cx.background_executor().spawn(async { crate::sys::system_tiling() });
        cx.spawn(async move |this, cx| {
            let now = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.system_tiling != now && !this.tiling_drawn {
                    this.system_tiling = now;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    // -- Accessibility --------------------------------------------------------------

    /// Whether Accessibility is given, found by trying, off the main
    /// thread. Asked when the settings open or come back in front, after
    /// Allow, and at each of the system's notices; never on a timer.
    pub fn check_trust(&mut self, cx: &mut Context<Self>) {
        if self.trust_drawn {
            return;
        }
        let task = cx.background_executor().spawn(async { crate::sys::trusted() });
        cx.spawn(async move |this, cx| {
            let now = task.await;
            let _ = this.update(cx, |this, cx| this.trust_found(now, cx));
        })
        .detach();
    }

    fn trust_found(&mut self, now: bool, cx: &mut Context<Self>) {
        let gained = now && !self.trusted;
        if self.trusted && !now {
            // A drag under way has nothing more to ask of any window.
            crate::sys::footprint(crate::sys::Footprint::Hide);
        }
        self.trusted = now;
        self.sync();
        if gained && self.asked_trust {
            // The system's question or System Settings are done: the
            // settings come back in front.
            self.asked_trust = false;
            self.open_settings(None, cx);
        }
        cx.notify();
    }

    /// The system's notice that Accessibility's list changed comes a
    /// moment before the change is written: asked again over the next few
    /// seconds, until it is another answer than before. One that stopped at
    /// a yes missed every grant taken away, whose first answer is still yes.
    pub fn check_trust_soon(&mut self, cx: &mut Context<Self>) {
        if self.trust_drawn {
            return;
        }
        let was = self.trusted;
        cx.spawn(async move |this, cx| {
            for _ in 0..12 {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                let now = cx.background_executor().spawn(async { crate::sys::trusted() }).await;
                let done = this.update(cx, |this, cx| {
                    if now != this.trusted {
                        this.trust_found(now, cx);
                    }
                    now != was
                });
                if done.unwrap_or(true) {
                    return;
                }
            }
        })
        .detach();
    }

    /// Allow: the system's question; pressed again, System Settings, where
    /// the switch is.
    pub fn ask_trust(&mut self, cx: &mut Context<Self>) {
        if self.asked_trust {
            self.open(crate::sys::ACCESSIBILITY_SETTINGS, cx);
        } else {
            self.asked_trust = true;
            cx.background_executor().spawn(async { crate::sys::ask_trust() }).detach();
        }
        self.check_trust_soon(cx);
        cx.notify();
    }

    // -- the settings that are not shortcuts -------------------------------------------

    pub fn set_launch_at_login(&mut self, on: bool, cx: &mut Context<Self>) {
        match crate::sys::set_launch_at_login(on) {
            Ok(()) => self.login_said = None,
            Err(e) => self.login_said = Some(e),
        }
        self.login_said_at.set(Said::New);
        self.at_login = crate::sys::launches_at_login();
        cx.notify();
    }

    pub fn set_menu_bar(&mut self, shown: bool, swap: bool, cx: &mut Context<Self>) {
        self.keep(
            move |c| {
                c.menu_bar.shown = shown;
                c.menu_bar.swap = swap;
            },
            cx,
        );
        crate::sys::set_menu_bar(swap, shown);
        self.sync();
    }

    /// Changes to how windows are placed, each written to the config and
    /// handed to the drags' thread.
    pub fn edit(&mut self, change: impl Fn(&mut Config), cx: &mut Context<Self>) {
        self.keep(change, cx);
        self.sync();
    }

    /// The drags' thread, the shortcuts and the menu brought in step with
    /// the config, Accessibility and the app in front.
    pub fn sync(&mut self) {
        let on = self.trusted && !self.ignoring() && !self.probe;
        self.snap.on.store(on, std::sync::atomic::Ordering::Relaxed);
        if let Ok(mut how) = self.snap.how.lock() {
            *how = self.cfg.snapping.clone();
        }
        crate::sys::set_menu_lines(self.menu_lines());
    }

    /// Another app came to the front.
    pub fn front_changed(&mut self, front: crate::sys::FrontApp, cx: &mut Context<Self>) {
        // The day's check for a newer version, by a moment that comes many
        // times a day and needs no clock.
        self.check_updates_daily(cx);
        // Mado itself in front (its settings): the app before it stays the
        // one the menu names.
        if front.id.starts_with("com.alkalinesoftware.mado") {
            return;
        }
        let was = self.ignoring();
        self.front = Some(front);
        if was != self.ignoring() {
            self.apply_shortcuts();
        }
        self.sync();
    }

    /// The app in front left alone, or no longer.
    pub fn toggle_ignore(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.front.as_ref().map(|f| f.id.clone()).filter(|id| !id.is_empty()) else { return };
        let on = !self.cfg.ignores(&id);
        self.ignore(&id, on, cx);
    }

    /// An app left alone, or no longer, from the menu or the settings' list.
    pub fn ignore(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        let id = id.to_string();
        self.edit(move |c| c.ignore(&id, on), cx);
        self.apply_shortcuts();
    }

    /// The menu bar item's menu, in the settings' order: each group's
    /// actions with a line between the groups, each with its picture and
    /// its shortcut. Then the app in front to leave alone, the settings,
    /// About, the updates, which name a newer version while one waits, and
    /// Quit.
    pub fn menu_lines(&self) -> Vec<crate::sys::MenuLine> {
        use crate::sys::MenuLine;
        use mado_core::action::Group;
        let item = |a: Action| MenuLine::Item { key: a.key().into(), title: t(a.name()).into(), icon: crate::assets::action_icon(a), keys: self.cfg.shortcut(a).filter(|_| !self.ignoring()), checked: false, enabled: true };
        let mut lines = Vec::new();
        for g in Group::ALL {
            if !lines.is_empty() {
                lines.push(MenuLine::Gap);
            }
            lines.extend(Action::ALL.into_iter().filter(|a| a.group() == g).map(item));
        }
        lines.push(MenuLine::Gap);
        let icon = |path: &str| crate::assets::bytes(path);
        if let Some(front) = self.front.as_ref().filter(|f| !f.id.is_empty()) {
            lines.push(MenuLine::Item { key: "ignore".into(), title: tf("Ignore {app}", &[("app", &front.name)]), icon: icon("icons/eye-off.svg"), keys: None, checked: self.ignoring(), enabled: true });
            lines.push(MenuLine::Gap);
        }
        lines.push(MenuLine::Item { key: "settings".into(), title: t("Settings…").into(), icon: icon("icons/settings.svg"), keys: None, checked: false, enabled: true });
        lines.push(MenuLine::Item { key: "about".into(), title: t("About Mado").into(), icon: icon("icons/info.svg"), keys: None, checked: false, enabled: true });
        if !update::from_store() {
            let (title, path) = match &self.update.found {
                Some(v) => (tf("Update to {version}…", &[("version", v)]), "icons/download.svg"),
                None => (t("Check for Updates…").into(), "icons/refresh.svg"),
            };
            lines.push(MenuLine::Item { key: "updates".into(), title, icon: icon(path), keys: None, checked: false, enabled: true });
        }
        lines.push(MenuLine::Item { key: "quit".into(), title: t("Quit Mado").into(), icon: icon("icons/logout.svg"), keys: Shortcut::from_config("cmd-q"), checked: false, enabled: true });
        lines
    }

    /// A line chosen from the menu bar item's menu.
    pub fn menu_pick(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "quit" => cx.quit(),
            "settings" => self.open_settings(None, cx),
            "about" => self.open_settings(Some("about"), cx),
            "updates" => self.show_updates(cx),
            "ignore" => self.toggle_ignore(cx),
            other => {
                if let Some(a) = Action::from_key(other) {
                    self.run(a, cx);
                }
            }
        }
    }

    // -- the settings window and the menu bar ---------------------------------------------

    /// The settings shown on `section`, or on their first; open already, with
    /// none named, they stay as they are.
    pub fn open_settings(&mut self, section: Option<&'static str>, cx: &mut Context<Self>) {
        let section = section.or_else(|| self.settings.is_none().then_some(crate::settings::SECTIONS[0].0));
        if let Some(s) = section {
            if self.settings_section != s {
                self.settings_section = s;
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
            }
        }
        // After this update: opening reads the model this call is inside.
        let weak = cx.entity().downgrade();
        cx.defer(move |cx| crate::settings::open(weak, cx));
        cx.notify();
    }

    /// The settings window has closed: out of the Dock, and a recording
    /// given up.
    pub fn settings_closed(&mut self, cx: &mut Context<Self>) {
        self.settings = None;
        self.ground.set(None);
        self.menus.close(cx);
        self.stop_recording(cx);
        crate::sys::in_dock(false);
    }

    /// The settings on the updates: a newer version that waits is on its
    /// button there, and with none known one is looked for.
    pub(crate) fn show_updates(&mut self, cx: &mut Context<Self>) {
        self.open_settings(Some("about"), cx);
        if self.update.found.is_none() && !self.update.checking && !update::from_store() {
            self.check_updates(true, cx);
        }
    }

    /// A newer version looked for once a day while that is on, at launch and
    /// as apps come forward; a check that failed is tried again an hour on.
    fn check_updates_daily(&self, cx: &mut Context<Self>) {
        let lately = self.update.tried.is_some_and(|at| at.elapsed() < Duration::from_secs(3600));
        if self.probe || lately || !self.cfg.app.check_updates || self.update.checking || self.update.installing || update::from_store() {
            return;
        }
        let state = update::UpdateState::load();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.);
        if now - state.last_check < 86_400. {
            return;
        }
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| this.check_updates(false, cx));
        })
        .detach();
    }

    /// Ask for the newest version, off the main thread. What a check the
    /// person `asked` for found is said beside the row's name; the daily
    /// one says only that a version waits, or that GitHub could not be
    /// reached.
    pub(crate) fn check_updates(&mut self, asked: bool, cx: &mut Context<Self>) {
        self.update.checking = true;
        self.update.tried = Some(Instant::now());
        self.update.outcome = None;
        self.update.said.set(Said::New);
        cx.notify();
        let task = cx.background_executor().spawn(async { update::latest() });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                this.update.checking = false;
                match found {
                    Ok(latest) => {
                        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.);
                        let _ = update::UpdateState { last_check: now, latest: latest.clone() }.save();
                        if update::is_newer(&latest, update::current_version()) {
                            this.update.found = Some(latest);
                        } else {
                            this.update.found = None;
                            this.update.outcome = asked.then_some(Outcome::UpToDate);
                        }
                    }
                    Err(e) => this.update.outcome = Some(Outcome::CheckFailed(tf("The check did not go through: {why}", &[("why", &e)]))),
                }
                this.update.said.set(Said::New);
                // The menu names what was found.
                this.sync();
                cx.notify();
            });
        })
        .detach();
    }

    /// Fetch the newest version and put it in place, then quit: the new
    /// app opens once this one has gone.
    pub(crate) fn install_update(&mut self, cx: &mut Context<Self>) {
        let Some(version) = self.update.found.clone() else { return };
        self.update.installing = true;
        self.update.progress = Some(0);
        self.update.outcome = None;
        self.update.said.set(Said::New);
        cx.notify();
        // How far the download is, and none once it is being put in place.
        let (tx, rx) = std::sync::mpsc::channel::<Option<u32>>();
        let task = cx.background_executor().spawn(async move {
            let file = update::download(&version, &|done, total| {
                if let Some(total) = total.filter(|t| *t > 0) {
                    let _ = tx.send(Some((done * 100 / total) as u32));
                }
            })?;
            let _ = tx.send(None);
            update::install(&file)
        });
        cx.spawn(async move |this, cx| {
            let ticker = async {
                loop {
                    cx.background_executor().timer(Duration::from_millis(200)).await;
                    let p = rx.try_iter().last();
                    if this
                        .update(cx, |this, cx| {
                            if let Some(p) = p.filter(|p| *p != this.update.progress) {
                                this.update.progress = p;
                                cx.notify();
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            };
            let done = first_of(task, ticker).await;
            let _ = this.update(cx, |this, cx| {
                this.update.installing = false;
                this.update.progress = None;
                match done {
                    Ok(()) => cx.quit(),
                    Err(e) => this.update.outcome = Some(Outcome::InstallFailed(tf("The update did not go through: {e}", &[("e", &e)]))),
                }
                this.update.said.set(Said::New);
                cx.notify();
            });
        })
        .detach();
    }

    // -- probes ------------------------------------------------------------------

    /// For a script: a state drawn, or a thing done, without the person's
    /// hands, by name (`main::play`, `docs/probing.md`).
    pub fn go(&mut self, step: &str, cx: &mut Context<Self>) {
        match step {
            // Accessibility drawn as not given, and as after one Allow.
            "untrusted" | "asked" => {
                self.trust_drawn = true;
                self.trusted = false;
                self.asked_trust = step == "asked";
            }
            // The first shortcut on the page waiting for keys.
            "record" => {
                self.recording = Some(self.picked);
            }
            // A press that cannot be a shortcut, on the first row.
            "wrong" => {
                self.recording = Some(self.picked);
                self.say_record(Some((self.picked, t(mado_core::shortcut::Invalid::NoModifier.said()).to_string())));
            }
            // An action run as its shortcut runs it: on the window of
            // `MADO_ONLY`'s app, else on the probe's own when it is in front.
            _ if step.starts_with("run:") => {
                if let Some(action) = Action::from_key(&step[4..]) {
                    self.run(action, cx);
                }
            }
            // An action chosen on Shortcuts.
            _ if step.starts_with("pick:") => {
                if let Some(a) = Action::from_key(&step[5..]) {
                    self.pick(a, cx);
                }
            }
            // Its key held for so many milliseconds, and let go.
            _ if step.starts_with("hold:") => {
                let (key, ms) = step[5..].split_once(',').unwrap_or((&step[5..], "1000"));
                if let Some(action) = Action::from_key(key) {
                    let n = crate::sys::HOLD.turn();
                    self.held = Some(action);
                    self.run(action, cx);
                    self.go_on(action, None, n, cx);
                    let ms = ms.parse().unwrap_or(1000);
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(Duration::from_millis(ms)).await;
                        let _ = this.update(cx, |this, _| this.let_go(Some(action)));
                    })
                    .detach();
                }
            }
            // Clear All and Restore Defaults, and the Undo either leaves.
            "clearall" => self.sweep_shortcuts(Sweep::Clear, cx),
            "defaults" => self.sweep_shortcuts(Sweep::Defaults, cx),
            "undo" => self.unsweep_shortcuts(cx),
            // The settings closed, and opened as the menu bar's item does.
            "close" => {
                if let Some(w) = self.settings {
                    cx.defer(move |cx| drop(w.update(cx, |_, window, _| window.remove_window())));
                }
            }
            "open" => self.open_settings(None, cx),
            _ if step.starts_with("section:") => self.open_settings(Some(crate::settings::section_named(&step[8..])), cx),
            // macOS's own tiling drawn as on or off, whatever the system's is.
            "tiling" | "tilingoff" => {
                self.tiling_drawn = true;
                self.system_tiling = Some(step == "tiling");
            }
            // The footprint over the left half of the probe's own window, for a
            // picture of it over something known; put away, as at a drag's end;
            // and as the sign that a window was not moved.
            "footprint" | "footprintgone" | "refuse" => {
                let news = match crate::sys::own_window() {
                    _ if step == "footprintgone" => crate::sys::Footprint::Hide,
                    Some((_, f)) if step == "refuse" => crate::sys::Footprint::Refuse(f),
                    Some((_, f)) => crate::sys::Footprint::Show(mado_core::layout::Rect::new(f.x + 16., f.y + 60., f.w / 2. - 24., f.h - 76.), None),
                    None => return,
                };
                crate::sys::footprint(news);
            }
            // An app left alone, as the settings' list leaves it.
            _ if step.starts_with("ignore:") => self.ignore(&step[7..], true, cx),
            // What went wrong, said over the page.
            "trouble" => self.say(tf("The settings could not be written: {e}", &[("e", &"Operation not permitted (os error 1)")]), cx),
            // A newer version waits: About's dot, its button and the
            // link to its notes.
            "updatefound" => self.update.found = Some("9.9.9".into()),
            // The Updates button's own press: a real check, fetched.
            "check" => self.check_updates(true, cx),
            // Each state the Updates row comes to after a press;
            // nothing is fetched.
            "checking" => self.update.checking = true,
            "uptodate" => self.update.outcome = Some(Outcome::UpToDate),
            "checkfailed" => self.update.outcome = Some(Outcome::CheckFailed(tf("The check did not go through: {why}", &[("why", &"GitHub answered 404")]))),
            "downloading" | "installing" => {
                self.update.found = Some("9.9.9".into());
                self.update.installing = true;
                self.update.progress = (step == "downloading").then_some(100);
            }
            "installfailed" => {
                self.update.found = Some("9.9.9".into());
                self.update.outcome = Some(Outcome::InstallFailed(tf("The update did not go through: {e}", &[("e", &"the disk image could not be opened")])));
            }
            // Open at login refused by the system.
            "loginrefused" => self.login_said = Some("Operation not permitted".into()),
            other => eprintln!("mado: no such step: {other}"),
        }
        self.sync();
        cx.notify();
    }
}

/// The first of a task and a loop that never ends: the task's answer.
async fn first_of<T: 'static>(task: Task<T>, ticker: impl std::future::Future<Output = ()>) -> T {
    use std::future::Future as _;
    use std::pin::pin;
    let mut task = pin!(task);
    let mut ticker = pin!(ticker);
    std::future::poll_fn(move |cx| {
        if let std::task::Poll::Ready(v) = task.as_mut().poll(cx) {
            return std::task::Poll::Ready(v);
        }
        let _ = ticker.as_mut().poll(cx);
        std::task::Poll::Pending
    })
    .await
}
