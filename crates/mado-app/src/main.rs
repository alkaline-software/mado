//! Mado (窓, a window): the window in front, moved and sized from the
//! keyboard.
//!
//! A menu bar app: an item in the menu bar and no Dock icon, except while
//! the settings are open. A shortcut puts the window in front where it
//! says (a half, a corner, the whole screen, the next display), or every
//! window on its screen in rows, columns or a grid; the core decides where
//! (`mado_core::layout`), and `sys` carries it out.

// A release build on Windows has no console window beside it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod csd;
mod fonts;
mod i18n;
mod licenses;
mod look;
mod mado;
mod menu;
#[allow(dead_code)] // zooming and what scrolls by itself, for a product that has them
mod scroll;
mod settings;
mod sys;
mod ui_state;
mod widgets;

use gpui::*;
use gpui_component::input;

use i18n::t;
use mado::{Escape, Mado, OpenSettings};
use mado_core::action::Action;
use mado_core::update;

actions!(mado_app, [Quit, CloseWindow, Hide, HideOthers, ShowAll, Minimize, Zoom, About, CheckUpdates, ReleaseNotes, ReportProblem]);

/// A shortcut is named as the Mac has it and bound as `secondary-<key>`,
/// which gpui makes ⌘ on a Mac and Ctrl elsewhere.
fn key_bindings() -> Vec<KeyBinding> {
    let mut keys = vec![
        KeyBinding::new("escape", Escape, Some(settings::SETTINGS_CONTEXT)),
        KeyBinding::new("secondary-,", OpenSettings, None),
        KeyBinding::new("secondary-w", CloseWindow, None),
        KeyBinding::new("secondary-q", Quit, None),
    ];
    if cfg!(target_os = "macos") {
        keys.extend([KeyBinding::new("secondary-h", Hide, None), KeyBinding::new("secondary-alt-h", HideOthers, None), KeyBinding::new("secondary-m", Minimize, None)]);
    }
    keys
}

/// The app's menus at the screen's top, there while the settings are
/// open and Mado is in the Dock: the Mac's own choices for an app, made
/// again when the language changes.
pub(crate) fn app_menus() -> Vec<Menu> {
    let mac = cfg!(target_os = "macos");
    let menu = |name: SharedString, items: Vec<MenuItem>| Menu { name, disabled: false, items };
    let mut app_items = vec![MenuItem::action(t("About Mado"), About)];
    // A store keeps its copy current itself.
    if !update::from_store() {
        app_items.push(MenuItem::action(t("Check for Updates…"), CheckUpdates));
    }
    app_items.extend([MenuItem::separator(), MenuItem::action(t("Settings…"), OpenSettings), MenuItem::separator()]);
    if mac {
        app_items.extend([MenuItem::action(t("Hide Mado"), Hide), MenuItem::action(t("Hide Others"), HideOthers), MenuItem::action(t("Show All"), ShowAll), MenuItem::separator()]);
    }
    app_items.push(MenuItem::action(t("Quit Mado"), Quit));
    vec![
        menu("Mado".into(), app_items),
        menu(t("File").into(), vec![MenuItem::action(t("Close Window"), CloseWindow)]),
        menu(
            t("Edit").into(),
            vec![
                MenuItem::os_action(t("Undo"), input::Undo, OsAction::Undo),
                MenuItem::os_action(t("Redo"), input::Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action(t("Cut"), input::Cut, OsAction::Cut),
                MenuItem::os_action(t("Copy"), input::Copy, OsAction::Copy),
                MenuItem::os_action(t("Paste"), input::Paste, OsAction::Paste),
                MenuItem::os_action(t("Select All"), input::SelectAll, OsAction::SelectAll),
            ],
        ),
        menu(t("Window").into(), vec![MenuItem::action(t("Minimize"), Minimize), MenuItem::action(t("Zoom"), Zoom)]),
        menu(t("Help").into(), vec![MenuItem::action(t("Release Notes"), ReleaseNotes), MenuItem::action(t("Report a Problem…"), ReportProblem)]),
    ]
}

/// The app's menus set, and two of them marked as the system's: the Window
/// menu, so macOS puts Move & Resize in it and Mado's own window moves by
/// them as any app's does (`sys::mark_windows_menu`), and Help, which has a
/// search of every menu.
pub(crate) fn set_app_menus(cx: &mut App) {
    cx.set_menus(app_menus());
    sys::mark_windows_menu(t("Window"));
    sys::mark_help_menu(t("Help"));
}

fn with_active_window(cx: &mut App, f: impl FnOnce(&mut Window) + 'static) {
    let Some(w) = cx.active_window() else { return };
    cx.defer(move |cx| {
        w.update(cx, |_, window, _| f(window)).ok();
    });
}

/// For a script: its steps, `;` between, 400 ms apart where no `wait=<ms>`
/// follows one (`docs/probing.md`): `shot=<path>` a picture there and then of
/// the settings and `footprint=<path>` of the footprint, `click:<x>,<y>` a
/// press and its release a few frames on, and what `settings::drive` and
/// `Mado::go` have.
async fn play(steps: &str, cx: &mut AsyncApp) {
    use std::time::Duration;
    let steps: Vec<&str> = steps.split(';').filter(|s| !s.is_empty()).collect();
    let wait = |s: &str| s.strip_prefix("wait=").and_then(|ms| ms.parse().ok()).map(Duration::from_millis);
    for (i, step) in steps.iter().enumerate() {
        if let Some(wait) = wait(step) {
            cx.background_executor().timer(wait).await;
            continue;
        }
        if let Some(at) = step.strip_prefix("click:") {
            for half in ["down", "up"] {
                cx.update(|cx| settings::drive(&format!("{half}:{at}"), cx));
                cx.background_executor().timer(Duration::from_millis(60)).await;
            }
        } else if let Some(path) = step.strip_prefix("shot=") {
            cx.update(|cx| shoot(std::path::Path::new(path), cx));
        } else if let Some(path) = step.strip_prefix("footprint=") {
            if let Err(e) = sys::shoot_footprint(std::path::Path::new(path)) {
                eprintln!("mado: {e}");
            }
        } else {
            cx.update(|cx| {
                if !settings::drive(step, cx) {
                    mado::get(cx).update(cx, |m, cx| m.go(step, cx));
                }
            });
        }
        if steps.get(i + 1).is_none_or(|next| wait(next).is_none()) {
            cx.background_executor().timer(Duration::from_millis(400)).await;
        }
    }
}

/// A picture of the settings, for a script.
fn shoot(path: &std::path::Path, cx: &mut App) {
    let shot = match mado::get(cx).read(cx).settings {
        Some(h) => h.update(cx, |_, w, _| sys::shoot_window(w, path)).unwrap_or_else(|e| Err(e.to_string())),
        None => Err("the settings are not open".into()),
    };
    if let Err(e) = shot {
        eprintln!("mado: {}: {e}", path.display());
    }
}

fn main() {
    // Velopack's installer runs the app with a hook to answer before
    // anything else.
    #[cfg(windows)]
    velopack::VelopackApp::build().run();
    sys::limit_waits();
    // A run a script drives leaves the person's clipboard alone.
    if sys::probe() {
        // SAFETY: nothing else has been started that reads the environment.
        unsafe { std::env::set_var("GPUI_OWN_PASTEBOARD", "1") };
    }
    let mut app = gpui_platform::application().with_assets(assets::Assets);
    if sys::behind() {
        // Not in the Dock for a moment either, as gpui starts.
        app = app.with_windowing(WindowingRequest::Headless);
    }
    // Opened again from Finder or Spotlight while running: the settings,
    // which is the way back to them with the menu bar item hidden.
    app.on_reopen(|cx| {
        if cx.try_global::<mado::Global_>().is_some() {
            let m = mado::get(cx);
            m.update(cx, |m, cx| m.open_settings(None, cx));
        }
    });
    app.run(move |cx: &mut App| {
        gpui_component::init(cx);
        gpui_component::tooltip::set_label(|text, window, cx| widgets::tip(text, window, cx));
        sys::hover_only_in_sight();
        sys::install_dock_icon();
        sys::stay_in_menu_bar();
        sys::stay_behind();
        let cfg = mado_core::config::Config::load();
        i18n::set(&i18n::chosen(&cfg.app.language));
        fonts::install(cx);
        look::install(cx);
        look::apply(&cfg.app.appearance, None, cx);

        // A copy with a home of its own is a script's: it holds no
        // shortcut, has no menu bar item and ends no other copy. Two that
        // held the shortcuts would each take them, so a copy opened while
        // another runs ends it, and the one opened last stays.
        let probe = sys::probe();
        if !probe {
            sys::end_other_copies();
        }
        let model = cx.new(Mado::new);
        cx.set_global(mado::Global_(model.clone()));

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_action(|_: &CloseWindow, cx| with_active_window(cx, |w| w.remove_window()));
        cx.on_action(|_: &Minimize, cx| with_active_window(cx, |w| w.minimize_window()));
        cx.on_action(|_: &Zoom, cx| with_active_window(cx, |w| w.zoom_window()));
        cx.on_action(|_: &About, cx| mado::get(cx).update(cx, |m, cx| m.open_settings(Some("about"), cx)));
        cx.on_action(|_: &CheckUpdates, cx| mado::get(cx).update(cx, |m, cx| m.show_updates(cx)));
        cx.on_action(|_: &ReleaseNotes, cx| mado::get(cx).update(cx, |m, cx| m.open(&update::release_page(update::current_version()), cx)));
        cx.on_action(|_: &ReportProblem, cx| mado::get(cx).update(cx, |m, cx| m.open(&format!("{}/issues", update::repo_page()), cx)));
        // A window half way to its place is let get there.
        cx.on_app_quit(|_| {
            sys::finish_moves();
            async {}
        })
        .detach();
        cx.background_executor().spawn(async { sys::put_back() }).detach();
        cx.on_action(|_: &Hide, cx| cx.hide());
        // The other apps are not for a copy out of the person's way to touch.
        if !sys::behind() {
            cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
            cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        }
        cx.on_action(|_: &OpenSettings, cx| {
            let m = mado::get(cx);
            m.update(cx, |m, cx| m.open_settings(None, cx));
        });
        cx.bind_keys(key_bindings());
        set_app_menus(cx);

        // The settings closed by any way (its button, ⌘W, Escape): out of
        // the Dock. `on_window_should_close` is not asked by ⌘W.
        cx.on_window_closed(|cx, id| {
            let m = mado::get(cx);
            let ours = m.read(cx).settings.is_some_and(|h| h.window_id() == id);
            if ours {
                m.update(cx, |m, cx| m.settings_closed(cx));
            }
        })
        .detach();

        if !probe {
            // The shortcuts: each press and each release, by its action's
            // place in the list.
            if let Some(mut presses) = sys::install_hotkeys() {
                let m = model.clone();
                cx.spawn(async move |cx| {
                    use futures::StreamExt as _;
                    while let Some((n, down)) = presses.next().await {
                        let Some(action) = Action::ALL.get(n as usize).copied() else { continue };
                        let _ = m.update(cx, |m, cx| if down { m.pressed(action, cx) } else { m.let_go(Some(action)) });
                    }
                })
                .detach();
            }
            model.update(cx, |m, _| m.apply_shortcuts());

            // The menu bar item: one click opens the settings, the other
            // shows its menu of the actions.
            let (swap, shown) = (cfg.menu_bar.swap, cfg.menu_bar.shown);
            if let Some(mut picks) = sys::install_menu_bar(swap, shown) {
                let m = model.clone();
                cx.spawn(async move |cx| {
                    use futures::StreamExt as _;
                    while let Some(pick) = picks.next().await {
                        let _ = m.update(cx, |m, cx| match pick {
                            sys::MenuPick::Line(key) => m.menu_pick(&key, cx),
                            sys::MenuPick::Settings => m.open_settings(None, cx),
                        });
                    }
                })
                .detach();
            }

            // The app in front, for Ignore and the menu's line naming it.
            let (now, mut fronts) = sys::front_apps();
            model.update(cx, |m, cx| {
                if let Some(now) = now {
                    m.front_changed(now, cx);
                }
            });
            let m = model.clone();
            cx.spawn(async move |cx| {
                use futures::StreamExt as _;
                while let Some(front) = fronts.next().await {
                    let _ = m.update(cx, |m, cx| m.front_changed(front, cx));
                }
            })
            .detach();
        }
        // Drags to the snap areas, watched off the main thread; the
        // footprint is drawn here. A probe's come from its script.
        let state = model.read(cx).snap.clone();
        let mut footprints = sys::install_snapping(state);
        cx.spawn(async move |_| {
            use futures::StreamExt as _;
            while let Some(news) = footprints.next().await {
                sys::footprint(news);
            }
        })
        .detach();
        model.update(cx, |m, _| m.sync());

        // The keys pressed while a shortcut is recorded.
        let mut pressed = sys::install_key_watch();
        let m = model.clone();
        cx.spawn(async move |cx| {
            use futures::StreamExt as _;
            while let Some((flags, key)) = pressed.next().await {
                let _ = m.update(cx, |m, cx| m.recorded(flags, key, cx));
            }
        })
        .detach();

        // Accessibility given or taken in System Settings, while Mado runs.
        let mut trust = sys::trust_changes();
        let m = model.clone();
        cx.spawn(async move |cx| {
            use futures::StreamExt as _;
            while trust.next().await.is_some() {
                let _ = m.update(cx, |m, cx| m.check_trust_soon(cx));
            }
        })
        .detach();

        // macOS's own tiling turned on or off, wherever it is.
        let mut tiling = sys::tiling_changes();
        let m = model.clone();
        cx.spawn(async move |cx| {
            use futures::StreamExt as _;
            while tiling.next().await.is_some() {
                let _ = m.update(cx, |m, cx| m.check_system_tiling(cx));
            }
        })
        .detach();

        // For a script: a section of the settings, steps, a picture.
        let section = std::env::var("MADO_SETTINGS").ok();
        let go = std::env::var("MADO_GO").ok();
        let shot = std::env::var_os("MADO_SHOT").filter(|p| !p.is_empty());
        let first_launch = !ui_state::UiState::load().opened;
        // `MADO_ONLY` alone: moves tried on that app's window, with no window
        // of Mado's own open.
        let moves = probe && section.is_none() && shot.is_none() && std::env::var_os("MADO_ONLY").is_some();
        if !moves && (section.is_some() || go.is_some() || shot.is_some() || first_launch || !cfg!(target_os = "macos")) {
            // The first launch shows the settings, where Accessibility is
            // allowed; later ones start in the menu bar.
            if first_launch && !probe {
                let mut ui = ui_state::UiState::load();
                ui.opened = true;
                ui.save();
            }
            model.update(cx, |m, cx| m.open_settings(section.as_deref().map(settings::section_named), cx));
        }
        if go.is_some() || shot.is_some() {
            // `MADO_SHOT_WAIT` takes the picture that long after the steps
            // (7000 shows a note gone).
            let quits = moves || shot.is_some();
            let wait = std::env::var("MADO_SHOT_WAIT").ok().and_then(|w| w.parse().ok()).unwrap_or(700);
            cx.spawn(async move |cx| {
                cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
                play(&go.unwrap_or_default(), cx).await;
                if let Some(path) = shot {
                    cx.background_executor().timer(std::time::Duration::from_millis(wait)).await;
                    cx.update(|cx| shoot(std::path::Path::new(&path), cx));
                }
                if quits {
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        }
    });
}
