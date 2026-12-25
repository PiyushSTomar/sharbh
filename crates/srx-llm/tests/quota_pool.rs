//! Integration tests for 31 d quota windows, canonical account IDs, Trust Rings, Draining hysteresis, and rotation ledger.

use async_trait::async_trait;
use srx_llm::{
    AccountHandle, AuthKind, BlobDigest, CredentialPool, LlmError, MAX_ROTATION_LEDGER,
    PoolSyncSink, PoolSyncUpdate, QuarantineState, QuotaPolicy, QuotaSource, QuotaTracker,
    QuotaWindowKind, RotationStrategy, RotationTrigger, StickyCredentialPool, TokenRefresher,
    TrustRing, account_fingerprint, canonical_account_id, scrub_handle_label,
};
use srx_proto::ContentDigest;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

struct NoopRefresher;

#[async_trait]
impl TokenRefresher for NoopRefresher {
    async fn refresh(&self, _account: &AccountHandle) -> Result<(), LlmError> {
        Ok(())
    }
}

struct CaptureSink(Arc<Mutex<Vec<PoolSyncUpdate>>>);

impl PoolSyncSink for CaptureSink {
    fn sync_account(&self, row: PoolSyncUpdate) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(row);
    }
}

#[test]
fn quota_tracker_preserves_31d_windows_provenance_fallbacks_and_staleness() {
    let clock = Arc::new(AtomicI64::new(1_000_000_000_000));
    let clock_fn = Arc::clone(&clock);
    let tracker = QuotaTracker::with_clock(
        QuotaPolicy::default(),
        Arc::new(move || clock_fn.load(Ordering::SeqCst)),
    );
    let key = "anthropic:acct01";
    let seven_days_ms = 7 * 86_400_000u64;
    let thirty_days_ms = 30 * 86_400_000u64;

    // 1) Local rolling ledger writes LocalLedger and retains 30 d reset.
    tracker.record_local_usage_at(
        key,
        5_000,
        QuotaWindowKind::Rolling30d,
        Some(100_000),
        thirty_days_ms,
        clock.load(Ordering::SeqCst),
    );
    let snap = tracker
        .snapshot(key)
        .unwrap_or_else(|| panic!("expected snapshot"));
    assert_eq!(snap.source, QuotaSource::LocalLedger);
    assert_eq!(snap.limit_kind, Some(QuotaWindowKind::Rolling30d));
    assert_eq!(snap.remaining_tokens, Some(95_000));
    assert_eq!(
        snap.quota_reset_at_ns,
        Some(1_000_000_000_000 + (thirty_days_ms as i64) * 1_000_000)
    );

    // 2) Official header reconciles with local ledger and preserves 7 d / 30 d reset.
    let now = clock.load(Ordering::SeqCst) + 60_000_000_000;
    clock.store(now, Ordering::SeqCst);
    tracker.record_headers_at(
        key,
        &[
            ("x-srx-quota-reset-ms".to_owned(), seven_days_ms.to_string()),
            ("x-srx-limit-kind".to_owned(), "rolling_7d".to_owned()),
            ("x-ratelimit-reset".to_owned(), "not-a-date".to_owned()),
            (
                "x-ratelimit-remaining-tokens".to_owned(),
                "90000".to_owned(),
            ),
        ],
        now,
    );
    let reconciled = tracker
        .snapshot(key)
        .unwrap_or_else(|| panic!("expected reconciled snapshot"));
    assert_eq!(reconciled.source, QuotaSource::Reconciled);
    assert_eq!(reconciled.limit_kind, Some(QuotaWindowKind::Rolling7d));
    assert_eq!(reconciled.header_parse_fallbacks, 1);
    assert_eq!(reconciled.remaining_tokens, Some(90_000));
    assert!(reconciled.quota_reset_at_ns.unwrap_or(0) >= now + (seven_days_ms as i64) * 1_000_000);

    // 3) Staleness check responds to clock movement.
    assert!(!tracker.is_stale(key, 1_000));
    clock.store(now + 5_000_000_000, Ordering::SeqCst);
    assert!(tracker.is_stale(key, 1_000));
    assert_eq!(
        tracker
            .snapshot(key)
            .unwrap_or_else(|| panic!("expected snapshot"))
            .staleness_ms(now + 5_000_000_000),
        5_000
    );

    // 4) quota_window includes long quota_reset_at_ns (> 24 h).
    let win = tracker
        .quota_window(key)
        .unwrap_or_else(|| panic!("expected window"));
    assert!(win.reset_at_ns > 1_000_000_000_000 + 2 * 86_400_000_000_000);

    // 5) Expiring past 30 d clears quota_reset_at_ns and limit_kind.
    clock.store(
        1_000_000_000_000 + (thirty_days_ms as i64) * 1_000_000 + 1,
        Ordering::SeqCst,
    );
    let expired = tracker
        .snapshot(key)
        .unwrap_or_else(|| panic!("expected expired snapshot"));
    assert_eq!(expired.quota_reset_at_ns, None);
    assert_eq!(expired.limit_kind, None);
}

#[tokio::test]
async fn canonical_account_id_and_scrubbed_pool_sync_prevent_pii_leaks() {
    let id1 = canonical_account_id("OpenAI", "user@example.com");
    let id2 = canonical_account_id(" openai ", "user@example.com");
    assert_eq!(id1, id2);
    let fp = account_fingerprint(id1);
    assert_eq!(fp.len(), 12);
    assert!(
        fp.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );

    assert_eq!(
        scrub_handle_label("user@example.com", id1),
        format!("acct-{fp}")
    );
    assert_eq!(
        scrub_handle_label("sk-secret-123456", id1),
        format!("acct-{fp}")
    );
    assert_eq!(scrub_handle_label("work-seat", id1), "work-seat");

    let updates = Arc::new(Mutex::new(Vec::new()));
    let pool = StickyCredentialPool::new(Arc::new(NoopRefresher));
    pool.set_sync_sink(Arc::new(CaptureSink(Arc::clone(&updates))));
    let email_handle = AccountHandle("alice@corp.example".to_owned());
    pool.add_account_with_ring(
        "openai",
        email_handle.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::OrgZdr,
    )
    .await;
    let _ = pool.report_status(&email_handle, 403, None).await;

    let captured = updates.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(captured.len(), 1);
    assert_eq!(
        captured[0].account_id,
        canonical_account_id("openai", "alice@corp.example")
    );
    assert_eq!(
        captured[0].account_fp,
        account_fingerprint(captured[0].account_id)
    );
    assert!(!captured[0].handle_label.contains('@'));
    assert_eq!(
        captured[0].handle_label,
        format!("acct-{}", captured[0].account_fp)
    );
}

#[tokio::test]
async fn trust_ring_blocks_org_to_personal_mesh_and_silent_local_downgrade() {
    let pool = StickyCredentialPool::new(Arc::new(NoopRefresher));
    let org = AccountHandle("org-zdr-1".to_owned());
    let personal = AccountHandle("personal-1".to_owned());
    let mesh = AccountHandle("mesh-1".to_owned());
    let local = AccountHandle("local-1".to_owned());
    pool.add_account_with_ring(
        "anthropic",
        org.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::OrgZdr,
    )
    .await;
    pool.add_account_with_ring(
        "anthropic",
        personal.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::Personal,
    )
    .await;
    pool.add_account_with_ring(
        "anthropic",
        mesh.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::Mesh,
    )
    .await;
    pool.add_account_with_ring(
        "anthropic",
        local.clone(),
        1,
        AuthKind::StaticApiKey,
        TrustRing::Local,
    )
    .await;

    let prefix = BlobDigest(ContentDigest([7u8; 32]));
    let lease = pool
        .select_for_thread(
            "anthropic",
            "t-org",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("expected org lease: {e}"));
    assert_eq!(lease.handle(), &org);
    drop(lease);

    // Exhaust OrgZdr; must NOT rotate to Personal, Mesh, or Local without opt-in.
    let _ = pool.report_status(&org, 429, Some(30_000)).await;
    let err = pool
        .select_for_thread(
            "anthropic",
            "t-org",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await;
    assert!(err.is_err());

    // Opt-in local downgrade succeeds cleanly.
    let local_lease = pool
        .select_for_thread(
            "anthropic",
            "t-org",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            true,
        )
        .await
        .unwrap_or_else(|e| panic!("expected local downgrade lease: {e}"));
    assert_eq!(local_lease.handle(), &local);
}

#[tokio::test]
async fn draining_hysteresis_keeps_warm_thread_and_fans_out_new_threads() {
    let clock = Arc::new(AtomicI64::new(5_000_000_000));
    let clock_fn = Arc::clone(&clock);
    let pool = StickyCredentialPool::with_clock(
        Arc::new(NoopRefresher),
        Arc::new(move || clock_fn.load(Ordering::SeqCst)),
    );
    let acct_a = AccountHandle("acct-a".to_owned());
    let acct_b = AccountHandle("acct-b".to_owned());
    pool.add_account_with_ring(
        "openai",
        acct_a.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::OrgZdr,
    )
    .await;
    pool.add_account_with_ring(
        "openai",
        acct_b.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::OrgZdr,
    )
    .await;

    let prefix = BlobDigest(ContentDigest([3u8; 32]));
    // 1) thread-1 pins to acct-a.
    let l1 = pool
        .select_for_thread(
            "openai",
            "thread-1",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("l1: {e}"));
    assert_eq!(l1.handle(), &acct_a);
    drop(l1);

    // 2) Mark acct-a Draining: warm thread-1 stays on acct-a; new thread-2 fans out to acct-b.
    assert!(pool.set_account_draining(&acct_a, true));
    let l1_warm = pool
        .select_for_thread(
            "openai",
            "thread-1",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("l1_warm: {e}"));
    assert_eq!(l1_warm.handle(), &acct_a);
    drop(l1_warm);

    let l2 = pool
        .select_for_thread(
            "openai",
            "thread-2",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("l2: {e}"));
    assert_eq!(l2.handle(), &acct_b);
    drop(l2);

    // 3) 429 on acct-a migrates & re-anchors thread-1 to acct-b (no ping-pong after cooldown).
    let state = pool.report_status(&acct_a, 429, Some(1_000)).await;
    assert!(matches!(state, QuarantineState::Cooldown { .. }));
    let l1_rot = pool
        .select_for_thread(
            "openai",
            "thread-1",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("l1_rot: {e}"));
    assert_eq!(l1_rot.handle(), &acct_b);
    drop(l1_rot);

    clock.store(10_000_000_000, Ordering::SeqCst);
    let l1_after = pool
        .select_for_thread(
            "openai",
            "thread-1",
            RotationStrategy::StickyCache,
            prefix,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("l1_after: {e}"));
    assert_eq!(l1_after.handle(), &acct_b);

    let ledger = pool.rotation_ledger();
    assert!(
        ledger
            .iter()
            .any(|r| r.trigger == RotationTrigger::SoftCapDrain)
    );
    assert!(ledger.iter().any(|r| {
        r.trigger == RotationTrigger::RateLimited429
            && r.cache_rebuild_expected
            && r.from_account_fp.is_some()
    }));
}

#[tokio::test]
async fn rotation_ledger_is_bounded_to_256_and_contains_no_raw_emails() {
    let pool = StickyCredentialPool::new(Arc::new(NoopRefresher));
    let a = AccountHandle("alpha@corp.example".to_owned());
    let b = AccountHandle("beta@corp.example".to_owned());
    pool.add_account_with_ring("openai", a.clone(), 1, AuthKind::OAuth, TrustRing::OrgZdr)
        .await;
    pool.add_account_with_ring("openai", b.clone(), 1, AuthKind::OAuth, TrustRing::OrgZdr)
        .await;

    for i in 0..300usize {
        let tid = format!("t-{i}");
        assert!(pool.pin_thread_account("openai", &tid, if i % 2 == 0 { &a } else { &b }));
    }
    let ledger = pool.rotation_ledger();
    assert_eq!(ledger.len(), MAX_ROTATION_LEDGER);
    assert_eq!(ledger[0].thread_id.as_deref(), Some("t-44"));
    assert_eq!(
        ledger[MAX_ROTATION_LEDGER - 1].thread_id.as_deref(),
        Some("t-299")
    );
    assert!(ledger.iter().all(|r| {
        !r.to_account_fp.contains('@')
            && r.from_account_fp
                .as_deref()
                .is_none_or(|f| !f.contains('@'))
            && !r.note.contains('@')
    }));
}
