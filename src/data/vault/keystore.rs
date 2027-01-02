//! AES-256-GCM with a key that never leaves Android Keystore.
use jni::{errors::Result, objects::{JByteArray, JObject, JValue}, JNIEnv, JavaVM};
use std::ffi::c_void;

pub fn run(vm: *mut c_void, data: &[u8], sealing: bool) -> Option<Vec<u8>> {
    let vm = unsafe { JavaVM::from_raw(vm.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let out = if sealing { seal(&mut env, data) } else { open(&mut env, data) };
    if out.is_err() { let _ = env.exception_clear(); }
    out.ok()
}

fn text<'a>(env: &mut JNIEnv<'a>, s: &str) -> Result<JObject<'a>> { Ok(env.new_string(s)?.into()) }

fn key<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>> {
    let provider = text(env, "AndroidKeyStore")?;
    let alias = text(env, "playtelos.data")?;
    let none = JObject::null();
    let store = env.call_static_method("java/security/KeyStore", "getInstance", "(Ljava/lang/String;)Ljava/security/KeyStore;", &[JValue::Object(&provider)])?.l()?;
    env.call_method(&store, "load", "(Ljava/security/KeyStore$LoadStoreParameter;)V", &[JValue::Object(&none)])?;
    let found = env.call_method(&store, "getKey", "(Ljava/lang/String;[C)Ljava/security/Key;", &[JValue::Object(&alias), JValue::Object(&none)])?.l()?;
    if !found.is_null() { return Ok(found); }
    let builder = env.new_object("android/security/keystore/KeyGenParameterSpec$Builder", "(Ljava/lang/String;I)V", &[JValue::Object(&alias), JValue::Int(3)])?;
    for (method, value) in [("setBlockModes", "GCM"), ("setEncryptionPaddings", "NoPadding")] {
        let v = text(env, value)?;
        let list = env.new_object_array(1, "java/lang/String", &v)?;
        env.call_method(&builder, method, "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;", &[JValue::Object(&list)])?;
    }
    let spec = env.call_method(&builder, "build", "()Landroid/security/keystore/KeyGenParameterSpec;", &[])?.l()?;
    let aes = text(env, "AES")?;
    let maker = env.call_static_method("javax/crypto/KeyGenerator", "getInstance", "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;", &[JValue::Object(&aes), JValue::Object(&provider)])?.l()?;
    env.call_method(&maker, "init", "(Ljava/security/spec/AlgorithmParameterSpec;)V", &[JValue::Object(&spec)])?;
    env.call_method(&maker, "generateKey", "()Ljavax/crypto/SecretKey;", &[])?.l()
}

fn cipher<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>> {
    let name = text(env, "AES/GCM/NoPadding")?;
    env.call_static_method("javax/crypto/Cipher", "getInstance", "(Ljava/lang/String;)Ljavax/crypto/Cipher;", &[JValue::Object(&name)])?.l()
}

fn finish(env: &mut JNIEnv, cipher: &JObject, data: &[u8]) -> Result<Vec<u8>> {
    let input = env.byte_array_from_slice(data)?;
    let out = env.call_method(cipher, "doFinal", "([B)[B", &[JValue::Object(&input)])?.l()?;
    env.convert_byte_array(JByteArray::from(out))
}

// Layout: one byte of IV length, the IV, then the ciphertext and its tag.
fn seal(env: &mut JNIEnv, data: &[u8]) -> Result<Vec<u8>> {
    let (key, cipher) = (key(env)?, cipher(env)?);
    env.call_method(&cipher, "init", "(ILjava/security/Key;)V", &[JValue::Int(1), JValue::Object(&key)])?;
    let iv = env.call_method(&cipher, "getIV", "()[B", &[])?.l()?;
    let iv = env.convert_byte_array(JByteArray::from(iv))?;
    let body = finish(env, &cipher, data)?;
    Ok([vec![iv.len() as u8], iv, body].concat())
}

fn open(env: &mut JNIEnv, data: &[u8]) -> Result<Vec<u8>> {
    let len = data.first().copied().unwrap_or(0) as usize;
    let (Some(iv), Some(body)) = (data.get(1..1 + len), data.get(1 + len..)) else { return Err(jni::errors::Error::NullPtr("short data")) };
    let (key, cipher) = (key(env)?, cipher(env)?);
    let iv = env.byte_array_from_slice(iv)?;
    let spec = env.new_object("javax/crypto/spec/GCMParameterSpec", "(I[B)V", &[JValue::Int(128), JValue::Object(&iv)])?;
    env.call_method(&cipher, "init", "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V", &[JValue::Int(2), JValue::Object(&key), JValue::Object(&spec)])?;
    finish(env, &cipher, body)
}
