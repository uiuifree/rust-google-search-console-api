//! Search Analytics query types and builder.

use crate::types::{Dimension, DimensionFilterGroup};
use serde::{Deserialize, Serialize};

/// Search type for filtering results.
///
/// Specifies the type of search to query data for.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum SearchType {
    /// Web search results (default).
    #[default]
    Web,
    /// Image search results.
    Image,
    /// Video search results.
    Video,
    /// News search results.
    News,
    /// Discover feed results.
    Discover,
    /// Google News app results.
    GoogleNews,
    /// Search results from Google Lens, Circle to Search on Android, and image
    /// uploads in Google Search.
    WebMultimodal,
}

/// Aggregation type for grouping results.
///
/// Controls how data is aggregated in the response.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum AggregationType {
    /// Auto aggregation based on dimensions (default).
    #[default]
    Auto,
    /// Aggregate by page URL.
    ByPage,
    /// Aggregate by property (site-level). Not supported for `discover` or `googleNews`.
    ByProperty,
    /// Aggregate by News Showcase panel. Needs a `NEWS_SHOWCASE` search appearance
    /// filter and the `discover` or `googleNews` search type.
    ByNewsShowcasePanel,
}

/// Data freshness state.
///
/// Controls whether to include preliminary or only finalized data.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum DataState {
    /// Include all available data, including fresh data that may still change.
    All,
    /// Only include finalized data. Google uses this when `dataState` is omitted.
    #[default]
    Final,
    /// Like `All`, and also hourly data that may be partial. Use with
    /// [`Dimension::Hour`].
    HourlyAll,
}

/// Request parameters for the Search Analytics query API.
///
/// Use the builder pattern for easier construction:
///
/// # Example
///
/// ```rust
/// use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
/// use google_search_console_api::types::Dimension;
///
/// let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
///     .dimensions(vec![Dimension::Query, Dimension::Page])
///     .row_limit(1000)
///     .build();
/// ```
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct SearchAnalyticsQueryRequest {
    /// Start date of the query (YYYY-MM-DD format).
    #[serde(rename = "startDate")]
    pub start_date: String,
    /// End date of the query (YYYY-MM-DD format).
    #[serde(rename = "endDate")]
    pub end_date: String,
    /// Dimensions to group results by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<Dimension>>,
    /// Type of search to filter by.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub search_type: Option<SearchType>,
    /// Filter groups to apply to the query.
    #[serde(
        rename = "dimensionFilterGroups",
        skip_serializing_if = "Option::is_none"
    )]
    pub dimension_filter_groups: Option<Vec<DimensionFilterGroup>>,
    /// How to aggregate the results.
    #[serde(rename = "aggregationType", skip_serializing_if = "Option::is_none")]
    pub aggregation_type: Option<AggregationType>,
    /// Maximum number of rows to return (1-25000).
    #[serde(rename = "rowLimit", skip_serializing_if = "Option::is_none")]
    pub row_limit: Option<usize>,
    /// Zero-based index of the first row to return (for pagination).
    #[serde(rename = "startRow", skip_serializing_if = "Option::is_none")]
    pub start_row: Option<usize>,
    /// Data freshness preference.
    #[serde(rename = "dataState", skip_serializing_if = "Option::is_none")]
    pub data_state: Option<DataState>,
}

impl SearchAnalyticsQueryRequest {
    /// Create a new builder for SearchAnalyticsQueryRequest.
    ///
    /// # Arguments
    ///
    /// * `start_date` - Start date in YYYY-MM-DD format
    /// * `end_date` - End date in YYYY-MM-DD format
    ///
    /// # Example
    ///
    /// ```rust
    /// use google_search_console_api::search_analytics::query::SearchAnalyticsQueryRequest;
    ///
    /// let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
    ///     .row_limit(100)
    ///     .build();
    /// ```
    pub fn builder(start_date: &str, end_date: &str) -> SearchAnalyticsQueryRequestBuilder {
        SearchAnalyticsQueryRequestBuilder {
            start_date: start_date.to_string(),
            end_date: end_date.to_string(),
            ..Default::default()
        }
    }
}

/// Builder for [`SearchAnalyticsQueryRequest`].
///
/// Use [`SearchAnalyticsQueryRequest::builder`] to create an instance.
#[derive(Default, Debug, Clone)]
pub struct SearchAnalyticsQueryRequestBuilder {
    start_date: String,
    end_date: String,
    dimensions: Option<Vec<Dimension>>,
    search_type: Option<SearchType>,
    dimension_filter_groups: Option<Vec<DimensionFilterGroup>>,
    aggregation_type: Option<AggregationType>,
    row_limit: Option<usize>,
    start_row: Option<usize>,
    data_state: Option<DataState>,
}

impl SearchAnalyticsQueryRequestBuilder {
    /// Set dimensions for grouping results.
    ///
    /// Results will be grouped by the specified dimensions.
    pub fn dimensions(mut self, dimensions: Vec<Dimension>) -> Self {
        self.dimensions = Some(dimensions);
        self
    }

    /// Set the search type filter.
    ///
    /// Filters results to only include data from the specified search type.
    pub fn search_type(mut self, search_type: SearchType) -> Self {
        self.search_type = Some(search_type);
        self
    }

    /// Set dimension filter groups.
    ///
    /// Filters results based on dimension values.
    pub fn dimension_filter_groups(mut self, groups: Vec<DimensionFilterGroup>) -> Self {
        self.dimension_filter_groups = Some(groups);
        self
    }

    /// Set the aggregation type.
    ///
    /// Controls how data is aggregated in the response.
    pub fn aggregation_type(mut self, aggregation_type: AggregationType) -> Self {
        self.aggregation_type = Some(aggregation_type);
        self
    }

    /// Set the maximum number of rows to return.
    ///
    /// Maximum value is 25000. Values greater than 25000 will be clamped.
    pub fn row_limit(mut self, limit: usize) -> Self {
        self.row_limit = Some(limit.min(25000));
        self
    }

    /// Set the starting row for pagination.
    ///
    /// Zero-based index of the first row to return.
    pub fn start_row(mut self, start: usize) -> Self {
        self.start_row = Some(start);
        self
    }

    /// Set the data state filter.
    ///
    /// Controls whether to include preliminary data.
    pub fn data_state(mut self, data_state: DataState) -> Self {
        self.data_state = Some(data_state);
        self
    }

    /// Build the request.
    ///
    /// Consumes the builder and returns the constructed request.
    pub fn build(self) -> SearchAnalyticsQueryRequest {
        SearchAnalyticsQueryRequest {
            start_date: self.start_date,
            end_date: self.end_date,
            dimensions: self.dimensions,
            search_type: self.search_type,
            dimension_filter_groups: self.dimension_filter_groups,
            aggregation_type: self.aggregation_type,
            row_limit: self.row_limit,
            start_row: self.start_row,
            data_state: self.data_state,
        }
    }
}

/// Response from a Search Analytics query.
///
/// <https://developers.google.com/webmaster-tools/v1/searchanalytics/query#response-body>
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct SearchAnalyticsQueryResponse {
    /// List of result rows.
    pub rows: Option<Vec<SearchAnalyticsQueryResponseRow>>,
    /// The aggregation type used for the response (`auto`, `byPage`, `byProperty`
    /// or `byNewsShowcasePanel`).
    #[serde(rename = "responseAggregationType")]
    pub response_aggregation_type: Option<String>,
    /// Where the data is still incomplete. Returned only when `dataState` is
    /// `all` or `hourly_all`.
    pub metadata: Option<SearchAnalyticsMetadata>,
}

/// Where the data of a Search Analytics response is still incomplete.
///
/// Times are in the `America/Los_Angeles` time zone. Values from this point on
/// may still change.
#[derive(Default, Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct SearchAnalyticsMetadata {
    /// First date (`YYYY-MM-DD`) whose data is incomplete. Returned when grouping
    /// by date with `dataState` `all` and the range includes such dates.
    #[serde(rename = "firstIncompleteDate", alias = "first_incomplete_date")]
    pub first_incomplete_date: Option<String>,
    /// First hour (ISO-8601 date-time with offset) whose data is incomplete.
    /// Returned when grouping by hour with `dataState` `hourly_all` and the
    /// range includes such hours.
    #[serde(rename = "firstIncompleteHour", alias = "first_incomplete_hour")]
    pub first_incomplete_hour: Option<String>,
}

/// A single row in the Search Analytics query response.
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct SearchAnalyticsQueryResponseRow {
    /// Values for the requested dimensions, in the order specified.
    pub keys: Option<Vec<String>>,
    /// Number of clicks.
    pub clicks: Option<f64>,
    /// Number of impressions.
    pub impressions: Option<f64>,
    /// Click-through rate (clicks / impressions).
    pub ctr: Option<f64>,
    /// Average position in search results.
    pub position: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DimensionFilterList;

    #[test]
    fn test_builder_basic() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31").build();

        assert_eq!(request.start_date, "2024-01-01");
        assert_eq!(request.end_date, "2024-01-31");
        assert!(request.dimensions.is_none());
        assert!(request.row_limit.is_none());
    }

    #[test]
    fn test_builder_with_dimensions() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
            .dimensions(vec![Dimension::Query, Dimension::Page])
            .build();

        let dims = request.dimensions.unwrap();
        assert_eq!(dims.len(), 2);
        assert_eq!(dims[0], Dimension::Query);
        assert_eq!(dims[1], Dimension::Page);
    }

    #[test]
    fn test_builder_row_limit_clamped() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
            .row_limit(50000)
            .build();

        assert_eq!(request.row_limit, Some(25000));
    }

    #[test]
    fn test_builder_row_limit_normal() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
            .row_limit(100)
            .build();

        assert_eq!(request.row_limit, Some(100));
    }

    #[test]
    fn test_builder_all_options() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
            .dimensions(vec![Dimension::Query])
            .search_type(SearchType::Web)
            .aggregation_type(AggregationType::ByPage)
            .data_state(DataState::Final)
            .row_limit(1000)
            .start_row(100)
            .build();

        assert_eq!(request.start_date, "2024-01-01");
        assert_eq!(request.end_date, "2024-01-31");
        assert_eq!(request.dimensions.unwrap().len(), 1);
        assert_eq!(request.search_type, Some(SearchType::Web));
        assert_eq!(request.aggregation_type, Some(AggregationType::ByPage));
        assert_eq!(request.data_state, Some(DataState::Final));
        assert_eq!(request.row_limit, Some(1000));
        assert_eq!(request.start_row, Some(100));
    }

    #[test]
    fn test_search_type_serialize() {
        assert_eq!(serde_json::to_string(&SearchType::Web).unwrap(), "\"web\"");
        assert_eq!(
            serde_json::to_string(&SearchType::Image).unwrap(),
            "\"image\""
        );
        assert_eq!(
            serde_json::to_string(&SearchType::Discover).unwrap(),
            "\"discover\""
        );
        assert_eq!(
            serde_json::to_string(&SearchType::GoogleNews).unwrap(),
            "\"googleNews\""
        );
        assert_eq!(
            serde_json::to_string(&SearchType::WebMultimodal).unwrap(),
            "\"webMultimodal\""
        );
    }

    #[test]
    fn test_aggregation_type_serialize() {
        assert_eq!(
            serde_json::to_string(&AggregationType::Auto).unwrap(),
            "\"auto\""
        );
        assert_eq!(
            serde_json::to_string(&AggregationType::ByPage).unwrap(),
            "\"byPage\""
        );
        assert_eq!(
            serde_json::to_string(&AggregationType::ByProperty).unwrap(),
            "\"byProperty\""
        );
        assert_eq!(
            serde_json::to_string(&AggregationType::ByNewsShowcasePanel).unwrap(),
            "\"byNewsShowcasePanel\""
        );
    }

    #[test]
    fn test_data_state_serialize() {
        assert_eq!(serde_json::to_string(&DataState::All).unwrap(), "\"all\"");
        assert_eq!(
            serde_json::to_string(&DataState::Final).unwrap(),
            "\"final\""
        );
        assert_eq!(
            serde_json::to_string(&DataState::HourlyAll).unwrap(),
            "\"hourly_all\""
        );
        assert_eq!(DataState::default(), DataState::Final);
    }

    #[test]
    fn test_request_serialize() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31")
            .dimensions(vec![Dimension::Query])
            .row_limit(100)
            .build();

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"startDate\":\"2024-01-01\""));
        assert!(json.contains("\"endDate\":\"2024-01-31\""));
        assert!(json.contains("\"dimensions\":[\"query\"]"));
        assert!(json.contains("\"rowLimit\":100"));
    }

    #[test]
    fn test_request_skip_none_fields() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-31").build();

        // Unset options, dataState included, are not sent at all
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            serde_json::json!({"startDate": "2024-01-01", "endDate": "2024-01-31"})
        );
    }

    #[test]
    fn test_request_serialize_all_options() {
        let request = SearchAnalyticsQueryRequest::builder("2024-01-01", "2024-01-02")
            .dimensions(vec![Dimension::Hour, Dimension::BrandedClassification])
            .search_type(SearchType::WebMultimodal)
            .aggregation_type(AggregationType::ByNewsShowcasePanel)
            .dimension_filter_groups(vec![DimensionFilterGroup {
                filter_lists: vec![DimensionFilterList {
                    dimension: "device".to_string(),
                    expressions: vec!["MOBILE".to_string(), "TABLET".to_string()],
                }],
                ..Default::default()
            }])
            .data_state(DataState::HourlyAll)
            .build();

        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            serde_json::json!({
                "startDate": "2024-01-01",
                "endDate": "2024-01-02",
                "dimensions": ["hour", "brandedClassification"],
                "type": "webMultimodal",
                "aggregationType": "byNewsShowcasePanel",
                "dimensionFilterGroups": [
                    {"filterLists": [{"dimension": "device", "expressions": ["MOBILE", "TABLET"]}]}
                ],
                "dataState": "hourly_all"
            })
        );
    }

    #[test]
    fn test_response_deserialize() {
        let json = r#"{
            "rows": [
                {
                    "keys": ["test query"],
                    "clicks": 100.0,
                    "impressions": 1000.0,
                    "ctr": 0.1,
                    "position": 5.5
                }
            ],
            "responseAggregationType": "auto"
        }"#;

        let response: SearchAnalyticsQueryResponse = serde_json::from_str(json).unwrap();
        assert!(response.rows.is_some());

        let rows = response.rows.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].clicks, Some(100.0));
        assert_eq!(rows[0].impressions, Some(1000.0));
        assert_eq!(rows[0].ctr, Some(0.1));
        assert_eq!(rows[0].position, Some(5.5));
    }

    #[test]
    fn test_response_empty_rows() {
        let json = r#"{}"#;

        let response: SearchAnalyticsQueryResponse = serde_json::from_str(json).unwrap();
        assert!(response.rows.is_none());
        assert!(response.metadata.is_none());
    }

    #[test]
    fn test_response_metadata_camel_case() {
        let json = r#"{
            "metadata": {
                "firstIncompleteDate": "2024-01-30",
                "firstIncompleteHour": "2024-01-30T10:00:00-08:00"
            }
        }"#;

        let response: SearchAnalyticsQueryResponse = serde_json::from_str(json).unwrap();
        assert_eq!(
            response.metadata,
            Some(SearchAnalyticsMetadata {
                first_incomplete_date: Some("2024-01-30".to_string()),
                first_incomplete_hour: Some("2024-01-30T10:00:00-08:00".to_string()),
            })
        );
    }

    #[test]
    fn test_response_metadata() {
        let json = r#"{
            "rows": [],
            "metadata": {
                "first_incomplete_date": "2024-01-30",
                "first_incomplete_hour": "2024-01-30T10:00:00-08:00"
            }
        }"#;

        let response: SearchAnalyticsQueryResponse = serde_json::from_str(json).unwrap();
        assert_eq!(
            response.metadata,
            Some(SearchAnalyticsMetadata {
                first_incomplete_date: Some("2024-01-30".to_string()),
                first_incomplete_hour: Some("2024-01-30T10:00:00-08:00".to_string()),
            })
        );
    }
}
