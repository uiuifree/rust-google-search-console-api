//! Common types used across the Search Console API.

use serde::{Deserialize, Serialize};

/// Filter group for dimension filters.
///
/// A row must match every filter of the group.
///
/// <https://developers.google.com/webmaster-tools/v1/searchanalytics/query#request-body>
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct DimensionFilterGroup {
    /// How the filters are combined. Only "and" is supported.
    #[serde(rename = "groupType", skip_serializing_if = "Option::is_none")]
    pub group_type: Option<String>,
    /// Filters that test one value each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<DimensionFilterGroupFilter>,
    /// Filters that match one dimension against several values. A dimension
    /// cannot be in both `filters` and `filter_lists` of one request.
    #[serde(rename = "filterLists", default, skip_serializing_if = "Vec::is_empty")]
    pub filter_lists: Vec<DimensionFilterList>,
}

/// Individual filter within a dimension filter group.
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct DimensionFilterGroupFilter {
    /// The dimension to filter on ("country", "device", "page", "query",
    /// "searchAppearance" or "brandedClassification").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimension: Option<String>,
    /// The operator for the filter ("equals" (default), "notEquals", "contains",
    /// "notContains", "includingRegex" or "excludingRegex").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<String>,
    /// The value to filter by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
}

/// Filter that matches one dimension against several values exactly.
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct DimensionFilterList {
    /// The dimension to filter on ("country" or "device").
    pub dimension: String,
    /// Values to match.
    pub expressions: Vec<String>,
}

/// Dimension for grouping search analytics data.
///
/// Use dimensions to group your search analytics data by specific criteria.
///
/// # Example
///
/// ```rust
/// use google_search_console_api::types::Dimension;
///
/// let dimensions = vec![Dimension::Query, Dimension::Page, Dimension::Date];
/// ```
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Dimension {
    /// Group by country (ISO 3166-1 alpha-3 country code).
    Country,
    /// Group by device type (desktop, mobile, tablet).
    Device,
    /// Group by page URL.
    Page,
    /// Group by search query.
    Query,
    /// Group by search appearance (e.g., rich results, AMP).
    SearchAppearance,
    /// Group by whether the query is branded (BRANDED, NON_BRANDED).
    BrandedClassification,
    /// Group by date.
    Date,
    /// Group by hour. Use with `dataState` `hourly_all`.
    Hour,
}

#[doc(hidden)]
#[deprecated(since = "0.2.0", note = "Use `Dimension` instead")]
pub type DIMENSION = Dimension;

/// Sitemap information.
///
/// <https://developers.google.com/webmaster-tools/v1/sitemaps#resource>
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct Sitemap {
    /// The URL of the sitemap.
    pub path: Option<String>,
    /// Date & time when this sitemap was last submitted.
    #[serde(rename = "lastSubmitted")]
    pub last_submitted: Option<String>,
    /// Whether the sitemap is pending processing.
    #[serde(rename = "isPending")]
    pub is_pending: Option<bool>,
    /// Whether this is a sitemap index file.
    #[serde(rename = "isSitemapsIndex")]
    pub is_sitemaps_index: Option<bool>,
    /// The type of sitemap (e.g., "sitemap", "rss", "atom", "urlList").
    #[serde(rename = "type")]
    pub sitemap_type: Option<String>,
    /// Date & time when this sitemap was last downloaded.
    #[serde(rename = "lastDownloaded")]
    pub last_downloaded: Option<String>,
    /// Number of warnings for this sitemap.
    pub warnings: Option<String>,
    /// Number of errors for this sitemap.
    pub errors: Option<String>,
    /// Contents of the sitemap.
    pub contents: Option<Vec<SitemapContent>>,
}

/// Content information within a sitemap.
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct SitemapContent {
    /// The type of content (e.g., "web", "image", "video", "news").
    #[serde(rename = "type")]
    pub content_type: Option<String>,
    /// Number of URLs submitted.
    pub submitted: Option<String>,
    /// Number of URLs indexed.
    pub indexed: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dimension_serialize() {
        assert_eq!(
            serde_json::to_string(&Dimension::Country).unwrap(),
            "\"country\""
        );
        assert_eq!(
            serde_json::to_string(&Dimension::Device).unwrap(),
            "\"device\""
        );
        assert_eq!(serde_json::to_string(&Dimension::Page).unwrap(), "\"page\"");
        assert_eq!(
            serde_json::to_string(&Dimension::Query).unwrap(),
            "\"query\""
        );
        assert_eq!(
            serde_json::to_string(&Dimension::SearchAppearance).unwrap(),
            "\"searchAppearance\""
        );
        assert_eq!(
            serde_json::to_string(&Dimension::BrandedClassification).unwrap(),
            "\"brandedClassification\""
        );
        assert_eq!(serde_json::to_string(&Dimension::Date).unwrap(), "\"date\"");
        assert_eq!(serde_json::to_string(&Dimension::Hour).unwrap(), "\"hour\"");
    }

    #[test]
    fn test_dimension_deserialize() {
        assert_eq!(
            serde_json::from_str::<Dimension>("\"country\"").unwrap(),
            Dimension::Country
        );
        assert_eq!(
            serde_json::from_str::<Dimension>("\"query\"").unwrap(),
            Dimension::Query
        );
        assert_eq!(
            serde_json::from_str::<Dimension>("\"date\"").unwrap(),
            Dimension::Date
        );
    }

    #[test]
    fn test_dimension_equality() {
        assert_eq!(Dimension::Query, Dimension::Query);
        assert_ne!(Dimension::Query, Dimension::Page);
    }

    #[test]
    fn test_sitemap_deserialize() {
        let json = r#"{
            "path": "https://example.com/sitemap.xml",
            "lastSubmitted": "2024-01-01T00:00:00Z",
            "isPending": false,
            "isSitemapsIndex": false,
            "type": "sitemap"
        }"#;

        let sitemap: Sitemap = serde_json::from_str(json).unwrap();
        assert_eq!(
            sitemap.path,
            Some("https://example.com/sitemap.xml".to_string())
        );
        assert_eq!(sitemap.is_pending, Some(false));
        assert_eq!(sitemap.sitemap_type, Some("sitemap".to_string()));
    }

    #[test]
    fn test_sitemap_default() {
        let sitemap = Sitemap::default();
        assert!(sitemap.path.is_none());
        assert!(sitemap.is_pending.is_none());
    }

    #[test]
    fn test_dimension_filter_group_serialize() {
        let filter = DimensionFilterGroupFilter {
            dimension: Some("query".to_string()),
            operator: Some("contains".to_string()),
            expression: Some("test".to_string()),
        };

        let group = DimensionFilterGroup {
            group_type: Some("and".to_string()),
            filters: vec![filter],
            filter_lists: vec![DimensionFilterList {
                dimension: "country".to_string(),
                expressions: vec!["jpn".to_string(), "usa".to_string()],
            }],
        };

        assert_eq!(
            serde_json::to_value(&group).unwrap(),
            serde_json::json!({
                "groupType": "and",
                "filters": [{"dimension": "query", "operator": "contains", "expression": "test"}],
                "filterLists": [{"dimension": "country", "expressions": ["jpn", "usa"]}]
            })
        );
    }

    #[test]
    fn test_dimension_filter_group_skips_unset_fields() {
        let group = DimensionFilterGroup {
            filters: vec![DimensionFilterGroupFilter {
                expression: Some("x".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };

        assert_eq!(
            serde_json::to_value(&group).unwrap(),
            serde_json::json!({"filters": [{"expression": "x"}]})
        );
        let parsed: DimensionFilterGroup = serde_json::from_str("{}").unwrap();
        assert!(parsed.filters.is_empty());
        assert!(parsed.filter_lists.is_empty());
    }
}
