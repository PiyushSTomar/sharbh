//! Minimal `cdylib` C-ABI leaf exporting the `srx-island` WASM policy studio functions.

use srx_island::PolicyStudio;
use std::ptr;
use std::sync::Mutex;

static STUDIO: Mutex<Option<PolicyStudio>> = Mutex::new(None);

/// Initialize the singleton policy studio engine.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_init() -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = Some(PolicyStudio::new());
    1
}

/// Evaluate one policy request and return `1` (ALLOW), `2` (DENY), or `3` (REQUIRE_APPROVAL).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_eval(
    principal: u32,
    action: u32,
    autonomy: u32,
    tier: u32,
    egress: u32,
    flags: u32,
) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.evaluate(principal, action, autonomy, tier, egress, flags),
        None => 0,
    }
}

/// Evaluate one policy request with `OrgMdmV2` tighten-only ceilings and flags.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code, clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_eval_org(
    principal: u32,
    action: u32,
    autonomy: u32,
    tier: u32,
    egress: u32,
    flags: u32,
    org_autonomy_cap: u32,
    org_tier_cap: u32,
    org_egress_cap: u32,
    org_flags: u32,
) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.evaluate_with_org(
            principal,
            action,
            autonomy,
            tier,
            egress,
            flags,
            org_autonomy_cap,
            org_tier_cap,
            org_egress_cap,
            org_flags,
        ),
        None => 0,
    }
}

/// Return a const pointer to the JSON decision receipt in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_eval` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_out_ptr() -> *const u8 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.output_ptr(),
        None => ptr::null(),
    }
}

/// Return the byte length of the JSON decision receipt.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_out_len() -> u32 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.output_len() as u32,
        None => 0,
    }
}

/// Return a const pointer to the UTF-8 status line in WASM linear memory.
// SAFETY: Pointer stays valid until the next `studio_eval` call in single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_ptr() -> *const u8 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.status_ptr(),
        None => ptr::null(),
    }
}

/// Return the byte length of the UTF-8 status line.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_status_len() -> u32 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.status_len() as u32,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_init_eval_and_accessors() {
        assert_eq!(studio_init(), 1);
        assert_eq!(studio_eval(0, 0, 1, 2, 1, 0), 2);
        assert!(!studio_out_ptr().is_null());
        assert!(studio_out_len() > 0);
        assert!(!studio_status_ptr().is_null());
        assert!(studio_status_len() > 0);
        assert_eq!(studio_eval_org(0, 1, 3, 2, 2, 32, 1, 1, 0, 1), 2);
        assert!(studio_out_len() > 0);
    }
}
