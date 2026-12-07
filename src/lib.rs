//! # Google Search Console API client for Rust
//!
//! An unofficial, async Rust client for the
//! [Google Search Console API](https://developers.google.com/webmaster-tools) (formerly the Webmasters API).
//! Use it to pull search performance data (clicks, impressions, CTR, average position), manage
//! sitemaps and properties, and run URL Inspection from SEO dashboards, reporting pipelines or
//! deploy scripts.
//!
//! ## Supported endpoints
//!
//! | Feature | Entry point |
//! | --- | --- |
//! | Search Analytics (`searchanalytics.query`) | [`SearchConsoleApi::search_analytics`] |
//! | Sitemaps: list / get / submit / delete | [`SearchConsoleApi::sitemaps`] |
//! | Sites (properties): list / get / add / delete | [`SearchConsoleApi::sites`] |
//! | URL Inspection: index status, AMP, mobile usability, rich results | [`SearchConsoleApi::url_inspection`] |
//!
//! ## Authentication
//!
//! Every method takes an OAuth2 access token as a plain `&str`.
//! The crate does not implement an OAuth flow; obtain a token with a crate such as `yup-oauth2`
//! using the scope `https://www.googleapis.com/auth/webmasters.readonly` (read) or
//! `https://www.googleapis.com/auth/webmasters` (read and write).
//!
//! Site URLs are passed exactly as Search Console shows the property: `https://example.com/`
//! for a URL-prefix property or `sc-domain:example.com` for a domain property.
//!
//! ## Example
//!
//! ```rust,no_run
//! use google_search_console_api::SearchConsoleApi;
//! use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
//! use google_search_console_api::types::Dimension;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), google_search_console_api::GoogleApiError> {
//!     let api = SearchConsoleApi::new();
//!     let token = "your_oauth_token";
//!     let site_url = "https://example.com/";
//!
//!     let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
//!         .dimensions(vec![Dimension::Query, Dimension::Page])
//!         .row_limit(100)
//!         .build();
//!
//!     let response = api.search_analytics().query(token, site_url, &request).await?;
//!
//!     for row in response.rows.unwrap_or_default() {
//!         println!("{:?} clicks={:?} impressions={:?}", row.keys, row.clicks, row.impressions);
//!     }
//!     Ok(())
//! }
//! ```
//!
//! To keep every field Google returns, including ones this crate has no type for, use
//! [`SearchAnalyticsApi::query_raw`], which returns the response as a [`serde_json::Value`].
//!
//! ## Errors
//!
//! All methods return `Result<T, `[`GoogleApiError`]`>`. Network failures, invalid JSON and
//! non-2xx responses (with the HTTP status and body) are each a separate variant, and the type
//! implements [`std::error::Error`].

mod error;
mod http;

pub mod search_analytics;
pub mod sitemaps;
pub mod sites;
pub mod types;
pub mod url_inspection;

/// Re-export of `reqwest`, for building a client to pass to
/// [`SearchConsoleApi::with_client`] without adding the dependency yourself.
pub use reqwest;

use reqwest::Method;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;
use urlencoding::encode;

pub use error::*;

use crate::search_analytics::query::{SearchAnalyticsQueryRequest, SearchAnalyticsQueryResponse};
use crate::sitemaps::ResponseSitemapApiList;
use crate::sites::{ResponseSiteApi, ResponseSiteListApi};
use crate::types::Sitemap;
use crate::url_inspection::{RequestUrlInspection, ResponseInspectionResult};

const DEFAULT_BASE_URL: &str = "https://www.googleapis.com/webmasters/v3";
const DEFAULT_V1_BASE_URL: &str = "https://searchconsole.googleapis.com/v1";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

/// Client for the Google Search Console API.
///
/// Holds one HTTP client that every call reuses, so create it once and share it
/// (it is cheap to clone). Tokens are not stored; pass one to each call.
///
/// Search Analytics, Sitemaps and Sites are served from the Webmasters API v3
/// (`https://www.googleapis.com/webmasters/v3`); URL Inspection from the
/// Search Console API v1 (`https://searchconsole.googleapis.com/v1`).
///
/// # Example
///
/// ```rust,no_run
/// use google_search_console_api::SearchConsoleApi;
///
/// # async fn example() -> Result<(), google_search_console_api::GoogleApiError> {
/// let api = SearchConsoleApi::new();
/// let sites = api.sites().list("token").await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct SearchConsoleApi {
    base_url: String,
    v1_base_url: String,
    client: reqwest::Client,
    timeout: Option<Duration>,
}

impl Default for SearchConsoleApi {
    fn default() -> Self {
        Self::new()
    }
}

impl SearchConsoleApi {
    /// Client for Google's endpoints. Requests time out after 120 seconds
    /// (a 25,000-row Search Analytics page can take a while).
    pub fn new() -> Self {
        SearchConsoleApi {
            base_url: DEFAULT_BASE_URL.to_string(),
            v1_base_url: DEFAULT_V1_BASE_URL.to_string(),
            client: reqwest::Client::new(),
            timeout: Some(DEFAULT_TIMEOUT),
        }
    }

    /// Uses the given HTTP client, for example one with a proxy. The 120 second
    /// default no longer applies, so set a timeout on the client if you want one.
    pub fn with_client(mut self, client: reqwest::Client) -> Self {
        self.client = client;
        self.timeout = None;
        self
    }

    /// Changes the base URL of Search Analytics, Sitemaps and Sites
    /// (default `https://www.googleapis.com/webmasters/v3`).
    /// Mainly for tests against a mock server.
    pub fn with_base_url<T: Into<String>>(mut self, base_url: T) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Changes the base URL of URL Inspection
    /// (default `https://searchconsole.googleapis.com/v1`).
    /// Mainly for tests against a mock server.
    pub fn with_v1_base_url<T: Into<String>>(mut self, base_url: T) -> Self {
        self.v1_base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Access the Search Analytics API.
    ///
    /// Query search performance data including clicks, impressions, CTR, and position.
    pub fn search_analytics(&self) -> SearchAnalyticsApi<'_> {
        SearchAnalyticsApi { api: self }
    }

    /// Access the Sitemaps API.
    ///
    /// List, submit, and delete sitemaps for your sites.
    pub fn sitemaps(&self) -> SitemapsApi<'_> {
        SitemapsApi { api: self }
    }

    /// Access the Sites API.
    ///
    /// Add, remove, and list sites in your Search Console account.
    pub fn sites(&self) -> SitesApi<'_> {
        SitesApi { api: self }
    }

    /// Access the URL Inspection API.
    ///
    /// Inspect URLs for indexing status, crawl info, and more.
    pub fn url_inspection(&self) -> UrlInspectionApi<'_> {
        UrlInspectionApi { api: self }
    }

    fn site_url(&self, site_url: &str) -> String {
        format!("{}/sites/{}", self.base_url, encode(site_url))
    }

    fn sitemap_url(&self, site_url: &str, feed: &str) -> String {
        format!("{}/sitemaps/{}", self.site_url(site_url), encode(feed))
    }
}

/// Search Analytics API client.
///
/// Query search traffic data for your site.
///
/// # API Reference
///
/// <https://developers.google.com/webmaster-tools/v1/searchanalytics>
#[derive(Debug, Clone, Copy)]
pub struct SearchAnalyticsApi<'a> {
    api: &'a SearchConsoleApi,
}

impl SearchAnalyticsApi<'_> {
    /// Query search analytics data (`POST sites/{siteUrl}/searchAnalytics/query`).
    ///
    /// Reads the response of [`query_raw`](Self::query_raw) into typed structs.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - Site URL (e.g., `https://example.com/` or `sc-domain:example.com`)
    /// * `request` - Query parameters
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use google_search_console_api::SearchConsoleApi;
    /// use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
    ///
    /// # async fn example() -> Result<(), google_search_console_api::GoogleApiError> {
    /// let api = SearchConsoleApi::new();
    /// let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
    ///     .row_limit(100)
    ///     .build();
    ///
    /// let response = api
    ///     .search_analytics()
    ///     .query("token", "https://example.com/", &request)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn query(
        &self,
        token: &str,
        site_url: &str,
        request: &SearchAnalyticsQueryRequest,
    ) -> Result<SearchAnalyticsQueryResponse, GoogleApiError> {
        let value = self.query_raw(token, site_url, request).await?;
        SearchAnalyticsQueryResponse::deserialize(&value)
            .map_err(|_| GoogleApiError::JsonParse(value.to_string()))
    }

    /// Same as [`query`](Self::query) but returns Google's JSON as is, including
    /// fields this crate has no type for.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use google_search_console_api::SearchConsoleApi;
    /// use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
    ///
    /// # async fn example() -> Result<(), google_search_console_api::GoogleApiError> {
    /// let api = SearchConsoleApi::new();
    /// let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31").build();
    /// let value = api
    ///     .search_analytics()
    ///     .query_raw("token", "https://example.com/", &request)
    ///     .await?;
    /// println!("{}", value["rows"]);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn query_raw(
        &self,
        token: &str,
        site_url: &str,
        request: &SearchAnalyticsQueryRequest,
    ) -> Result<Value, GoogleApiError> {
        let url = format!("{}/searchAnalytics/query", self.api.site_url(site_url));
        self.api.post(&url, token, request).await
    }
}

/// Sitemaps API client.
///
/// Manage sitemaps for your sites.
///
/// # API Reference
///
/// <https://developers.google.com/webmaster-tools/v1/sitemaps>
#[derive(Debug, Clone, Copy)]
pub struct SitemapsApi<'a> {
    api: &'a SearchConsoleApi,
}

impl SitemapsApi<'_> {
    /// Delete a sitemap (`DELETE sites/{siteUrl}/sitemaps/{feedpath}`).
    ///
    /// Google answers with an empty body.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - Site URL
    /// * `feed_path` - Full URL of the sitemap to delete
    pub async fn delete(
        &self,
        token: &str,
        site_url: &str,
        feed_path: &str,
    ) -> Result<(), GoogleApiError> {
        let url = self.api.sitemap_url(site_url, feed_path);
        self.api
            .send_without_body(Method::DELETE, &url, token)
            .await
    }

    /// Get information about a specific sitemap (`GET sites/{siteUrl}/sitemaps/{feedpath}`).
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - Site URL
    /// * `feed` - Full URL of the sitemap
    pub async fn get(
        &self,
        token: &str,
        site_url: &str,
        feed: &str,
    ) -> Result<Sitemap, GoogleApiError> {
        let url = self.api.sitemap_url(site_url, feed);
        self.api.get(&url, token).await
    }

    /// List all sitemaps for a site (`GET sites/{siteUrl}/sitemaps`).
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - Site URL
    pub async fn list(
        &self,
        token: &str,
        site_url: &str,
    ) -> Result<ResponseSitemapApiList, GoogleApiError> {
        let url = format!("{}/sitemaps", self.api.site_url(site_url));
        self.api.get(&url, token).await
    }

    /// Submit a sitemap, or resubmit one already submitted
    /// (`PUT sites/{siteUrl}/sitemaps/{feedpath}`).
    ///
    /// Google answers with an empty body.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - Site URL
    /// * `feed` - Full URL of the sitemap to submit
    pub async fn submit(
        &self,
        token: &str,
        site_url: &str,
        feed: &str,
    ) -> Result<(), GoogleApiError> {
        let url = self.api.sitemap_url(site_url, feed);
        self.api.send_without_body(Method::PUT, &url, token).await
    }
}

/// Sites API client.
///
/// Manage sites in your Search Console account.
///
/// # API Reference
///
/// <https://developers.google.com/webmaster-tools/v1/sites>
#[derive(Debug, Clone, Copy)]
pub struct SitesApi<'a> {
    api: &'a SearchConsoleApi,
}

impl SitesApi<'_> {
    /// Add a site to Search Console (`PUT sites/{siteUrl}`).
    ///
    /// Google answers with an empty body.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - URL of the site to add
    pub async fn add(&self, token: &str, site_url: &str) -> Result<(), GoogleApiError> {
        let url = self.api.site_url(site_url);
        self.api.send_without_body(Method::PUT, &url, token).await
    }

    /// Remove a site from Search Console (`DELETE sites/{siteUrl}`).
    ///
    /// Google answers with an empty body.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - URL of the site to remove
    pub async fn delete(&self, token: &str, site_url: &str) -> Result<(), GoogleApiError> {
        let url = self.api.site_url(site_url);
        self.api
            .send_without_body(Method::DELETE, &url, token)
            .await
    }

    /// Get information about a specific site (`GET sites/{siteUrl}`).
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `site_url` - URL of the site
    pub async fn get(
        &self,
        token: &str,
        site_url: &str,
    ) -> Result<ResponseSiteApi, GoogleApiError> {
        let url = self.api.site_url(site_url);
        self.api.get(&url, token).await
    }

    /// List all sites in your Search Console account (`GET sites`).
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    pub async fn list(&self, token: &str) -> Result<ResponseSiteListApi, GoogleApiError> {
        let url = format!("{}/sites", self.api.base_url);
        self.api.get(&url, token).await
    }
}

/// URL Inspection API client.
///
/// Inspect URLs for indexing status and other information.
///
/// # API Reference
///
/// <https://developers.google.com/webmaster-tools/v1/urlInspection.index>
#[derive(Debug, Clone, Copy)]
pub struct UrlInspectionApi<'a> {
    api: &'a SearchConsoleApi,
}

impl UrlInspectionApi<'_> {
    /// Inspect a URL (`POST urlInspection/index:inspect`).
    ///
    /// Returns indexing status, crawl info, AMP status, mobile usability, and rich results.
    ///
    /// # Arguments
    ///
    /// * `token` - OAuth2 access token
    /// * `request` - Inspection request parameters
    pub async fn inspect(
        &self,
        token: &str,
        request: &RequestUrlInspection,
    ) -> Result<ResponseInspectionResult, GoogleApiError> {
        let url = format!("{}/urlInspection/index:inspect", self.api.v1_base_url);
        self.api.post(&url, token, request).await
    }
}
