//! C ABI. Inputs are borrowed and outputs are owned by the caller.
use ctp_core::{Engine, Envelope, Mode, State};
use std::{
    ffi::{CStr, CString, c_char},
    ptr::null_mut,
};
pub struct Session {
    e: Engine,
    st: State,
}
fn now() -> u64 {
    time::OffsetDateTime::now_utc().unix_timestamp() as u64
}
/// # Safety
/// policy must point to a valid NUL terminated UTF8 string for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ctp_new(policy: *const c_char) -> *mut Session {
    if policy.is_null() {
        return null_mut();
    }
    let Ok(s) = unsafe { CStr::from_ptr(policy) }.to_str() else {
        return null_mut();
    };
    let Ok(e) = Engine::new(s) else {
        return null_mut();
    };
    let st = e.state(now());
    Box::into_raw(Box::new(Session { e, st }))
}
fn process(ctx: &mut Session, x: &str) -> Option<String> {
    let req: serde_json::Value = serde_json::from_str(x).ok()?;
    let y: serde_json::Value = match req["mode"].as_str()? {
        "unpack" => ctx
            .st
            .restore(
                &serde_json::from_value::<Envelope>(req["envelope"].clone()).ok()?,
                now(),
            )
            .ok()?
            .into(),
        "unshield" => ctx
            .st
            .vault
            .restore(req["text"].as_str()?, now())
            .ok()?
            .into(),
        _ => serde_json::to_value(
            ctx.e
                .transform(
                    req["text"].as_str()?,
                    serde_json::from_value::<Mode>(req["mode"].clone()).ok()?,
                    &mut ctx.st,
                    now(),
                )
                .ok()?,
        )
        .ok()?,
    };
    serde_json::to_string(&y).ok()
}
/// # Safety
/// ctx must be a live, exclusively borrowed session. request must be a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ctp_call(ctx: *mut Session, request: *const c_char) -> *mut c_char {
    if ctx.is_null() || request.is_null() {
        return null_mut();
    }
    let Ok(s) = unsafe { CStr::from_ptr(request) }.to_str() else {
        return null_mut();
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        process(unsafe { &mut *ctx }, s)
    }))
    .ok()
    .flatten()
    .and_then(|x| CString::new(x).ok())
    .map_or(null_mut(), CString::into_raw)
}
/// # Safety
/// Pass null or a live result from ctp_call exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ctp_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) })
    }
}
/// # Safety
/// Pass null or a live ctp_new handle exactly once, with no calls in flight.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ctp_drop(ctx: *mut Session) {
    if !ctx.is_null() {
        drop(unsafe { Box::from_raw(ctx) })
    }
}
