slint::include_modules!();
mod app;
mod data;
mod domain;
mod platform;
mod update;
mod steam;
pub use app::run;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().unwrap_or_default();
    platform::init(app.clone());
    slint::android::init(app).unwrap();
    run(dir);
}
