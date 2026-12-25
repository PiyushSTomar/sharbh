//! Integration tests for the frozen ABI-v1 appearance bridge (`GetAppearance`, `SetAppearance`, `ListThemes`).

use srx_icons::theme::{ThemeId, spec_for};
use srx_mobile::{
    MobileAppearanceDto, MobileAppearanceState, MobileError, MobileRequest, MobileResponse,
    MobileThemeEntry, SRX_MOBILE_ABI_VERSION, SRX_MOBILE_OK, SurfaceKind, srx_abi_version,
    srx_mobile_create, srx_mobile_destroy, srx_mobile_free_buf, srx_mobile_last_error,
    srx_mobile_send_frame,
};
use std::ptr;

const fn pack_rgba8(c: srx_icons::theme::Rgba8) -> u32 {
    ((c.r as u32) << 24) | ((c.g as u32) << 16) | ((c.b as u32) << 8) | (c.a as u32)
}

#[allow(unsafe_code)]
fn call_frame(handle: u64, req: &MobileRequest) -> Result<MobileResponse, (i32, String)> {
    let encoded = postcard::to_allocvec(req).unwrap_or_else(|e| panic!("encode request: {e}"));
    let mut out_ptr: *mut u8 = ptr::null_mut();
    let mut out_len: usize = 0;
    // SAFETY: `encoded` is valid for `encoded.len()` bytes and output pointers are valid and distinct.
    let rc = unsafe {
        srx_mobile_send_frame(
            handle,
            encoded.as_ptr(),
            encoded.len(),
            &mut out_ptr,
            &mut out_len,
        )
    };
    if rc != SRX_MOBILE_OK {
        let mut err_ptr: *mut u8 = ptr::null_mut();
        let mut err_len: usize = 0;
        // SAFETY: Output pointers are valid, aligned, writable, and distinct.
        let _ = unsafe { srx_mobile_last_error(handle, &mut err_ptr, &mut err_len) };
        let msg = if !err_ptr.is_null() && err_len > 0 {
            // SAFETY: Returned by `srx_mobile_last_error` and freed once below.
            let slice = unsafe { std::slice::from_raw_parts(err_ptr, err_len) };
            let text = String::from_utf8_lossy(slice).into_owned();
            // SAFETY: Returned by `srx_mobile_last_error`.
            unsafe { srx_mobile_free_buf(err_ptr, err_len) };
            text
        } else {
            String::new()
        };
        return Err((rc, msg));
    }
    // SAFETY: `srx_mobile_send_frame` returned OK with an allocated `(out_ptr, out_len)` buffer.
    let slice = unsafe { std::slice::from_raw_parts(out_ptr, out_len) };
    let resp: MobileResponse =
        postcard::from_bytes(slice).unwrap_or_else(|e| panic!("decode response: {e}"));
    // SAFETY: `(out_ptr, out_len)` was allocated by `srx_mobile_send_frame` and freed once.
    unsafe { srx_mobile_free_buf(out_ptr, out_len) };
    Ok(resp)
}

#[test]
fn tail_append_discriminants_preserve_existing_wire_positions() {
    let ping =
        postcard::to_allocvec(&MobileRequest::Ping).unwrap_or_else(|e| panic!("encode Ping: {e}"));
    let get_mesh = postcard::to_allocvec(&MobileRequest::GetMeshBanner)
        .unwrap_or_else(|e| panic!("encode GetMeshBanner: {e}"));
    let get_app = postcard::to_allocvec(&MobileRequest::GetAppearance)
        .unwrap_or_else(|e| panic!("encode GetAppearance: {e}"));
    let set_app = postcard::to_allocvec(&MobileRequest::SetAppearance {
        theme_slug: "sharbh-dark".to_owned(),
        cvd_safe: false,
        density_u8: 1,
        fidelity_u8: Some(2),
    })
    .unwrap_or_else(|e| panic!("encode SetAppearance: {e}"));
    let list_themes = postcard::to_allocvec(&MobileRequest::ListThemes)
        .unwrap_or_else(|e| panic!("encode ListThemes: {e}"));

    assert_eq!(ping, [0u8]);
    assert_eq!(get_mesh, [18u8]);
    assert_eq!(get_app, [19u8]);
    assert_eq!(set_app[0], 20u8);
    assert_eq!(list_themes, [21u8]);

    let dto = MobileAppearanceState::default().snapshot();
    let app_resp = postcard::to_allocvec(&MobileResponse::AppearanceSnapshot(dto.clone()))
        .unwrap_or_else(|e| panic!("encode AppearanceSnapshot: {e}"));
    assert_eq!(app_resp[0], 16u8);
    let decoded: MobileResponse = postcard::from_bytes(&app_resp)
        .unwrap_or_else(|e| panic!("decode AppearanceSnapshot: {e}"));
    assert_eq!(decoded, MobileResponse::AppearanceSnapshot(dto));

    let catalog = MobileAppearanceState::theme_catalog();
    let cat_resp = postcard::to_allocvec(&MobileResponse::ThemeCatalog(catalog.clone()))
        .unwrap_or_else(|e| panic!("encode ThemeCatalog: {e}"));
    assert_eq!(cat_resp[0], 17u8);
    let decoded_cat: MobileResponse =
        postcard::from_bytes(&cat_resp).unwrap_or_else(|e| panic!("decode ThemeCatalog: {e}"));
    assert_eq!(decoded_cat, MobileResponse::ThemeCatalog(catalog));
}

#[test]
fn ffi_appearance_defaults_density_tokens_and_catalog() {
    assert_eq!(srx_abi_version(), SRX_MOBILE_ABI_VERSION);
    assert_eq!(SRX_MOBILE_ABI_VERSION, 1);

    let handle = srx_mobile_create();
    assert_ne!(handle, 0);

    // Defaults: sharbh-dark, Normal (1), F2 Flat (2), touch floors 44/48/64.
    let initial = match call_frame(handle, &MobileRequest::GetAppearance) {
        Ok(MobileResponse::AppearanceSnapshot(dto)) => dto,
        other => panic!("unexpected initial appearance response: {other:?}"),
    };
    assert_eq!(initial.theme_slug, "sharbh-dark");
    assert!(initial.is_dark);
    assert!(!initial.cvd_safe);
    assert_eq!(initial.density_u8, 1);
    assert_eq!(initial.fidelity_u8, 2);
    assert!(initial.touch_target_ios_pt >= 44);
    assert!(initial.touch_target_android_dp >= 48);
    assert!(initial.tv_touch_target_pt >= 64);
    assert!(initial.clamp_reason.is_none());

    let expected_spec = spec_for(ThemeId::SharbhDark, false);
    assert_eq!(
        initial.bg_canvas_rgba,
        pack_rgba8(expected_spec.chrome().bg_canvas)
    );
    assert_eq!(
        initial.accent_primary_rgba,
        pack_rgba8(expected_spec.chrome().accent_primary)
    );
    assert_eq!(
        initial.capsule_cedar_bg_rgba,
        pack_rgba8(expected_spec.safety().cedar.bg())
    );
    assert_eq!(
        initial.capsule_tainted_bg_rgba,
        pack_rgba8(expected_spec.safety().tainted.bg())
    );
    assert_eq!(
        initial.capsule_tv_bg_rgba,
        pack_rgba8(expected_spec.safety().tv_readonly.bg())
    );

    // Compact (0) preserves 44/48/64 touch-target floors and updates spacing tokens.
    let compact: MobileAppearanceDto = match call_frame(
        handle,
        &MobileRequest::SetAppearance {
            theme_slug: "patra-light".to_owned(),
            cvd_safe: true,
            density_u8: 0,
            fidelity_u8: None,
        },
    ) {
        Ok(MobileResponse::AppearanceSnapshot(dto)) => dto,
        other => panic!("unexpected compact appearance response: {other:?}"),
    };
    assert_eq!(compact.theme_slug, "patra-light");
    assert!(!compact.is_dark);
    assert!(compact.cvd_safe);
    assert_eq!(compact.density_u8, 0);
    assert_eq!(compact.fidelity_u8, 2);
    assert!(compact.density_card_pad_px < initial.density_card_pad_px);
    assert!(compact.density_row_h_px < initial.density_row_h_px);
    assert!(compact.touch_target_ios_pt >= 44);
    assert!(compact.touch_target_android_dp >= 48);
    assert!(compact.tv_touch_target_pt >= 64);

    let patra_cvd = spec_for(ThemeId::PatraLight, true);
    assert_eq!(
        compact.bg_canvas_rgba,
        pack_rgba8(patra_cvd.chrome().bg_canvas)
    );
    assert_eq!(
        compact.accent_primary_rgba,
        pack_rgba8(patra_cvd.chrome().accent_primary)
    );

    // Comfortable (2) raises spacing above Normal.
    let comfortable = match call_frame(
        handle,
        &MobileRequest::SetAppearance {
            theme_slug: "hc-dark".to_owned(),
            cvd_safe: false,
            density_u8: 2,
            fidelity_u8: Some(4),
        },
    ) {
        Ok(MobileResponse::AppearanceSnapshot(dto)) => dto,
        other => panic!("unexpected comfortable appearance response: {other:?}"),
    };
    assert_eq!(comfortable.theme_slug, "hc-dark");
    assert_eq!(comfortable.density_u8, 2);
    assert_eq!(comfortable.fidelity_u8, 4);
    assert!(comfortable.density_card_pad_px > initial.density_card_pad_px);
    assert!(comfortable.touch_target_ios_pt >= 44);
    assert!(comfortable.touch_target_android_dp >= 48);
    assert!(comfortable.tv_touch_target_pt >= 64);

    // ThemeCatalog returns all 62 compiled themes (22 trinity + 40 community) with swatch colors.
    let themes: Vec<MobileThemeEntry> = match call_frame(handle, &MobileRequest::ListThemes) {
        Ok(MobileResponse::ThemeCatalog(list)) => list,
        other => panic!("unexpected theme catalog response: {other:?}"),
    };
    assert_eq!(themes.len(), 62);
    assert_eq!(themes.iter().filter(|t| t.group == "trinity").count(), 22);
    assert_eq!(themes.iter().filter(|t| t.group == "community").count(), 40);
    assert!(themes.iter().any(|t| t.slug == "sharbh-dark" && t.is_dark));
    assert!(themes.iter().any(|t| t.slug == "patra-light" && !t.is_dark));
    assert!(
        themes
            .iter()
            .any(|t| t.slug == "catppuccin-mocha" && t.group == "community")
    );
    assert!(
        themes
            .iter()
            .any(|t| t.slug == "nord" && t.group == "community")
    );
    assert!(
        themes
            .iter()
            .any(|t| t.slug == "ayu-dark" && t.group == "community")
    );
    assert!(
        themes
            .iter()
            .any(|t| t.slug == "rose-pine" && t.group == "community")
    );
    assert!(
        themes
            .iter()
            .any(|t| t.slug == "hc-dark" && t.is_high_contrast)
    );
    assert!(themes.iter().all(|t| !t.display_name.is_empty()));
    assert!(themes.iter().all(|t| (t.swatch_bg_rgba & 0xFF) == 0xFF));

    // Community theme resolves live over postcard without falling back.
    for slug in ["catppuccin-mocha", "nord", "ayu-dark", "rose-pine"] {
        let dto = match call_frame(
            handle,
            &MobileRequest::SetAppearance {
                theme_slug: slug.to_owned(),
                cvd_safe: false,
                density_u8: 1,
                fidelity_u8: None,
            },
        ) {
            Ok(MobileResponse::AppearanceSnapshot(dto)) => dto,
            other => panic!("unexpected community theme response for {slug}: {other:?}"),
        };
        assert_eq!(dto.theme_slug, slug);
        assert!(dto.clamp_reason.is_none());
    }

    // Invalid density and control characters are rejected.
    assert!(
        call_frame(
            handle,
            &MobileRequest::SetAppearance {
                theme_slug: "sharbh-dark".to_owned(),
                cvd_safe: false,
                density_u8: 9,
                fidelity_u8: None,
            },
        )
        .is_err()
    );
    assert!(
        call_frame(
            handle,
            &MobileRequest::SetAppearance {
                theme_slug: "sharbh\u{202E}dark".to_owned(),
                cvd_safe: false,
                density_u8: 1,
                fidelity_u8: None,
            },
        )
        .is_err()
    );

    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);
}

#[test]
fn tv_kiosk_locks_comfortable_and_rejects_mutation() {
    let mut state = MobileAppearanceState::new(SurfaceKind::TvKiosk);
    let snap = state.snapshot();
    assert_eq!(snap.density_u8, 2);
    assert_eq!(snap.fidelity_u8, 2);
    assert_eq!(snap.tv_touch_target_pt, 64);
    assert_eq!(
        state.apply("patra-light", false, 0, Some(4)),
        Err(MobileError::TvRemoteConfirmRejected)
    );

    let handle = srx_mobile_create();
    assert_ne!(handle, 0);
    // Move to Compact first, then lock surface to TvKiosk.
    assert!(
        call_frame(
            handle,
            &MobileRequest::SetAppearance {
                theme_slug: "sharbh-dark".to_owned(),
                cvd_safe: false,
                density_u8: 0,
                fidelity_u8: Some(4),
            },
        )
        .is_ok()
    );
    assert!(
        call_frame(
            handle,
            &MobileRequest::SurfaceInfo {
                surface: SurfaceKind::TvKiosk,
            },
        )
        .is_ok()
    );
    let locked = match call_frame(handle, &MobileRequest::GetAppearance) {
        Ok(MobileResponse::AppearanceSnapshot(dto)) => dto,
        other => panic!("unexpected locked appearance response: {other:?}"),
    };
    assert_eq!(locked.density_u8, 2);
    assert_eq!(locked.fidelity_u8, 2);
    assert_eq!(locked.clamp_reason.as_deref(), Some("tv_kiosk_locked"));
    assert_eq!(locked.tv_touch_target_pt, 64);

    let rejected = call_frame(
        handle,
        &MobileRequest::SetAppearance {
            theme_slug: "sharbh-light".to_owned(),
            cvd_safe: true,
            density_u8: 0,
            fidelity_u8: Some(3),
        },
    );
    match rejected {
        Err((_, msg)) => assert!(
            msg.contains("TV remote cannot confirm"),
            "unexpected TV error message: {msg}"
        ),
        Ok(resp) => panic!("expected TV kiosk mutation rejection, got {resp:?}"),
    }

    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);
}
