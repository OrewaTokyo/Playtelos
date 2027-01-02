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
