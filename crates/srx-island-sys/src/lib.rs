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

/// Return a mutable pointer to the WASM input scratch buffer.
// SAFETY: Pointer stays valid until the next call inside single-threaded WASM.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_in_ptr() -> *mut u8 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.input_mut_ptr(),
        None => ptr::null_mut(),
    }
}

/// Return the byte capacity of the WASM input scratch buffer.
// SAFETY: Exports a flat scalar-only C ABI symbol returning a byte length.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_in_cap() -> u32 {
    let guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_ref() {
        Some(engine) => engine.input_cap() as u32,
        None => 0,
    }
}

/// Encode an unsigned `SyncFrontierWaterline` from `input[..len]` into Base45 + QR SVG path.
// SAFETY: Clamps `len` inside `PolicyStudio::optical_encode` with zero raw pointer args.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_optical_encode(len: u32) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.optical_encode(len as usize),
        None => 0,
    }
}

/// Decode and SHA-256-verify a pasted optical Base45 frame from `input[..len]`.
// SAFETY: Clamps `len` inside `PolicyStudio::optical_decode` with zero raw pointer args.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_optical_decode(len: u32) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => engine.optical_decode(len as usize),
        None => 0,
    }
}

/// Evaluate one Sensitive Vaults / Identity request (`inv-16a..inv-16f`, `ADR-0027`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn studio_eval_vault(
    action: u32,
    vault_kind: u32,
    trust_rank: u32,
    attestation_tier: u32,
    flags: u32,
) -> u32 {
    let mut guard = match STUDIO.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    match guard.as_mut() {
        Some(engine) => {
            engine.evaluate_vault(action, vault_kind, trust_rank, attestation_tier, flags)
        }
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
        assert_eq!(studio_eval_vault(1, 2, 4, 1, 0), 2);
        assert_eq!(studio_eval_vault(1, 2, 4, 1, 4), 1);
    }

    #[test]
    fn abi_optical_encode_decode_and_tamper() {
        assert_eq!(studio_init(), 1);
        let cap = studio_in_cap() as usize;
        assert!(cap >= 4096);
        let head = "ab".repeat(20);
        let crdt = "cd".repeat(32);
        let enc_in = format!("sharbh-airgap-ws.1\n{head}\n{crdt}\n1735000000");
        // SAFETY: `studio_in_ptr` points to a buffer of length `cap`.
        #[allow(unsafe_code)]
        unsafe {
            ptr::copy_nonoverlapping(enc_in.as_ptr(), studio_in_ptr(), enc_in.len());
        }
        assert_eq!(studio_optical_encode(enc_in.len() as u32), 1);
        // SAFETY: `studio_out_ptr` is valid for `studio_out_len` bytes right after encode.
        #[allow(unsafe_code)]
        let enc_json = unsafe {
            std::str::from_utf8(std::slice::from_raw_parts(
                studio_out_ptr(),
                studio_out_len() as usize,
            ))
            .unwrap_or("")
            .to_owned()
        };
        assert!(enc_json.contains("SRX-FRONTIER-V1:1/1:"));
        let sha = enc_json
            .split("\"commitment_sha256\": \"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");
        let frame = enc_json
            .split("\"frame\": \"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");
        let dec_in = format!("{sha}\n{frame}");
        // SAFETY: `studio_in_ptr` points to a buffer of length `cap`.
        #[allow(unsafe_code)]
        unsafe {
            ptr::copy_nonoverlapping(dec_in.as_ptr(), studio_in_ptr(), dec_in.len());
        }
        assert_eq!(studio_optical_decode(dec_in.len() as u32), 1);

        // Flip 1 char inside the Base45 payload -> must fail cleanly.
        let mut tampered_frame = frame.as_bytes().to_vec();
        let last = tampered_frame.len() - 2;
        tampered_frame[last] = if tampered_frame[last] == b'A' {
            b'B'
        } else {
            b'A'
        };
        let dec_bad = format!("{sha}\n{}", String::from_utf8_lossy(&tampered_frame));
        // SAFETY: `studio_in_ptr` points to a buffer of length `cap`.
        #[allow(unsafe_code)]
        unsafe {
            ptr::copy_nonoverlapping(dec_bad.as_ptr(), studio_in_ptr(), dec_bad.len());
        }
        assert_eq!(studio_optical_decode(dec_bad.len() as u32), 2);
    }
}
