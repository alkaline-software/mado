//! The Accessibility API and the few CoreFoundation calls around it,
//! declared by hand: the crates that wrap them pull in far more than the
//! calls used here.
//!
//! CoreFoundation strings and arrays are the same objects as Foundation's
//! (toll-free bridged), so a value read here is looked at as an
//! `NSString` or `NSArray` rather than through CF's own getters. CF
//! objects may be used from any thread, and every call here runs off the
//! main thread: each is a question to another app.

use std::ffi::c_void;

use objc2_foundation::{NSArray, NSNumber, NSString};

pub type Ref = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CGSize {
    w: f64,
    h: f64,
}

const VALUE_POINT: u32 = 1;
const VALUE_SIZE: u32 = 2;

/// What the system answers an app that Accessibility has not been given.
pub const API_DISABLED: i32 = -25211;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: Ref) -> bool;
    static kAXTrustedCheckOptionPrompt: Ref;
    fn AXUIElementCreateSystemWide() -> Ref;
    fn AXUIElementCreateApplication(pid: i32) -> Ref;
    fn AXUIElementCopyAttributeValue(element: Ref, attribute: Ref, value: *mut Ref) -> i32;
    fn AXUIElementCopyMultipleAttributeValues(element: Ref, attributes: Ref, options: u32, values: *mut Ref) -> i32;
    fn AXUIElementSetAttributeValue(element: Ref, attribute: Ref, value: Ref) -> i32;
    fn AXUIElementSetMessagingTimeout(element: Ref, seconds: f32) -> i32;
    fn AXUIElementGetPid(element: Ref, pid: *mut i32) -> i32;
    fn AXUIElementCopyElementAtPosition(element: Ref, x: f32, y: f32, out: *mut Ref) -> i32;
    fn AXUIElementPerformAction(element: Ref, action: Ref) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> Ref;
    fn AXValueGetTypeID() -> usize;
    fn AXValueGetValue(value: Ref, kind: u32, out: *mut c_void) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRetain(r: Ref) -> Ref;
    fn CFRelease(r: Ref);
    fn CFHash(r: Ref) -> usize;
    fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: isize, key_cb: Ref, value_cb: Ref) -> Ref;
    fn CFBooleanGetValue(b: Ref) -> bool;
    fn CFGetTypeID(r: Ref) -> usize;
    fn CFBooleanGetTypeID() -> usize;
    fn CFArrayGetCount(array: Ref) -> isize;
    fn CFArrayGetValueAtIndex(array: Ref, at: isize) -> Ref;
    fn CFArrayGetTypeID() -> usize;
    fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
    fn CFNumberGetValue(number: Ref, kind: isize, out: *mut c_void) -> bool;
    static kCFBooleanTrue: Ref;
    static kCFBooleanFalse: Ref;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> Ref;
}

/// `kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements`.
const ON_SCREEN: u32 = (1 << 0) | (1 << 4);
/// `kCFNumberDoubleType`.
const NUMBER_DOUBLE: isize = 13;

extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const std::ffi::c_char) -> *mut c_void;
}

/// Whether the system lets Mado read and move other apps' windows. It is
/// asked by doing it: the Dock, which always runs and is never Mado, is
/// asked its role, and a refusal for want of Accessibility says no. Never
/// the app in front: with Mado's settings in front, Mado answered its own
/// question and said yes without the grant. `AXIsProcessTrusted` answers a
/// running process with what it was at launch, so a grant made while Mado
/// runs would go unseen; it decides only when the question says neither.
pub fn trusted() -> bool {
    use objc2_app_kit::NSRunningApplication;
    let dock = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str("com.apple.dock")).iter().map(|a| a.processIdentifier()).find(|&pid| pid > 0);
    let Some(pid) = dock else { return unsafe { AXIsProcessTrusted() } };
    let app = unsafe { AXUIElementCreateApplication(pid) };
    if app.is_null() {
        return unsafe { AXIsProcessTrusted() };
    }
    let attr = NSString::from_str("AXRole");
    let mut out: Ref = std::ptr::null_mut();
    let err = unsafe { AXUIElementCopyAttributeValue(app, as_ref(&attr), &mut out) };
    unsafe {
        if !out.is_null() {
            CFRelease(out);
        }
        CFRelease(app);
    }
    match err {
        0 => true,
        API_DISABLED => false,
        _ => unsafe { AXIsProcessTrusted() },
    }
}

/// The system's own question, which puts Mado in Accessibility's list
/// and offers to open it there.
pub fn ask_trust() {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let options = CFDictionaryCreate(std::ptr::null_mut(), keys.as_ptr(), values.as_ptr(), 1, &kCFTypeDictionaryKeyCallBacks as *const c_void as Ref, &kCFTypeDictionaryValueCallBacks as *const c_void as Ref);
        AXIsProcessTrustedWithOptions(options);
        CFRelease(options);
    }
}

/// How long any question to any app may take, set once for the process.
/// A timeout set on one app's element covers that element alone; its
/// windows would wait the system's six seconds on an app that hangs.
pub fn limit_waits() {
    unsafe {
        let all = AXUIElementCreateSystemWide();
        if !all.is_null() {
            AXUIElementSetMessagingTimeout(all, TIMEOUT);
            CFRelease(all);
        }
    }
}

const TIMEOUT: f32 = 0.25;

/// A window as the window server has it: its app, its number and its frame.
struct Shown {
    pid: i32,
    id: u64,
    frame: mado_core::layout::Rect,
}

/// The windows on screen in the Space shown, front to back, as the
/// window server lists them. Only an app's own windows (layer 0) that can
/// be seen, not the menu bar, the Dock or a panel floating over them. It
/// asks the window server, not the apps, and answers at once.
fn shown() -> Vec<Shown> {
    let list = unsafe { CGWindowListCopyWindowInfo(ON_SCREEN, 0) };
    if list.is_null() {
        return Vec::new();
    }
    let list = Value(list);
    let number = |dict: Ref, key: &str| -> Option<f64> {
        let k = NSString::from_str(key);
        let v = unsafe { CFDictionaryGetValue(dict, as_ref(&k)) };
        let mut out = 0f64;
        (!v.is_null() && unsafe { CFNumberGetValue(v, NUMBER_DOUBLE, &mut out as *mut f64 as *mut c_void) }).then_some(out)
    };
    let bounds_key = NSString::from_str("kCGWindowBounds");
    let n = unsafe { CFArrayGetCount(list.0) };
    (0..n)
        .filter_map(|i| {
            let dict = unsafe { CFArrayGetValueAtIndex(list.0, i) };
            if number(dict, "kCGWindowLayer") != Some(0.) || !number(dict, "kCGWindowAlpha").is_some_and(|a| a > 0.) {
                return None;
            }
            let b = unsafe { CFDictionaryGetValue(dict, as_ref(&bounds_key)) };
            if b.is_null() {
                return None;
            }
            let frame = mado_core::layout::Rect::new(number(b, "X")?, number(b, "Y")?, number(b, "Width")?, number(b, "Height")?);
            Some(Shown { pid: number(dict, "kCGWindowOwnerPID")? as i32, id: number(dict, "kCGWindowNumber")? as u64, frame })
        })
        .collect()
}

/// Each window on screen's app and number, front to back.
pub fn windows_on_screen() -> Vec<(i32, u64)> {
    shown().into_iter().map(|w| (w.pid, w.id)).collect()
}

/// The window the window server shows topmost at a point, in the
/// Accessibility API's points: its app and number. This is the window a
/// press there drags; Accessibility's own hit test asks the apps, and
/// one that does not answer for the point gives the window under it. A
/// probe's press goes through every window it may not move, since its app
/// stands behind the person's work.
pub fn window_under(x: f64, y: f64) -> Option<(i32, u64)> {
    let inside = |f: &mado_core::layout::Rect| x >= f.x && x < f.right() && y >= f.y && y < f.bottom();
    let only = super::probe().then(super::apps::only);
    shown().into_iter().find(|w| only.is_none_or(|pid| pid == Some(w.pid)) && inside(&w.frame)).map(|w| (w.pid, w.id))
}

/// Where an app's frontmost window is on screen, asking the app nothing.
pub fn frame_on_screen(pid: i32) -> Option<mado_core::layout::Rect> {
    shown().into_iter().find(|w| w.pid == pid).map(|w| w.frame)
}

/// What an element said to several questions asked as one (`Element::values`), by their places.
pub struct Said(Option<Value>);

impl Said {
    /// Whether it answered at all: an app that is busy may not in time.
    pub fn answered(&self) -> bool {
        self.0.is_some()
    }

    /// Held by the list: no longer than it.
    fn at(&self, i: usize) -> Option<Ref> {
        let all = self.0.as_ref()?;
        if i as isize >= unsafe { CFArrayGetCount(all.0) } {
            return None;
        }
        Some(unsafe { CFArrayGetValueAtIndex(all.0, i as isize) }).filter(|r| !r.is_null())
    }

    pub fn string(&self, i: usize) -> Option<String> {
        string(self.at(i)?)
    }

    pub fn bool(&self, i: usize) -> Option<bool> {
        bool(self.at(i)?)
    }

    pub fn number(&self, i: usize) -> Option<f64> {
        number(self.at(i)?)
    }

    pub fn elements(&self, i: usize) -> Vec<Element> {
        self.at(i).map(elements).unwrap_or_default()
    }

    /// The frame of a window asked for its `AXPosition` and `AXSize`, at these places. One with no answer is another kind of value there, an error, and gives no frame.
    pub fn frame(&self, position: usize, size: usize) -> Option<mado_core::layout::Rect> {
        let ((x, y), (w, h)) = (point(self.at(position)?)?, extent(self.at(size)?)?);
        Some(mado_core::layout::Rect::new(x, y, w, h))
    }
}

fn string(v: Ref) -> Option<String> {
    let obj = unsafe { &*(v as *const objc2::runtime::AnyObject) };
    obj.downcast_ref::<NSString>().map(|s| s.to_string())
}

fn bool(v: Ref) -> Option<bool> {
    unsafe {
        if CFGetTypeID(v) == CFBooleanGetTypeID() {
            return Some(CFBooleanGetValue(v));
        }
    }
    let obj = unsafe { &*(v as *const objc2::runtime::AnyObject) };
    obj.downcast_ref::<NSNumber>().map(|n| n.boolValue())
}

fn number(v: Ref) -> Option<f64> {
    let obj = unsafe { &*(v as *const objc2::runtime::AnyObject) };
    obj.downcast_ref::<NSNumber>().map(|n| n.doubleValue())
}

fn elements(v: Ref) -> Vec<Element> {
    if unsafe { CFGetTypeID(v) } != unsafe { CFArrayGetTypeID() } {
        return Vec::new();
    }
    let n = unsafe { CFArrayGetCount(v) };
    (0..n)
        .filter_map(|i| {
            let r = unsafe { CFArrayGetValueAtIndex(v, i) };
            (!r.is_null()).then(|| {
                unsafe { AXUIElementSetMessagingTimeout(r, TIMEOUT) };
                Element(unsafe { CFRetain(r) })
            })
        })
        .collect()
}

fn point(v: Ref) -> Option<(f64, f64)> {
    let mut p = CGPoint::default();
    (unsafe { CFGetTypeID(v) == AXValueGetTypeID() && AXValueGetValue(v, VALUE_POINT, &mut p as *mut CGPoint as *mut c_void) }).then_some((p.x, p.y))
}

fn extent(v: Ref) -> Option<(f64, f64)> {
    let mut s = CGSize::default();
    (unsafe { CFGetTypeID(v) == AXValueGetTypeID() && AXValueGetValue(v, VALUE_SIZE, &mut s as *mut CGSize as *mut c_void) }).then_some((s.w, s.h))
}

/// An owned reference to an Accessibility element: an app or a window.
pub struct Element(Ref);

unsafe impl Send for Element {}
unsafe impl Sync for Element {}

impl Drop for Element {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

/// A value an attribute holds, released when dropped.
struct Value(Ref);

impl Drop for Value {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

fn as_ref(s: &NSString) -> Ref {
    s as *const NSString as Ref
}

/// The window server's number for a window, by the private call every
/// window manager on the Mac uses, looked up by name so a macOS without
/// it loses the number and nothing else.
type GetWindow = unsafe extern "C" fn(Ref, *mut u32) -> i32;

fn get_window() -> Option<GetWindow> {
    static FOUND: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let at = *FOUND.get_or_init(|| unsafe { dlsym(-2isize as *mut c_void, c"_AXUIElementGetWindow".as_ptr()) as usize });
    (at != 0).then(|| unsafe { std::mem::transmute::<usize, GetWindow>(at) })
}

impl Element {
    /// The whole system, through which the app in front is found.
    pub fn system() -> Option<Element> {
        let r = unsafe { AXUIElementCreateSystemWide() };
        (!r.is_null()).then(|| Element(r))
    }

    /// The app with this process id; every question to it gives up after
    /// a quarter of a second.
    pub fn app(pid: i32) -> Option<Element> {
        let r = unsafe { AXUIElementCreateApplication(pid) };
        if r.is_null() {
            return None;
        }
        unsafe { AXUIElementSetMessagingTimeout(r, TIMEOUT) };
        Some(Element(r))
    }

    /// The window under a point of the screen, in the API's points: the
    /// element there, or the window it belongs to.
    pub fn window_at(x: f64, y: f64) -> Option<Element> {
        let system = Element::system()?;
        let mut out: Ref = std::ptr::null_mut();
        let err = unsafe { AXUIElementCopyElementAtPosition(system.0, x as f32, y as f32, &mut out) };
        if err != 0 || out.is_null() {
            return None;
        }
        unsafe { AXUIElementSetMessagingTimeout(out, TIMEOUT) };
        let el = Element(out);
        if el.string("AXRole").as_deref() == Some("AXWindow") {
            return Some(el);
        }
        el.element("AXWindow").ok()
    }

    fn copy(&self, attribute: &str) -> Result<Value, i32> {
        let attr = NSString::from_str(attribute);
        let mut out: Ref = std::ptr::null_mut();
        let err = unsafe { AXUIElementCopyAttributeValue(self.0, as_ref(&attr), &mut out) };
        if err == 0 && !out.is_null() {
            Ok(Value(out))
        } else {
            Err(err)
        }
    }

    /// The element an attribute names (an app's focused window), or the
    /// system's error.
    pub fn element(&self, attribute: &str) -> Result<Element, i32> {
        let v = self.copy(attribute)?;
        let r = v.0;
        std::mem::forget(v);
        unsafe { AXUIElementSetMessagingTimeout(r, TIMEOUT) };
        Ok(Element(r))
    }

    /// An app's windows, the minimized and those of other Spaces among
    /// them when the app lists them.
    pub fn windows(&self) -> Vec<Element> {
        self.list("AXWindows")
    }

    fn list(&self, attribute: &str) -> Vec<Element> {
        self.copy(attribute).map(|v| elements(v.0)).unwrap_or_default()
    }

    /// Several attributes in one question. Each is a trip to the app and back: a window's place and size were two, a menu's item four. One the app has no answer for is nothing here, as asked alone.
    pub fn values<const N: usize>(&self, attributes: [&str; N]) -> Said {
        let names = NSArray::from_retained_slice(&attributes.map(NSString::from_str));
        let mut out: Ref = std::ptr::null_mut();
        let err = unsafe { AXUIElementCopyMultipleAttributeValues(self.0, objc2::rc::Retained::as_ptr(&names) as Ref, 0, &mut out) };
        Said((err == 0 && !out.is_null()).then(|| Value(out)))
    }

    pub fn string(&self, attribute: &str) -> Option<String> {
        string(self.copy(attribute).ok()?.0)
    }

    pub fn bool(&self, attribute: &str) -> Option<bool> {
        bool(self.copy(attribute).ok()?.0)
    }

    /// The element pressed, as a click on it: a menu's item chosen.
    pub fn press(&self) -> bool {
        let action = NSString::from_str("AXPress");
        unsafe { AXUIElementPerformAction(self.0, as_ref(&action)) == 0 }
    }

    pub fn set_bool(&self, attribute: &str, value: bool) -> bool {
        let attr = NSString::from_str(attribute);
        let v = unsafe { if value { kCFBooleanTrue } else { kCFBooleanFalse } };
        unsafe { AXUIElementSetAttributeValue(self.0, as_ref(&attr), v) == 0 }
    }

    /// Where a window is and how big, in the API's points, if it says.
    pub fn frame(&self) -> Option<mado_core::layout::Rect> {
        self.values(["AXPosition", "AXSize"]).frame(0, 1)
    }

    pub fn set_position(&self, x: f64, y: f64) -> bool {
        let p = CGPoint { x, y };
        self.set_value("AXPosition", unsafe { AXValueCreate(VALUE_POINT, &p as *const CGPoint as *const c_void) })
    }

    pub fn set_size(&self, w: f64, h: f64) -> bool {
        let s = CGSize { w, h };
        self.set_value("AXSize", unsafe { AXValueCreate(VALUE_SIZE, &s as *const CGSize as *const c_void) })
    }

    fn set_value(&self, attribute: &str, value: Ref) -> bool {
        if value.is_null() {
            return false;
        }
        let attr = NSString::from_str(attribute);
        let ok = unsafe { AXUIElementSetAttributeValue(self.0, as_ref(&attr), value) == 0 };
        unsafe { CFRelease(value) };
        ok
    }

    pub fn pid(&self) -> Option<i32> {
        let mut pid = 0;
        (unsafe { AXUIElementGetPid(self.0, &mut pid) } == 0).then_some(pid)
    }

    /// What Mado knows a window by between presses: the window server's
    /// number, else the element's own hash with its app's process id.
    pub fn window_id(&self) -> u64 {
        if let Some(f) = get_window() {
            let mut id = 0u32;
            if unsafe { f(self.0, &mut id) } == 0 && id != 0 {
                return id as u64;
            }
        }
        let pid = self.pid().unwrap_or(0) as u64;
        (pid << 32) | (unsafe { CFHash(self.0) } as u64 & 0xFFFF_FFFF) | (1 << 63)
    }
}

impl Clone for Element {
    fn clone(&self) -> Self {
        Element(unsafe { CFRetain(self.0) })
    }
}
