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
