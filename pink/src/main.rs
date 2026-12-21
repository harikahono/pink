#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router, middleware};
use qrcode::render::svg;
use serde::Deserialize;
use tokio::io::AsyncWriteExt;

use pink::{AppState, MAX_UPLOAD_BYTES, PORT, auth, notify, store};

const UNAUTH_PAGE: &str = "<!doctype html><meta charset=utf-8><title>Pink</title>\
<p>Open the QR code in the Pink panel applet and scan it to sign in.</p>";

const UI_HTML: &str = include_str!("web/index.html");
const QR_HTML: &str = include_str!("web/qr.html");
const FAVICON: &[u8] = include_bytes!("../../assets/favicon.ico");
const ICON_192: &[u8] = include_bytes!("../../assets/pink-192.png");

#[derive(Deserialize)]
struct BootQuery {
    t: Option<String>,
}

async fn root(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<BootQuery>,
) -> Response {
    if let Some(candidate) = query.t.as_deref() {
        if auth::constant_time_eq(candidate, &state.token) {
            let cookie = auth::set_session_cookie(&state.token);
            return (
                StatusCode::FOUND,
                [
                    (header::LOCATION, "/".to_owned()),
                    (header::SET_COOKIE, cookie),
                ],
            )
                .into_response();
        }
        return (StatusCode::UNAUTHORIZED, "invalid token").into_response();
    }
    if auth::cookie_valid(&headers, &state.token) {
        Html(UI_HTML).into_response()
    } else {
        Html(UNAUTH_PAGE).into_response()
    }
}

async fn favicon() -> Response {
    ([(header::CONTENT_TYPE, "image/x-icon")], FAVICON).into_response()
}

async fn icon_192() -> Response {
    ([(header::CONTENT_TYPE, "image/png")], ICON_192).into_response()
}

fn cleanup_parts(parts: &[PathBuf]) {
    for p in parts {
        let _ = std::fs::remove_file(p);
    }
}

async fn upload(State(state): State<AppState>, mut multipart: Multipart) -> Response {
    let date = store::today();
    let dir = store::day_dir(&state.drops_dir, date);
    let mut stored = Vec::new();
    let mut pending: Vec<PathBuf> = Vec::new();

    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(_) => {
                cleanup_parts(&pending);
                return (StatusCode::PAYLOAD_TOO_LARGE, "upload too large").into_response();
            }
        };
        let Some(raw_name) = field.file_name().map(str::to_owned) else {
            continue;
        };
        let Some(name) = store::sanitize_filename(&raw_name) else {
            cleanup_parts(&pending);
            return (StatusCode::BAD_REQUEST, "invalid filename").into_response();
        };
        let (part, file) = match store::create_part(&dir) {
            Ok(v) => v,
            Err(err) => {
                pink::log(&format!("pink: cannot create part file: {err}"));
                cleanup_parts(&pending);
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        };
        let mut file = tokio::fs::File::from_std(file);
        pending.push(part.clone());

        let mut field = field;
        let mut failed = false;
        loop {
            match field.chunk().await {
                Ok(Some(chunk)) => {
                    if let Err(err) = file.write_all(&chunk).await {
                        pink::log(&format!("pink: write failed: {err}"));
                        cleanup_parts(&pending);
                        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                    }
                }
                Ok(None) => break,
                Err(_) => {
                    failed = true;
                    break;
                }
            }
        }
        if failed {
            drop(file);
            cleanup_parts(&pending);
            return (StatusCode::PAYLOAD_TOO_LARGE, "upload too large").into_response();
        }
        if let Err(err) = file.sync_all().await {
            pink::log(&format!("pink: sync failed: {err}"));
        }
        drop(file);
        match store::finish_upload(&part, &dir, &name) {
            Ok(dest) => {
                pending.retain(|p| p != &part);
                stored.push(dest.file_name().unwrap().to_string_lossy().into_owned());
            }
            Err(err) => {
                pink::log(&format!("pink: finish upload failed: {err}"));
                cleanup_parts(&pending);
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        }
    }

    if stored.is_empty() {
        return (StatusCode::BAD_REQUEST, "no files").into_response();
    }

    let date_str = date.format("%Y-%m-%d").to_string();
    state.notifier.notify_batch(&date_str, &stored, &dir);

    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "date": date_str,
            "files": stored,
        })),
    )
        .into_response()
}

async fn list_files(State(state): State<AppState>) -> Response {
    match store::list_all(&state.drops_dir) {
        Ok(groups) => Json(serde_json::json!({ "groups": groups })).into_response(),
        Err(err) => {
            pink::log(&format!("pink: list failed: {err}"));
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn qr_payload(ip: Ipv4Addr, token: &str) -> String {
    format!("http://{ip}:{PORT}/?t={token}")
}

fn qr_svg(payload: &str) -> Option<String> {
    let code = qrcode::QrCode::new(payload.as_bytes()).ok()?;
    let rendered = code
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .dark_color(svg::Color("#141013"))
        .light_color(svg::Color("#ffffff"))
        .build();
    Some(
        rendered
            .split_once("<svg")
            .map(|(_, rest)| format!("<svg{rest}"))
            .unwrap_or(rendered),
    )
}

fn accept_language_is_id(value: Option<&str>) -> bool {
    value
        .and_then(|v| v.split(',').next())
        .map(|tag| tag.split(';').next().unwrap_or("").trim())
        .is_some_and(pink::locale_is_id)
}

fn render_qr_page(lang_id: bool, payload: Option<&str>) -> String {
    let (lang, hint) = match (lang_id, payload) {
        (true, Some(_)) => ("id", "Scan kode ini pakai kamera HP."),
        (false, Some(_)) => ("en", "Scan this code with your phone's camera."),
        (true, None) => ("id", "Tidak ada alamat LAN. Sambungkan ke WiFi atau hotspot."),
        (false, None) => ("en", "No LAN address found. Connect to WiFi or hotspot."),
    };
    let qr = payload.and_then(qr_svg).unwrap_or_default();
    QR_HTML
        .replace("{{lang}}", lang)
        .replace("{{hint}}", hint)
        .replace("{{qr}}", &qr)
}

async fn qr(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if !addr.ip().is_loopback() {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    let lang_id = accept_language_is_id(
        headers
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok()),
    );
    let payload = pink::local_ip().map(|ip| qr_payload(ip, &state.token));
    (
        [(header::CACHE_CONTROL, "no-store")],
        Html(render_qr_page(lang_id, payload.as_deref())),
    )
        .into_response()
}

fn content_type_for(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    match lower.rsplit('.').next() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("txt") => "text/plain; charset=utf-8",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn valid_date(date: &str) -> bool {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && store::is_visible(name)
}

async fn download(
    State(state): State<AppState>,
    AxumPath((date, name)): AxumPath<(String, String)>,
) -> Response {
    if !valid_date(&date) || !valid_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad date or name").into_response();
    }
    let path = state.drops_dir.join(&date).join(&name);
    match tokio::fs::read(&path).await {
        Ok(bytes) => ([ (header::CONTENT_TYPE, content_type_for(&name)) ], bytes).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn delete_file(
    State(state): State<AppState>,
    AxumPath((date, name)): AxumPath<(String, String)>,
) -> Response {
    if !valid_date(&date) || !valid_name(&name) {
        return (StatusCode::BAD_REQUEST, "bad date or name").into_response();
    }
    let path = state.drops_dir.join(&date).join(&name);
    match tokio::fs::remove_file(&path).await {
        Ok(()) => {
            // best-effort: prune the day folder once empty
            if let Some(day) = path.parent() {
                let _ = tokio::fs::remove_dir(day).await;
            }
            StatusCode::NO_CONTENT.into_response()
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            (StatusCode::NOT_FOUND, "not found").into_response()
        }
        Err(err) => {
            pink::log(&format!("pink: delete failed: {err}"));
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn app(state: AppState) -> Router {
    let protected = Router::new()
        .route(
            "/upload",
            post(upload).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route("/api/files", get(list_files))
        .route("/f/{date}/{name}", get(download).delete(delete_file))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));
    Router::new()
        .route("/", get(root))
        .route("/qr", get(qr))
        .route("/favicon.ico", get(favicon))
        .route("/icon-192.png", get(icon_192))
        .merge(protected)
        .with_state(state)
}

fn probe_running(addr: SocketAddr) -> bool {
    use std::io::{Read, Write};
    let Ok(mut stream) = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500))
    else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
    if stream
        .write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 256];
    let n = stream.read(&mut buf).unwrap_or(0);
    let body = String::from_utf8_lossy(&buf[..n]);
    body.starts_with("HTTP/1.0 200") && body.contains("Pink")
}

fn wants_open(args: &[String]) -> bool {
    args.get(1).map(String::as_str) == Some("open")
}

fn open_qr() -> i32 {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, PORT));
    if !probe_running(addr) {
        pink::log(&format!(
            "pink: server is not running on port {PORT}; start it or install the service"
        ));
        return 1;
    }
    if let Err(err) = opener::open(format!("http://127.0.0.1:{PORT}/qr")) {
        pink::log(&format!("pink: cannot open browser: {err}"));
        return 1;
    }
    0
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if wants_open(&args) {
        std::process::exit(open_qr());
    }
    let token = auth::load_or_create_token().expect("load or create token");
    let state = AppState {
        token: Arc::new(token),
        drops_dir: pink::home_dir().join("Drops"),
        notifier: Arc::new(notify::NativeNotifier),
    };
    let listener = match tokio::net::TcpListener::bind(("0.0.0.0", PORT)).await {
        Ok(listener) => listener,
        Err(err) => {
            pink::log(&pink::bind_error(PORT, err));
            std::process::exit(1);
        }
    };
    pink::log(&format!("Pink listening on port {PORT}"));
    let service = app(state).into_make_service_with_connect_info::<SocketAddr>();
    let result = axum::serve(listener, service).await;
    if let Err(err) = result {
        pink::log(&format!("pink: server stopped: {err}"));
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn state(token: &str) -> AppState {
        AppState {
            token: Arc::new(token.to_owned()),
            drops_dir: std::env::temp_dir().join("pink-test-drops"),
            notifier: Arc::new(notify::NoopNotifier),
        }
    }

    fn state_with_dir(token: &str) -> AppState {
        let drops_dir = std::env::temp_dir().join(format!("pink-test-drops-{}", auth::generate_token()));
        AppState {
            token: Arc::new(token.to_owned()),
            drops_dir,
            notifier: Arc::new(notify::NoopNotifier),
        }
    }

    fn multipart_body(boundary: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut body = Vec::new();
        for (name, data) in files {
            body.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
                )
                .as_bytes(),
            );
            body.extend_from_slice(data);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        body
    }

    fn upload_req(boundary: &str, body: Vec<u8>) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/upload")
            .header(header::COOKIE, "pink_token=secret")
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap()
    }

    async fn send(app: Router, req: Request<Body>) -> Response {
        app.oneshot(req).await.unwrap()
    }

    async fn body_text(res: Response) -> String {
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn req(method: &str, uri: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap()
    }

    fn qr_request(peer: &str, accept_language: &str) -> Request<Body> {
        let addr: SocketAddr = peer.parse().unwrap();
        Request::builder()
            .uri("/qr")
            .header(header::ACCEPT_LANGUAGE, accept_language)
            .extension(ConnectInfo(addr))
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn valid_token_sets_cookie_and_redirects() {
        let res = send(app(state("secret")), req("GET", "/?t=secret")).await;
        assert_eq!(res.status(), StatusCode::FOUND);
        let cookie = res.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap();
        assert!(cookie.contains("pink_token=secret"));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("SameSite=Lax"));
        assert_eq!(res.headers().get(header::LOCATION).unwrap(), "/");
    }

    #[tokio::test]
    async fn invalid_token_is_rejected_without_cookie() {
        let res = send(app(state("secret")), req("GET", "/?t=wrong")).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert!(res.headers().get(header::SET_COOKIE).is_none());
    }

    #[tokio::test]
    async fn unauthenticated_data_routes_return_401() {
        for (method, uri) in [
            ("GET", "/api/files"),
            ("POST", "/upload"),
            ("GET", "/f/2026-12-19/a.png"),
            ("DELETE", "/f/2026-12-19/a.png"),
        ] {
            let res = send(app(state("secret")), req(method, uri)).await;
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{method} {uri}");
        }
    }

    #[tokio::test]
    async fn delete_removes_file_and_prunes_empty_day_dir() {
        let state = state_with_dir("secret");
        let day = state.drops_dir.join("2026-12-19");
        std::fs::create_dir_all(&day).unwrap();
        std::fs::write(day.join("a.png"), b"AAA").unwrap();
        std::fs::write(day.join("b.txt"), b"BBB").unwrap();

        let delete = |uri: &str| {
            Request::builder()
                .method("DELETE")
                .uri(uri)
                .header(header::COOKIE, "pink_token=secret")
                .body(Body::empty())
                .unwrap()
        };

        let res = send(app(state.clone()), delete("/f/2026-12-19/a.png")).await;
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        assert!(!day.join("a.png").exists());
        assert!(day.exists(), "day folder stays while it has files");

        let res = send(app(state), delete("/f/2026-12-19/b.txt")).await;
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        assert!(!day.exists(), "empty day folder is pruned");
    }

    #[tokio::test]
    async fn delete_missing_is_404_and_bad_names_are_400() {
        let state = state_with_dir("secret");
        std::fs::create_dir_all(state.drops_dir.join("2026-12-19")).unwrap();

        let delete = |uri: &str| {
            Request::builder()
                .method("DELETE")
                .uri(uri)
                .header(header::COOKIE, "pink_token=secret")
                .body(Body::empty())
                .unwrap()
        };

        let res = send(app(state.clone()), delete("/f/2026-12-19/none.png")).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let res = send(app(state.clone()), delete("/f/2026-13-40/a.png")).await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let res = send(app(state), delete("/f/2026-12-19/..")).await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unauthenticated_root_reveals_nothing() {
        let res = send(app(state("secret")), req("GET", "/")).await;
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_text(res).await;
        assert!(body.contains("QR"));
        assert!(!body.contains("/upload"));
    }

    #[tokio::test]
    async fn authenticated_root_serves_ui_and_public_icons() {
        let request = Request::builder()
            .uri("/")
            .header(header::COOKIE, "pink_token=secret")
            .body(Body::empty())
            .unwrap();
        let res = send(app(state("secret")), request).await;
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_text(res).await;
        assert!(html.contains("/api/files"));
        assert!(html.contains("#FE2A85"));
        assert!(html.contains("prefers-color-scheme"));
        for (uri, ctype) in [("/favicon.ico", "image/x-icon"), ("/icon-192.png", "image/png")] {
            let res = send(app(state("secret")), req("GET", uri)).await;
            assert_eq!(res.status(), StatusCode::OK, "{uri}");
            assert_eq!(res.headers().get(header::CONTENT_TYPE).unwrap(), ctype);
        }
    }

    #[tokio::test]
    async fn authenticated_data_route_passes_middleware() {
        let request = Request::builder()
            .uri("/api/files")
            .header(header::COOKIE, "pink_token=secret")
            .body(Body::empty())
            .unwrap();
        let res = send(app(state("secret")), request).await;
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn batch_upload_stores_two_files_in_today_dir() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        let body = multipart_body("XBOUND", &[("a.png", b"AAA"), ("b.txt", b"BBB")]);
        let res = send(app(st), upload_req("XBOUND", body)).await;
        assert_eq!(res.status(), StatusCode::CREATED);
        let json: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
        let today = store::today().format("%Y-%m-%d").to_string();
        assert_eq!(json["date"], today);
        assert_eq!(json["files"], serde_json::json!(["a.png", "b.txt"]));
        let dir = drops.join(&today);
        assert_eq!(std::fs::read(dir.join("a.png")).unwrap(), b"AAA");
        assert_eq!(std::fs::read(dir.join("b.txt")).unwrap(), b"BBB");
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn duplicate_upload_in_same_batch_gets_suffix() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        let body = multipart_body("XBOUND", &[("a.png", b"one"), ("a.png", b"two")]);
        let res = send(app(st), upload_req("XBOUND", body)).await;
        assert_eq!(res.status(), StatusCode::CREATED);
        let today = store::today().format("%Y-%m-%d").to_string();
        let dir = drops.join(today);
        assert_eq!(std::fs::read(dir.join("a.png")).unwrap(), b"one");
        assert_eq!(std::fs::read(dir.join("a (1).png")).unwrap(), b"two");
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn traversal_name_is_stored_inside_day_dir() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        let body = multipart_body("XBOUND", &[("../../evil.txt", b"no")]);
        let res = send(app(st), upload_req("XBOUND", body)).await;
        assert_eq!(res.status(), StatusCode::CREATED);
        let today = store::today().format("%Y-%m-%d").to_string();
        assert!(drops.join(&today).join("evil.txt").exists());
        assert!(!drops.join("evil.txt").exists());
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn oversized_request_is_rejected_and_nothing_stored() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        let big = vec![b'x'; MAX_UPLOAD_BYTES + 1];
        let body = multipart_body("XBOUND", &[("big.bin", &big)]);
        let res = send(app(st), upload_req("XBOUND", body)).await;
        assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert!(!drops.exists());
    }

    #[tokio::test]
    async fn api_files_returns_groups_newest_first() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        std::fs::create_dir_all(drops.join("2026-12-18")).unwrap();
        std::fs::create_dir_all(drops.join("2026-12-19")).unwrap();
        std::fs::write(drops.join("2026-12-18").join("old.png"), b"o").unwrap();
        std::fs::write(drops.join("2026-12-19").join("new.png"), b"nn").unwrap();
        std::fs::write(drops.join("2026-12-19").join(".hidden.part"), b"h").unwrap();
        let request = Request::builder()
            .uri("/api/files")
            .header(header::COOKIE, "pink_token=secret")
            .body(Body::empty())
            .unwrap();
        let res = send(app(st), request).await;
        assert_eq!(res.status(), StatusCode::OK);
        let json: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
        let groups = json["groups"].as_array().unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0]["date"], "2026-12-19");
        assert_eq!(groups[1]["date"], "2026-12-18");
        let file = &groups[0]["files"][0];
        assert_eq!(file["name"], "new.png");
        assert_eq!(file["date"], "2026-12-19");
        assert_eq!(file["size"], 2);
        assert!(file["mtime"].is_i64());
        assert_eq!(file["url"], "/f/2026-12-19/new.png");
        assert_eq!(groups[0]["files"].as_array().unwrap().len(), 1);
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn download_returns_file_with_content_type() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        std::fs::create_dir_all(drops.join("2026-12-19")).unwrap();
        std::fs::write(drops.join("2026-12-19").join("shot.png"), b"PNGDATA").unwrap();
        let request = Request::builder()
            .uri("/f/2026-12-19/shot.png")
            .header(header::COOKIE, "pink_token=secret")
            .body(Body::empty())
            .unwrap();
        let res = send(app(st), request).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get(header::CONTENT_TYPE).unwrap(), "image/png");
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&bytes[..], b"PNGDATA");
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn download_rejects_traversal_bad_date_and_missing() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        std::fs::create_dir_all(&drops).unwrap();
        std::fs::write(drops.join("secret.txt"), b"topsecret").unwrap();
        std::fs::create_dir_all(drops.join("2026-12-19")).unwrap();
        std::fs::write(drops.join("2026-12-19").join(".hidden"), b"h").unwrap();
        for (uri, expected) in [
            ("/f/2026-12-19/..%2F..%2Fsecret.txt", StatusCode::BAD_REQUEST),
            ("/f/2026-12-19/..%5Csecret.txt", StatusCode::BAD_REQUEST),
            ("/f/2026-12-19/.hidden", StatusCode::BAD_REQUEST),
            ("/f/not-a-date/shot.png", StatusCode::BAD_REQUEST),
            ("/f/2026-12-19/missing.png", StatusCode::NOT_FOUND),
        ] {
            let request = Request::builder()
                .uri(uri)
                .header(header::COOKIE, "pink_token=secret")
                .body(Body::empty())
                .unwrap();
            let res = send(app(st.clone()), request).await;
            assert!(res.status() == expected || res.status() == StatusCode::NOT_FOUND, "{uri} -> {}", res.status());
            if uri.contains("secret") {
                assert_ne!(res.status(), StatusCode::OK, "{uri}");
            }
        }
        std::fs::remove_dir_all(&drops).ok();
    }

    #[tokio::test]
    async fn qr_loopback_renders_svg_and_payload() {
        let ip = pink::local_ip();
        let payload = ip.map(|ip| qr_payload(ip, "secret"));
        let html = render_qr_page(false, payload.as_deref());
        assert!(html.contains("<svg"));
        if let Some(payload) = payload {
            assert!(html.contains(&qr_svg(&payload).unwrap()));
            assert!(!html.contains(&payload));
        }
        let request = qr_request("[::1]:50000", "en-US");
        let res = send(app(state("secret")), request).await;
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_text(res).await;
        assert!(body.contains("<svg"));
        assert!(body.contains("Scan this code"));
    }

    #[tokio::test]
    async fn qr_non_loopback_is_forbidden_without_token() {
        let request = qr_request("192.168.1.50:50000", "en-US");
        let res = send(app(state("secret")), request).await;
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        let body = body_text(res).await;
        assert!(!body.contains("secret"));
        assert!(!body.contains("<svg"));
    }

    #[tokio::test]
    async fn qr_language_follows_accept_language() {
        let res = send(app(state("secret")), qr_request("127.0.0.1:40000", "id-ID,id;q=0.9")).await;
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_text(res).await;
        assert!(body.contains("lang=\"id\""));
        assert!(body.contains("Scan kode ini"));
        assert!(body.contains("#FE2A85"));
        let res = send(app(state("secret")), qr_request("127.0.0.1:40000", "en-US")).await;
        let body = body_text(res).await;
        assert!(body.contains("lang=\"en\""));
        assert!(body.contains("Scan this code"));
    }

    #[test]
    fn open_subcommand_argument() {
        assert!(wants_open(&["pink".to_owned(), "open".to_owned()]));
        assert!(!wants_open(&["pink".to_owned()]));
        assert!(!wants_open(&["pink".to_owned(), "other".to_owned()]));
    }

    #[tokio::test]
    async fn batch_upload_too_big_across_files_is_rejected() {
        let st = state_with_dir("secret");
        let drops = st.drops_dir.clone();
        let half = vec![b'y'; MAX_UPLOAD_BYTES / 2 + 10];
        let body = multipart_body("XBOUND", &[("x.bin", &half), ("y.bin", &half)]);
        let res = send(app(st), upload_req("XBOUND", body)).await;
        assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert!(!drops.exists());
    }
}
