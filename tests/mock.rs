//! Tests against a local mock server. They check the URL, method, headers and
//! body of every request and how the response is read, without calling Google.

use google_search_console_api::search_analytics::query::{
    DataState, SearchAnalyticsMetadata, SearchAnalyticsQueryRequest,
};
use google_search_console_api::sites::PermissionLevel;
use google_search_console_api::types::{
    Dimension, DimensionFilterGroup, DimensionFilterGroupFilter,
};
use google_search_console_api::url_inspection::{RequestUrlInspection, Verdict};
use google_search_console_api::{GoogleApiError, SearchConsoleApi};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

const SITE: &str = "https://example.com/";
const SITE_PATH: &str = "https%3A%2F%2Fexample.com%2F";
const FEED: &str = "https://example.com/sitemap.xml";
const FEED_PATH: &str = "https%3A%2F%2Fexample.com%2Fsitemap.xml";

/// What the mock server received.
#[derive(Debug)]
struct Received {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: String,
}

impl Received {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap()
    }

    fn assert_bearer(&self) {
        assert_eq!(self.header("authorization"), Some("Bearer test-token"));
        assert_eq!(self.header("accept"), Some("application/json"));
    }

    fn assert_no_body(&self) {
        assert_eq!(self.body, "");
        assert_eq!(self.header("content-type"), None);
    }

    fn assert_json_body(&self, expected: Value) {
        assert_eq!(self.header("content-type"), Some("application/json"));
        assert_eq!(self.json(), expected);
    }
}

struct MockServer {
    url: String,
    received: JoinHandle<Received>,
}

impl MockServer {
    /// Answers one request with `status` and `body`.
    async fn start(status: u16, body: &str) -> MockServer {
        let response = format!(
            "HTTP/1.1 {status} Mock\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        Self::start_raw(response.into_bytes()).await
    }

    /// Answers one request with the given bytes as they are.
    async fn start_raw(response: Vec<u8>) -> MockServer {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let received = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let received = read_request(&mut socket).await;
            socket.write_all(&response).await.unwrap();
            socket.shutdown().await.unwrap();
            received
        });
        MockServer { url, received }
    }

    /// Client whose v3 and v1 base URLs both point at this server.
    fn api(&self) -> SearchConsoleApi {
        SearchConsoleApi::new()
            .with_base_url(format!("{}/webmasters/v3/", self.url))
            .with_v1_base_url(format!("{}/v1", self.url))
    }

    async fn received(self) -> Received {
        self.received.await.unwrap()
    }
}

async fn read_request(socket: &mut TcpStream) -> Received {
    let mut buffer = Vec::new();
    let mut chunk = [0; 4096];
    let header_end = loop {
        let n = socket.read(&mut chunk).await.unwrap();
        assert_ne!(n, 0, "connection closed before the headers ended");
        buffer.extend_from_slice(&chunk[..n]);
        if let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
    };
    let head = String::from_utf8(buffer[..header_end].to_vec()).unwrap();
    let mut lines = head.split("\r\n");
    let mut request_line = lines.next().unwrap().split(' ');
    let method = request_line.next().unwrap().to_string();
    let path = request_line.next().unwrap().to_string();
    let headers: HashMap<String, String> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.to_string()))
        .collect();
    let length: usize = headers
        .get("content-length")
        .map_or(0, |value| value.parse().unwrap());
    while buffer.len() < header_end + length {
        let n = socket.read(&mut chunk).await.unwrap();
        assert_ne!(n, 0, "connection closed before the body ended");
        buffer.extend_from_slice(&chunk[..n]);
    }
    let body = String::from_utf8(buffer[header_end..header_end + length].to_vec()).unwrap();
    Received {
        method,
        path,
        headers,
        body,
    }
}

fn query_request() -> SearchAnalyticsQueryRequest {
    SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
        .dimensions(vec![Dimension::Page, Dimension::Date])
        .data_state(DataState::All)
        .row_limit(25_000)
        .start_row(25_000)
        .build()
}

// --- Search Analytics ---

#[tokio::test]
async fn search_analytics_query_sends_post_and_reads_rows() {
    // 16_777_217 and the long decimals cannot be held by an f32
    let server = MockServer::start(
        200,
        r#"{
            "rows": [
                {"keys": ["https://example.com/a", "2024-01-30"], "clicks": 16777217, "impressions": 123456789, "ctr": 0.123456789012345, "position": 1.000000123}
            ],
            "responseAggregationType": "byPage",
            "metadata": {"first_incomplete_date": "2024-01-30"}
        }"#,
    )
    .await;

    let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
        .dimensions(vec![Dimension::Page, Dimension::Date])
        .dimension_filter_groups(vec![DimensionFilterGroup {
            filters: vec![DimensionFilterGroupFilter {
                dimension: Some("page".into()),
                operator: Some("contains".into()),
                expression: Some("/blog/".into()),
            }],
            ..Default::default()
        }])
        .data_state(DataState::All)
        .build();
    let response = server
        .api()
        .search_analytics()
        .query("test-token", "sc-domain:example.com", &request)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "POST");
    assert_eq!(
        received.path,
        "/webmasters/v3/sites/sc-domain%3Aexample.com/searchAnalytics/query"
    );
    received.assert_bearer();
    received.assert_json_body(json!({
        "startDate": "2024-01-01",
        "endDate": "2024-01-31",
        "dimensions": ["page", "date"],
        "dimensionFilterGroups": [
            {"filters": [{"dimension": "page", "operator": "contains", "expression": "/blog/"}]}
        ],
        "dataState": "all"
    }));

    let rows = response.rows.unwrap();
    assert_eq!(
        rows[0].keys,
        Some(vec!["https://example.com/a".into(), "2024-01-30".into()])
    );
    assert_eq!(rows[0].clicks, Some(16_777_217.0));
    assert_eq!(rows[0].impressions, Some(123_456_789.0));
    assert_eq!(rows[0].ctr, Some(0.123456789012345));
    assert_eq!(rows[0].position, Some(1.000000123));
    assert_eq!(
        response.response_aggregation_type.as_deref(),
        Some("byPage")
    );
    assert_eq!(
        response.metadata,
        Some(SearchAnalyticsMetadata {
            first_incomplete_date: Some("2024-01-30".into()),
            first_incomplete_hour: None,
        })
    );
}

#[tokio::test]
async fn search_analytics_query_raw_keeps_unknown_fields() {
    let body = r#"{
        "rows": [
            {"keys": ["q"], "clicks": 3, "impressions": 16777217, "ctr": 0.1234567890123, "position": 2.5, "futureRowField": {"a": [1, 2]}}
        ],
        "responseAggregationType": "auto",
        "metadata": {"first_incomplete_hour": "2024-01-30T10:00:00-08:00", "futureMetadata": true},
        "futureTopLevel": "kept"
    }"#;
    let server = MockServer::start(200, body).await;

    let value = server
        .api()
        .search_analytics()
        .query_raw("test-token", SITE, &query_request())
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "POST");
    assert_eq!(
        received.path,
        format!("/webmasters/v3/sites/{SITE_PATH}/searchAnalytics/query")
    );
    received.assert_bearer();
    received.assert_json_body(json!({
        "startDate": "2024-01-01",
        "endDate": "2024-01-31",
        "dimensions": ["page", "date"],
        "dataState": "all",
        "rowLimit": 25000,
        "startRow": 25000
    }));

    let expected: Value = serde_json::from_str(body).unwrap();
    assert_eq!(value, expected);
    assert_eq!(value["rows"][0]["impressions"].as_f64(), Some(16_777_217.0));
    assert_eq!(value["rows"][0]["ctr"].as_f64(), Some(0.1234567890123));
}

#[tokio::test]
async fn search_analytics_query_reports_unexpected_shape() {
    let server = MockServer::start(200, r#"{"rows": "not a list"}"#).await;

    let error = server
        .api()
        .search_analytics()
        .query("test-token", SITE, &query_request())
        .await
        .unwrap_err();
    // Holds the response body, like a body that is not JSON at all
    assert!(
        matches!(&error, GoogleApiError::JsonParse(body) if body == r#"{"rows":"not a list"}"#),
        "{error}"
    );
}

// --- Sitemaps ---

#[tokio::test]
async fn sitemaps_list_sends_get_without_body() {
    let server = MockServer::start(
        200,
        r#"{"sitemap": [{"path": "https://example.com/sitemap.xml", "isPending": false, "warnings": "2", "contents": [{"type": "web", "submitted": "10"}]}]}"#,
    )
    .await;

    let response = server
        .api()
        .sitemaps()
        .list("test-token", SITE)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "GET");
    assert_eq!(
        received.path,
        format!("/webmasters/v3/sites/{SITE_PATH}/sitemaps")
    );
    received.assert_bearer();
    received.assert_no_body();

    let sitemap = &response.sitemap[0];
    assert_eq!(sitemap.path.as_deref(), Some(FEED));
    assert_eq!(sitemap.warnings.as_deref(), Some("2"));
    let contents = sitemap.contents.as_ref().unwrap();
    assert_eq!(contents[0].submitted.as_deref(), Some("10"));
}

#[tokio::test]
async fn sitemaps_get_sends_get_without_body() {
    let server = MockServer::start(
        200,
        r#"{"path": "https://example.com/sitemap.xml", "isSitemapsIndex": false, "errors": "0"}"#,
    )
    .await;

    let response = server
        .api()
        .sitemaps()
        .get("test-token", SITE, FEED)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "GET");
    assert_eq!(
        received.path,
        format!("/webmasters/v3/sites/{SITE_PATH}/sitemaps/{FEED_PATH}")
    );
    received.assert_bearer();
    received.assert_no_body();
    assert_eq!(response.path.as_deref(), Some(FEED));
    assert_eq!(response.is_sitemaps_index, Some(false));
    assert_eq!(response.errors.as_deref(), Some("0"));
}

#[tokio::test]
async fn sitemaps_submit_sends_put_without_body() {
    let server = MockServer::start(200, "").await;

    server
        .api()
        .sitemaps()
        .submit("test-token", SITE, FEED)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "PUT");
    assert_eq!(
        received.path,
        format!("/webmasters/v3/sites/{SITE_PATH}/sitemaps/{FEED_PATH}")
    );
    received.assert_bearer();
    received.assert_no_body();
    assert_eq!(received.header("content-length"), Some("0"));
}

#[tokio::test]
async fn sitemaps_delete_sends_delete_without_body() {
    let server = MockServer::start(204, "").await;

    server
        .api()
        .sitemaps()
        .delete("test-token", SITE, FEED)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "DELETE");
    assert_eq!(
        received.path,
        format!("/webmasters/v3/sites/{SITE_PATH}/sitemaps/{FEED_PATH}")
    );
    received.assert_bearer();
    received.assert_no_body();
}

// --- Sites ---

#[tokio::test]
async fn sites_list_sends_get_without_body() {
    let server = MockServer::start(
        200,
        r#"{"siteEntry": [{"siteUrl": "sc-domain:example.com", "permissionLevel": "siteOwner"}]}"#,
    )
    .await;

    let response = server.api().sites().list("test-token").await.unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "GET");
    assert_eq!(received.path, "/webmasters/v3/sites");
    received.assert_bearer();
    received.assert_no_body();
    assert_eq!(response.site_entry[0].site_url, "sc-domain:example.com");
    assert!(matches!(
        response.site_entry[0].permission_level,
        PermissionLevel::SiteOwner
    ));
}

#[tokio::test]
async fn sites_get_sends_get_without_body() {
    let server = MockServer::start(
        200,
        r#"{"siteUrl": "https://example.com/", "permissionLevel": "siteFullUser"}"#,
    )
    .await;

    let response = server.api().sites().get("test-token", SITE).await.unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "GET");
    assert_eq!(received.path, format!("/webmasters/v3/sites/{SITE_PATH}"));
    received.assert_bearer();
    received.assert_no_body();
    assert_eq!(response.site_url, SITE);
    assert!(matches!(
        response.permission_level,
        PermissionLevel::SiteFullUser
    ));
}

#[tokio::test]
async fn sites_add_sends_put_without_body() {
    let server = MockServer::start(200, "").await;

    server.api().sites().add("test-token", SITE).await.unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "PUT");
    assert_eq!(received.path, format!("/webmasters/v3/sites/{SITE_PATH}"));
    received.assert_bearer();
    received.assert_no_body();
    assert_eq!(received.header("content-length"), Some("0"));
}

#[tokio::test]
async fn sites_delete_sends_delete_without_body() {
    let server = MockServer::start(204, "").await;

    server
        .api()
        .sites()
        .delete("test-token", SITE)
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "DELETE");
    assert_eq!(received.path, format!("/webmasters/v3/sites/{SITE_PATH}"));
    received.assert_bearer();
    received.assert_no_body();
}

// --- URL Inspection ---

#[tokio::test]
async fn url_inspection_sends_post_to_v1() {
    let server = MockServer::start(
        200,
        r#"{"inspectionResult": {"inspectionResultLink": "https://search.google.com/x", "indexStatusResult": {"verdict": "PASS", "coverageState": "Submitted and indexed"}}}"#,
    )
    .await;

    let response = server
        .api()
        .url_inspection()
        .inspect(
            "test-token",
            &RequestUrlInspection {
                inspection_url: "https://example.com/page".into(),
                site_url: SITE.into(),
                language_code: "ja".into(),
            },
        )
        .await
        .unwrap();

    let received = server.received().await;
    assert_eq!(received.method, "POST");
    assert_eq!(received.path, "/v1/urlInspection/index:inspect");
    received.assert_bearer();
    received.assert_json_body(json!({
        "inspectionUrl": "https://example.com/page",
        "siteUrl": SITE,
        "languageCode": "ja"
    }));
    let index = response.inspection_result.index_status_result.unwrap();
    assert!(matches!(index.verdict, Some(Verdict::PASS)));
    assert_eq!(
        index.coverage_state.as_deref(),
        Some("Submitted and indexed")
    );
}

// --- Errors ---

#[tokio::test]
async fn client_error_status_is_reported_with_body() {
    let body = r#"{"error": {"code": 403, "message": "User does not have sufficient permission", "status": "PERMISSION_DENIED"}}"#;
    let server = MockServer::start(403, body).await;

    let error = server
        .api()
        .search_analytics()
        .query_raw("test-token", SITE, &query_request())
        .await
        .unwrap_err();

    match error {
        GoogleApiError::Api { status, message } => {
            assert_eq!(status, 403);
            assert_eq!(message, body);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[tokio::test]
async fn server_error_status_is_reported() {
    let server = MockServer::start(503, "backend unavailable").await;

    let error = server
        .api()
        .search_analytics()
        .query("test-token", SITE, &query_request())
        .await
        .unwrap_err();

    assert!(
        matches!(&error, GoogleApiError::Api { status: 503, message } if message == "backend unavailable"),
        "{error}"
    );
}

#[tokio::test]
async fn non_json_body_is_reported() {
    let server = MockServer::start(200, "<html>").await;

    let error = server
        .api()
        .sitemaps()
        .list("test-token", SITE)
        .await
        .unwrap_err();

    assert!(
        matches!(&error, GoogleApiError::JsonParse(body) if body == "<html>"),
        "{error}"
    );
}

#[tokio::test]
async fn empty_body_of_get_is_reported() {
    let server = MockServer::start(200, "").await;

    let error = server.api().sites().list("test-token").await.unwrap_err();

    assert!(
        matches!(&error, GoogleApiError::JsonParse(body) if body.is_empty()),
        "{error}"
    );
}

#[tokio::test]
async fn empty_body_of_post_is_reported() {
    let server = MockServer::start(200, "").await;

    let error = server
        .api()
        .search_analytics()
        .query_raw("test-token", SITE, &query_request())
        .await
        .unwrap_err();

    assert!(
        matches!(&error, GoogleApiError::JsonParse(body) if body.is_empty()),
        "{error}"
    );
}

#[tokio::test]
async fn error_status_of_body_less_operation_is_reported() {
    let server = MockServer::start(404, "not found").await;

    let error = server
        .api()
        .sitemaps()
        .delete("test-token", SITE, FEED)
        .await
        .unwrap_err();

    assert!(
        matches!(&error, GoogleApiError::Api { status: 404, message } if message == "not found"),
        "{error}"
    );
}

#[tokio::test]
async fn refused_connection_is_reported() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let api = SearchConsoleApi::new().with_base_url(format!("http://127.0.0.1:{port}"));
    let error = api
        .search_analytics()
        .query_raw("SECRET-TOKEN", SITE, &query_request())
        .await
        .unwrap_err();

    assert!(matches!(error, GoogleApiError::Connection(_)), "{error}");
    assert!(!format!("{error}").contains("SECRET-TOKEN"));
}

#[tokio::test]
async fn cut_off_body_is_reported() {
    let server = MockServer::start_raw(
        b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\nconnection: close\r\n\r\n{".to_vec(),
    )
    .await;

    let error = server.api().sites().list("test-token").await.unwrap_err();

    assert!(matches!(error, GoogleApiError::Connection(_)), "{error}");
}

#[tokio::test]
async fn invalid_base_url_is_reported() {
    let api = SearchConsoleApi::new().with_base_url("not a url");

    let error = api.sites().list("test-token").await.unwrap_err();

    assert!(matches!(error, GoogleApiError::Connection(_)), "{error}");
}

// --- Client settings ---

#[tokio::test]
async fn with_client_uses_the_given_client() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    // Accepts the connection but never answers
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        tokio::time::sleep(Duration::from_secs(5)).await;
        drop(socket);
    });

    let client = google_search_console_api::reqwest::Client::builder()
        .timeout(Duration::from_millis(100))
        .build()
        .unwrap();
    let api = SearchConsoleApi::new()
        .with_client(client)
        .with_base_url(url);
    let started = Instant::now();
    let error = api.sites().list("test-token").await.unwrap_err();

    // The client's 100 ms timeout fired, not the 120 s default
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(matches!(error, GoogleApiError::Connection(_)), "{error}");
    server.abort();
}

#[test]
fn default_points_at_google() {
    let debug = format!("{:?}", SearchConsoleApi::default());
    assert!(
        debug.contains("\"https://www.googleapis.com/webmasters/v3\""),
        "{debug}"
    );
    assert!(
        debug.contains("\"https://searchconsole.googleapis.com/v1\""),
        "{debug}"
    );
    assert!(debug.contains("timeout: Some(120s)"), "{debug}");
}
