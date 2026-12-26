//! Zero-dependency loopback static preview server (`cargo xtask site serve`).

use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const DEFAULT_SERVE_DIR: &str = "dist/website";
const DEFAULT_SERVE_PORT: u16 = 8080;
const MAX_REQUEST_BYTES: usize = 16 * 1024;
const MAX_SERVE_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CONCURRENT_CONNS: usize = 32;
const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0o400000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0o4000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn is_unsafe_path_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

struct ConnGuard(Arc<AtomicUsize>);

impl Drop for ConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeConfig {
    pub root: PathBuf,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResolveError {
    BadRequest,
    Forbidden,
    NotFound,
}

pub fn print_serve_usage() {
    println!("Usage: cargo xtask site serve [--dir <path>] [--port <u16>]");
    println!("  --dir <path>   Static output directory (default: {DEFAULT_SERVE_DIR})");
    println!("  --port <u16>   Loopback port on 127.0.0.1 (default: {DEFAULT_SERVE_PORT})");
}

pub fn parse_serve_args(repo_root: &Path, args: &[String]) -> Result<Option<ServeConfig>, String> {
    let mut dir: Option<PathBuf> = None;
    let mut port = DEFAULT_SERVE_PORT;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                print_serve_usage();
                return Ok(None);
            }
            "--dir" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "Missing path after --dir.".to_owned())?;
                if val.is_empty() || val.chars().any(is_unsafe_path_char) {
                    return Err("Invalid --dir value.".to_owned());
                }
                dir = Some(PathBuf::from(val));
                i += 2;
            }
            "--port" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| "Missing port number after --port.".to_owned())?;
                port = val
                    .parse::<u16>()
                    .map_err(|_| "Invalid --port value.".to_owned())?;
                i += 2;
            }
            _ => {
                return Err("Unknown site serve argument.".to_owned());
            }
        }
    }

    let raw_root = dir.unwrap_or_else(|| repo_root.join(DEFAULT_SERVE_DIR));
    let root = validate_root_dir(&raw_root)?;
    Ok(Some(ServeConfig { root, port }))
}

fn validate_root_dir(raw_root: &Path) -> Result<PathBuf, String> {
    let meta = fs::symlink_metadata(raw_root)
        .map_err(|e| format!("Serve root '{}' is unavailable: {e}", raw_root.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(format!(
            "Serve root '{}' must be a regular non-symlink directory.",
            raw_root.display()
        ));
    }
    fs::canonicalize(raw_root).map_err(|e| {
        format!(
            "Failed canonicalizing serve root '{}': {e}",
            raw_root.display()
        )
    })
}

pub fn run_serve(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(cfg) = parse_serve_args(repo_root, args)? else {
        return Ok(());
    };
    let listener = TcpListener::bind(("127.0.0.1", cfg.port))
        .map_err(|e| format!("Failed binding 127.0.0.1:{}: {e}", cfg.port))?;
    let bound = listener
        .local_addr()
        .map_err(|e| format!("Failed reading bound address: {e}"))?;
    println!(
        "Serving {} on http://{bound}/ (Ctrl+C to stop)",
        cfg.root.display()
    );
    let active_conns = Arc::new(AtomicUsize::new(0));
    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                let acquired = {
                    let mut cur = active_conns.load(Ordering::Acquire);
                    loop {
                        if cur >= MAX_CONCURRENT_CONNS {
                            break false;
                        }
                        match active_conns.compare_exchange_weak(
                            cur,
                            cur + 1,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        ) {
                            Ok(_) => break true,
                            Err(actual) => cur = actual,
                        }
                    }
                };
                if !acquired {
                    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
                    let _ = write_response(
                        &mut stream,
                        "503 Service Unavailable",
                        "text/plain; charset=utf-8",
                        b"503 Service Unavailable\n",
                        false,
                        Some("Retry-After: 1"),
                    );
                    continue;
                }
                let guard = ConnGuard(Arc::clone(&active_conns));
                let root = cfg.root.clone();
                thread::spawn(move || {
                    let _guard = guard;
                    let _ = handle_connection(stream, &root);
                });
            }
            Err(err) => {
                eprintln!("WARN: accept failed: {err}");
            }
        }
    }
    Ok(())
}

fn percent_decode(input: &str) -> Result<String, ResolveError> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(ResolveError::BadRequest);
            }
            let hi = hex_val(bytes[i + 1]).ok_or(ResolveError::BadRequest)?;
            let lo = hex_val(bytes[i + 2]).ok_or(ResolveError::BadRequest)?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| ResolveError::BadRequest)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn resolve_request_path(canon_root: &Path, raw_target: &str) -> Result<PathBuf, ResolveError> {
    let path_only = raw_target.split(['?', '#']).next().unwrap_or("");
    if !path_only.starts_with('/') {
        return Err(ResolveError::BadRequest);
    }
    let decoded = percent_decode(path_only)?;
    if decoded.contains('\\') || decoded.contains(':') || decoded.chars().any(is_unsafe_path_char) {
        return Err(ResolveError::BadRequest);
    }

    let mut cur = canon_root.to_path_buf();
    for seg in decoded.split('/') {
        if seg.is_empty() {
            continue;
        }
        if seg == "."
            || seg == ".."
            || seg.starts_with(' ')
            || seg.ends_with(' ')
            || seg.ends_with('.')
        {
            return Err(ResolveError::BadRequest);
        }
        let mut comps = Path::new(seg).components();
        match comps.next() {
            Some(Component::Normal(name)) if comps.next().is_none() => {
                cur.push(name);
            }
            _ => return Err(ResolveError::BadRequest),
        }
        let meta = match fs::symlink_metadata(&cur) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ResolveError::NotFound),
            Err(_) => return Err(ResolveError::Forbidden),
        };
        if meta.file_type().is_symlink() {
            return Err(ResolveError::Forbidden);
        }
    }

    let meta = match fs::symlink_metadata(&cur) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ResolveError::NotFound),
        Err(_) => return Err(ResolveError::Forbidden),
    };
    if meta.file_type().is_dir() {
        cur.push("index.html");
        let idx_meta = match fs::symlink_metadata(&cur) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ResolveError::NotFound),
            Err(_) => return Err(ResolveError::Forbidden),
        };
        if idx_meta.file_type().is_symlink() || !idx_meta.file_type().is_file() {
            return Err(ResolveError::Forbidden);
        }
    } else if !meta.file_type().is_file() {
        return Err(ResolveError::Forbidden);
    }

    let canon_file = fs::canonicalize(&cur).map_err(|_| ResolveError::NotFound)?;
    if !canon_file.starts_with(canon_root) {
        return Err(ResolveError::Forbidden);
    }
    Ok(canon_file)
}

fn mime_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("json") => "application/json; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("txt") | Some("md") => "text/plain; charset=utf-8",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("mp4") => "video/mp4",
        Some("m4a") => "audio/mp4",
        Some("opus") => "audio/ogg; codecs=opus",
        Some("vtt") => "text/vtt; charset=utf-8",
        Some("yaml") | Some("yml") => "application/yaml; charset=utf-8",
        Some("lark") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn read_regular_capped(path: &Path) -> io::Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink()
        || !meta.file_type().is_file()
        || meta.len() > MAX_SERVE_FILE_BYTES
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file is not a bounded regular file",
        ));
    }
    let file = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .read(true)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK)
                .open(path)?
        }
        #[cfg(not(unix))]
        {
            fs::OpenOptions::new().read(true).open(path)?
        }
    };
    let fmeta = file.metadata()?;
    if !fmeta.is_file() || fmeta.len() > MAX_SERVE_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file is not a bounded regular file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (fmeta.dev(), fmeta.ino()) != (meta.dev(), meta.ino()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "file changed between stat and open",
            ));
        }
    }
    let mut bytes = Vec::with_capacity(fmeta.len().min(64 * 1024) as usize);
    file.take(MAX_SERVE_FILE_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_SERVE_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file exceeds serve size cap",
        ));
    }
    Ok(bytes)
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
    extra_header: Option<&str>,
) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\n\
Content-Type: {content_type}\r\n\
Content-Length: {}\r\n\
X-Content-Type-Options: nosniff\r\n\
X-Frame-Options: SAMEORIGIN\r\n\
Referrer-Policy: no-referrer\r\n\
Cache-Control: no-store\r\n\
Connection: close\r\n",
        body.len()
    );
    if let Some(extra) = extra_header {
        head.push_str(extra);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if !head_only && !body.is_empty() {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn read_request_line(stream: &mut TcpStream) -> io::Result<Option<String>> {
    let mut buf = Vec::with_capacity(512);
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        let room = MAX_REQUEST_BYTES.saturating_sub(buf.len());
        let take = n.min(room);
        buf.extend_from_slice(&chunk[..take]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            let text = String::from_utf8_lossy(&buf);
            let line = text.split("\r\n").next().unwrap_or("").to_owned();
            return Ok(Some(line));
        }
        if buf.len() >= MAX_REQUEST_BYTES {
            return Ok(None);
        }
    }
    if buf.is_empty() || !buf.windows(2).any(|w| w == b"\r\n") {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&buf);
    Ok(text.split("\r\n").next().map(str::to_owned))
}

fn handle_connection(mut stream: TcpStream, canon_root: &Path) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let Some(req_line) = read_request_line(&mut stream)? else {
        return write_response(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            b"400 Bad Request\n",
            false,
            None,
        );
    };
    let mut parts = req_line.split_whitespace();
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return write_response(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            b"400 Bad Request\n",
            false,
            None,
        );
    };
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") {
        return write_response(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            b"400 Bad Request\n",
            false,
            None,
        );
    }
    let head_only = match method {
        "GET" => false,
        "HEAD" => true,
        _ => {
            return write_response(
                &mut stream,
                "405 Method Not Allowed",
                "text/plain; charset=utf-8",
                b"405 Method Not Allowed\n",
                false,
                Some("Allow: GET, HEAD"),
            );
        }
    };

    match resolve_request_path(canon_root, target) {
        Ok(file) => match read_regular_capped(&file) {
            Ok(bytes) => write_response(
                &mut stream,
                "200 OK",
                mime_type(&file),
                &bytes,
                head_only,
                None,
            ),
            Err(_) => write_response(
                &mut stream,
                "403 Forbidden",
                "text/plain; charset=utf-8",
                b"403 Forbidden\n",
                head_only,
                None,
            ),
        },
        Err(ResolveError::BadRequest) => write_response(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            b"400 Bad Request\n",
            head_only,
            None,
        ),
        Err(ResolveError::Forbidden) => write_response(
            &mut stream,
            "403 Forbidden",
            "text/plain; charset=utf-8",
            b"403 Forbidden\n",
            head_only,
            None,
        ),
        Err(ResolveError::NotFound) => {
            let not_found_page = canon_root.join("404.html");
            if let Ok(meta) = fs::symlink_metadata(&not_found_page)
                && !meta.file_type().is_symlink()
                && meta.file_type().is_file()
                && let Ok(canon_404) = fs::canonicalize(&not_found_page)
                && canon_404.starts_with(canon_root)
                && let Ok(bytes) = read_regular_capped(&canon_404)
            {
                write_response(
                    &mut stream,
                    "404 Not Found",
                    "text/html; charset=utf-8",
                    &bytes,
                    head_only,
                    None,
                )
            } else {
                write_response(
                    &mut stream,
                    "404 Not Found",
                    "text/plain; charset=utf-8",
                    b"404 Not Found\n",
                    head_only,
                    None,
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-site-serve-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    fn send_raw(addr: std::net::SocketAddr, req: &str) -> String {
        let mut s = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
        let _ = s.set_read_timeout(Some(IO_TIMEOUT));
        s.write_all(req.as_bytes())
            .unwrap_or_else(|e| panic!("write: {e}"));
        let mut resp = Vec::new();
        let _ = s.read_to_end(&mut resp);
        String::from_utf8_lossy(&resp).into_owned()
    }

    #[test]
    fn serve_handles_routes_methods_traversal_symlinks_and_occupied_port() {
        let base = unique_dir("all");
        let root = base.join("site");
        let assets = root.join("assets");
        let _ = fs::create_dir_all(&assets);
        fs::write(root.join("index.html"), b"<h1>Home</h1>")
            .unwrap_or_else(|e| panic!("write index: {e}"));
        fs::write(root.join("404.html"), b"<h1>Missing</h1>")
            .unwrap_or_else(|e| panic!("write 404: {e}"));
        fs::write(assets.join("site.css"), b"body{color:white}")
            .unwrap_or_else(|e| panic!("write css: {e}"));
        let outside = base.join("secret.txt");
        fs::write(&outside, b"top-secret").unwrap_or_else(|e| panic!("write secret: {e}"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, root.join("escape.txt"))
                .unwrap_or_else(|e| panic!("symlink: {e}"));
        }

        let canon_root = validate_root_dir(&root).unwrap_or_else(|e| panic!("validate root: {e}"));
        let listener =
            TcpListener::bind(("127.0.0.1", 0)).unwrap_or_else(|e| panic!("bind 0: {e}"));
        let addr = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"));

        // Occupied port returns Err.
        assert!(TcpListener::bind(("127.0.0.1", addr.port())).is_err());

        let serve_root = canon_root.clone();
        let handle = thread::spawn(move || {
            let expected = if cfg!(unix) { 6 } else { 5 };
            for _ in 0..expected {
                if let Ok((stream, _)) = listener.accept() {
                    let _ = handle_connection(stream, &serve_root);
                }
            }
        });

        let get_home = send_raw(addr, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(get_home.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(get_home.contains("Content-Type: text/html; charset=utf-8\r\n"));
        assert!(get_home.contains("X-Frame-Options: SAMEORIGIN\r\n"));
        assert!(get_home.contains("Referrer-Policy: no-referrer\r\n"));
        assert!(get_home.ends_with("<h1>Home</h1>"));

        let head_css = send_raw(
            addr,
            "HEAD /assets/site.css?v=123 HTTP/1.1\r\nHost: localhost\r\n\r\n",
        );
        assert!(head_css.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head_css.contains("Content-Type: text/css; charset=utf-8\r\n"));
        assert!(head_css.ends_with("\r\n\r\n"));

        let missing = send_raw(addr, "GET /missing/ HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(missing.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(missing.ends_with("<h1>Missing</h1>"));

        let dotdot = send_raw(
            addr,
            "GET /%2e%2e/secret.txt HTTP/1.1\r\nHost: localhost\r\n\r\n",
        );
        assert!(dotdot.starts_with("HTTP/1.1 400 Bad Request\r\n"));

        let post = send_raw(addr, "POST / HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(post.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));

        #[cfg(unix)]
        {
            let sym = send_raw(addr, "GET /escape.txt HTTP/1.1\r\nHost: localhost\r\n\r\n");
            assert!(sym.starts_with("HTTP/1.1 403 Forbidden\r\n"));
        }

        let _ = handle.join();
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn serve_rejects_bad_request_lines_oversized_headers_unsafe_paths_and_symlink_404() {
        let base = unique_dir("hardening");
        let root = base.join("site");
        let _ = fs::create_dir_all(&root);
        fs::write(root.join("index.html"), b"<h1>Home</h1>")
            .unwrap_or_else(|e| panic!("write index: {e}"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("index.html"), root.join("404.html"))
                .unwrap_or_else(|e| panic!("symlink 404: {e}"));
        }

        let canon_root = validate_root_dir(&root).unwrap_or_else(|e| panic!("validate root: {e}"));
        let listener =
            TcpListener::bind(("127.0.0.1", 0)).unwrap_or_else(|e| panic!("bind 0: {e}"));
        let addr = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"));

        let oversized_hdr = format!(
            "GET / HTTP/1.1\r\nX-Pad: {}\r\n\r\n",
            "a".repeat(MAX_REQUEST_BYTES)
        );
        let cases: Vec<String> = vec![
            "GET / HTTP/2.0\r\nHost: localhost\r\n\r\n".to_owned(),
            "GET / HTTP/1.1 EXTRA\r\nHost: localhost\r\n\r\n".to_owned(),
            oversized_hdr,
            "GET /a:b HTTP/1.1\r\nHost: localhost\r\n\r\n".to_owned(),
            "GET /a%E2%80%AEb HTTP/1.1\r\nHost: localhost\r\n\r\n".to_owned(),
            "GET /a%F3%A0%81%81b HTTP/1.1\r\nHost: localhost\r\n\r\n".to_owned(),
        ];
        let total = cases.len() + usize::from(cfg!(unix));
        let serve_root = canon_root.clone();
        let handle = thread::spawn(move || {
            for _ in 0..total {
                if let Ok((stream, _)) = listener.accept() {
                    let _ = handle_connection(stream, &serve_root);
                }
            }
        });

        for raw in &cases {
            let resp = send_raw(addr, raw);
            assert!(
                resp.starts_with("HTTP/1.1 400 Bad Request\r\n"),
                "expected 400, got: {resp}"
            );
        }

        #[cfg(unix)]
        {
            let sym_404 = send_raw(addr, "GET /nope HTTP/1.1\r\nHost: localhost\r\n\r\n");
            assert!(sym_404.starts_with("HTTP/1.1 404 Not Found\r\n"));
            assert!(sym_404.ends_with("404 Not Found\n"));
            assert!(!sym_404.contains("<h1>Home</h1>"));
        }

        let _ = handle.join();
        let _ = fs::remove_dir_all(&base);
    }
}
