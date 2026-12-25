//! Bounded PDF stream decompression and obfuscated action rejection tests (`INV-GUI-12`).

use srx_webview::{WebviewError, render_pdf_visual_preview};

fn encode_ascii85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for chunk in data.chunks(4) {
        let mut buf = [0u8; 4];
        buf[..chunk.len()].copy_from_slice(chunk);
        let mut val = u32::from_be_bytes(buf);
        if chunk.len() == 4 && val == 0 {
            out.push(b'z');
            continue;
        }
        let mut digits = [0u8; 5];
        for slot in digits.iter_mut().rev() {
            *slot = (val % 85) as u8 + b'!';
            val /= 85;
        }
        let take = if chunk.len() == 4 { 5 } else { chunk.len() + 1 };
        out.extend_from_slice(&digits[..take]);
    }
    out.extend_from_slice(b"~>");
    out
}

fn wrap_pdf(obj_header: &str, stream_body: &[u8]) -> Vec<u8> {
    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n2 0 obj << /Type /Page >> endobj\n3 0 obj << ");
    pdf.extend_from_slice(obj_header.as_bytes());
    pdf.extend_from_slice(b" >>\nstream\n");
    pdf.extend_from_slice(stream_body);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");
    pdf
}

#[test]
fn valid_flate_compressed_pdf_passes() -> Result<(), WebviewError> {
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(b"(Safe hello text)", 6);
    let pdf = wrap_pdf("/Filter /FlateDecode", &compressed);
    let out = render_pdf_visual_preview(&pdf, 0, 64, 64)?;
    assert_eq!(out.pdf_version, "1.7");
    Ok(())
}

#[test]
fn rejects_flate_hidden_forbidden_actions_and_hex_escapes() {
    for payload in [
        b"/JavaScript (app.alert(1))".as_slice(),
        b"/J#61vaScript (app.alert(1))".as_slice(),
        b"/JS (1)".as_slice(),
        b"/Launch << /F (cmd.exe) >>".as_slice(),
        b"/OpenAction << /S /JS >>".as_slice(),
        b"/SubmitForm << /F (https://evil.example) >>".as_slice(),
        b"/RichMedia".as_slice(),
        b"/URI (https://evil.example)".as_slice(),
    ] {
        let compressed = miniz_oxide::deflate::compress_to_vec_zlib(payload, 6);
        let pdf = wrap_pdf("/Filter /FlateDecode", &compressed);
        assert!(
            matches!(
                render_pdf_visual_preview(&pdf, 0, 64, 64),
                Err(WebviewError::PdfRejected(_))
            ),
            "expected rejection for payload {:?}",
            String::from_utf8_lossy(payload)
        );
    }
}

#[test]
fn rejects_chained_ascii85_flate_and_objstm_hidden_js() {
    let flate = miniz_oxide::deflate::compress_to_vec_zlib(b"/JS (evil)", 6);
    let chained = encode_ascii85(&flate);
    let pdf_chained = wrap_pdf("/Filter [/ASCII85Decode /FlateDecode]", &chained);
    assert!(matches!(
        render_pdf_visual_preview(&pdf_chained, 0, 64, 64),
        Err(WebviewError::PdfRejected(_))
    ));

    let objstm_pdf = wrap_pdf("/Type /ObjStm /Filter /FlateDecode", &flate);
    assert!(matches!(
        render_pdf_visual_preview(&objstm_pdf, 0, 64, 64),
        Err(WebviewError::PdfRejected(_))
    ));
}

#[test]
fn rejects_flate_zip_bomb_ratio_cap() {
    let zeros = vec![0u8; 256 * 1024];
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&zeros, 9);
    let pdf = wrap_pdf("/Filter /FlateDecode", &compressed);
    assert!(matches!(
        render_pdf_visual_preview(&pdf, 0, 64, 64),
        Err(WebviewError::PdfRejected(_))
    ));
}
