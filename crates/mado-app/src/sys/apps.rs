//! The apps running, for the list of those to leave alone, and what is kept
//! of one while its windows move.

use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use objc2_foundation::NSString;

/// An app by its process and its bundle id: the two together are one launch
/// of it, near enough, since a process number is used again.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Named {
    pub pid: i32,
    pub id: String,
}

pub fn named(pid: i32) -> Option<Named> {
    let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(Named { pid, id: app.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default() })
}

/// The app a probe copy moves the windows of: the first running that
/// `MADO_ONLY` names, by its bundle id.
pub fn only() -> Option<i32> {
    let id = std::env::var("MADO_ONLY").ok().filter(|v| !v.is_empty())?;
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(&id)).firstObject().map(|a| a.processIdentifier())
}

/// Whether an app's windows may be moved: all of them, but by a probe copy.
pub fn may_move(pid: i32) -> bool {
    !super::probe() || only() == Some(pid)
}

fn note() -> std::path::PathBuf {
    mado_core::paths::state_dir().join("enhanced.json")
}

/// The apps out of their enhanced mode now, or as a Mado that ended in the
/// middle of a move left them.
pub fn enhanced_noted() -> Vec<Named> {
    mado_core::paths::read_as(&note())
}

pub fn note_enhanced(change: impl FnOnce(&mut Vec<Named>)) {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = enhanced_noted();
    let before = all.clone();
    change(&mut all);
    if all == before {
        return;
    }
    if all.is_empty() {
        let _ = std::fs::remove_file(note());
    } else if let Ok(v) = serde_json::to_value(&all) {
        let _ = mado_core::paths::write_json(&note(), &v);
    }
}

/// The apps the Dock shows, Mado apart: each one's bundle id, its name, and
/// its icon as a PNG `px` pixels square. An app with no bundle id cannot be
/// told apart from another, and one that runs twice is one. On the main
/// thread, as the list opens.
pub fn running(px: f64) -> Vec<(String, String, Option<Vec<u8>>)> {
    let me = std::process::id() as i32;
    let mut out: Vec<(String, String, Option<Vec<u8>>)> = Vec::new();
    for a in NSWorkspace::sharedWorkspace().runningApplications().iter() {
        if a.activationPolicy() != NSApplicationActivationPolicy::Regular || a.processIdentifier() == me || a.isTerminated() {
            continue;
        }
        let id = a.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default();
        if !id.is_empty() && out.iter().all(|(o, ..)| *o != id) {
            let name = a.localizedName().map(|s| s.to_string()).unwrap_or_else(|| id.clone());
            out.push((id, name, a.icon().and_then(|i| png(&i, px))));
        }
    }
    out
}

/// An installed app's icon by its bundle id, running or not.
pub fn icon(bundle_id: &str, px: f64) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let path = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?.path()?;
    png(&workspace.iconForFile(&path), px)
}

/// An installed app's name by its bundle id, running or not, as the Finder
/// shows it; the id itself where the Mac has no such app now.
pub fn name(bundle_id: &str) -> String {
    let id = NSString::from_str(bundle_id);
    if let Some(name) = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).firstObject().and_then(|a| a.localizedName()) {
        return name.to_string();
    }
    let path = NSWorkspace::sharedWorkspace().URLForApplicationWithBundleIdentifier(&id).and_then(|url| url.path());
    path.map(|p| objc2_foundation::NSFileManager::defaultManager().displayNameAtPath(&p).to_string().trim_end_matches(".app").to_string()).unwrap_or_else(|| bundle_id.to_string())
}

fn png(image: &objc2_app_kit::NSImage, px: f64) -> Option<Vec<u8>> {
    use objc2::AllocAnyThread as _;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext};
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize};

    let side = px as isize;
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            side,
            side,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    let rect = NSRect::new(NSPoint::new(0., 0.), NSSize::new(px, px));
    image.drawInRect_fromRect_operation_fraction(rect, NSRect::ZERO, NSCompositingOperation::SourceOver, 1.0);
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();
    let data = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
    Some(data.to_vec())
}
