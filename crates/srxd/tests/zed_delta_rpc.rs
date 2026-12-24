//! Integration tests for lean `srxd` Zed Delta RPC backing state (`CMD_DELTA_*`, `0x00B8..=0x00BF`).

use srx_proto::{
    DeltaBlameReq, DeltaCommentReq, DeltaForkReq, DeltaRecordOpReq, DeltaRewindReq, DeltaShareReq,
    DeltaSwitchReq,
};
use srxd::delta::DeltaDaemonState;

#[test]
fn delta_daemon_state_records_scrubs_forks_rewinds_blames_comments_and_refuses_clouds() {
    let mut state = DeltaDaemonState::new(b"test-seed-key-material");

    // 1. Record an operation containing a secret and BiDi control char.
    let op1 = match state.record_op(&DeltaRecordOpReq {
        parent_op_ids: Vec::new(),
        thread_id: "thread-main".to_owned(),
        turn_id: 1,
        worktree_id: "vwt-main".to_owned(),
        author_kind: "agent".to_owned(),
        author_label: "local-default".to_owned(),
        acp_source: Some("srx".to_owned()),
        change_id_hex: "0123456789abcdef0123456789abcdef".to_owned(),
        diff_bytes_b64: "K2ZuIG1haW4oKSB7fQ==".to_owned(),
        prompt_text: "fix bug with sk-secret123456".to_owned(),
        file_path: "src/main.rs".to_owned(),
        line_start: 10,
        line_end: 20,
        line_delta: 4,
        summary: "Updated main\u{202E} using sk-secret123456 and ghp_abc123".to_owned(),
        timestamp_ns: 1_000,
    }) {
        Ok(r) => r,
        Err(e) => panic!("record_op failed: {e}"),
    };
    assert_eq!(op1.op_id, 1);
    assert!(!op1.summary.contains("sk-secret"));
    assert!(!op1.summary.contains("ghp_abc123"));
    assert!(!op1.summary.contains('\u{202E}'));
    assert!(op1.summary.contains("[REDACTED]"));
    assert_eq!(op1.patch_hash_hex.len(), 64);
    assert_eq!(op1.prompt_digest_hex.len(), 64);

    // 2. Add and remap an anchored comment.
    let c1 = match state.comment(&DeltaCommentReq {
        action: "add".to_owned(),
        comment_id: None,
        thread_id: "thread-main".to_owned(),
        file_path: "src/main.rs".to_owned(),
        line_1based: 15,
        op_id: op1.op_id,
        author: "reviewer".to_owned(),
        body: "Verify bounds with AKIAIOSFODNN7EXAMPLE".to_owned(),
        resolved: false,
    }) {
        Ok(c) => c,
        Err(e) => panic!("add comment failed: {e}"),
    };
    assert!(!c1.body.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(c1.body.contains("[REDACTED]"));

    // A second edit above line 15 shifts the anchored comment down by 3.
    let op2 = match state.record_op(&DeltaRecordOpReq {
        parent_op_ids: vec![op1.op_id],
        thread_id: "thread-main".to_owned(),
        turn_id: 2,
        worktree_id: "vwt-main".to_owned(),
        author_kind: "human".to_owned(),
        author_label: "dev".to_owned(),
        acp_source: None,
        change_id_hex: "fedcba9876543210fedcba9876543210".to_owned(),
        diff_bytes_b64: "K2xldCB4ID0gMTs=".to_owned(),
        prompt_text: String::new(),
        file_path: "src/main.rs".to_owned(),
        line_start: 1,
        line_end: 5,
        line_delta: 3,
        summary: "Insert imports".to_owned(),
        timestamp_ns: 2_000,
    }) {
        Ok(r) => r,
        Err(e) => panic!("second record_op failed: {e}"),
    };
    let snap = state.snapshot();
    assert_eq!(snap.comments[0].line_1based, 18);

    // 3. Resolve comment.
    let resolved = match state.comment(&DeltaCommentReq {
        action: "resolve".to_owned(),
        comment_id: Some(c1.id),
        thread_id: String::new(),
        file_path: String::new(),
        line_1based: 0,
        op_id: 0,
        author: String::new(),
        body: String::new(),
        resolved: true,
    }) {
        Ok(c) => c,
        Err(e) => panic!("resolve failed: {e}"),
    };
    assert!(resolved.resolved);

    // 4. Agent Blame returns the matching operation.
    let blame = match state.blame(&DeltaBlameReq {
        file_path: "src/main.rs".to_owned(),
        line_1based: 12,
    }) {
        Ok(b) => b,
        Err(e) => panic!("blame failed: {e}"),
    };
    assert_eq!(blame.op.as_ref().map(|o| o.op_id), Some(op1.op_id));

    // 5. Fork, switch, and immutably rewind virtual worktree (ops preserved!).
    let wt = match state.fork_worktree(&DeltaForkReq {
        name: "experiment".to_owned(),
        from_op_id: op1.op_id,
        thread_id: "thread-exp".to_owned(),
    }) {
        Ok(w) => w,
        Err(e) => panic!("fork failed: {e}"),
    };
    assert_eq!(wt.id, "vwt-2");
    assert_eq!(wt.head_op_id, op1.op_id);

    let switched = match state.switch_worktree(&DeltaSwitchReq {
        worktree_id: wt.id.clone(),
    }) {
        Ok(w) => w,
        Err(e) => panic!("switch failed: {e}"),
    };
    assert_eq!(switched.id, "vwt-2");

    let rewound = match state.rewind(&DeltaRewindReq {
        worktree_id: "vwt-main".to_owned(),
        target_op_id: op1.op_id,
    }) {
        Ok(w) => w,
        Err(e) => panic!("rewind failed: {e}"),
    };
    assert_eq!(rewound.head_op_id, op1.op_id);
    // Both immutable ops remain intact.
    assert_eq!(state.snapshot().ops.len(), 2);
    assert_eq!(state.snapshot().ops[1].op_id, op2.op_id);

    // 6. Share refuses proprietary clouds and accepts self-hosted relays.
    for forbidden in [
        "https://delta.dev/relay",
        "https://api.zed.dev/relay",
        "https://zed.industries/sync",
        "http://evil.example.org/relay",
    ] {
        assert!(
            state
                .share(&DeltaShareReq {
                    thread_id: "thread-exp".to_owned(),
                    relay_url: forbidden.to_owned(),
                })
                .is_err(),
            "expected refusal for {forbidden}"
        );
    }
    let ok = match state.share(&DeltaShareReq {
        thread_id: "thread-exp".to_owned(),
        relay_url: "https://relay.example.org".to_owned(),
    }) {
        Ok(r) => r,
        Err(e) => panic!("share failed: {e}"),
    };
    assert_eq!(
        ok.link,
        "srx://thread/thread-exp?relay=https://relay.example.org"
    );
}

#[test]
fn delta_daemon_state_rejects_relay_bypasses_parent_flood_and_redacts_bearer_credentials() {
    let mut state = DeltaDaemonState::new(b"test-seed-hardening");

    // 1. Relay URL and thread_id bypasses are rejected.
    for bypass in [
        "https://ok@delta.dev/relay",
        "https://delta.dev./relay",
        "https://api.zed.dev./relay",
        "https://delta.dev?x=1",
        "https://delta.dev#x",
        "http://localhost.evil.com/relay",
        "http://127.0.0.1.nip.io/relay",
        "https://relay.example.org&inject=1",
        "https:///empty",
    ] {
        assert!(
            state
                .share(&DeltaShareReq {
                    thread_id: "thread-main".to_owned(),
                    relay_url: bypass.to_owned(),
                })
                .is_err(),
            "expected bypass refusal for {bypass}"
        );
    }
    assert!(
        state
            .share(&DeltaShareReq {
                thread_id: "..".to_owned(),
                relay_url: "https://relay.example.org".to_owned(),
            })
            .is_err()
    );
    assert!(
        state
            .share(&DeltaShareReq {
                thread_id: "thread-main".to_owned(),
                relay_url: "http://[::1]:8080/relay".to_owned(),
            })
            .is_ok()
    );
    assert!(
        state
            .share(&DeltaShareReq {
                thread_id: "thread-main".to_owned(),
                relay_url: "https://relay.example.org:8443/v1".to_owned(),
            })
            .is_ok()
    );

    // 2. Invalid file paths, parent_op_ids, and oversized prompt_text are rejected.
    for bad_path in [
        "./src/main.rs",
        "src//main.rs",
        "C:foo",
        "src/\u{200B}main.rs",
    ] {
        assert!(
            state
                .record_op(&DeltaRecordOpReq {
                    parent_op_ids: Vec::new(),
                    thread_id: "thread-main".to_owned(),
                    turn_id: 1,
                    worktree_id: "vwt-main".to_owned(),
                    author_kind: "agent".to_owned(),
                    author_label: "local".to_owned(),
                    acp_source: None,
                    change_id_hex: "0".repeat(32),
                    diff_bytes_b64: String::new(),
                    prompt_text: String::new(),
                    file_path: bad_path.to_owned(),
                    line_start: 1,
                    line_end: 1,
                    line_delta: 0,
                    summary: "bad".to_owned(),
                    timestamp_ns: 1,
                })
                .is_err(),
            "expected bad path refusal for {bad_path:?}"
        );
    }
    assert!(
        state
            .record_op(&DeltaRecordOpReq {
                parent_op_ids: (1..=65).collect(),
                thread_id: "thread-main".to_owned(),
                turn_id: 1,
                worktree_id: "vwt-main".to_owned(),
                author_kind: "agent".to_owned(),
                author_label: "local".to_owned(),
                acp_source: None,
                change_id_hex: "0".repeat(32),
                diff_bytes_b64: String::new(),
                prompt_text: String::new(),
                file_path: "src/lib.rs".to_owned(),
                line_start: 1,
                line_end: 1,
                line_delta: 0,
                summary: "too many parents".to_owned(),
                timestamp_ns: 1,
            })
            .is_err()
    );
    assert!(
        state
            .record_op(&DeltaRecordOpReq {
                parent_op_ids: vec![99],
                thread_id: "thread-main".to_owned(),
                turn_id: 1,
                worktree_id: "vwt-main".to_owned(),
                author_kind: "agent".to_owned(),
                author_label: "local".to_owned(),
                acp_source: None,
                change_id_hex: "0".repeat(32),
                diff_bytes_b64: String::new(),
                prompt_text: String::new(),
                file_path: "src/lib.rs".to_owned(),
                line_start: 1,
                line_end: 1,
                line_delta: 0,
                summary: "unknown parent".to_owned(),
                timestamp_ns: 1,
            })
            .is_err()
    );
    assert!(
        state
            .record_op(&DeltaRecordOpReq {
                parent_op_ids: Vec::new(),
                thread_id: "thread-main".to_owned(),
                turn_id: 1,
                worktree_id: "vwt-main".to_owned(),
                author_kind: "agent".to_owned(),
                author_label: "local".to_owned(),
                acp_source: None,
                change_id_hex: "0".repeat(32),
                diff_bytes_b64: String::new(),
                prompt_text: "x".repeat(srxd::delta::MAX_DAEMON_DELTA_DIFF_BYTES + 1),
                file_path: "src/lib.rs".to_owned(),
                line_start: 1,
                line_end: 1,
                line_delta: 0,
                summary: "oversized prompt".to_owned(),
                timestamp_ns: 1,
            })
            .is_err()
    );

    // 3. Bearer credential and key=value secret redaction.
    let op1 = match state.record_op(&DeltaRecordOpReq {
        parent_op_ids: Vec::new(),
        thread_id: "thread-main".to_owned(),
        turn_id: 1,
        worktree_id: "vwt-main".to_owned(),
        author_kind: "agent".to_owned(),
        author_label: "local".to_owned(),
        acp_source: None,
        change_id_hex: "0".repeat(32),
        diff_bytes_b64: String::new(),
        prompt_text: String::new(),
        file_path: "src/lib.rs".to_owned(),
        line_start: 1,
        line_end: 2,
        line_delta: 0,
        summary: "Authorization: Bearer super-secret-jwt token=sk-secret999".to_owned(),
        timestamp_ns: 2,
    }) {
        Ok(r) => r,
        Err(e) => panic!("record_op failed: {e}"),
    };
    assert!(!op1.summary.contains("super-secret-jwt"));
    assert!(!op1.summary.contains("sk-secret999"));
    assert!(op1.summary.contains("[REDACTED]"));

    // Duplicate parent rejected.
    assert!(
        state
            .record_op(&DeltaRecordOpReq {
                parent_op_ids: vec![op1.op_id, op1.op_id],
                thread_id: "thread-main".to_owned(),
                turn_id: 2,
                worktree_id: "vwt-main".to_owned(),
                author_kind: "agent".to_owned(),
                author_label: "local".to_owned(),
                acp_source: None,
                change_id_hex: "1".repeat(32),
                diff_bytes_b64: String::new(),
                prompt_text: String::new(),
                file_path: "src/lib.rs".to_owned(),
                line_start: 1,
                line_end: 2,
                line_delta: 0,
                summary: "dup parent".to_owned(),
                timestamp_ns: 3,
            })
            .is_err()
    );

    // 4. Empty/control-only comment body rejected.
    assert!(
        state
            .comment(&DeltaCommentReq {
                action: "add".to_owned(),
                comment_id: None,
                thread_id: "thread-main".to_owned(),
                file_path: "src/lib.rs".to_owned(),
                line_1based: 1,
                op_id: op1.op_id,
                author: "rev".to_owned(),
                body: "\u{200B}\u{202E}\n\t ".to_owned(),
                resolved: false,
            })
            .is_err()
    );
}
