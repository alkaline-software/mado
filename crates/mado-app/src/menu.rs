//! The list a field of Settings drops: the languages, one of them chosen,
//! and the apps to ignore, each on or off. A small card under its field,
//! or over it where there is more room, its right edge on the field's, over
//! a clear layer any press puts away.
//!
//! It fades in over `MENU_IN` and out over `MENU_OUT`, where it stands, both off its own clock
//! on the card itself, so a row keeps its id from coming to going. It has the
//! keyboard while it is open (`struck`). One longer than its room ends at a
//! whole row and scrolls.

use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{h_flex, v_flex, ActiveTheme as _, Icon, Sizable as _};

use crate::scroll::{rows_in_sight, show_row, Scrollers};
use crate::widgets::{chosen, float_shadow_at, hover_layer, lift, mix, next_frame, press_off, run, swallow_click, told, MENU_IN, MENU_OUT};

/// What stands before a row's words.
#[derive(Clone)]
pub enum Sign {
    Icon(&'static str),
    /// A flag, a picture in its own colors.
    Flag(&'static str),
    /// Another app's own icon.
    App(Option<Arc<Image>>),
}

#[derive(Clone)]
pub struct Entry {
    pub id: SharedString,
    pub sign: Sign,
    pub label: SharedString,
    pub chosen: bool,
    /// A line stands over it: it begins another kind. In a list short enough to be seen whole.
    pub apart: bool,
}

pub struct Menu {
    pub what: &'static str,
    /// The field it drops from, where it was as it was pressed, and what keeps to it since.
    under: Bounds<Pixels>,
    hung: Hung,
    pub entries: Vec<Entry>,
    /// Its rows are on or off each by itself, and a press on one leaves it open.
    pub ticks: bool,
    /// The row the pointer or the arrows are on.
    lit: Option<usize>,
    scroll: ScrollHandle,
    /// When it was first drawn.
    born: Cell<Option<Instant>>,
}

/// The menu open, and the one going out.
#[derive(Default)]
pub struct Menus {
    pub open: Option<Menu>,
    gone: Option<(Menu, Instant)>,
}

const ROW_H: f32 = 30.;
const GAP: f32 = 2.;
const PAD: f32 = 5.;
/// The least a card is wide: one of a narrow field reaches out to its left.
const LEAST: f32 = 160.;
/// What a line between two kinds takes, with its air.
const RULE: f32 = 9.;
/// Between the field and the card, and the least between the card and the window's edge.
const OFF: f32 = 6.;
const EDGE: f32 = 12.;
/// The most rows of a long list in sight at once.
const MOST: usize = 9;

/// What a key does to a menu.
#[derive(Debug, PartialEq, Eq)]
pub enum Struck {
    To(usize),
    Pick(usize),
    Close,
    /// Nothing, and nothing under the menu hears it.
    Nothing,
    /// Not the menu's: a shortcut with ⌘.
    Past,
}

/// The arrows go along the rows and round, a letter goes to the next that
/// begins with it, Return and Space take the one lit, Escape puts the menu
/// away.
pub fn struck(entries: &[Entry], lit: Option<usize>, key: &Keystroke) -> Struck {
    let m = &key.modifiers;
    let n = entries.len();
    if m.platform || m.control || m.function || n == 0 {
        return if key.key == "escape" { Struck::Close } else { Struck::Past };
    }
    match key.key.as_str() {
        "escape" => Struck::Close,
        "down" => Struck::To(lit.map_or(0, |i| (i + 1) % n)),
        "up" => Struck::To(lit.map_or(n - 1, |i| (i + n - 1) % n)),
        "home" => Struck::To(0),
        "end" => Struck::To(n - 1),
        "enter" | "space" => lit.map_or(Struck::Nothing, Struck::Pick),
        k if k.chars().count() == 1 => {
            let from = lit.map_or(0, |i| i + 1);
            let begins = |i: &usize| entries[*i].label.to_lowercase().starts_with(k);
            (0..n).map(|by| (from + by) % n).find(begins).map_or(Struck::Nothing, Struck::To)
        }
        _ => Struck::Nothing,
    }
}

impl Menus {
    pub fn show(&mut self, what: &'static str, under: Bounds<Pixels>, ticks: bool, entries: Vec<Entry>) {
        self.gone = None;
        self.open = Some(Menu { what, under, hung: Hung::default(), entries, ticks, lit: None, scroll: ScrollHandle::new(), born: Cell::default() });
    }

    pub fn is_open(&self, what: &str) -> bool {
        self.open.as_ref().is_some_and(|m| m.what == what)
    }

    /// The row lit; by a key, it is brought into sight.
    pub fn light(&mut self, to: Option<usize>, by_key: bool) -> bool {
        let Some(m) = &mut self.open else { return false };
        if by_key {
            if let Some(i) = to {
                show_row(&m.scroll, 0., ROW_H + GAP, i);
            }
        }
        std::mem::replace(&mut m.lit, to) != to
    }

    pub fn lit(&self) -> Option<usize> {
        self.open.as_ref()?.lit
    }

    /// Put away, kept for its going.
    pub fn close<V: 'static>(&mut self, cx: &mut Context<V>) {
        let Some(m) = self.open.take() else { return };
        self.gone = Some((m, Instant::now()));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MENU_OUT + Duration::from_millis(20)).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
        cx.notify();
    }

    /// What to draw over the view: the open menu, or the one going out.
    pub fn render<V: 'static>(&self, on: Answers<V>, scrollers: &Scrollers, window: &Window, cx: &mut Context<V>) -> Option<AnyElement> {
        if let Some(m) = &self.open {
            scrollers.name_over(&m.scroll);
            return Some(card(m, None, on, window, cx));
        }
        let (m, at) = self.gone.as_ref()?;
        run(*at, MENU_OUT).1.then(|| card(m, Some(*at), on, window, cx))
    }
}

/// What the view does with a menu: a row taken, the pointer on one or on
/// none, a press off the card.
pub struct Answers<V> {
    pub pick: fn(&mut V, usize, &mut Window, &mut Context<V>),
    pub light: fn(&mut V, Option<usize>, &mut Context<V>),
    pub close: fn(&mut V, &mut Window, &mut Context<V>),
}

fn card<V: 'static>(m: &Menu, going: Option<Instant>, on: Answers<V>, window: &Window, cx: &mut Context<V>) -> AnyElement {
    let theme = cx.theme().clone();
    let dark = theme.mode.is_dark();
    // In the dark appearance the palette's hover is a shade off the card and
    // cannot be seen: a wash of the ink is.
    let (wash, held) = if dark { (theme.foreground.opacity(0.11), theme.foreground.opacity(0.06)) } else { (theme.list_hover, theme.muted) };
    let Answers { pick, light, close } = on;
    let row = |i: usize, cx: &mut Context<V>| {
        let e = &m.entries[i];
        let key = format!("menu-{}-{}", m.what, e.id);
        let ground = mix(if e.chosen && !m.ticks { held } else { transparent_black() }, wash, chosen(&key, m.lit == Some(i)));
        let ticked = chosen(&format!("{key}-tick"), e.chosen);
        h_flex()
            .id(ElementId::Name(key.clone().into()))
            .relative()
            .flex_shrink_0()
            .h(px(ROW_H))
            .px(px(10.))
            .gap(px(8.))
            .items_center()
            .rounded(px(8.))
            .cursor_pointer()
            .bg(ground)
            .child(hover_layer(key.clone()))
            .child(hover_layer(format!("{key}-tick")))
            .when(going.is_none(), |d| {
                d.on_mouse_move(cx.listener(move |this, _, _, cx| light(this, Some(i), cx))).on_click(cx.listener(move |this, _, window, cx| {
                    swallow_click(window, cx);
                    pick(this, i, window, cx)
                }))
            })
            .child(match &e.sign {
                Sign::Icon(path) => h_flex().w(px(17.)).flex_shrink_0().justify_center().child(Icon::default().path(*path).with_size(px(15.)).text_color(theme.muted_foreground)).into_any_element(),
                Sign::Flag(path) => img(*path).w(px(17.)).h(px(12.)).flex_shrink_0().into_any_element(),
                Sign::App(Some(icon)) => img(icon.clone()).size(px(17.)).flex_shrink_0().into_any_element(),
                Sign::App(None) => h_flex().w(px(17.)).flex_shrink_0().justify_center().child(Icon::default().path("icons/app-window.svg").with_size(px(15.)).text_color(theme.muted_foreground)).into_any_element(),
            })
            .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).child(e.label.clone()))
            .child(Icon::default().path("icons/check.svg").with_size(px(13.)).flex_shrink_0().text_color(theme.link).opacity(ticked))
            .into_any_element()
    };

    let n = m.entries.len();
    let under = m.hung.bounds(m.under);
    let lines = m.entries.iter().filter(|e| e.apart).count() as f32 * RULE;
    let each = ROW_H + GAP;
    // Under the field, or over it where there is more room there.
    let (above, below) = (f32::from(under.top()) - OFF - EDGE, f32::from(window.viewport_size().height - under.bottom()) - OFF - EDGE);
    let fits = |room: f32| ((room - 2. * (PAD + 1.) - lines + GAP) / each).floor().max(1.) as usize;
    let up = fits(below) < n.min(MOST) && fits(above) > fits(below);
    let shown = n.min(MOST).min(fits(if up { above } else { below }));
    let tall = shown as f32 * each - GAP + if shown == n { lines } else { 0. };
    let body = if shown < n {
        let list = rows_in_sight(&m.scroll, 0., each, GAP, n, |i| row(i, cx));
        div().relative().h(px(tall)).child(div().id("menu-rows").size_full().overflow_y_scroll().track_scroll(&m.scroll).child(list)).children(more(&m.scroll, n as f32 * each - GAP - tall, theme.popover)).vertical_scrollbar(&m.scroll).into_any_element()
    } else {
        let mut all = v_flex().gap(px(GAP));
        for i in 0..n {
            if m.entries[i].apart {
                all = all.child(div().flex_shrink_0().h(px(1.)).mx(px(6.)).my(px((RULE - 1. - GAP) / 2.)).bg(theme.border));
            }
            all = all.child(row(i, cx));
        }
        all.into_any_element()
    };

    let (t, moving) = match going {
        None => {
            let born = m.born.get().unwrap_or_else(|| {
                let now = Instant::now();
                m.born.set(Some(now));
                now
            });
            run(born, MENU_IN)
        }
        Some(gone) => {
            let (t, moving) = run(gone, MENU_OUT);
            (1. - t, moving)
        }
    };
    let wide = under.size.width.max(px(LEAST));
    let (solid, shadow) = lift(t);
    let high = tall + 2. * (PAD + 1.);
    let top = if up { f32::from(under.top()) - OFF - high } else { f32::from(under.bottom()) + OFF };
    let card = div()
        .id(ElementId::Name(format!("menu-{}", m.what).into()))
        .absolute()
        .top(px(top))
        .left(under.right() - wide)
        .w(wide)
        .p(px(PAD))
        .rounded(px(12.))
        .bg(theme.popover)
        .border_1()
        .border_color(theme.border)
        .shadow(float_shadow_at(&theme, shadow))
        .opacity(solid)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, window, cx| swallow_click(window, cx))
        .when(going.is_none(), |d| {
            d.on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if !over {
                    light(this, None, cx)
                }
            }))
        })
        .child(body)
        .when(moving, |d| d.child(next_frame()));
    let sheet = div().absolute().inset_0();
    let sheet = match going {
        None => press_off(sheet.id("menu-sheet"), cx.listener(move |this, _, window, cx| close(this, window, cx))).into_any_element(),
        Some(_) => sheet.into_any_element(),
    };
    let card = hanging(&m.hung, m.under, told(cx, close), card);
    div().absolute().inset_0().child(sheet).child(card).into_any_element()
}

/// The ground laid over the rows at an end there is more past, thinning
/// inward: a list that ends at a whole row says nothing of the rest. `most` is
/// how far it scrolls.
fn more(scroll: &ScrollHandle, most: f32, ground: Hsla) -> Vec<Div> {
    const DEEP: f32 = 22.;
    let at = -f32::from(scroll.offset().y);
    let fade = |angle: f32, by: f32| div().absolute().left_0().right_0().h(px(DEEP)).opacity((by / DEEP).clamp(0., 1.)).bg(linear_gradient(angle, linear_color_stop(ground, 0.), linear_color_stop(ground.opacity(0.), 1.)));
    vec![fade(180., at).top_0(), fade(0., most - at).bottom_0()]
}

#[cfg(test)]
mod tests {
    use super::{struck, Entry, Sign, Struck};
    use gpui::Keystroke;

    #[test]
    fn a_menu_goes_by_the_keyboard() {
        let all: Vec<Entry> = ["Calendar", "Mail", "Maps", "Zoom"].iter().map(|n| Entry { id: (*n).into(), sign: Sign::App(None), label: (*n).into(), chosen: false, apart: false }).collect();
        let press = |lit, key: &str| struck(&all, lit, &Keystroke::parse(key).unwrap());
        assert_eq!((press(None, "down"), press(Some(3), "down"), press(None, "up"), press(Some(0), "up")), (Struck::To(0), Struck::To(0), Struck::To(3), Struck::To(3)));
        assert_eq!((press(None, "m"), press(Some(1), "m"), press(Some(2), "m"), press(None, "x")), (Struck::To(1), Struck::To(2), Struck::To(1), Struck::Nothing));
        assert_eq!((press(Some(2), "enter"), press(Some(2), "space"), press(None, "enter")), (Struck::Pick(2), Struck::Pick(2), Struck::Nothing));
        assert_eq!((press(Some(2), "escape"), press(Some(2), "cmd-w"), press(None, "tab")), (Struck::Close, Struck::Past, Struck::Nothing));
    }
}
