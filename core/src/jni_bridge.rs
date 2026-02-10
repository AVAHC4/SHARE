//! JNI bridge — exposes the Rust core to Android via JNI.
//!
//! Function names follow JNI naming convention:
//! `Java_<package>_<class>_<method>` with underscores escaped.

use crate::ffi::SwiftDropEngine;
use jni::JNIEnv;
use jni::objects::{JClass, JString, JObject};
use jni::sys::{jlong, jstring};
use std::ffi::CString;

// ── Engine lifecycle ─────────────────────────────────────────────────

/// Java_com_swiftdrop_app_core_SwiftDropCore_engineNew
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_engineNew(
    mut env: JNIEnv,
    _class: JClass,
    device_name: JString,
) -> jlong {
    let name: String = match env.get_string(&device_name) {
        Ok(s) => s.into(),
        Err(_) => "Android Device".to_string(),
    };

    match SwiftDropEngine::new(name) {
        Ok(engine) => Box::into_raw(Box::new(engine)) as jlong,
        Err(_) => 0,
    }
}

/// Java_com_swiftdrop_app_core_SwiftDropCore_engineFree
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_engineFree(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle != 0 {
        unsafe {
            drop(Box::from_raw(handle as *mut SwiftDropEngine));
        }
    }
}

/// Java_com_swiftdrop_app_core_SwiftDropCore_deviceId
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_deviceId(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(handle as *const SwiftDropEngine) };
    let id = engine.device_id();
    match env.new_string(&id) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// ── Discovery (QR data) ─────────────────────────────────────────────

/// Java_com_swiftdrop_app_core_SwiftDropCore_generateQrData
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_generateQrData(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    local_ip: JString,
) -> jstring {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(handle as *const SwiftDropEngine) };
    let ip: String = match env.get_string(&local_ip) {
        Ok(s) => s.into(),
        Err(_) => "0.0.0.0".to_string(),
    };

    match engine.generate_qr_data(&ip) {
        Ok(data) => match env.new_string(&data) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        Err(_) => std::ptr::null_mut(),
    }
}

// ── Transfer ─────────────────────────────────────────────────────────

/// Java_com_swiftdrop_app_core_SwiftDropCore_sendFile
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_sendFile(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    peer_addr: JString,
    file_path: JString,
    callback: JObject,
) -> jstring {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(handle as *const SwiftDropEngine) };

    let addr: String = match env.get_string(&peer_addr) {
        Ok(s) => s.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    let path: String = match env.get_string(&file_path) {
        Ok(s) => s.into(),
        Err(_) => return std::ptr::null_mut(),
    };

    // For now, use a no-op progress callback from Rust side.
    // Full JNI callback bridging requires GlobalRef + AttachCurrentThread.
    let progress_fn: Box<dyn Fn(crate::ffi::TransferProgressFFI) + Send + Sync> =
        Box::new(|_| {});

    match engine.send_file(&addr, &path, progress_fn) {
        Ok(stats) => {
            let json = serde_json::json!({
                "bytesTransferred": stats.bytes_transferred,
                "throughputMbps": stats.throughput_mbps,
                "durationSecs": stats.duration_secs,
                "filesTransferred": stats.files_transferred,
            });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({ "error": format!("{}", e) });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

/// Java_com_swiftdrop_app_core_SwiftDropCore_sendDirectory
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_sendDirectory(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    peer_addr: JString,
    dir_path: JString,
    callback: JObject,
) -> jstring {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(handle as *const SwiftDropEngine) };

    let addr: String = match env.get_string(&peer_addr) {
        Ok(s) => s.into(),
        Err(_) => return std::ptr::null_mut(),
    };
    let path: String = match env.get_string(&dir_path) {
        Ok(s) => s.into(),
        Err(_) => return std::ptr::null_mut(),
    };

    let progress_fn: Box<dyn Fn(crate::ffi::TransferProgressFFI) + Send + Sync> =
        Box::new(|_| {});

    match engine.send_directory(&addr, &path, progress_fn) {
        Ok(stats) => {
            let json = serde_json::json!({
                "bytesTransferred": stats.bytes_transferred,
                "throughputMbps": stats.throughput_mbps,
                "durationSecs": stats.duration_secs,
                "filesTransferred": stats.files_transferred,
            });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({ "error": format!("{}", e) });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

// ── Benchmark ────────────────────────────────────────────────────────

/// Java_com_swiftdrop_app_core_SwiftDropCore_benchmarkRaw
#[no_mangle]
pub extern "system" fn Java_com_swiftdrop_app_core_SwiftDropCore_benchmarkRaw(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    peer_addr: JString,
    size_bytes: jlong,
) -> jstring {
    if handle == 0 {
        return std::ptr::null_mut();
    }
    let engine = unsafe { &*(handle as *const SwiftDropEngine) };

    let addr: String = match env.get_string(&peer_addr) {
        Ok(s) => s.into(),
        Err(_) => return std::ptr::null_mut(),
    };

    match engine.run_benchmark_raw(&addr, size_bytes as u64) {
        Ok(result) => {
            let json = serde_json::json!({
                "throughputMbps": result.throughput_mbps,
                "durationSecs": result.duration_secs,
                "dataSizeBytes": result.data_size_bytes,
            });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({ "error": format!("{}", e) });
            match env.new_string(json.to_string()) {
                Ok(s) => s.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}
