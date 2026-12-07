# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-12-07

### Changed

- **Breaking:** `SearchConsoleApi` is a client. Build it with `SearchConsoleApi::new()` and take
  each API from it: `api.search_analytics().query(token, site, &request)`. Tokens are still passed
  on every call. "Upgrading from 0.3" in the README lists every change.
- **Breaking:** `search_analytics().query` takes the request by reference.
- **Breaking:** the `clicks`, `impressions`, `ctr` and `position` of a Search Analytics row are
  `f64`, as Google sends them. `f32` lost digits.
- **Breaking:** `sites().add`, `sites().delete`, `sitemaps().submit` and `sitemaps().delete` return
  `()`, because Google answers them without a body. `sitemaps().get` returns `Sitemap`.
- **Breaking:** an empty body from a GET or POST call is a `GoogleApiError::JsonParse` error.
- Requests time out after 120 seconds. One HTTP client is reused for every call.

### Added

- `SearchConsoleApi::with_client`, `with_base_url` and `with_v1_base_url`: your own `reqwest`
  client, and other endpoints (for example a mock server in tests).
- `search_analytics().query_raw` returns Google's answer as `serde_json::Value`, with every field.
- `metadata` on the Search Analytics response: the first incomplete date or hour, returned with
  `dataState` `all` or `hourly_all`.
- `DataState::HourlyAll`, `Dimension::Hour`, `Dimension::BrandedClassification`,
  `SearchType::WebMultimodal`, `AggregationType::ByNewsShowcasePanel` and `filterLists` in
  dimension filter groups.
- Response types derive `Clone`.

### Removed

- **Breaking:** the Mobile-Friendly Test API (`mobile_friendly_test`). Google retired it on
  2023-12-01.
- **Breaking:** `SitemapsApi::put`, which sent a request the API does not define. Use `submit`.
- **Breaking:** `GoogleApiError::Auth`, which was never returned. An invalid token is an
  `Api { status: 401, .. }` error.

### Fixed

- GET requests sent their parameters as a JSON string in the body, and PUT and DELETE requests
  sent `{}`. They send no body now.
- Unset fields of a Search Analytics request and its filters are left out instead of sent as
  `null`. `dataState` is sent only when set.
