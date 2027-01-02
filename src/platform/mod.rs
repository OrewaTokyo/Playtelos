#[cfg(target_os = "android")]
mod share;

#[cfg(target_os = "android")]
static APP: std::sync::OnceLock<slint::android::AndroidApp> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn init(app: slint::android::AndroidApp) { let _ = APP.set(app); }

/// The Java VM, needed to reach Android Keystore.
#[cfg(target_os = "android")]
pub fn vm() -> Option<*mut std::ffi::c_void> { APP.get().map(|a| a.vm_as_ptr().cast()) }

/// Blocks screenshots, screen recording and the recent-apps preview on Android.
pub fn set_secure(on: bool) {
    #[cfg(target_os = "android")]
    if let Some(app) = APP.get() {
        use slint::android::android_activity::WindowManagerFlags as F;
        let (add, remove) = if on { (F::SECURE, F::empty()) } else { (F::empty(), F::SECURE) };
        app.set_window_flags(add, remove);
    }
    #[cfg(not(target_os = "android"))]
    let _ = on;
}

/// Shares a PNG on Android, or saves it to Pictures on a computer. Returns a note for the screen.
pub fn share_image(png: &[u8], name: &str) -> &'static str {
    #[cfg(target_os = "android")]
    {
        let ok = APP.get().is_some_and(|a| share::run(a.vm_as_ptr().cast(), a.activity_as_ptr().cast(), png, name));
        if ok { "Saved to Pictures/Playtelos." } else { "Couldn't share the image." }
    }
    #[cfg(not(target_os = "android"))]
    {
        let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
        let dir = std::path::Path::new(&home).join("Pictures").join("Playtelos");
        let ok = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(name), png)).is_ok();
        if ok { "Saved to Pictures/Playtelos." } else { "Couldn't save the image." }
    }
}
