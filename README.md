# google-search-console-api — Rust client for the Google Search Console API

[![Crates.io](https://img.shields.io/crates/v/google-search-console-api.svg)](https://crates.io/crates/google-search-console-api)
[![Documentation](https://docs.rs/google-search-console-api/badge.svg)](https://docs.rs/google-search-console-api)
[![Downloads](https://img.shields.io/crates/d/google-search-console-api.svg)](https://crates.io/crates/google-search-console-api)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

An unofficial, async **Rust client library for the Google Search Console API** (formerly the Webmasters API).
Pull search performance data (clicks, impressions, CTR, average position), manage sitemaps and
properties, and run URL Inspection from Rust — without generated code or heavy dependencies.

Typical use cases: SEO dashboards and reporting pipelines, exporting Search Console data to a database
or CSV, monitoring indexing status of URLs, automating sitemap submission after a deploy.

- **Async / Tokio** — built on `reqwest` and `serde`, works with any Tokio-based application
- **Typed request and response structs** for every endpoint, with a builder for Search Analytics queries
- **Raw JSON for Search Analytics** — `query_raw` returns Google's response as a `serde_json::Value`, so no field is lost
- **One reusable client** — bring your own `reqwest::Client` (proxy, timeout) and point it at a mock server in tests
- **Single error type** (`GoogleApiError`) covering network, API and JSON errors
- **Bring your own token** — no OAuth flow is bundled; pass any valid OAuth2 access token

## Table of contents

- [Supported endpoints](#supported-endpoints)
- [Installation](#installation)
- [The client](#the-client)
- [Authentication](#authentication)
- [Quick start: Search Analytics](#quick-start-search-analytics)
- [Sitemaps](#sitemaps)
- [Sites (properties)](#sites-properties)
- [URL Inspection](#url-inspection)
- [Error handling](#error-handling)
- [Upgrading from 0.3](#upgrading-from-03)
- [FAQ](#faq)
- [日本語での概要](#日本語での概要)
- [License](#license)

## Supported endpoints

| Feature | Google API endpoint | Rust entry point |
| --- | --- | --- |
| Search Analytics (clicks, impressions, CTR, position by query / page / country / device / date / hour / search appearance) | `searchanalytics.query` | `api.search_analytics().query` / `query_raw` |
| Sitemaps: list, get, submit (also resubmits), delete | `sitemaps.list` / `get` / `submit` / `delete` | `api.sitemaps()` |
| Sites (properties): list, get, add, delete | `sites.list` / `get` / `add` / `delete` | `api.sites()` |
| URL Inspection: index status, AMP, mobile usability, rich results | `urlInspection.index.inspect` | `api.url_inspection().inspect` |

`api` is a [`SearchConsoleApi`](#the-client). Search Analytics supports all query options of the API:
dimensions, `type` (web, image, video, news, discover, googleNews, webMultimodal), dimension filter groups
(`filters` and `filterLists`), aggregation type, `rowLimit` / `startRow` paging and `dataState`
(`final`, `all`, `hourly_all`). The response includes `metadata` (`first_incomplete_date` /
`first_incomplete_hour`).

## Installation

```toml
[dependencies]
google-search-console-api = "0.4"
tokio = { version = "1", features = ["full"] }
```

Or with cargo:

```bash
cargo add google-search-console-api
```

Minimum supported Rust version: 1.88 (required by `reqwest` 0.13 and its dependencies). HTTP is handled by `reqwest` 0.13 (rustls by default).

## The client

`SearchConsoleApi` holds one HTTP client that every call reuses. Create it once and share it
(it is cheap to clone). Tokens are not stored in it; pass one to each call.

```rust
use google_search_console_api::SearchConsoleApi;
use std::time::Duration;

// Google's endpoints, requests time out after 120 seconds
// (a 25,000-row Search Analytics page can take a while)
let api = SearchConsoleApi::new();

// Your own reqwest client (proxy, timeout, ...). The 120 second default no longer applies.
let client = google_search_console_api::reqwest::Client::builder()
    .timeout(Duration::from_secs(60))
    .build()?;
let api = SearchConsoleApi::new().with_client(client);

// Point it at a mock server in tests.
// with_base_url: Search Analytics, Sitemaps, Sites (default https://www.googleapis.com/webmasters/v3)
// with_v1_base_url: URL Inspection (default https://searchconsole.googleapis.com/v1)
let api = SearchConsoleApi::new()
    .with_base_url("http://127.0.0.1:8080/webmasters/v3")
    .with_v1_base_url("http://127.0.0.1:8080/v1");
```

## Authentication

Every method takes an **OAuth2 access token** as a plain `&str`.
The library does not implement an OAuth flow itself, so you can use a service account, an installed-app
flow, or a token issued by your own infrastructure.

Required scopes:

| Scope | Allows |
| --- | --- |
| `https://www.googleapis.com/auth/webmasters.readonly` | Search Analytics, list sites and sitemaps, URL Inspection |
| `https://www.googleapis.com/auth/webmasters` | All of the above plus adding / deleting sites and sitemaps |

Example with a **service account** using [yup-oauth2](https://crates.io/crates/yup-oauth2)
(add the service account's email as a user of the property in Search Console first):

```rust
use yup_oauth2::{read_service_account_key, ServiceAccountAuthenticator};

async fn get_token() -> String {
    let secret = read_service_account_key("service-account.json")
        .await
        .expect("failed to read service account key");

    let auth = ServiceAccountAuthenticator::builder(secret)
        .build()
        .await
        .expect("failed to create authenticator");

    // `webmasters` covers reads and writes; use `webmasters.readonly` if you only query data.
    let scopes = &["https://www.googleapis.com/auth/webmasters"];
    let token = auth.token(scopes).await.expect("failed to get token");

    token.token().expect("access token").to_string()
}
```

### Long-running jobs (token lifetime)

Google's access tokens expire after about an hour. Build the authenticator once and call
`auth.token()` before each batch of requests: yup-oauth2 keeps the token in memory and fetches
a new one when it is within a minute of expiring.

```rust
use google_search_console_api::SearchConsoleApi;
use std::time::Duration;
use yup_oauth2::{read_service_account_key, ServiceAccountAuthenticator};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret = read_service_account_key("service-account.json").await?;
    let auth = ServiceAccountAuthenticator::builder(secret).build().await?;
    let scopes = &["https://www.googleapis.com/auth/webmasters.readonly"];
    let api = SearchConsoleApi::new();

    loop {
        // The cached token, or a new one if it is about to expire.
        let token = auth.token(scopes).await?;
        let token = token.token().ok_or("no access token")?;

        let sites = api.sites().list(token).await?;
        println!("{sites:?}");

        tokio::time::sleep(Duration::from_secs(1800)).await;
    }
}
```

## Quick start: Search Analytics

Query search performance data grouped by query and page:

```rust
use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
use google_search_console_api::types::Dimension;
use google_search_console_api::SearchConsoleApi;

#[tokio::main]
async fn main() {
    let api = SearchConsoleApi::new();
    let token = get_token().await;
    // Use the property exactly as shown in Search Console:
    // "https://example.com/" for a URL-prefix property, "sc-domain:example.com" for a domain property.
    let site_url = "https://example.com/";

    let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
        .dimensions(vec![Dimension::Query, Dimension::Page])
        .row_limit(100)
        .build();

    let response = api
        .search_analytics()
        .query(&token, site_url, &request)
        .await
        .expect("failed to query search analytics");

    for row in response.rows.unwrap_or_default() {
        println!(
            "keys={:?} clicks={:?} impressions={:?} ctr={:?} position={:?}",
            row.keys, row.clicks, row.impressions, row.ctr, row.position
        );
    }
}
```

`clicks`, `impressions`, `ctr` and `position` are `f64`, the type Google documents.

To store Google's answer without losing anything (including fields this crate has no type for yet),
use `query_raw`, which returns the response as a `serde_json::Value`:

```rust
let value = api
    .search_analytics()
    .query_raw(&token, site_url, &request)
    .await
    .expect("failed to query search analytics");
println!("{}", value); // rows, responseAggregationType, metadata, ...
```

Paging through more than 25,000 rows, filtering, and search type:

```rust
use google_search_console_api::search_analytics::query::{SearchAnalyticsQueryRequest, SearchType};
use google_search_console_api::types::{Dimension, DimensionFilterGroup, DimensionFilterGroupFilter};

let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
    .dimensions(vec![Dimension::Date, Dimension::Page])
    .search_type(SearchType::Web)
    .dimension_filter_groups(vec![DimensionFilterGroup {
        group_type: Some("and".to_string()),
        filters: vec![DimensionFilterGroupFilter {
            dimension: Some("page".to_string()),
            operator: Some("contains".to_string()),
            expression: Some("/blog/".to_string()),
        }],
        ..Default::default()
    }])
    .row_limit(25_000)
    .start_row(25_000) // second page
    .build();
```

## Sitemaps

```rust
use google_search_console_api::SearchConsoleApi;

#[tokio::main]
async fn main() {
    let api = SearchConsoleApi::new();
    let token = get_token().await;
    let site_url = "https://example.com/";

    // List all sitemaps
    let sitemaps = api
        .sitemaps()
        .list(&token, site_url)
        .await
        .expect("failed to list sitemaps");
    println!("{:?}", sitemaps);

    // Submit (or resubmit) a sitemap
    api.sitemaps()
        .submit(&token, site_url, "https://example.com/sitemap.xml")
        .await
        .expect("failed to submit sitemap");

    // Delete a sitemap
    api.sitemaps()
        .delete(&token, site_url, "https://example.com/old-sitemap.xml")
        .await
        .expect("failed to delete sitemap");
}
```

## Sites (properties)

```rust
use google_search_console_api::SearchConsoleApi;

#[tokio::main]
async fn main() {
    let api = SearchConsoleApi::new();
    let token = get_token().await;

    // List all properties the token can access
    let sites = api.sites().list(&token).await.expect("failed to list sites");
    println!("{:?}", sites);

    // Get one property (includes the permission level)
    let site = api
        .sites()
        .get(&token, "https://example.com/")
        .await
        .expect("failed to get site");
    println!("{:?}", site);
}
```

## URL Inspection

Check whether a URL is indexed, how Google last crawled it, and whether it has AMP, mobile usability or
rich result issues. Note that Google limits the URL Inspection API to 2,000 queries per day per property.

```rust
use google_search_console_api::url_inspection::RequestUrlInspection;
use google_search_console_api::SearchConsoleApi;

#[tokio::main]
async fn main() {
    let api = SearchConsoleApi::new();
    let token = get_token().await;

    let request = RequestUrlInspection {
        inspection_url: "https://example.com/page".to_string(),
        site_url: "https://example.com/".to_string(),
        language_code: "en".to_string(),
    };

    let result = api
        .url_inspection()
        .inspect(&token, &request)
        .await
        .expect("failed to inspect URL");

    println!("{:?}", result.inspection_result);
}
```

## Error handling

All methods return `Result<T, GoogleApiError>`. The error implements `std::error::Error`, so it works
with `?`, `anyhow`, `thiserror` and friends.

```rust
use google_search_console_api::{GoogleApiError, SearchConsoleApi};

match api.sites().list(&token).await {
    Ok(sites) => println!("{:?}", sites),
    Err(GoogleApiError::Api { status: 401, .. }) => eprintln!("token is invalid or expired"),
    Err(GoogleApiError::Api { status: 403, message }) => eprintln!("no access to this property: {message}"),
    Err(GoogleApiError::Api { status: 429, .. }) => eprintln!("rate limited, retry later"),
    Err(GoogleApiError::Api { status, message }) => eprintln!("API error {status}: {message}"),
    Err(GoogleApiError::Connection(e)) => eprintln!("network error or timeout: {e}"),
    Err(GoogleApiError::JsonParse(body)) => eprintln!("unexpected response: {body}"),
}
```

## Upgrading from 0.3

0.4 changes the entry point and is not backward compatible.

| 0.3 | 0.4 |
| --- | --- |
| `SearchConsoleApi::search_analytics().query(token, site, request)` | `let api = SearchConsoleApi::new();` then `api.search_analytics().query(token, site, &request)` (same for `sitemaps()`, `sites()`, `url_inspection()`) |
| — | `api.search_analytics().query_raw(token, site, &request)` returns the response as `serde_json::Value` |
| Row `clicks` / `impressions` / `ctr` / `position`: `Option<f32>` | `Option<f64>` |
| `SearchAnalyticsQueryResponse { rows, response_aggregation_type }` | adds `metadata: Option<SearchAnalyticsMetadata>` |
| `DimensionFilterGroup { group_type, filters }` | adds `filter_lists`; build it with `..Default::default()` |
| `DataState::default()` is `All` | `Final` (what Google uses when `dataState` is omitted); `HourlyAll` added |
| `sitemaps().put(...)` (sent a POST Google does not have) | removed; `sitemaps().submit(...)` also resubmits |
| `sites().add` / `sites().delete` / `sitemaps().submit` / `sitemaps().delete` return `serde_json::Value` | return `()` (Google's response has no body) |
| `sitemaps().get(...)` returns `serde_json::Value` | returns `types::Sitemap`, the same type as the items of `sitemaps().list` |
| `SearchConsoleApi::mobile_friendly_test()`, module `mobile_friendly_test` | removed: Google retired the Mobile-Friendly Test API on 2023-12-01 |
| `GoogleApiError::Auth` (never returned) | removed; an invalid token is `GoogleApiError::Api { status: 401, .. }` |
| No client timeout | 120 seconds by default; `with_client` uses the timeout of your client instead |

New enum values: `Dimension::Hour`, `Dimension::BrandedClassification`, `SearchType::WebMultimodal`,
`AggregationType::ByNewsShowcasePanel`. A `match` that lists every variant of these enums needs the new arms.

## FAQ

**Is this the official Google client?**
No. It is an independent, hand-written client focused on the Search Console endpoints, kept small so it
is easy to read and to vendor. The generated `google-webmasters3` crate covers the same API with a very
different (generated) interface.

**Which site URL format should I use?**
The same string Search Console shows for the property: `https://example.com/` (URL-prefix property,
trailing slash included) or `sc-domain:example.com` (domain property). The library URL-encodes it for you.

**How far back can I query?**
Search Analytics keeps the last 16 months. Data for the most recent 2–3 days may be incomplete; use
`data_state(DataState::All)` to include it. The response's `metadata.first_incomplete_date` then tells
you from which date the numbers may still change.

**Why does Search Analytics return no rows?**
Usually the token does not have access to the property, the date range is in the future, or the
property string does not match exactly. A `403` in `GoogleApiError::Api` means the account is not a user
of that property.

**Does it work with a domain property (`sc-domain:`)?**
Yes, for Search Analytics, sitemaps, sites and URL Inspection.

**Can I use it from a sync context?**
The client is async only. Wrap calls in a Tokio runtime (`tokio::runtime::Runtime::new()?.block_on(...)`).

## 日本語での概要

Google Search Console API（旧 Webmasters API）を Rust から呼ぶための非公式クライアントです。
検索アナリティクス（クリック数・表示回数・CTR・掲載順位をクエリ／ページ／国／デバイス／日付別に取得）、
サイトマップの登録・削除、プロパティの一覧、URL 検査（インデックス登録状況）に対応しています。
SEO ダッシュボードの作成、Search Console データの DB や CSV への書き出し、デプロイ後のサイトマップ自動送信などに使えます。
認証は OAuth2 のアクセストークンを文字列で渡すだけなので、サービスアカウントでも自前の認証基盤でも利用できます。

## API reference

- [Search Analytics](https://developers.google.com/webmaster-tools/v1/searchanalytics/query)
- [Sitemaps](https://developers.google.com/webmaster-tools/v1/sitemaps)
- [Sites](https://developers.google.com/webmaster-tools/v1/sites)
- [URL Inspection](https://developers.google.com/webmaster-tools/v1/urlInspection.index/inspect)
- [Rust API docs on docs.rs](https://docs.rs/google-search-console-api)

## License

MIT License — see [LICENSE](LICENSE).
