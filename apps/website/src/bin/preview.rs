//! Local loopback-only HTTP preview server for `apps/website` (`irsyads.com`).
//!
//! Uses the shared website request classifier so registered institutional routes
//! and aliases return HTTP `200 OK`, while
//! unregistered document paths (including `/ar/about`, `/zh/about`, and unknown
//! `/id/*` paths) return real HTTP `404 Not Found` with the existing WASM/CSS
//! 404 shell. Missing assets and source/config/dotfile paths return plain
//! HTTP `404 Not Found`.
//!
//! Strictly binds to `127.0.0.1` only (never `0.0.0.0` or LAN interfaces).

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
mod server {
    use irsyads_website::http::{request_target, RequestTarget};
    use std::env;
    use std::fs;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::path::{Component, Path, PathBuf};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    const DEFAULT_PORT: u16 = 4400;
    const MAX_HEADER_BYTES: usize = 8192;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) enum ResponseKind {
        StaticFile { path: PathBuf, content_type: &'static str },
        HtmlDocument { status_code: u16, reason: &'static str },
        PlainError { status_code: u16, reason: &'static str, body: &'static str },
    }

    pub(crate) fn run() {
        let (port, dist_dir) = parse_args();
        let canonical_dist = fs::canonicalize(&dist_dir).unwrap_or_else(|err| {
            eprintln!("Failed to locate dist directory '{}': {err}", dist_dir.display());
            std::process::exit(1);
        });
        if !canonical_dist.join("index.html").is_file() {
            eprintln!(
                "Missing index.html in '{}'. Run `trunk build --offline` first.",
                canonical_dist.display()
            );
            std::process::exit(1);
        }

        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let listener = TcpListener::bind(addr).unwrap_or_else(|err| {
            eprintln!("Failed to bind 127.0.0.1:{port}: {err}");
            std::process::exit(1);
        });
        let root = Arc::new(canonical_dist);

        println!(
            "IRSYADS website loopback preview listening on http://127.0.0.1:{port} (dist: {})",
            root.display()
        );

        for stream in listener.incoming().flatten() {
            let root = Arc::clone(&root);
            thread::spawn(move || {
                let _ = handle_connection(stream, &root);
            });
        }
    }

    fn parse_args() -> (u16, PathBuf) {
        let mut port = env::var("PREVIEW_PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(DEFAULT_PORT);
        let mut dist: Option<PathBuf> = None;

        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--port" | "-p" => {
                    if let Some(val) = args.next() {
                        if let Ok(parsed) = val.parse::<u16>() {
                            port = parsed;
                        }
                    }
                }
                "--dist" | "-d" => {
                    if let Some(val) = args.next() {
                        dist = Some(PathBuf::from(val));
                    }
                }
                _ => {}
            }
        }

        let dist_dir = dist.unwrap_or_else(|| {
            let local = PathBuf::from("dist");
            if local.join("index.html").is_file() {
                local
            } else {
                PathBuf::from("apps/website/dist")
            }
        });

        (port, dist_dir)
    }

    fn handle_connection(mut stream: TcpStream, dist_root: &Path) -> std::io::Result<()> {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

        let limited = stream.try_clone()?.take((MAX_HEADER_BYTES + 1) as u64);
        let mut reader = BufReader::new(limited);
        let mut request_line = String::new();
        let first_len = reader.read_line(&mut request_line)?;
        if first_len == 0 {
            return Ok(());
        }

        // Drain request headers up to empty line, strictly bounded at MAX_HEADER_BYTES.
        let mut total_bytes = first_len;
        let mut header_line = String::new();
        while total_bytes <= MAX_HEADER_BYTES {
            header_line.clear();
            let n = reader.read_line(&mut header_line)?;
            total_bytes += n;
            if n == 0 || header_line == "\r\n" || header_line == "\n" {
                break;
            }
        }
        if total_bytes > MAX_HEADER_BYTES {
            return write_response(
                &mut stream,
                431,
                "Request Header Fields Too Large",
                "text/plain; charset=utf-8",
                b"Request Header Fields Too Large\n",
                false,
                None,
            );
        }

        let mut parts = request_line.split_whitespace();
        let method = parts.next().unwrap_or("");
        let target = parts.next().unwrap_or("/");

        let is_head = match method {
            "GET" => false,
            "HEAD" => true,
            _ => {
                return write_response(
                    &mut stream,
                    405,
                    "Method Not Allowed",
                    "text/plain; charset=utf-8",
                    b"Method Not Allowed\n",
                    false,
                    Some("GET, HEAD"),
                );
            }
        };

        let raw_path = target.split('?').next().unwrap_or("/");
        match classify_request(raw_path, dist_root) {
            ResponseKind::StaticFile { path, content_type } => match fs::read(&path) {
                Ok(bytes) => write_response(&mut stream, 200, "OK", content_type, &bytes, is_head, None),
                Err(_) => write_response(
                    &mut stream,
                    404,
                    "Not Found",
                    "text/plain; charset=utf-8",
                    b"Not Found\n",
                    is_head,
                    None,
                ),
            },
            ResponseKind::HtmlDocument { status_code, reason } => {
                match fs::read_to_string(dist_root.join("index.html")) {
                    Ok(html) => {
                        let cleaned = strip_trunk_autoreload(&html);
                        write_response(
                            &mut stream,
                            status_code,
                            reason,
                            "text/html; charset=utf-8",
                            cleaned.as_bytes(),
                            is_head,
                            None,
                        )
                    }
                    Err(_) => write_response(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        "text/plain; charset=utf-8",
                        b"Missing dist/index.html\n",
                        is_head,
                        None,
                    ),
                }
            }
            ResponseKind::PlainError { status_code, reason, body } => write_response(
                &mut stream,
                status_code,
                reason,
                "text/plain; charset=utf-8",
                body.as_bytes(),
                is_head,
                None,
            ),
        }
    }

    fn write_response(
        stream: &mut TcpStream,
        status_code: u16,
        reason: &str,
        content_type: &str,
        body: &[u8],
        is_head: bool,
        allow: Option<&str>,
    ) -> std::io::Result<()> {
        let allow_hdr = allow.map_or_else(String::new, |a| format!("Allow: {a}\r\n"));
        let header = format!(
            "HTTP/1.1 {status_code} {reason}\r\n\
             Content-Type: {content_type}\r\n\
             Content-Length: {}\r\n\
             Cache-Control: no-cache\r\n\
             X-Content-Type-Options: nosniff\r\n\
             {allow_hdr}\
             Connection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes())?;
        if !is_head {
            stream.write_all(body)?;
        }
        stream.flush()
    }

    /// Resolves the shared path classification against the current build directory.
    pub(crate) fn classify_request(raw_path: &str, dist_root: &Path) -> ResponseKind {
        match request_target(raw_path) {
            RequestTarget::Page => ResponseKind::HtmlDocument { status_code: 200, reason: "OK" },
            RequestTarget::MissingPage => ResponseKind::HtmlDocument { status_code: 404, reason: "Not Found" },
            RequestTarget::Asset => {
                let path = Path::new(raw_path.trim_start_matches('/'));
                if path.components().all(|part| matches!(part, Component::Normal(_))) {
                    if let Ok(file) = fs::canonicalize(dist_root.join(path)) {
                        if file.starts_with(dist_root) && file.is_file() {
                            return ResponseKind::StaticFile { content_type: mime_type(&file), path: file };
                        }
                    }
                }
                missing_asset()
            }
            RequestTarget::MissingAsset => missing_asset(),
        }
    }

    fn missing_asset() -> ResponseKind {
        ResponseKind::PlainError { status_code: 404, reason: "Not Found", body: "Not Found\n" }
    }

    pub(crate) fn mime_type(path: &Path) -> &'static str {
        match path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("html") => "text/html; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("js" | "mjs") => "application/javascript; charset=utf-8",
            Some("wasm") => "application/wasm",
            Some("webp") => "image/webp",
            Some("svg") => "image/svg+xml",
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("ico") => "image/x-icon",
            Some("woff2") => "font/woff2",
            Some("json") => "application/json; charset=utf-8",
            _ => "application/octet-stream",
        }
    }

    /// Removes Trunk's dev-server live-reload `<script>` block if `dist/index.html`
    /// came from `trunk serve` instead of `trunk build`, preventing broken WS errors.
    pub(crate) fn strip_trunk_autoreload(html: &str) -> String {
        const MARKER: &str = "{{__TRUNK_ADDRESS__}}";
        let Some(marker_idx) = html.find(MARKER) else {
            return html.to_owned();
        };
        let Some(script_start) = html[..marker_idx].rfind("<script") else {
            return html.to_owned();
        };
        let Some(rel_end) = html[marker_idx..].find("</script>") else {
            return html.to_owned();
        };
        let script_end = marker_idx + rel_end + "</script>".len();
        let mut cleaned = String::with_capacity(html.len());
        cleaned.push_str(&html[..script_start]);
        cleaned.push_str(&html[script_end..]);
        cleaned
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use irsyads_website::http::is_safe_path;

        #[test]
        fn strips_trunk_autoreload_script_cleanly() {
            let sample = "<body><script>const a='{{__TRUNK_ADDRESS__}}';</script></body>";
            assert_eq!(strip_trunk_autoreload(sample), "<body></body>");

            let clean = "<body><main>ok</main></body>";
            assert_eq!(strip_trunk_autoreload(clean), clean);
        }

        #[test]
        fn blocks_unsafe_and_hidden_paths() {
            for bad in [
                "/.trunk-lock",
                "/.stage/irsyads.css",
                "/../Cargo.toml",
                "/%2e%2e/README.md",
                "/foo\\bar",
                "/.env",
            ] {
                assert!(!is_safe_path(bad), "should reject {bad}");
            }
            assert!(is_safe_path("/about"));
            assert!(is_safe_path("/id/services/"));
            assert!(is_safe_path("/mascots/page-mascot/owl-directions.webp"));
        }

        #[test]
        fn distinguishes_registered_unregistered_and_missing_assets() {
            let tmp = env::temp_dir().join("irsyads_preview_test_dist");
            let _ = fs::create_dir_all(&tmp);
            let _ = fs::write(tmp.join("index.html"), "<html></html>");
            let _ = fs::write(tmp.join("app.css"), "body{}");
            let canon = fs::canonicalize(&tmp).expect("canonical tmp");

            assert_eq!(
                classify_request("/about", &canon),
                ResponseKind::HtmlDocument { status_code: 200, reason: "OK" }
            );
            assert_eq!(
                classify_request("/id/layanan/", &canon),
                ResponseKind::HtmlDocument { status_code: 200, reason: "OK" }
            );
            assert_eq!(
                classify_request("/ar/about", &canon),
                ResponseKind::HtmlDocument { status_code: 404, reason: "Not Found" }
            );
            assert_eq!(
                classify_request("/zh/about", &canon),
                ResponseKind::HtmlDocument { status_code: 404, reason: "Not Found" }
            );
            assert_eq!(
                classify_request("/id/not-a-route", &canon),
                ResponseKind::HtmlDocument { status_code: 404, reason: "Not Found" }
            );
            assert_eq!(
                classify_request("/missing.js", &canon),
                ResponseKind::PlainError { status_code: 404, reason: "Not Found", body: "Not Found\n" }
            );
            assert_eq!(
                classify_request("/Cargo.toml", &canon),
                ResponseKind::PlainError { status_code: 404, reason: "Not Found", body: "Not Found\n" }
            );
            assert!(matches!(
                classify_request("/app.css", &canon),
                ResponseKind::StaticFile { content_type: "text/css; charset=utf-8", .. }
            ));

            let _ = fs::remove_dir_all(&tmp);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    server::run();
}
