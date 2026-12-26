#![cfg(feature = "pqc-tls")]
#![forbid(unsafe_code)]

//! Live `RFC 10024` `X25519MLKEM768` TLS 1.3 E2E tests over `srx-sandbox::pqc_tls`.

use rcgen::{
    BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, PKCS_ECDSA_P256_SHA256,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{
    ClientConfig, ClientConnection, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig,
    ServerConnection,
};
use srx_sandbox::{
    X25519MLKEM768, build_pqc_strict_webpki_client_config, build_pqc_tls13_client_config,
    pqc_ring_provider,
};
use std::io::{Read, Write};
use std::sync::Arc;

fn make_cert_material() -> Result<
    (
        CertificateDer<'static>,
        PrivateKeyDer<'static>,
        RootCertStore,
    ),
    String,
> {
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| format!("ca params: {e}"))?;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "srx-sandbox-pqc-tls-ca");
    let ca_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("ca key: {e}"))?;
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| format!("ca self_signed: {e}"))?;
    let ca_issuer = Issuer::new(ca_params, ca_key);

    let srv_params = CertificateParams::new(vec!["localhost".to_owned()])
        .map_err(|e| format!("srv params: {e}"))?;
    let srv_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("srv key: {e}"))?;
    let srv_cert = srv_params
        .signed_by(&srv_key, &ca_issuer)
        .map_err(|e| format!("srv sign: {e}"))?;
    let srv_der = PrivateKeyDer::try_from(srv_key.serialize_der())
        .map_err(|e| format!("srv key der: {e}"))?;

    let mut roots = RootCertStore::empty();
    roots
        .add(ca_cert.der().clone())
        .map_err(|e| format!("add root: {e}"))?;
    Ok((srv_cert.der().clone(), srv_der, roots))
}

fn drive_handshake(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let mut buf = Vec::new();
    for _ in 0..32 {
        if !client.is_handshaking() && !server.is_handshaking() {
            return Ok(());
        }
        while client.wants_write() {
            buf.clear();
            client
                .write_tls(&mut buf)
                .map_err(|e| format!("client write_tls: {e}"))?;
            let mut slice = buf.as_slice();
            server
                .read_tls(&mut slice)
                .map_err(|e| format!("server read_tls: {e}"))?;
            server
                .process_new_packets()
                .map_err(|e| format!("server process_new_packets: {e}"))?;
        }
        while server.wants_write() {
            buf.clear();
            server
                .write_tls(&mut buf)
                .map_err(|e| format!("server write_tls: {e}"))?;
            let mut slice = buf.as_slice();
            client
                .read_tls(&mut slice)
                .map_err(|e| format!("client read_tls: {e}"))?;
            client
                .process_new_packets()
                .map_err(|e| format!("client process_new_packets: {e}"))?;
        }
    }
    Err("TLS handshake did not complete within 32 turns".to_owned())
}

fn exchange_app_data(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
) -> Result<(), String> {
    let mut wire = Vec::new();
    client
        .writer()
        .write_all(b"ping-pqc")
        .map_err(|e| format!("client write app: {e}"))?;
    client
        .write_tls(&mut wire)
        .map_err(|e| format!("client write_tls app: {e}"))?;
    let mut slice = wire.as_slice();
    server
        .read_tls(&mut slice)
        .map_err(|e| format!("server read_tls app: {e}"))?;
    server
        .process_new_packets()
        .map_err(|e| format!("server process app: {e}"))?;
    let mut recv = [0u8; 8];
    server
        .reader()
        .read_exact(&mut recv)
        .map_err(|e| format!("server read app: {e}"))?;
    assert_eq!(&recv, b"ping-pqc");

    wire.clear();
    server
        .writer()
        .write_all(b"pong-pqc")
        .map_err(|e| format!("server write app: {e}"))?;
    server
        .write_tls(&mut wire)
        .map_err(|e| format!("server write_tls app: {e}"))?;
    let mut slice = wire.as_slice();
    client
        .read_tls(&mut slice)
        .map_err(|e| format!("client read_tls app: {e}"))?;
    client
        .process_new_packets()
        .map_err(|e| format!("client process app: {e}"))?;
    let mut recv_reply = [0u8; 8];
    client
        .reader()
        .read_exact(&mut recv_reply)
        .map_err(|e| format!("client read app: {e}"))?;
    assert_eq!(&recv_reply, b"pong-pqc");
    Ok(())
}

#[test]
fn live_archive_x25519mlkem768_tls13_handshake_and_downgrade_rejection() -> Result<(), String> {
    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        assert!(X25519MLKEM768.start().is_err());
        assert!(build_pqc_tls13_client_config(RootCertStore::empty()).is_err());
        assert!(build_pqc_strict_webpki_client_config().is_err());
        assert!(srx_sandbox::proxy_server::build_pqc_strict_rustls_client_config().is_ok());
        return Ok(());
    }

    // KX roundtrip and invalid share rejection.
    let client_kx = X25519MLKEM768
        .start()
        .map_err(|e| format!("kx start: {e}"))?;
    let server_kx = X25519MLKEM768
        .start_and_complete(client_kx.pub_key())
        .map_err(|e| format!("kx start_and_complete: {e}"))?;
    let client_ss = client_kx
        .complete(&server_kx.pub_key)
        .map_err(|e| format!("kx complete: {e}"))?;
    assert_eq!(client_ss.secret_bytes().len(), 64);
    assert_eq!(client_ss.secret_bytes(), server_kx.secret.secret_bytes());
    assert!(X25519MLKEM768.start_and_complete(&[0u8; 16]).is_err());
    assert!(X25519MLKEM768.start_and_complete(&[0u8; 1216]).is_err());
    let zero_kx = X25519MLKEM768
        .start()
        .map_err(|e| format!("zero kx start: {e}"))?;
    assert!(zero_kx.complete(&[0u8; 1120]).is_err());
    assert!(build_pqc_tls13_client_config(RootCertStore::empty()).is_err());

    // Ensure proxy_server helper delegates cleanly when live-linked.
    let _strict_cfg: ClientConfig =
        srx_sandbox::proxy_server::build_pqc_strict_rustls_client_config()
            .map_err(|e| format!("build_pqc_strict_rustls_client_config: {e}"))?;

    let (srv_cert, srv_key, roots) = make_cert_material()?;
    let client_cfg = Arc::new(
        build_pqc_tls13_client_config(roots)
            .map_err(|e| format!("build_pqc_tls13_client_config: {e}"))?,
    );
    let server_name = ServerName::try_from("localhost").map_err(|e| format!("server name: {e}"))?;

    // Hybrid X25519MLKEM768 TLS 1.3 handshake + app data.
    let pqc_server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("pqc srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert.clone()], srv_key.clone_key())
        .map_err(|e| format!("pqc srv cert: {e}"))?;
    let mut client = ClientConnection::new(Arc::clone(&client_cfg), server_name.clone())
        .map_err(|e| format!("client conn: {e}"))?;
    let mut server =
        ServerConnection::new(Arc::new(pqc_server_cfg)).map_err(|e| format!("server conn: {e}"))?;
    drive_handshake(&mut client, &mut server)?;
    assert_eq!(client.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        client.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        server.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    exchange_app_data(&mut client, &mut server)?;

    // Classical X25519 TLS 1.3 fallback against an X25519-only ring server.
    #[allow(deprecated)]
    let ring_provider_raw = rustls::crypto::ring::default_provider();
    let mut classical_provider = ring_provider_raw.clone();
    classical_provider.kx_groups = vec![rustls::crypto::ring::kx_group::X25519];
    let classical_server_cfg = ServerConfig::builder_with_provider(Arc::new(classical_provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("classical srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert.clone()], srv_key.clone_key())
        .map_err(|e| format!("classical srv cert: {e}"))?;
    let mut fb_client = ClientConnection::new(Arc::clone(&client_cfg), server_name.clone())
        .map_err(|e| format!("fb client: {e}"))?;
    let mut fb_server = ServerConnection::new(Arc::new(classical_server_cfg))
        .map_err(|e| format!("fb server: {e}"))?;
    drive_handshake(&mut fb_client, &mut fb_server)?;
    assert_eq!(fb_client.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        fb_client.negotiated_key_exchange_group().map(|g| g.name()),
        Some(NamedGroup::X25519)
    );
    exchange_app_data(&mut fb_client, &mut fb_server)?;

    // TLS 1.2 downgrade must be rejected by the TLS 1.3-only PQC client.
    let tls12_server_cfg = ServerConfig::builder_with_provider(Arc::new(ring_provider_raw))
        .with_protocol_versions(&[&rustls::version::TLS12])
        .map_err(|e| format!("tls12 srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert], srv_key)
        .map_err(|e| format!("tls12 srv cert: {e}"))?;
    let mut d_client =
        ClientConnection::new(client_cfg, server_name).map_err(|e| format!("d client: {e}"))?;
    let mut d_server =
        ServerConnection::new(Arc::new(tls12_server_cfg)).map_err(|e| format!("d server: {e}"))?;
    assert!(drive_handshake(&mut d_client, &mut d_server).is_err());

    Ok(())
}

fn make_cert_material_for(
    san_host: &str,
) -> Result<
    (
        CertificateDer<'static>,
        PrivateKeyDer<'static>,
        RootCertStore,
    ),
    String,
> {
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| format!("ca params: {e}"))?;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "srx-sandbox-pqc-proxy-ca");
    let ca_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("ca key: {e}"))?;
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| format!("ca self_signed: {e}"))?;
    let ca_issuer = Issuer::new(ca_params, ca_key);

    let srv_params = CertificateParams::new(vec![san_host.to_owned()])
        .map_err(|e| format!("srv params: {e}"))?;
    let srv_key =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|e| format!("srv key: {e}"))?;
    let srv_cert = srv_params
        .signed_by(&srv_key, &ca_issuer)
        .map_err(|e| format!("srv sign: {e}"))?;
    let srv_der = PrivateKeyDer::try_from(srv_key.serialize_der())
        .map_err(|e| format!("srv key der: {e}"))?;

    let mut roots = RootCertStore::empty();
    roots
        .add(ca_cert.der().clone())
        .map_err(|e| format!("add root: {e}"))?;
    Ok((srv_cert.der().clone(), srv_der, roots))
}

fn b64url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < data.len() {
            out.push(TABLE[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        }
        if i + 2 < data.len() {
            out.push(TABLE[(b2 & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

fn sign_test_receipt(
    sk: &ed25519_dalek::SigningKey,
    receipt_id: [u8; 16],
    body: &[u8],
    scope: &str,
    expires_ns: i64,
) -> Result<String, String> {
    use ed25519_dalek::Signer;
    use sha2::{Digest, Sha256};
    use srx_policy::{ActionRisk, ContentDigest, DeclassificationReceipt};

    let digest = ContentDigest(*blake3::hash(body).as_bytes());
    let mut receipt = DeclassificationReceipt {
        receipt_id,
        source_digest: digest,
        destination_scope: scope.to_owned(),
        action_risk: ActionRisk::ExternalMutation,
        approved_by: "sarvex".to_owned(),
        expires_ns,
        signature: [0u8; 64],
    };
    let mut h = Sha256::new();
    h.update(b"srx.declass.v1");
    h.update(receipt.receipt_id);
    h.update(receipt.source_digest.0);
    h.update((receipt.destination_scope.len() as u64).to_le_bytes());
    h.update(receipt.destination_scope.as_bytes());
    h.update([receipt.action_risk as u8]);
    h.update((receipt.approved_by.len() as u64).to_le_bytes());
    h.update(receipt.approved_by.as_bytes());
    h.update(receipt.expires_ns.to_le_bytes());
    let d = h.finalize();
    let mut msg = [0u8; 32];
    msg.copy_from_slice(&d);
    receipt.signature = sk.sign(&msg).to_bytes();
    let json = serde_json::to_vec(&receipt).map_err(|e| format!("receipt json: {e}"))?;
    Ok(b64url_encode(&json))
}

#[tokio::test]
async fn proxy_startup_with_pqc_strict_tls_fails_closed_when_unlinked() -> Result<(), String> {
    use srx_proto::{EgressTier, SessionId};
    use srx_sandbox::proxy_server::{
        AggregatorGuardPolicy, ProxyRunConfig, build_pqc_required_rustls_client_config,
        run_proxy_with_options,
    };
    use srx_sandbox::{ProxyConfig, ProxyMode, SandboxError};
    use std::sync::atomic::{AtomicBool, Ordering};

    if srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        return Ok(());
    }

    assert!(matches!(
        build_pqc_required_rustls_client_config(),
        Err(SandboxError::PolicyDenied(_))
    ));

    let sk = ed25519_dalek::SigningKey::from_bytes(&[0x42u8; 32]);
    let pubkey = sk.verifying_key().to_bytes();
    let run_cfg = ProxyRunConfig {
        proxy: ProxyConfig {
            session_id: SessionId([21u8; 16]),
            mode: ProxyMode::ScopedReverseProxy,
            egress_tier: EgressTier::InternetRelay,
            allowlist: Vec::new(),
            deny_private_ranges: true,
            max_body_bytes: 65_536,
        },
        upstream_base_url: "https://api.pqc.invalid".to_owned(),
        aggregator_policy: AggregatorGuardPolicy::default(),
        allow_lan_rfc1918: false,
        pqc_strict_tls: true,
    };

    let bound = Arc::new(AtomicBool::new(false));
    let bound_cb = Arc::clone(&bound);
    let err = run_proxy_with_options(run_cfg, pubkey, None, None, None, move |_| {
        bound_cb.store(true, Ordering::SeqCst);
    })
    .await;
    assert!(matches!(err, Err(SandboxError::PolicyDenied(_))));
    assert!(!bound.load(Ordering::SeqCst));
    Ok(())
}

#[tokio::test]
async fn live_scoped_reverse_proxy_negotiates_x25519mlkem768_and_rejects_tls12_upstream()
-> Result<(), String> {
    use srx_proto::{EgressTier, SessionId};
    use srx_sandbox::proxy_server::{
        AggregatorGuardPolicy, ProxyRunConfig, build_pqc_required_rustls_client_config,
        run_proxy_with_options,
    };
    use srx_sandbox::{PinnedAllowRule, ProxyConfig, ProxyMode};
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::oneshot;

    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        return Ok(());
    }

    let _required_cfg = build_pqc_required_rustls_client_config()
        .map_err(|e| format!("build_pqc_required_rustls_client_config: {e}"))?;

    let (srv_cert, srv_key, roots) = make_cert_material_for("api.pqc.invalid")?;
    let client_cfg = Arc::new(
        build_pqc_tls13_client_config(roots)
            .map_err(|e| format!("build_pqc_tls13_client_config: {e}"))?,
    );

    // 1. Live TLS 1.3 PQC upstream server behind ScopedReverseProxy.
    let pqc_server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("pqc srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert.clone()], srv_key.clone_key())
        .map_err(|e| format!("pqc srv cert: {e}"))?;
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(pqc_server_cfg));
    let up_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind pqc upstream: {e}"))?;
    let up_addr = up_listener
        .local_addr()
        .map_err(|e| format!("pqc upstream addr: {e}"))?;

    let (neg_tx, neg_rx) = oneshot::channel();
    let up_task = tokio::spawn(async move {
        let (tcp, _) = up_listener
            .accept()
            .await
            .map_err(|e| format!("accept: {e}"))?;
        let mut tls = acceptor
            .accept(tcp)
            .await
            .map_err(|e| format!("tls accept: {e}"))?;
        let (_, conn) = tls.get_ref();
        let proto = conn.protocol_version();
        let group = conn.negotiated_key_exchange_group().map(|g| g.name());
        let _ = neg_tx.send((proto, group));
        let mut buf = [0u8; 4096];
        let _ = tls.read(&mut buf).await;
        let body = r#"{"pqc":"ok"}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        tls.write_all(resp.as_bytes())
            .await
            .map_err(|e| format!("tls write: {e}"))?;
        let _ = tls.shutdown().await;
        Ok::<(), String>(())
    });

    let sk = ed25519_dalek::SigningKey::from_bytes(&[0x73u8; 32]);
    let pubkey = sk.verifying_key().to_bytes();
    let run_cfg = ProxyRunConfig {
        proxy: ProxyConfig {
            session_id: SessionId([22u8; 16]),
            mode: ProxyMode::ScopedReverseProxy,
            egress_tier: EgressTier::InternetRelay,
            allowlist: vec![PinnedAllowRule {
                scheme: "https".to_owned(),
                host: "api.pqc.invalid".to_owned(),
                path_prefix: "/v1/".to_owned(),
                credential_slot: String::new(),
                account_handle_header: None,
                require_cedar_permit: false,
                max_redirects: 0,
            }],
            deny_private_ranges: true,
            max_body_bytes: 65_536,
        },
        upstream_base_url: "https://api.pqc.invalid".to_owned(),
        aggregator_policy: AggregatorGuardPolicy::default(),
        allow_lan_rfc1918: false,
        pqc_strict_tls: true,
    };

    let (addr_tx, addr_rx) = oneshot::channel();
    let proxy_task = tokio::spawn(run_proxy_with_options(
        run_cfg.clone(),
        pubkey,
        None,
        Some(Arc::clone(&client_cfg)),
        Some(up_addr),
        move |addr| {
            let _ = addr_tx.send(addr);
        },
    ));
    let proxy_addr = addr_rx.await.map_err(|e| format!("proxy addr: {e}"))?;

    let req_body = br#"{"model":"pqc-test"}"#;
    let now_ns = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("clock: {e}"))?
            .as_nanos(),
    )
    .map_err(|e| format!("now_ns overflow: {e}"))?;
    let rcpt = sign_test_receipt(
        &sk,
        [0x11u8; 16],
        req_body,
        "https://api.pqc.invalid/v1/chat/completions",
        now_ns.saturating_add(60_000_000_000),
    )?;
    let http_req = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: api.pqc.invalid\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Srx-Declassification-Receipt: {rcpt}\r\nConnection: close\r\n\r\n",
        req_body.len()
    );
    let mut sock = TcpStream::connect(proxy_addr)
        .await
        .map_err(|e| format!("connect proxy: {e}"))?;
    sock.write_all(http_req.as_bytes())
        .await
        .map_err(|e| format!("write req head: {e}"))?;
    sock.write_all(req_body)
        .await
        .map_err(|e| format!("write req body: {e}"))?;
    let mut resp = String::new();
    sock.read_to_string(&mut resp)
        .await
        .map_err(|e| format!("read resp: {e}"))?;
    assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"), "got resp: {resp}");
    assert!(resp.ends_with(r#"{"pqc":"ok"}"#), "got resp: {resp}");

    let (proto, group) = neg_rx.await.map_err(|e| format!("neg rx: {e}"))?;
    assert_eq!(proto, Some(ProtocolVersion::TLSv1_3));
    assert_eq!(group, Some(NamedGroup::X25519MLKEM768));

    proxy_task.abort();
    up_task.await.map_err(|e| format!("up join: {e}"))??;

    // 2. TLS 1.2-only upstream must be rejected with 502 Bad Gateway.
    #[allow(deprecated)]
    let ring_provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls12_server_cfg = ServerConfig::builder_with_provider(ring_provider)
        .with_protocol_versions(&[&rustls::version::TLS12])
        .map_err(|e| format!("tls12 srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert], srv_key)
        .map_err(|e| format!("tls12 srv cert: {e}"))?;
    let tls12_acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(tls12_server_cfg));
    let up12_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind tls12 upstream: {e}"))?;
    let up12_addr = up12_listener
        .local_addr()
        .map_err(|e| format!("tls12 upstream addr: {e}"))?;
    let up12_task = tokio::spawn(async move {
        if let Ok((tcp, _)) = up12_listener.accept().await {
            let _ = tls12_acceptor.accept(tcp).await;
        }
    });

    let (addr12_tx, addr12_rx) = oneshot::channel();
    let proxy12_task = tokio::spawn(run_proxy_with_options(
        run_cfg,
        pubkey,
        None,
        Some(client_cfg),
        Some(up12_addr),
        move |addr| {
            let _ = addr12_tx.send(addr);
        },
    ));
    let proxy12_addr = addr12_rx.await.map_err(|e| format!("proxy12 addr: {e}"))?;

    let rcpt12 = sign_test_receipt(
        &sk,
        [0x12u8; 16],
        req_body,
        "https://api.pqc.invalid/v1/chat/completions",
        now_ns.saturating_add(60_000_000_000),
    )?;
    let http_req12 = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: api.pqc.invalid\r\nContent-Type: application/json\r\nContent-Length: {}\r\nX-Srx-Declassification-Receipt: {rcpt12}\r\nConnection: close\r\n\r\n",
        req_body.len()
    );
    let mut sock12 = TcpStream::connect(proxy12_addr)
        .await
        .map_err(|e| format!("connect proxy12: {e}"))?;
    sock12
        .write_all(http_req12.as_bytes())
        .await
        .map_err(|e| format!("write req12 head: {e}"))?;
    sock12
        .write_all(req_body)
        .await
        .map_err(|e| format!("write req12 body: {e}"))?;
    let mut resp12 = String::new();
    sock12
        .read_to_string(&mut resp12)
        .await
        .map_err(|e| format!("read resp12: {e}"))?;
    assert!(
        resp12.starts_with("HTTP/1.1 502 Bad Gateway\r\n"),
        "expected 502 Bad Gateway for TLS 1.2 upstream, got: {resp12}"
    );

    proxy12_task.abort();
    up12_task.abort();
    Ok(())
}

#[tokio::test]
async fn live_hub_download_negotiates_x25519mlkem768_and_fails_closed_when_unlinked()
-> Result<(), String> {
    use sha2::{Digest, Sha256};
    use srx_proto::EgressTier;
    use srx_sandbox::{
        HubDownloadPolicy, HubFetchTarget, PinnedAllowRule, SandboxError, download_hub_artifact,
    };
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::oneshot;

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("clock: {e}"))?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-pqc-hub-{}-{nonce}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("create temp dir: {e}"))?;
    let dest = dir.join("artifact.bin");
    let allowlist = vec![PinnedAllowRule {
        scheme: "https".to_owned(),
        host: "hub.pqc.invalid".to_owned(),
        path_prefix: "/v1/".to_owned(),
        credential_slot: String::new(),
        account_handle_header: None,
        require_cedar_permit: false,
        max_redirects: 0,
    }];
    let target = HubFetchTarget {
        url: "https://hub.pqc.invalid/v1/artifact.bin".to_owned(),
        max_bytes: 1024,
        expected_sha256: None,
    };

    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        let policy = HubDownloadPolicy {
            egress_tier: EgressTier::InternetRelay,
            allow_lan_rfc1918: false,
            pqc_strict_tls: true,
            allowlist,
            redirect_host_allowlist: Vec::new(),
            max_redirects: 0,
            auth_bearer: None,
            tls_config: None,
            tls_addr_override: None,
        };
        let err = download_hub_artifact(&target, &dest, &policy).await;
        let _ = std::fs::remove_dir_all(&dir);
        assert!(matches!(err, Err(SandboxError::PolicyDenied(_))));
        return Ok(());
    }

    let payload = b"sharbh-pqc-hub-payload";
    let mut expected_hex = String::with_capacity(64);
    for b in Sha256::digest(payload) {
        expected_hex.push_str(&format!("{b:02x}"));
    }

    let (srv_cert, srv_key, roots) = make_cert_material_for("hub.pqc.invalid")?;
    let client_cfg = Arc::new(
        build_pqc_tls13_client_config(roots)
            .map_err(|e| format!("build_pqc_tls13_client_config: {e}"))?,
    );
    let pqc_server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("pqc srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert], srv_key)
        .map_err(|e| format!("pqc srv cert: {e}"))?;
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(pqc_server_cfg));
    let up_listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind hub upstream: {e}"))?;
    let up_addr = up_listener
        .local_addr()
        .map_err(|e| format!("hub upstream addr: {e}"))?;

    let (neg_tx, neg_rx) = oneshot::channel();
    let up_task = tokio::spawn(async move {
        let (tcp, _) = up_listener
            .accept()
            .await
            .map_err(|e| format!("accept: {e}"))?;
        let mut tls = acceptor
            .accept(tcp)
            .await
            .map_err(|e| format!("tls accept: {e}"))?;
        let (_, conn) = tls.get_ref();
        let proto = conn.protocol_version();
        let group = conn.negotiated_key_exchange_group().map(|g| g.name());
        let _ = neg_tx.send((proto, group));
        let mut buf = [0u8; 4096];
        let _ = tls.read(&mut buf).await;
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        );
        tls.write_all(head.as_bytes())
            .await
            .map_err(|e| format!("write head: {e}"))?;
        tls.write_all(payload)
            .await
            .map_err(|e| format!("write body: {e}"))?;
        let _ = tls.shutdown().await;
        Ok::<(), String>(())
    });

    let policy = HubDownloadPolicy {
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        pqc_strict_tls: true,
        allowlist,
        redirect_host_allowlist: Vec::new(),
        max_redirects: 0,
        auth_bearer: None,
        tls_config: Some(client_cfg),
        tls_addr_override: Some(up_addr),
    };
    let fetched = download_hub_artifact(&target, &dest, &policy)
        .await
        .map_err(|e| format!("download_hub_artifact: {e}"))?;
    up_task.await.map_err(|e| format!("up join: {e}"))??;

    let bytes = std::fs::read(&dest).map_err(|e| format!("read dest: {e}"))?;
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(bytes, payload);
    assert_eq!(fetched.sha256, expected_hex);

    let (proto, group) = neg_rx.await.map_err(|e| format!("neg rx: {e}"))?;
    assert_eq!(proto, Some(ProtocolVersion::TLSv1_3));
    assert_eq!(group, Some(NamedGroup::X25519MLKEM768));
    Ok(())
}

#[cfg(feature = "oci-fetch")]
#[tokio::test]
async fn live_oci_pull_negotiates_x25519mlkem768_and_fails_closed_when_unlinked()
-> Result<(), String> {
    use sha2::{Digest, Sha256};
    use srx_proto::EgressTier;
    use srx_sandbox::{MAX_OCI_REDIRECTS, OciFetchPolicy, SandboxError, pull_verified_oci_blob};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let blob = b"sharbh-pqc-oci-wasm-v1".to_vec();
    let mut blob_sha = String::with_capacity(64);
    for b in Sha256::digest(&blob) {
        blob_sha.push_str(&format!("{b:02x}"));
    }
    let media_type = "application/vnd.wasm.content.layer.v1+wasm";
    let manifest_bytes = format!(
        r#"{{"schemaVersion":2,"mediaType":"application/vnd.oci.image.manifest.v1+json","layers":[{{"mediaType":"{media_type}","digest":"sha256:{blob_sha}","size":{}}}]}}"#,
        blob.len()
    )
    .into_bytes();
    let mut manifest_sha = String::with_capacity(64);
    for b in Sha256::digest(&manifest_bytes) {
        manifest_sha.push_str(&format!("{b:02x}"));
    }
    let manifest_path = format!("/v2/sharbhdev/plugins/pqc/manifests/sha256:{manifest_sha}");
    let blob_path = format!("/v2/sharbhdev/plugins/pqc/blobs/sha256:{blob_sha}");
    let uri = format!("oci://ghcr.io/sharbhdev/plugins/pqc@sha256:{manifest_sha}");

    if !srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        let policy = OciFetchPolicy {
            egress_tier: EgressTier::InternetRelay,
            allow_lan_rfc1918: false,
            pqc_strict_tls: true,
            max_artifact_bytes: 1024 * 1024,
            allowed_registries: vec!["ghcr.io".to_owned()],
            allowed_redirect_hosts: Vec::new(),
            max_redirects: MAX_OCI_REDIRECTS,
            timeout_secs: 5,
            tls_config: None,
            tls_addr_override: None,
        };
        let err = pull_verified_oci_blob(&uri, &policy).await;
        assert!(matches!(err, Err(SandboxError::PolicyDenied(_))));
        return Ok(());
    }

    let (srv_cert, srv_key, roots) = make_cert_material_for("ghcr.io")?;
    let client_cfg = Arc::new(
        build_pqc_tls13_client_config(roots)
            .map_err(|e| format!("build_pqc_tls13_client_config: {e}"))?,
    );
    let pqc_server_cfg = ServerConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("pqc srv versions: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![srv_cert], srv_key)
        .map_err(|e| format!("pqc srv cert: {e}"))?;
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(pqc_server_cfg));
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("bind oci upstream: {e}"))?;
    let addr = listener
        .local_addr()
        .map_err(|e| format!("oci upstream addr: {e}"))?;

    let blob_for_srv = blob.clone();
    let srv_task = tokio::spawn(async move {
        let mut negotiated = Vec::with_capacity(2);
        for _ in 0..2 {
            let (tcp, _) = listener
                .accept()
                .await
                .map_err(|e| format!("accept: {e}"))?;
            let mut tls = acceptor
                .accept(tcp)
                .await
                .map_err(|e| format!("tls accept: {e}"))?;
            let (_, conn) = tls.get_ref();
            negotiated.push((
                conn.protocol_version(),
                conn.negotiated_key_exchange_group().map(|g| g.name()),
            ));
            let mut buf = vec![0u8; 4096];
            let n = tls
                .read(&mut buf)
                .await
                .map_err(|e| format!("tls read: {e}"))?;
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let path = first_line.split_whitespace().nth(1).unwrap_or("");
            let (ctype, body) = if path == manifest_path {
                (
                    "application/vnd.oci.image.manifest.v1+json",
                    manifest_bytes.as_slice(),
                )
            } else if path == blob_path {
                (media_type, blob_for_srv.as_slice())
            } else {
                return Err(format!("unexpected OCI request path: {path}"));
            };
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            tls.write_all(head.as_bytes())
                .await
                .map_err(|e| format!("write head: {e}"))?;
            tls.write_all(body)
                .await
                .map_err(|e| format!("write body: {e}"))?;
            let _ = tls.shutdown().await;
        }
        Ok::<_, String>(negotiated)
    });

    let policy = OciFetchPolicy {
        egress_tier: EgressTier::InternetRelay,
        allow_lan_rfc1918: false,
        pqc_strict_tls: true,
        max_artifact_bytes: 1024 * 1024,
        allowed_registries: vec!["ghcr.io".to_owned()],
        allowed_redirect_hosts: Vec::new(),
        max_redirects: MAX_OCI_REDIRECTS,
        timeout_secs: 5,
        tls_config: Some(client_cfg),
        tls_addr_override: Some(addr),
    };
    let pulled = pull_verified_oci_blob(&uri, &policy)
        .await
        .map_err(|e| format!("pull_verified_oci_blob: {e}"))?;
    let negotiated = srv_task.await.map_err(|e| format!("srv join: {e}"))??;

    assert_eq!(pulled.bytes, blob);
    assert_eq!(negotiated.len(), 2);
    for (proto, group) in negotiated {
        assert_eq!(proto, Some(ProtocolVersion::TLSv1_3));
        assert_eq!(group, Some(NamedGroup::X25519MLKEM768));
    }
    Ok(())
}
