//! Saves a picture to the gallery and opens Android's share sheet.
use jni::{errors::Result, objects::{JObject, JValue}, JNIEnv, JavaVM};
use std::ffi::c_void;

pub fn run(vm: *mut c_void, activity: *mut c_void, png: &[u8], name: &str) -> bool {
    let Ok(vm) = (unsafe { JavaVM::from_raw(vm.cast()) }) else { return false };
    let Ok(mut env) = vm.attach_current_thread() else { return false };
    let activity = unsafe { JObject::from_raw(activity.cast()) };
    let ok = send(&mut env, &activity, png, name).is_ok();
    if !ok { let _ = env.exception_clear(); }
    ok
}

fn text<'a>(env: &mut JNIEnv<'a>, s: &str) -> Result<JObject<'a>> { Ok(env.new_string(s)?.into()) }

fn send(env: &mut JNIEnv, activity: &JObject, png: &[u8], name: &str) -> Result<()> {
    let resolver = env.call_method(activity, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()?;
    let values = env.new_object("android/content/ContentValues", "()V", &[])?;
    for (k, v) in [("_display_name", name), ("mime_type", "image/png"), ("relative_path", "Pictures/Playtelos")] {
        let (k, v) = (text(env, k)?, text(env, v)?);
        env.call_method(&values, "put", "(Ljava/lang/String;Ljava/lang/String;)V", &[JValue::Object(&k), JValue::Object(&v)])?;
    }
    let base = env.get_static_field("android/provider/MediaStore$Images$Media", "EXTERNAL_CONTENT_URI", "Landroid/net/Uri;")?.l()?;
    let uri = env.call_method(&resolver, "insert", "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;", &[JValue::Object(&base), JValue::Object(&values)])?.l()?;
    let out = env.call_method(&resolver, "openOutputStream", "(Landroid/net/Uri;)Ljava/io/OutputStream;", &[JValue::Object(&uri)])?.l()?;
    let bytes = env.byte_array_from_slice(png)?;
    env.call_method(&out, "write", "([B)V", &[JValue::Object(&bytes)])?;
    env.call_method(&out, "close", "()V", &[])?;

    let action = text(env, "android.intent.action.SEND")?;
    let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
    let kind = text(env, "image/png")?;
    env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&kind)])?;
    let extra = text(env, "android.intent.extra.STREAM")?;
    env.call_method(&intent, "putExtra", "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;", &[JValue::Object(&extra), JValue::Object(&uri)])?;
    env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(1)])?;
    let title = text(env, "Share card")?;
    let chooser = env.call_static_method("android/content/Intent", "createChooser", "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;", &[JValue::Object(&intent), JValue::Object(&title)])?.l()?;
    env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&chooser)])?;
    Ok(())
}
