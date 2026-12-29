//! macOS's own tiling by dragging, as Desktop & Dock's two switches have it:
//! whether it is on, and a word each time one of them is turned.

use futures::channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, AllocAnyThread as _, DefinedClass as _};
use objc2_foundation::{NSDictionary, NSKeyValueObservingOptions, NSObject, NSObjectNSKeyValueObserverRegistration as _, NSProcessInfo, NSString, NSUserDefaults};

/// Where the window manager keeps its settings. A probe's script may name
/// another place (`MADO_WINDOW_MANAGER`), and turn the switches there: these
/// are the person's.
fn place() -> String {
    std::env::var("MADO_WINDOW_MANAGER").ok().filter(|_| super::probe()).unwrap_or_else(|| "com.apple.WindowManager".into())
}
/// To a side of the screen, and to the menu bar.
const SWITCHES: [&str; 2] = ["EnableTilingByEdgeDrag", "EnableTopTilingByEdgeDrag"];

fn suite(name: &str) -> Option<Retained<NSUserDefaults>> {
    NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(name)))
}

/// Whether either is on: one never touched is. None before macOS 15, which
/// has no such tiling.
pub fn on() -> Option<bool> {
    if NSProcessInfo::processInfo().operatingSystemVersion().majorVersion < 15 {
        return None;
    }
    let settings = suite(&place())?;
    Some(SWITCHES.into_iter().any(|key| {
        let key = NSString::from_str(key);
        settings.objectForKey(&key).is_none() || settings.boolForKey(&key)
    }))
}

define_class!(
    // Told of each change by the system.
    #[unsafe(super(NSObject))]
    #[name = "MadoSettingWatch"]
    #[ivars = UnboundedSender<()>]
    struct Watch;

    impl Watch {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn changed(&self, _key: Option<&NSString>, _of: Option<&AnyObject>, _change: Option<&NSDictionary>, _context: *mut std::ffi::c_void) {
            let _ = self.ivars().unbounded_send(());
        }
    }
);

/// A message each time one of the two is turned, in System Settings or
/// anywhere else, for the app's life. The system tells an observer of an app's
/// settings of what another writes there, by the main thread's run loop, so
/// nothing asks over and over. On the main thread.
pub fn changes() -> UnboundedReceiver<()> {
    let (tx, rx) = unbounded();
    let Some(settings) = suite(&place()) else { return rx };
    let watch = Watch::alloc().set_ivars(tx);
    let watch: Retained<Watch> = unsafe { msg_send![super(watch), init] };
    for key in SWITCHES {
        unsafe { settings.addObserver_forKeyPath_options_context(&watch, &NSString::from_str(key), NSKeyValueObservingOptions::empty(), std::ptr::null_mut()) };
    }
    // Kept for the app's life.
    std::mem::forget((settings, watch));
    rx
}
