// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// ArchiveFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::archive_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ArchiveFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl ArchiveFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// CreateFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::create_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CreateFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl CreateFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// CreateVariantForFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::create_variant_for_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CreateVariantForFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl CreateVariantForFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// DeleteVariantFromFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::delete_variant_from_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct DeleteVariantFromFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl DeleteVariantFromFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// ExportFeatureFlagHistoryOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::export_feature_flag_history`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ExportFeatureFlagHistoryOptionalParams {
    /// Only include changes made after this time, for example `2026-01-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no lower bound.
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include changes made before this time, for example `2026-02-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no upper bound. Must be after `start_date` when both are set.
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include changes to flags that belong to at least one of these teams. Use team handles without the `team:` prefix, as repeated parameters, such as `teams=checkout&teams=payments`. Handles from `teams` and `team:<handle>` values from `tags` are treated as one set. Handles that are empty, have surrounding white space, or include the `team:` prefix return a `400 Bad Request` error.
    pub teams: Option<Vec<String>>,
    /// Only include changes to flags that have all of these exact tags, as repeated parameters, such as `tags=env:prod&tags=tier:1`. Values of the form `team:<handle>` match any selected team and are combined with `teams`. Empty values are ignored.
    pub tags: Option<Vec<String>>,
    /// Only include changes to this feature flag.
    pub feature_flag_id: Option<uuid::Uuid>,
    /// Only include changes to this environment. Changes to the flag itself, which have no environment, are always included.
    pub environment_id: Option<uuid::Uuid>,
    /// Also include review events for change requests that needed approval: rejected requests and requests still pending review. Applies only to organizations with flag approvals enabled.
    pub include_suggestion_events: Option<bool>,
}

impl ExportFeatureFlagHistoryOptionalParams {
    /// Only include changes made after this time, for example `2026-01-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no lower bound.
    pub fn start_date(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.start_date = Some(value);
        self
    }
    /// Only include changes made before this time, for example `2026-02-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no upper bound. Must be after `start_date` when both are set.
    pub fn end_date(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.end_date = Some(value);
        self
    }
    /// Only include changes to flags that belong to at least one of these teams. Use team handles without the `team:` prefix, as repeated parameters, such as `teams=checkout&teams=payments`. Handles from `teams` and `team:<handle>` values from `tags` are treated as one set. Handles that are empty, have surrounding white space, or include the `team:` prefix return a `400 Bad Request` error.
    pub fn teams(mut self, value: Vec<String>) -> Self {
        self.teams = Some(value);
        self
    }
    /// Only include changes to flags that have all of these exact tags, as repeated parameters, such as `tags=env:prod&tags=tier:1`. Values of the form `team:<handle>` match any selected team and are combined with `teams`. Empty values are ignored.
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }
    /// Only include changes to this feature flag.
    pub fn feature_flag_id(mut self, value: uuid::Uuid) -> Self {
        self.feature_flag_id = Some(value);
        self
    }
    /// Only include changes to this environment. Changes to the flag itself, which have no environment, are always included.
    pub fn environment_id(mut self, value: uuid::Uuid) -> Self {
        self.environment_id = Some(value);
        self
    }
    /// Also include review events for change requests that needed approval: rejected requests and requests still pending review. Applies only to organizations with flag approvals enabled.
    pub fn include_suggestion_events(mut self, value: bool) -> Self {
        self.include_suggestion_events = Some(value);
        self
    }
}

/// ListFeatureFlagHistoryOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::list_feature_flag_history`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListFeatureFlagHistoryOptionalParams {
    /// Only include changes made after this time, for example `2026-01-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no lower bound.
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include changes made before this time, for example `2026-02-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no upper bound. Must be after `start_date` when both are set.
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// Only include changes to flags that belong to at least one of these teams. Use team handles without the `team:` prefix, as repeated parameters, such as `teams=checkout&teams=payments`. Handles from `teams` and `team:<handle>` values from `tags` are treated as one set. Handles that are empty, have surrounding white space, or include the `team:` prefix return a `400 Bad Request` error.
    pub teams: Option<Vec<String>>,
    /// Only include changes to flags that have all of these exact tags, as repeated parameters, such as `tags=env:prod&tags=tier:1`. Values of the form `team:<handle>` match any selected team and are combined with `teams`. Empty values are ignored.
    pub tags: Option<Vec<String>>,
    /// Only include changes to this feature flag.
    pub feature_flag_id: Option<uuid::Uuid>,
    /// Only include changes to this environment. Changes to the flag itself, which have no environment, are always included.
    pub environment_id: Option<uuid::Uuid>,
    /// Also include review events for change requests that needed approval: rejected requests and requests still pending review. Applies only to organizations with flag approvals enabled.
    pub include_suggestion_events: Option<bool>,
    /// Maximum number of events to return. Defaults to `25`. Values above `50` return `50` events. Non-positive or empty values use the default. A non-integer value returns a `400 Bad Request` error.
    pub page_limit: Option<i64>,
    /// Number of matching events to skip before returning results. Defaults to `0`. Negative or empty values are set to `0`. A non-integer value returns a `400 Bad Request` error.
    pub page_offset: Option<i64>,
}

impl ListFeatureFlagHistoryOptionalParams {
    /// Only include changes made after this time, for example `2026-01-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no lower bound.
    pub fn start_date(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.start_date = Some(value);
        self
    }
    /// Only include changes made before this time, for example `2026-02-01T00:00:00Z`. The bound is exclusive, so a change made exactly at this time is not included. Omit for no upper bound. Must be after `start_date` when both are set.
    pub fn end_date(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.end_date = Some(value);
        self
    }
    /// Only include changes to flags that belong to at least one of these teams. Use team handles without the `team:` prefix, as repeated parameters, such as `teams=checkout&teams=payments`. Handles from `teams` and `team:<handle>` values from `tags` are treated as one set. Handles that are empty, have surrounding white space, or include the `team:` prefix return a `400 Bad Request` error.
    pub fn teams(mut self, value: Vec<String>) -> Self {
        self.teams = Some(value);
        self
    }
    /// Only include changes to flags that have all of these exact tags, as repeated parameters, such as `tags=env:prod&tags=tier:1`. Values of the form `team:<handle>` match any selected team and are combined with `teams`. Empty values are ignored.
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }
    /// Only include changes to this feature flag.
    pub fn feature_flag_id(mut self, value: uuid::Uuid) -> Self {
        self.feature_flag_id = Some(value);
        self
    }
    /// Only include changes to this environment. Changes to the flag itself, which have no environment, are always included.
    pub fn environment_id(mut self, value: uuid::Uuid) -> Self {
        self.environment_id = Some(value);
        self
    }
    /// Also include review events for change requests that needed approval: rejected requests and requests still pending review. Applies only to organizations with flag approvals enabled.
    pub fn include_suggestion_events(mut self, value: bool) -> Self {
        self.include_suggestion_events = Some(value);
        self
    }
    /// Maximum number of events to return. Defaults to `25`. Values above `50` return `50` events. Non-positive or empty values use the default. A non-integer value returns a `400 Bad Request` error.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of matching events to skip before returning results. Defaults to `0`. Negative or empty values are set to `0`. A non-integer value returns a `400 Bad Request` error.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// ListFeatureFlagsOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::list_feature_flags`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListFeatureFlagsOptionalParams {
    /// Filter feature flags by an exact, case-sensitive key. Use `search` for partial matching.
    pub key: Option<String>,
    /// Filter by archived status. If `true`, return only archived flags. If `false`, return only flags that are not archived. If omitted, return both.
    pub is_archived: Option<bool>,
    /// Deprecated alias for `page[limit]`. Use `page[limit]` for new requests. Used only when `page[limit]` is absent. When both parameters are omitted, the server defaults to `25`. Values that exceed `50` are set to `50`; non-positive or empty values use the server default.
    pub limit: Option<i64>,
    /// Deprecated alias for `page[offset]`. Used only when `page[offset]` is absent. Defaults to `0`. Negative or empty values are set to `0`.
    pub offset: Option<i64>,
    /// Filter by exact tag values using repeated parameters, such as `tags=env:prod&tags=purpose:sitemap`. A flag must have all ordinary tags. Values of the form `team:<handle>` match any selected team and are combined with `teams` into one set. The result must match all ordinary tags, any selected team, and all other filters. Empty values are ignored.
    pub tags: Option<Vec<String>>,
    /// Filter by team handles without the `team:` prefix. Use repeated parameters to filter by multiple team handles, such as `teams=checkout&teams=payments`. A flag must belong to at least one selected team. Team handles from `teams` and `team:<handle>` values from tags are treated as a single set and combined with ordinary tags and other filters using AND logic. Duplicate handles do not duplicate results. Unknown handles do not match any flags. Empty handles, surrounding white space, or using the `team:` prefix return a bad request error. Response tags are unchanged.
    pub teams: Option<Vec<String>>,
    /// Filter by status across production environments. Use repeated parameters to match any selected status. `ENABLED` matches at least one enabled production environment without a variant override. `OVERRIDDEN` matches at least one enabled production environment with a variant override. `DISABLED` matches flags whose associated production environments are all disabled. A flag can match both `ENABLED` and `OVERRIDDEN` in different environments. Flags without associated production environments do not match. This does not filter by a specific environment. Unknown values do not match any status.
    pub production_status: Option<Vec<crate::datadogV2::model::FeatureFlagProductionStatus>>,
    /// Filter by SDK availability. `CLIENT` returns flags with channel `CLIENT` or `ALL`. `SERVER` returns flags with channel `SERVER` or `ALL`. `ALL`, an empty value, or omission applies no channel restriction; it does not select only flags whose channel is `ALL`. Values are case-insensitive and surrounding white space is ignored. Invalid values return a bad request error.
    pub distribution_channel: Option<crate::datadogV2::model::FeatureFlagDistributionChannel>,
    /// Case-insensitive substring search on flag names, keys, and tag names. Combined with all other filters. An empty value applies no search restriction.
    pub search: Option<String>,
    /// Filter by variant value types using repeated parameters. A flag must match at least one selected type. Empty values are ignored. Invalid types return a bad request error.
    pub value_type: Option<Vec<crate::datadogV2::model::ValueType>>,
    /// Filter by creator UUIDs using repeated parameters. A flag must match at least one creator. Empty values are ignored. Invalid UUIDs return a bad request error.
    pub created_by: Option<Vec<uuid::Uuid>>,
    /// Filter by feature flag UUIDs using repeated parameters. A flag must match at least one ID and all other filters. Duplicate IDs return each flag once. Unknown IDs and IDs from other organizations do not match any flags. Empty or invalid UUIDs return a bad request error. Pagination still applies.
    pub flag_ids: Option<Vec<uuid::Uuid>>,
    /// Filter by the computed staleness status: `ACTIVE`, `STALE`, or `PERMANENT`. Values are case-insensitive and surrounding white space is ignored. An empty value or omission applies no restriction. Invalid values return a bad request error. Read the computed result from `staleness_details.staleness_status`, not the legacy `staleness_status` response field.
    pub staleness_status: Option<crate::datadogV2::model::FeatureFlagStalenessStatus>,
    /// Filter to flags that reference this saved filter in their targeting conditions. An empty value or omission applies no restriction. An invalid UUID returns a bad request error.
    pub saved_filter_id: Option<uuid::Uuid>,
    /// Sort by `name`, `updated_at`, `created_at`, or `evaluations`. Use a comma-separated list for multiple sort fields and prefix a field with `-` for descending order. The default is `updated_at` descending. When favorites are enabled, the authenticated user's favorite flags take precedence over the selected ordering. Unknown fields return a bad request error.
    pub sort: Option<String>,
    /// Maximum number of flags to return. Defaults to `25` and is capped at `50`. Values that exceed `50` are set to `50`. Non-positive or empty values use the default. A non-integer value returns a bad request error. Takes precedence over `limit` when both are present. Pagination applies even when no pagination parameters are supplied.
    pub page_limit: Option<i64>,
    /// Number of matching flags to skip before returning results. Defaults to `0`. Negative or empty values are set to `0`. A non-integer value returns a bad request error. Takes precedence over `offset` when both are present.
    pub page_offset: Option<i64>,
}

impl ListFeatureFlagsOptionalParams {
    /// Filter feature flags by an exact, case-sensitive key. Use `search` for partial matching.
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    /// Filter by archived status. If `true`, return only archived flags. If `false`, return only flags that are not archived. If omitted, return both.
    pub fn is_archived(mut self, value: bool) -> Self {
        self.is_archived = Some(value);
        self
    }
    /// Deprecated alias for `page[limit]`. Use `page[limit]` for new requests. Used only when `page[limit]` is absent. When both parameters are omitted, the server defaults to `25`. Values that exceed `50` are set to `50`; non-positive or empty values use the server default.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
    /// Deprecated alias for `page[offset]`. Used only when `page[offset]` is absent. Defaults to `0`. Negative or empty values are set to `0`.
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }
    /// Filter by exact tag values using repeated parameters, such as `tags=env:prod&tags=purpose:sitemap`. A flag must have all ordinary tags. Values of the form `team:<handle>` match any selected team and are combined with `teams` into one set. The result must match all ordinary tags, any selected team, and all other filters. Empty values are ignored.
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }
    /// Filter by team handles without the `team:` prefix. Use repeated parameters to filter by multiple team handles, such as `teams=checkout&teams=payments`. A flag must belong to at least one selected team. Team handles from `teams` and `team:<handle>` values from tags are treated as a single set and combined with ordinary tags and other filters using AND logic. Duplicate handles do not duplicate results. Unknown handles do not match any flags. Empty handles, surrounding white space, or using the `team:` prefix return a bad request error. Response tags are unchanged.
    pub fn teams(mut self, value: Vec<String>) -> Self {
        self.teams = Some(value);
        self
    }
    /// Filter by status across production environments. Use repeated parameters to match any selected status. `ENABLED` matches at least one enabled production environment without a variant override. `OVERRIDDEN` matches at least one enabled production environment with a variant override. `DISABLED` matches flags whose associated production environments are all disabled. A flag can match both `ENABLED` and `OVERRIDDEN` in different environments. Flags without associated production environments do not match. This does not filter by a specific environment. Unknown values do not match any status.
    pub fn production_status(
        mut self,
        value: Vec<crate::datadogV2::model::FeatureFlagProductionStatus>,
    ) -> Self {
        self.production_status = Some(value);
        self
    }
    /// Filter by SDK availability. `CLIENT` returns flags with channel `CLIENT` or `ALL`. `SERVER` returns flags with channel `SERVER` or `ALL`. `ALL`, an empty value, or omission applies no channel restriction; it does not select only flags whose channel is `ALL`. Values are case-insensitive and surrounding white space is ignored. Invalid values return a bad request error.
    pub fn distribution_channel(
        mut self,
        value: crate::datadogV2::model::FeatureFlagDistributionChannel,
    ) -> Self {
        self.distribution_channel = Some(value);
        self
    }
    /// Case-insensitive substring search on flag names, keys, and tag names. Combined with all other filters. An empty value applies no search restriction.
    pub fn search(mut self, value: String) -> Self {
        self.search = Some(value);
        self
    }
    /// Filter by variant value types using repeated parameters. A flag must match at least one selected type. Empty values are ignored. Invalid types return a bad request error.
    pub fn value_type(mut self, value: Vec<crate::datadogV2::model::ValueType>) -> Self {
        self.value_type = Some(value);
        self
    }
    /// Filter by creator UUIDs using repeated parameters. A flag must match at least one creator. Empty values are ignored. Invalid UUIDs return a bad request error.
    pub fn created_by(mut self, value: Vec<uuid::Uuid>) -> Self {
        self.created_by = Some(value);
        self
    }
    /// Filter by feature flag UUIDs using repeated parameters. A flag must match at least one ID and all other filters. Duplicate IDs return each flag once. Unknown IDs and IDs from other organizations do not match any flags. Empty or invalid UUIDs return a bad request error. Pagination still applies.
    pub fn flag_ids(mut self, value: Vec<uuid::Uuid>) -> Self {
        self.flag_ids = Some(value);
        self
    }
    /// Filter by the computed staleness status: `ACTIVE`, `STALE`, or `PERMANENT`. Values are case-insensitive and surrounding white space is ignored. An empty value or omission applies no restriction. Invalid values return a bad request error. Read the computed result from `staleness_details.staleness_status`, not the legacy `staleness_status` response field.
    pub fn staleness_status(
        mut self,
        value: crate::datadogV2::model::FeatureFlagStalenessStatus,
    ) -> Self {
        self.staleness_status = Some(value);
        self
    }
    /// Filter to flags that reference this saved filter in their targeting conditions. An empty value or omission applies no restriction. An invalid UUID returns a bad request error.
    pub fn saved_filter_id(mut self, value: uuid::Uuid) -> Self {
        self.saved_filter_id = Some(value);
        self
    }
    /// Sort by `name`, `updated_at`, `created_at`, or `evaluations`. Use a comma-separated list for multiple sort fields and prefix a field with `-` for descending order. The default is `updated_at` descending. When favorites are enabled, the authenticated user's favorite flags take precedence over the selected ordering. Unknown fields return a bad request error.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Maximum number of flags to return. Defaults to `25` and is capped at `50`. Values that exceed `50` are set to `50`. Non-positive or empty values use the default. A non-integer value returns a bad request error. Takes precedence over `limit` when both are present. Pagination applies even when no pagination parameters are supplied.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of matching flags to skip before returning results. Defaults to `0`. Negative or empty values are set to `0`. A non-integer value returns a bad request error. Takes precedence over `offset` when both are present.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// ListFeatureFlagsEnvironmentsOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::list_feature_flags_environments`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListFeatureFlagsEnvironmentsOptionalParams {
    /// This parameter is currently ignored. Use dd_env to filter environments.
    pub name: Option<String>,
    /// This parameter is currently ignored. Use dd_env to filter environments.
    pub key: Option<String>,
    /// Filter environments whose queries list contains an exact match for the provided DD_ENV value.
    pub dd_env: Option<String>,
    /// This parameter is currently ignored. All matching environments are returned.
    pub limit: Option<i64>,
    /// This parameter is currently ignored. All matching environments are returned.
    pub offset: Option<i64>,
}

impl ListFeatureFlagsEnvironmentsOptionalParams {
    /// This parameter is currently ignored. Use dd_env to filter environments.
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    /// This parameter is currently ignored. Use dd_env to filter environments.
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    /// Filter environments whose queries list contains an exact match for the provided DD_ENV value.
    pub fn dd_env(mut self, value: String) -> Self {
        self.dd_env = Some(value);
        self
    }
    /// This parameter is currently ignored. All matching environments are returned.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
    /// This parameter is currently ignored. All matching environments are returned.
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }
}

/// ListSavedFiltersOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::list_saved_filters`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSavedFiltersOptionalParams {
    /// Filter saved filters by a case-insensitive substring match on the name.
    pub search: Option<String>,
    /// The page offset. Must be zero or greater. Page size is fixed at 50.
    pub offset: Option<i64>,
    /// If `true`, include archived saved filters. Defaults to `false`.
    pub include_archived: Option<bool>,
    /// If `true`, include the full targeting rules and conditions for each saved filter. Defaults to `false`.
    pub include_rules: Option<bool>,
}

impl ListSavedFiltersOptionalParams {
    /// Filter saved filters by a case-insensitive substring match on the name.
    pub fn search(mut self, value: String) -> Self {
        self.search = Some(value);
        self
    }
    /// The page offset. Must be zero or greater. Page size is fixed at 50.
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }
    /// If `true`, include archived saved filters. Defaults to `false`.
    pub fn include_archived(mut self, value: bool) -> Self {
        self.include_archived = Some(value);
        self
    }
    /// If `true`, include the full targeting rules and conditions for each saved filter. Defaults to `false`.
    pub fn include_rules(mut self, value: bool) -> Self {
        self.include_rules = Some(value);
        self
    }
}

/// UnarchiveFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::unarchive_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UnarchiveFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl UnarchiveFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// UpdateAllocationsForFeatureFlagInEnvironmentOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::update_allocations_for_feature_flag_in_environment`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UpdateAllocationsForFeatureFlagInEnvironmentOptionalParams {
    /// The key of the default variant to set. When approval is required, omit this parameter
    /// and submit a `DEFAULT_VARIANT` suggestion separately.
    pub default_variant_key: Option<String>,
}

impl UpdateAllocationsForFeatureFlagInEnvironmentOptionalParams {
    /// The key of the default variant to set. When approval is required, omit this parameter
    /// and submit a `DEFAULT_VARIANT` suggestion separately.
    pub fn default_variant_key(mut self, value: String) -> Self {
        self.default_variant_key = Some(value);
        self
    }
}

/// UpdateFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::update_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UpdateFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl UpdateFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// UpdateVariantForFeatureFlagOptionalParams is a struct for passing parameters to the method [`FeatureFlagsAPI::update_variant_for_feature_flag`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UpdateVariantForFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub creation_source: Option<crate::datadogV2::model::FeatureFlagCreationSource>,
}

impl UpdateVariantForFeatureFlagOptionalParams {
    /// Caller-reported history attribution. When omitted, requests whose User-Agent starts with
    /// `terraform-provider-datadog/` are attributed to `TF`. Other requests with no explicit source
    /// have no source recorded. A flag created, updated, or archived with `TF` attribution is marked
    /// as managed by Terraform. Values are case-sensitive.
    /// Empty, unrecognized, or repeated values return a 400 Bad Request response.
    pub fn creation_source(
        mut self,
        value: crate::datadogV2::model::FeatureFlagCreationSource,
    ) -> Self {
        self.creation_source = Some(value);
        self
    }
}

/// ApplyFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::apply_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ApplyFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// ApproveFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::approve_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ApproveFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// ArchiveFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::archive_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArchiveFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ArchiveSavedFilterError is a struct for typed errors of method [`FeatureFlagsAPI::archive_saved_filter`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArchiveSavedFilterError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateAllocationsForFeatureFlagInEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::create_allocations_for_feature_flag_in_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateAllocationsForFeatureFlagInEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::create_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateFeatureFlagsEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::create_feature_flags_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateFeatureFlagsEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::create_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSavedFilterError is a struct for typed errors of method [`FeatureFlagsAPI::create_saved_filter`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSavedFilterError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    SavedFilterJSONAPIErrorResponse(crate::datadogV2::model::SavedFilterJSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateVariantForFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::create_variant_for_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateVariantForFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteFeatureFlagsEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::delete_feature_flags_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteFeatureFlagsEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::delete_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteVariantFromFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::delete_variant_from_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteVariantFromFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DisableFeatureFlagEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::disable_feature_flag_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DisableFeatureFlagEnvironmentError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// EnableFeatureFlagEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::enable_feature_flag_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EnableFeatureFlagEnvironmentError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ExportFeatureFlagHistoryError is a struct for typed errors of method [`FeatureFlagsAPI::export_feature_flag_history`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExportFeatureFlagHistoryError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::get_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetFeatureFlagsEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::get_feature_flags_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFeatureFlagsEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::get_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// GetSavedFilterError is a struct for typed errors of method [`FeatureFlagsAPI::get_saved_filter`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSavedFilterError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListFeatureFlagHistoryError is a struct for typed errors of method [`FeatureFlagsAPI::list_feature_flag_history`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListFeatureFlagHistoryError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListFeatureFlagsError is a struct for typed errors of method [`FeatureFlagsAPI::list_feature_flags`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListFeatureFlagsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListFeatureFlagsEnvironmentsError is a struct for typed errors of method [`FeatureFlagsAPI::list_feature_flags_environments`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListFeatureFlagsEnvironmentsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSavedFiltersError is a struct for typed errors of method [`FeatureFlagsAPI::list_saved_filters`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSavedFiltersError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// PauseExposureScheduleError is a struct for typed errors of method [`FeatureFlagsAPI::pause_exposure_schedule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PauseExposureScheduleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RejectFlagSuggestionError is a struct for typed errors of method [`FeatureFlagsAPI::reject_flag_suggestion`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RejectFlagSuggestionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// ResumeExposureScheduleError is a struct for typed errors of method [`FeatureFlagsAPI::resume_exposure_schedule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResumeExposureScheduleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// StartExposureScheduleError is a struct for typed errors of method [`FeatureFlagsAPI::start_exposure_schedule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StartExposureScheduleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// StopExposureScheduleError is a struct for typed errors of method [`FeatureFlagsAPI::stop_exposure_schedule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StopExposureScheduleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UnarchiveFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::unarchive_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UnarchiveFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateAllocationsForFeatureFlagInEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::update_allocations_for_feature_flag_in_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateAllocationsForFeatureFlagInEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::update_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateFeatureFlagApprovalsError is a struct for typed errors of method [`FeatureFlagsAPI::update_feature_flag_approvals`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateFeatureFlagApprovalsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    FeatureFlagForbiddenResponse(crate::datadogV2::model::FeatureFlagForbiddenResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateFeatureFlagsEnvironmentError is a struct for typed errors of method [`FeatureFlagsAPI::update_feature_flags_environment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateFeatureFlagsEnvironmentError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSavedFilterAttributesError is a struct for typed errors of method [`FeatureFlagsAPI::update_saved_filter_attributes`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSavedFilterAttributesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    PatchSavedFilterForbiddenResponse(crate::datadogV2::model::PatchSavedFilterForbiddenResponse),
    PatchSavedFilterConflictResponse(crate::datadogV2::model::PatchSavedFilterConflictResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateVariantForFeatureFlagError is a struct for typed errors of method [`FeatureFlagsAPI::update_variant_for_feature_flag`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateVariantForFeatureFlagError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage feature flags, environments, and approval suggestions.
#[derive(Debug, Clone)]
pub struct FeatureFlagsAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for FeatureFlagsAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl FeatureFlagsAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let reqwest_client_builder = {
            let builder = config.apply_headers(reqwest::Client::builder());
            #[cfg(not(target_arch = "wasm32"))]
            let builder = if let Some(proxy_url) = &config.proxy_url {
                builder.proxy(reqwest::Proxy::all(proxy_url).expect("Failed to parse proxy URL"))
            } else {
                builder
            };
            builder
        };

        let middleware_client_builder = {
            let builder =
                reqwest_middleware::ClientBuilder::new(reqwest_client_builder.build().unwrap());
            #[cfg(feature = "retry")]
            let builder = if config.enable_retry {
                struct RetryableStatus;
                impl reqwest_retry::RetryableStrategy for RetryableStatus {
                    fn handle(
                        &self,
                        res: &Result<reqwest::Response, reqwest_middleware::Error>,
                    ) -> Option<reqwest_retry::Retryable> {
                        match res {
                            Ok(success) => reqwest_retry::default_on_request_success(success),
                            Err(_) => None,
                        }
                    }
                }
                let backoff_policy = reqwest_retry::policies::ExponentialBackoff::builder()
                    .build_with_max_retries(config.max_retries);

                let retry_middleware =
                    reqwest_retry::RetryTransientMiddleware::new_with_policy_and_strategy(
                        backoff_policy,
                        RetryableStatus,
                    );

                builder.with(retry_middleware)
            } else {
                builder
            };
            builder
        };

        let client = middleware_client_builder.build();

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Applies a previously approved feature flag change suggestion. Requires contributor or
    /// editor access to the flag. Pending, rejected, or discarded suggestions return `409 Conflict`.
    /// An already applied suggestion also returns `409 Conflict`, except that retrying an applied
    /// experiment action succeeds. This endpoint does not require a request body.
    ///
    /// When an `ALLOCATIONS` suggestion is applied, either by this endpoint or by an approval that applies it,
    /// each exposure schedule with `autostart` set to `true`, no `absolute_start_time`, and no future
    /// `scheduled_start_time` starts at apply time. This includes a schedule that is already running, so a
    /// suggestion that omits its `absolute_start_time` restarts its rollout. If its `selection_interval_ms` is
    /// greater than `0`, every step except the last uses that interval. An `absolute_start_time` in the
    /// suggestion is kept, including one set by the allocations request that built the suggestion, so time spent
    /// waiting for approval counts toward its rollout steps.
    /// Schedules with `apm_retention`, in the suggestion or on the saved schedule, are the exception: apply does
    /// not start them, and they start only through the exposure schedule start endpoint. When the suggestion omits
    /// `apm_retention` or `absolute_start_time` for a saved schedule with `apm_retention`, apply keeps the saved
    /// values, so a running schedule keeps its start, unless the suggestion changes its rollout strategy, which
    /// stops it.
    pub async fn apply_flag_suggestion(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagSuggestionResponse,
        datadog::Error<ApplyFlagSuggestionError>,
    > {
        match self
            .apply_flag_suggestion_with_http_info(suggestion_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Applies a previously approved feature flag change suggestion. Requires contributor or
    /// editor access to the flag. Pending, rejected, or discarded suggestions return `409 Conflict`.
    /// An already applied suggestion also returns `409 Conflict`, except that retrying an applied
    /// experiment action succeeds. This endpoint does not require a request body.
    ///
    /// When an `ALLOCATIONS` suggestion is applied, either by this endpoint or by an approval that applies it,
    /// each exposure schedule with `autostart` set to `true`, no `absolute_start_time`, and no future
    /// `scheduled_start_time` starts at apply time. This includes a schedule that is already running, so a
    /// suggestion that omits its `absolute_start_time` restarts its rollout. If its `selection_interval_ms` is
    /// greater than `0`, every step except the last uses that interval. An `absolute_start_time` in the
    /// suggestion is kept, including one set by the allocations request that built the suggestion, so time spent
    /// waiting for approval counts toward its rollout steps.
    /// Schedules with `apm_retention`, in the suggestion or on the saved schedule, are the exception: apply does
    /// not start them, and they start only through the exposure schedule start endpoint. When the suggestion omits
    /// `apm_retention` or `absolute_start_time` for a saved schedule with `apm_retention`, apply keeps the saved
    /// values, so a running schedule keeps its start, unless the suggestion changes its rollout strategy, which
    /// stops it.
    pub async fn apply_flag_suggestion_with_http_info(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagSuggestionResponse>,
        datadog::Error<ApplyFlagSuggestionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.apply_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/suggestions/{suggestion_id}/apply",
            local_configuration.get_operation_host(local_operation_id),
            suggestion_id = datadog::urlencode(suggestion_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagSuggestionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ApplyFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Approves a feature flag change suggestion and applies the change immediately by default.
    /// Set `apply` to `false` to approve without applying, then call `ApplyFlagSuggestion` later.
    /// Until it is applied or deleted, an approved suggestion still blocks conflicting changes.
    /// Requires editor access to the flag or the Feature Flag Approvals Override permission.
    /// A creator cannot approve their own suggestion unless they have override permission.
    /// Applied or discarded suggestions return `409 Conflict`. Retrying approval of an already
    /// applied experiment action with `apply` set to `true` succeeds.
    pub async fn approve_flag_suggestion(
        &self,
        suggestion_id: uuid::Uuid,
        body: crate::datadogV2::model::ApproveFlagSuggestionRequest,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagSuggestionResponse,
        datadog::Error<ApproveFlagSuggestionError>,
    > {
        match self
            .approve_flag_suggestion_with_http_info(suggestion_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Approves a feature flag change suggestion and applies the change immediately by default.
    /// Set `apply` to `false` to approve without applying, then call `ApplyFlagSuggestion` later.
    /// Until it is applied or deleted, an approved suggestion still blocks conflicting changes.
    /// Requires editor access to the flag or the Feature Flag Approvals Override permission.
    /// A creator cannot approve their own suggestion unless they have override permission.
    /// Applied or discarded suggestions return `409 Conflict`. Retrying approval of an already
    /// applied experiment action with `apply` set to `true` succeeds.
    pub async fn approve_flag_suggestion_with_http_info(
        &self,
        suggestion_id: uuid::Uuid,
        body: crate::datadogV2::model::ApproveFlagSuggestionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagSuggestionResponse>,
        datadog::Error<ApproveFlagSuggestionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.approve_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/suggestions/{suggestion_id}/approve",
            local_configuration.get_operation_host(local_operation_id),
            suggestion_id = datadog::urlencode(suggestion_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagSuggestionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ApproveFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Archives a feature flag. Archived flags are hidden from the main list but remain accessible
    /// and can be unarchived.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// If backend approvals are enabled and the flag requires approval, a Terraform-attributed archive
    /// returns 403 instead of creating a suggestion, unless the caller has the Feature Flag Approvals
    /// Override permission.
    pub async fn archive_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        params: ArchiveFeatureFlagOptionalParams,
    ) -> Result<crate::datadogV2::model::FeatureFlagResponse, datadog::Error<ArchiveFeatureFlagError>>
    {
        match self
            .archive_feature_flag_with_http_info(feature_flag_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Archives a feature flag. Archived flags are hidden from the main list but remain accessible
    /// and can be unarchived.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// If backend approvals are enabled and the flag requires approval, a Terraform-attributed archive
    /// returns 403 instead of creating a suggestion, unless the caller has the Feature Flag Approvals
    /// Override permission.
    pub async fn archive_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        params: ArchiveFeatureFlagOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<ArchiveFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.archive_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/archive",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ArchiveFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Archives a saved filter. Archived saved filters are hidden from the default saved-filter list and cannot be newly referenced by feature flags.
    /// Feature flags that already reference the filter continue to evaluate it. Archived saved filters remain retrievable by ID.
    ///
    /// Archiving an already archived saved filter succeeds without changing its original archive timestamp.
    /// Saved filters that are deleted or belong to another organization return a not found error.
    /// No request body is required. A successful request returns no response body.
    pub async fn archive_saved_filter(
        &self,
        saved_filter_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<ArchiveSavedFilterError>> {
        match self
            .archive_saved_filter_with_http_info(saved_filter_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Archives a saved filter. Archived saved filters are hidden from the default saved-filter list and cannot be newly referenced by feature flags.
    /// Feature flags that already reference the filter continue to evaluate it. Archived saved filters remain retrievable by ID.
    ///
    /// Archiving an already archived saved filter succeeds without changing its original archive timestamp.
    /// Saved filters that are deleted or belong to another organization return a not found error.
    /// No request body is required. A successful request returns no response body.
    pub async fn archive_saved_filter_with_http_info(
        &self,
        saved_filter_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<ArchiveSavedFilterError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.archive_saved_filter";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/saved-filters/{saved_filter_id}/archive",
            local_configuration.get_operation_host(local_operation_id),
            saved_filter_id = datadog::urlencode(saved_filter_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<ArchiveSavedFilterError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates a new targeting rule (allocation) for a feature flag in an environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `202 Accepted` with an
    /// `approval-required` resource. No allocation is created and no suggestion is persisted.
    /// The resource ID is the flag ID. Submit its `property`, `action`, `suggestion`, and `environment_id`
    /// to `CreateFlagSuggestion`, together with `notification_rule_targets`, to request approval.
    /// The suggestion value contains the complete desired allocation set, including the new rule.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict`, including for callers with override permission or when
    /// approval is no longer required.
    pub async fn create_allocations_for_feature_flag_in_environment(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateAllocationsRequest,
    ) -> Result<
        crate::datadogV2::model::AllocationResponse,
        datadog::Error<CreateAllocationsForFeatureFlagInEnvironmentError>,
    > {
        match self
            .create_allocations_for_feature_flag_in_environment_with_http_info(
                feature_flag_id,
                environment_id,
                body,
            )
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Creates a new targeting rule (allocation) for a feature flag in an environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `202 Accepted` with an
    /// `approval-required` resource. No allocation is created and no suggestion is persisted.
    /// The resource ID is the flag ID. Submit its `property`, `action`, `suggestion`, and `environment_id`
    /// to `CreateFlagSuggestion`, together with `notification_rule_targets`, to request approval.
    /// The suggestion value contains the complete desired allocation set, including the new rule.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict`, including for callers with override permission or when
    /// approval is no longer required.
    pub async fn create_allocations_for_feature_flag_in_environment_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateAllocationsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AllocationResponse>,
        datadog::Error<CreateAllocationsForFeatureFlagInEnvironmentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_allocations_for_feature_flag_in_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/environments/{environment_id}/allocations",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::AllocationResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateAllocationsForFeatureFlagInEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates a new feature flag with variants.
    pub async fn create_feature_flag(
        &self,
        body: crate::datadogV2::model::CreateFeatureFlagRequest,
        params: CreateFeatureFlagOptionalParams,
    ) -> Result<crate::datadogV2::model::FeatureFlagResponse, datadog::Error<CreateFeatureFlagError>>
    {
        match self.create_feature_flag_with_http_info(body, params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Creates a new feature flag with variants.
    pub async fn create_feature_flag_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateFeatureFlagRequest,
        params: CreateFeatureFlagOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<CreateFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates an environment for organizing feature flags. A non-null subject authorization provider ID
    /// must be registered in the current organization and site, even when authorization is disabled. An unknown
    /// ID returns `400 Bad Request`; an unavailable registry returns `503 Service Unavailable`.
    pub async fn create_feature_flags_environment(
        &self,
        body: crate::datadogV2::model::CreateEnvironmentRequest,
    ) -> Result<
        crate::datadogV2::model::EnvironmentResponse,
        datadog::Error<CreateFeatureFlagsEnvironmentError>,
    > {
        match self
            .create_feature_flags_environment_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Creates an environment for organizing feature flags. A non-null subject authorization provider ID
    /// must be registered in the current organization and site, even when authorization is disabled. An unknown
    /// ID returns `400 Bad Request`; an unavailable registry returns `503 Service Unavailable`.
    pub async fn create_feature_flags_environment_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateEnvironmentRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::EnvironmentResponse>,
        datadog::Error<CreateFeatureFlagsEnvironmentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_feature_flags_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/environments",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::EnvironmentResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateFeatureFlagsEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates a persisted suggestion for a feature flag change that requires approval.
    /// The change is not applied until the suggestion is approved and applied. Requires
    /// contributor or editor access to the flag. The request must contain at least one
    /// `notification_rule_targets` handle for review notifications.
    ///
    /// Use this endpoint to submit the proposed change from the `202 Accepted` approval-required
    /// response of `CreateAllocationsForFeatureFlagInEnvironment`. Other approval-gated mutation endpoints
    /// return `201 Created` with a persisted suggestion. Do not submit those suggestions again.
    ///
    /// An `environment_id` is required for `ALLOCATIONS`, `DEFAULT_VARIANT`, and `OVERRIDE_VARIANT`.
    /// For allocation and variant changes, `suggestion` is a JSON-encoded string, not a nested
    /// JSON object. Conflicting suggestions that are pending, or approved but not yet applied,
    /// return `409 Conflict`.
    ///
    /// The allocations in an `ALLOCATIONS` suggestion are validated with the rules that
    /// `UpdateAllocationsForFeatureFlagInEnvironment` applies to a change that requires approval, including the
    /// rules for request fields, targeting rules and their `ONE_OF` and `NOT_ONE_OF` value limits, variant and
    /// metric references, draft allocations, and exposure schedules. A schedule with `apm_retention` that has not
    /// started must be started with the exposure schedule start endpoint, not with `autostart` or an
    /// `absolute_start_time`. That endpoint's Product Analytics Experiments Write permission checks also apply.
    /// If that endpoint would reject the allocations, this endpoint returns the same error: `400 Bad Request` for
    /// invalid allocations, for example a `UNIFORM_INTERVALS` schedule with a `selection_interval_ms` of `0`,
    /// `403 Forbidden` when the caller lacks the Experiments Write permission the lineup needs, and
    /// `409 Conflict` for a lineup that changes or omits a draft allocation.
    pub async fn create_flag_suggestion(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateFlagSuggestionRequest,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagSuggestionResponse,
        datadog::Error<CreateFlagSuggestionError>,
    > {
        match self
            .create_flag_suggestion_with_http_info(feature_flag_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Creates a persisted suggestion for a feature flag change that requires approval.
    /// The change is not applied until the suggestion is approved and applied. Requires
    /// contributor or editor access to the flag. The request must contain at least one
    /// `notification_rule_targets` handle for review notifications.
    ///
    /// Use this endpoint to submit the proposed change from the `202 Accepted` approval-required
    /// response of `CreateAllocationsForFeatureFlagInEnvironment`. Other approval-gated mutation endpoints
    /// return `201 Created` with a persisted suggestion. Do not submit those suggestions again.
    ///
    /// An `environment_id` is required for `ALLOCATIONS`, `DEFAULT_VARIANT`, and `OVERRIDE_VARIANT`.
    /// For allocation and variant changes, `suggestion` is a JSON-encoded string, not a nested
    /// JSON object. Conflicting suggestions that are pending, or approved but not yet applied,
    /// return `409 Conflict`.
    ///
    /// The allocations in an `ALLOCATIONS` suggestion are validated with the rules that
    /// `UpdateAllocationsForFeatureFlagInEnvironment` applies to a change that requires approval, including the
    /// rules for request fields, targeting rules and their `ONE_OF` and `NOT_ONE_OF` value limits, variant and
    /// metric references, draft allocations, and exposure schedules. A schedule with `apm_retention` that has not
    /// started must be started with the exposure schedule start endpoint, not with `autostart` or an
    /// `absolute_start_time`. That endpoint's Product Analytics Experiments Write permission checks also apply.
    /// If that endpoint would reject the allocations, this endpoint returns the same error: `400 Bad Request` for
    /// invalid allocations, for example a `UNIFORM_INTERVALS` schedule with a `selection_interval_ms` of `0`,
    /// `403 Forbidden` when the caller lacks the Experiments Write permission the lineup needs, and
    /// `409 Conflict` for a lineup that changes or omits a draft allocation.
    pub async fn create_flag_suggestion_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateFlagSuggestionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagSuggestionResponse>,
        datadog::Error<CreateFlagSuggestionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/suggestions",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagSuggestionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates a saved filter: a reusable set of targeting conditions that many feature flags can reference.
    /// Datadog generates the saved filter ID; use the `data.id` returned in the response to reference the filter
    /// from dependent operations.
    /// Supports both `RULES` and `LIST` filters. Must contain at least one targeting rule.
    /// Filter names are unique within an organization, so a name that is already in use returns `409 Conflict`.
    /// Saved filters cannot reference other saved filters; a condition carrying a saved filter reference returns
    /// `400 Bad Request`. A saved filter can be referenced from a feature flag's allocation targeting rules and
    /// from experiment protocol targeting rules.
    /// The optional `migration_metadata` attribute is returned by this operation and by the list operation, which
    /// lets a migration tool recognize the filters it has already imported and make a re-run idempotent.
    pub async fn create_saved_filter(
        &self,
        body: crate::datadogV2::model::CreateSavedFilterRequest,
    ) -> Result<crate::datadogV2::model::SavedFilterResponse, datadog::Error<CreateSavedFilterError>>
    {
        match self.create_saved_filter_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Creates a saved filter: a reusable set of targeting conditions that many feature flags can reference.
    /// Datadog generates the saved filter ID; use the `data.id` returned in the response to reference the filter
    /// from dependent operations.
    /// Supports both `RULES` and `LIST` filters. Must contain at least one targeting rule.
    /// Filter names are unique within an organization, so a name that is already in use returns `409 Conflict`.
    /// Saved filters cannot reference other saved filters; a condition carrying a saved filter reference returns
    /// `400 Bad Request`. A saved filter can be referenced from a feature flag's allocation targeting rules and
    /// from experiment protocol targeting rules.
    /// The optional `migration_metadata` attribute is returned by this operation and by the list operation, which
    /// lets a migration tool recognize the filters it has already imported and make a re-run idempotent.
    pub async fn create_saved_filter_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateSavedFilterRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SavedFilterResponse>,
        datadog::Error<CreateSavedFilterError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_saved_filter";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/saved-filters",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::SavedFilterResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateSavedFilterError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Adds a single new variant to an existing feature flag. This endpoint is
    /// additive-only: it never modifies existing variants. A request whose `key`
    /// already exists on the flag is rejected with `409 Conflict`; a `value`
    /// whose type does not match the flag's `value_type` is rejected with `400`.
    /// The server generates the variant UUID and returns it in the response body;
    /// callers (for example, the flag-migration tool) need this UUID to reference
    /// the new variant in subsequent allocation syncs.
    pub async fn create_variant_for_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateVariantRequest,
        params: CreateVariantForFeatureFlagOptionalParams,
    ) -> Result<
        crate::datadogV2::model::VariantResponse,
        datadog::Error<CreateVariantForFeatureFlagError>,
    > {
        match self
            .create_variant_for_feature_flag_with_http_info(feature_flag_id, body, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Adds a single new variant to an existing feature flag. This endpoint is
    /// additive-only: it never modifies existing variants. A request whose `key`
    /// already exists on the flag is rejected with `409 Conflict`; a `value`
    /// whose type does not match the flag's `value_type` is rejected with `400`.
    /// The server generates the variant UUID and returns it in the response body;
    /// callers (for example, the flag-migration tool) need this UUID to reference
    /// the new variant in subsequent allocation syncs.
    pub async fn create_variant_for_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::CreateVariantRequest,
        params: CreateVariantForFeatureFlagOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::VariantResponse>,
        datadog::Error<CreateVariantForFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_variant_for_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/variants",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::VariantResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateVariantForFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes an environment. This operation cannot be undone.
    pub async fn delete_feature_flags_environment(
        &self,
        environment_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteFeatureFlagsEnvironmentError>> {
        match self
            .delete_feature_flags_environment_with_http_info(environment_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes an environment. This operation cannot be undone.
    pub async fn delete_feature_flags_environment_with_http_info(
        &self,
        environment_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteFeatureFlagsEnvironmentError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_feature_flags_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/environments/{environment_id}",
            local_configuration.get_operation_host(local_operation_id),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteFeatureFlagsEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes a pending suggestion or discards an approved suggestion that has not been
    /// applied. Requires editor access to the flag, or contributor access for the suggestion's
    /// creator. Applied and rejected suggestions return `409 Conflict`. A missing or already
    /// discarded suggestion returns `204 No Content`.
    pub async fn delete_flag_suggestion(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteFlagSuggestionError>> {
        match self
            .delete_flag_suggestion_with_http_info(suggestion_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes a pending suggestion or discards an approved suggestion that has not been
    /// applied. Requires editor access to the flag, or contributor access for the suggestion's
    /// creator. Applied and rejected suggestions return `409 Conflict`. A missing or already
    /// discarded suggestion returns `204 No Content`.
    pub async fn delete_flag_suggestion_with_http_info(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteFlagSuggestionError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/suggestions/{suggestion_id}",
            local_configuration.get_operation_host(local_operation_id),
            suggestion_id = datadog::urlencode(suggestion_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes a variant from a feature flag.
    /// When backend approvals are enabled and this change requires approval, callers without the Feature Flag Approvals Override permission receive `201 Created` with a persisted suggestion, in the same format as the `GetFlagSuggestion` response. The change is not applied until the suggestion is approved and applied. Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`, `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but not yet applied, returns `409 Conflict` without applying the change, including for callers with override permission or when approval is no longer required.
    pub async fn delete_variant_from_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        variant_id: uuid::Uuid,
        params: DeleteVariantFromFeatureFlagOptionalParams,
    ) -> Result<(), datadog::Error<DeleteVariantFromFeatureFlagError>> {
        match self
            .delete_variant_from_feature_flag_with_http_info(feature_flag_id, variant_id, params)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes a variant from a feature flag.
    /// When backend approvals are enabled and this change requires approval, callers without the Feature Flag Approvals Override permission receive `201 Created` with a persisted suggestion, in the same format as the `GetFlagSuggestion` response. The change is not applied until the suggestion is approved and applied. Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`, `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but not yet applied, returns `409 Conflict` without applying the change, including for callers with override permission or when approval is no longer required.
    pub async fn delete_variant_from_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        variant_id: uuid::Uuid,
        params: DeleteVariantFromFeatureFlagOptionalParams,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteVariantFromFeatureFlagError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_variant_from_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/variants/{variant_id}",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            variant_id = datadog::urlencode(variant_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteVariantFromFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Disables a feature flag in a specific environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion, in the same format as the `GetFlagSuggestion` response. The change is not
    /// applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    pub async fn disable_feature_flag_environment(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DisableFeatureFlagEnvironmentError>> {
        match self
            .disable_feature_flag_environment_with_http_info(feature_flag_id, environment_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Disables a feature flag in a specific environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion, in the same format as the `GetFlagSuggestion` response. The change is not
    /// applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    pub async fn disable_feature_flag_environment_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DisableFeatureFlagEnvironmentError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.disable_feature_flag_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/environments/{environment_id}/disable",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DisableFeatureFlagEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Enables a feature flag in a specific environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion, in the same format as the `GetFlagSuggestion` response. The change is not
    /// applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    pub async fn enable_feature_flag_environment(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<EnableFeatureFlagEnvironmentError>> {
        match self
            .enable_feature_flag_environment_with_http_info(feature_flag_id, environment_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Enables a feature flag in a specific environment.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion, in the same format as the `GetFlagSuggestion` response. The change is not
    /// applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    pub async fn enable_feature_flag_environment_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<EnableFeatureFlagEnvironmentError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.enable_feature_flag_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/environments/{environment_id}/enable",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<EnableFeatureFlagEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Exports the organization's feature flag change events as a CSV file, newest first, without pagination.
    /// It accepts the same filters as the List feature flag change history endpoint, and its columns match the CSV export on the flag history page:
    /// Flag Version, Flag Name, Flag Key, Flag UUID, Action, User Name, User Email, User Type, Environment, and Timestamp.
    ///
    /// If an export fails before the file starts to stream, for example because of an invalid filter, the response is a
    /// JSON:API error. A `403` response lists its error messages as strings instead.
    /// Large exports stream as they are read.
    /// If an export fails after streaming starts, the connection closes before the file ends, so the download fails instead of
    /// returning a file with missing rows. An export must finish within the 60-second request timeout. If an export times out,
    /// narrow the date range.
    pub async fn export_feature_flag_history(
        &self,
        params: ExportFeatureFlagHistoryOptionalParams,
    ) -> Result<String, datadog::Error<ExportFeatureFlagHistoryError>> {
        match self
            .export_feature_flag_history_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Exports the organization's feature flag change events as a CSV file, newest first, without pagination.
    /// It accepts the same filters as the List feature flag change history endpoint, and its columns match the CSV export on the flag history page:
    /// Flag Version, Flag Name, Flag Key, Flag UUID, Action, User Name, User Email, User Type, Environment, and Timestamp.
    ///
    /// If an export fails before the file starts to stream, for example because of an invalid filter, the response is a
    /// JSON:API error. A `403` response lists its error messages as strings instead.
    /// Large exports stream as they are read.
    /// If an export fails after streaming starts, the connection closes before the file ends, so the download fails instead of
    /// returning a file with missing rows. An export must finish within the 60-second request timeout. If an export times out,
    /// narrow the date range.
    pub async fn export_feature_flag_history_with_http_info(
        &self,
        params: ExportFeatureFlagHistoryOptionalParams,
    ) -> Result<datadog::ResponseContent<String>, datadog::Error<ExportFeatureFlagHistoryError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.export_feature_flag_history";

        // unbox and build optional parameters
        let start_date = params.start_date;
        let end_date = params.end_date;
        let teams = params.teams;
        let tags = params.tags;
        let feature_flag_id = params.feature_flag_id;
        let environment_id = params.environment_id;
        let include_suggestion_events = params.include_suggestion_events;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/history/export",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = start_date {
            local_req_builder = local_req_builder.query(&[(
                "start_date",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = end_date {
            local_req_builder = local_req_builder.query(&[(
                "end_date",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local) = teams {
            for param in local {
                local_req_builder = local_req_builder.query(&[("teams", &param.to_string())]);
            }
        };
        if let Some(ref local) = tags {
            for param in local {
                local_req_builder = local_req_builder.query(&[("tags", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = feature_flag_id {
            local_req_builder =
                local_req_builder.query(&[("feature_flag_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = environment_id {
            local_req_builder =
                local_req_builder.query(&[("environment_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_suggestion_events {
            local_req_builder = local_req_builder
                .query(&[("include_suggestion_events", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content.clone(),
                entity: Some(local_content),
            })
        } else {
            let local_entity: Option<ExportFeatureFlagHistoryError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the details of a specific feature flag
    /// including variants and environment status.
    pub async fn get_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
    ) -> Result<crate::datadogV2::model::FeatureFlagResponse, datadog::Error<GetFeatureFlagError>>
    {
        match self.get_feature_flag_with_http_info(feature_flag_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns the details of a specific feature flag
    /// including variants and environment status.
    pub async fn get_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<GetFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_feature_flag";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the details of a specific environment.
    pub async fn get_feature_flags_environment(
        &self,
        environment_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::EnvironmentResponse,
        datadog::Error<GetFeatureFlagsEnvironmentError>,
    > {
        match self
            .get_feature_flags_environment_with_http_info(environment_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns the details of a specific environment.
    pub async fn get_feature_flags_environment_with_http_info(
        &self,
        environment_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::EnvironmentResponse>,
        datadog::Error<GetFeatureFlagsEnvironmentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_feature_flags_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/environments/{environment_id}",
            local_configuration.get_operation_host(local_operation_id),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::EnvironmentResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetFeatureFlagsEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a feature flag change suggestion by ID. Use `lifecycle_status` to distinguish
    /// pending, approved, applied, rejected, and discarded suggestions. An approved suggestion
    /// has not yet been applied; an applied suggestion has changed the flag.
    pub async fn get_flag_suggestion(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagSuggestionResponse,
        datadog::Error<GetFlagSuggestionError>,
    > {
        match self.get_flag_suggestion_with_http_info(suggestion_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns a feature flag change suggestion by ID. Use `lifecycle_status` to distinguish
    /// pending, approved, applied, rejected, and discarded suggestions. An approved suggestion
    /// has not yet been applied; an applied suggestion has changed the flag.
    pub async fn get_flag_suggestion_with_http_info(
        &self,
        suggestion_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagSuggestionResponse>,
        datadog::Error<GetFlagSuggestionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/suggestions/{suggestion_id}",
            local_configuration.get_operation_host(local_operation_id),
            suggestion_id = datadog::urlencode(suggestion_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagSuggestionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a saved filter by ID, including its full targeting rules, conditions, and values.
    /// Supports both saved lists and saved rules. Targeting rules are combined with OR,
    /// and conditions within each rule are combined with AND.
    /// Returns the stored filter definition rather than evaluating it against users or organizations.
    /// Archived filters can be retrieved. Filters that are deleted or belong to another organization return a not found error.
    pub async fn get_saved_filter(
        &self,
        saved_filter_id: uuid::Uuid,
    ) -> Result<crate::datadogV2::model::SavedFilterResponse, datadog::Error<GetSavedFilterError>>
    {
        match self.get_saved_filter_with_http_info(saved_filter_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns a saved filter by ID, including its full targeting rules, conditions, and values.
    /// Supports both saved lists and saved rules. Targeting rules are combined with OR,
    /// and conditions within each rule are combined with AND.
    /// Returns the stored filter definition rather than evaluating it against users or organizations.
    /// Archived filters can be retrieved. Filters that are deleted or belong to another organization return a not found error.
    pub async fn get_saved_filter_with_http_info(
        &self,
        saved_filter_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SavedFilterResponse>,
        datadog::Error<GetSavedFilterError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_saved_filter";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/saved-filters/{saved_filter_id}",
            local_configuration.get_operation_host(local_operation_id),
            saved_filter_id = datadog::urlencode(saved_filter_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::SavedFilterResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetSavedFilterError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the organization's feature flag change events, newest first.
    /// Each event includes a readable description of the change.
    /// All filters are optional, and events must match every filter you set. Without a date range, the whole history is listed.
    /// Results are paginated with `page[limit]` and `page[offset]`; follow `links.next` to read further back.
    pub async fn list_feature_flag_history(
        &self,
        params: ListFeatureFlagHistoryOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListFeatureFlagHistoryResponse,
        datadog::Error<ListFeatureFlagHistoryError>,
    > {
        match self.list_feature_flag_history_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns the organization's feature flag change events, newest first.
    /// Each event includes a readable description of the change.
    /// All filters are optional, and events must match every filter you set. Without a date range, the whole history is listed.
    /// Results are paginated with `page[limit]` and `page[offset]`; follow `links.next` to read further back.
    pub async fn list_feature_flag_history_with_http_info(
        &self,
        params: ListFeatureFlagHistoryOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListFeatureFlagHistoryResponse>,
        datadog::Error<ListFeatureFlagHistoryError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_feature_flag_history";

        // unbox and build optional parameters
        let start_date = params.start_date;
        let end_date = params.end_date;
        let teams = params.teams;
        let tags = params.tags;
        let feature_flag_id = params.feature_flag_id;
        let environment_id = params.environment_id;
        let include_suggestion_events = params.include_suggestion_events;
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/history",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = start_date {
            local_req_builder = local_req_builder.query(&[(
                "start_date",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = end_date {
            local_req_builder = local_req_builder.query(&[(
                "end_date",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local) = teams {
            for param in local {
                local_req_builder = local_req_builder.query(&[("teams", &param.to_string())]);
            }
        };
        if let Some(ref local) = tags {
            for param in local {
                local_req_builder = local_req_builder.query(&[("tags", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = feature_flag_id {
            local_req_builder =
                local_req_builder.query(&[("feature_flag_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = environment_id {
            local_req_builder =
                local_req_builder.query(&[("environment_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_suggestion_events {
            local_req_builder = local_req_builder
                .query(&[("include_suggestion_events", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListFeatureFlagHistoryResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListFeatureFlagHistoryError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a paginated list of feature flags for the organization.
    /// Supports filtering by key, tags, teams, SDK availability, production status, and other flag properties.
    /// Use `page[limit]` and `page[offset]` to paginate, or follow the `next` link in the response.
    pub async fn list_feature_flags(
        &self,
        params: ListFeatureFlagsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListFeatureFlagsResponse,
        datadog::Error<ListFeatureFlagsError>,
    > {
        match self.list_feature_flags_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns a paginated list of feature flags for the organization.
    /// Supports filtering by key, tags, teams, SDK availability, production status, and other flag properties.
    /// Use `page[limit]` and `page[offset]` to paginate, or follow the `next` link in the response.
    pub async fn list_feature_flags_with_http_info(
        &self,
        params: ListFeatureFlagsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListFeatureFlagsResponse>,
        datadog::Error<ListFeatureFlagsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_feature_flags";

        // unbox and build optional parameters
        let key = params.key;
        let is_archived = params.is_archived;
        let limit = params.limit;
        let offset = params.offset;
        let tags = params.tags;
        let teams = params.teams;
        let production_status = params.production_status;
        let distribution_channel = params.distribution_channel;
        let search = params.search;
        let value_type = params.value_type;
        let created_by = params.created_by;
        let flag_ids = params.flag_ids;
        let staleness_status = params.staleness_status;
        let saved_filter_id = params.saved_filter_id;
        let sort = params.sort;
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = key {
            local_req_builder = local_req_builder.query(&[("key", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = is_archived {
            local_req_builder =
                local_req_builder.query(&[("is_archived", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = limit {
            local_req_builder =
                local_req_builder.query(&[("limit", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = offset {
            local_req_builder =
                local_req_builder.query(&[("offset", &local_query_param.to_string())]);
        };
        if let Some(ref local) = tags {
            for param in local {
                local_req_builder = local_req_builder.query(&[("tags", &param.to_string())]);
            }
        };
        if let Some(ref local) = teams {
            for param in local {
                local_req_builder = local_req_builder.query(&[("teams", &param.to_string())]);
            }
        };
        if let Some(ref local) = production_status {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("production_status", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = distribution_channel {
            local_req_builder = local_req_builder
                .query(&[("distribution_channel", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = search {
            local_req_builder =
                local_req_builder.query(&[("search", &local_query_param.to_string())]);
        };
        if let Some(ref local) = value_type {
            for param in local {
                local_req_builder = local_req_builder.query(&[("value_type", &param.to_string())]);
            }
        };
        if let Some(ref local) = created_by {
            for param in local {
                local_req_builder = local_req_builder.query(&[("created_by", &param.to_string())]);
            }
        };
        if let Some(ref local) = flag_ids {
            for param in local {
                local_req_builder = local_req_builder.query(&[("flag_ids", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = staleness_status {
            local_req_builder =
                local_req_builder.query(&[("staleness_status", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = saved_filter_id {
            local_req_builder =
                local_req_builder.query(&[("saved_filter_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListFeatureFlagsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListFeatureFlagsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a list of environments for the organization.
    /// Use `dd_env` to filter by an exact DD_ENV value in an environment's `queries` list.
    pub async fn list_feature_flags_environments(
        &self,
        params: ListFeatureFlagsEnvironmentsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListEnvironmentsResponse,
        datadog::Error<ListFeatureFlagsEnvironmentsError>,
    > {
        match self
            .list_feature_flags_environments_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns a list of environments for the organization.
    /// Use `dd_env` to filter by an exact DD_ENV value in an environment's `queries` list.
    pub async fn list_feature_flags_environments_with_http_info(
        &self,
        params: ListFeatureFlagsEnvironmentsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListEnvironmentsResponse>,
        datadog::Error<ListFeatureFlagsEnvironmentsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_feature_flags_environments";

        // unbox and build optional parameters
        let name = params.name;
        let key = params.key;
        let dd_env = params.dd_env;
        let limit = params.limit;
        let offset = params.offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/environments",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = name {
            local_req_builder =
                local_req_builder.query(&[("name", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = key {
            local_req_builder = local_req_builder.query(&[("key", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = dd_env {
            local_req_builder =
                local_req_builder.query(&[("dd_env", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = limit {
            local_req_builder =
                local_req_builder.query(&[("limit", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = offset {
            local_req_builder =
                local_req_builder.query(&[("offset", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListEnvironmentsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListFeatureFlagsEnvironmentsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a page of saved filters for the organization, each with the number of feature flags that reference it.
    /// Page size is fixed at 50; paginate by stepping `offset`. The `meta.total` field carries the full count.
    /// Each item includes `migration_metadata` when present, which lets a migration tool match filters against its
    /// source system without fetching each one individually.
    pub async fn list_saved_filters(
        &self,
        params: ListSavedFiltersOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SavedFiltersListResponse,
        datadog::Error<ListSavedFiltersError>,
    > {
        match self.list_saved_filters_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns a page of saved filters for the organization, each with the number of feature flags that reference it.
    /// Page size is fixed at 50; paginate by stepping `offset`. The `meta.total` field carries the full count.
    /// Each item includes `migration_metadata` when present, which lets a migration tool match filters against its
    /// source system without fetching each one individually.
    pub async fn list_saved_filters_with_http_info(
        &self,
        params: ListSavedFiltersOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SavedFiltersListResponse>,
        datadog::Error<ListSavedFiltersError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_saved_filters";

        // unbox and build optional parameters
        let search = params.search;
        let offset = params.offset;
        let include_archived = params.include_archived;
        let include_rules = params.include_rules;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/saved-filters",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = search {
            local_req_builder =
                local_req_builder.query(&[("search", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = offset {
            local_req_builder =
                local_req_builder.query(&[("offset", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_archived {
            local_req_builder =
                local_req_builder.query(&[("include_archived", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_rules {
            local_req_builder =
                local_req_builder.query(&[("include_rules", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::SavedFiltersListResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListSavedFiltersError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Pauses a progressive rollout while preserving rollout state.
    pub async fn pause_exposure_schedule(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::AllocationExposureScheduleResponse,
        datadog::Error<PauseExposureScheduleError>,
    > {
        match self
            .pause_exposure_schedule_with_http_info(exposure_schedule_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Pauses a progressive rollout while preserving rollout state.
    pub async fn pause_exposure_schedule_with_http_info(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AllocationExposureScheduleResponse>,
        datadog::Error<PauseExposureScheduleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.pause_exposure_schedule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/exposure-schedules/{exposure_schedule_id}/pause",
            local_configuration.get_operation_host(local_operation_id),
            exposure_schedule_id = datadog::urlencode(exposure_schedule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::AllocationExposureScheduleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<PauseExposureScheduleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Rejects a pending feature flag change suggestion without applying the change. Requires
    /// editor access to the flag or the Feature Flag Approvals Override permission. Rejecting
    /// an already rejected suggestion succeeds. Approved, applied, or discarded suggestions
    /// return `409 Conflict`.
    pub async fn reject_flag_suggestion(
        &self,
        suggestion_id: uuid::Uuid,
        body: crate::datadogV2::model::RejectFlagSuggestionRequest,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagSuggestionResponse,
        datadog::Error<RejectFlagSuggestionError>,
    > {
        match self
            .reject_flag_suggestion_with_http_info(suggestion_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Rejects a pending feature flag change suggestion without applying the change. Requires
    /// editor access to the flag or the Feature Flag Approvals Override permission. Rejecting
    /// an already rejected suggestion succeeds. Approved, applied, or discarded suggestions
    /// return `409 Conflict`.
    pub async fn reject_flag_suggestion_with_http_info(
        &self,
        suggestion_id: uuid::Uuid,
        body: crate::datadogV2::model::RejectFlagSuggestionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagSuggestionResponse>,
        datadog::Error<RejectFlagSuggestionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.reject_flag_suggestion";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/suggestions/{suggestion_id}/reject",
            local_configuration.get_operation_host(local_operation_id),
            suggestion_id = datadog::urlencode(suggestion_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagSuggestionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<RejectFlagSuggestionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Resumes progression for a previously paused progressive rollout.
    pub async fn resume_exposure_schedule(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::AllocationExposureScheduleResponse,
        datadog::Error<ResumeExposureScheduleError>,
    > {
        match self
            .resume_exposure_schedule_with_http_info(exposure_schedule_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Resumes progression for a previously paused progressive rollout.
    pub async fn resume_exposure_schedule_with_http_info(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AllocationExposureScheduleResponse>,
        datadog::Error<ResumeExposureScheduleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.resume_exposure_schedule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/exposure-schedules/{exposure_schedule_id}/resume",
            local_configuration.get_operation_host(local_operation_id),
            exposure_schedule_id = datadog::urlencode(exposure_schedule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::AllocationExposureScheduleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ResumeExposureScheduleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Starts a progressive rollout and begins progression.
    pub async fn start_exposure_schedule(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::AllocationExposureScheduleResponse,
        datadog::Error<StartExposureScheduleError>,
    > {
        match self
            .start_exposure_schedule_with_http_info(exposure_schedule_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Starts a progressive rollout and begins progression.
    pub async fn start_exposure_schedule_with_http_info(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AllocationExposureScheduleResponse>,
        datadog::Error<StartExposureScheduleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.start_exposure_schedule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/exposure-schedules/{exposure_schedule_id}/start",
            local_configuration.get_operation_host(local_operation_id),
            exposure_schedule_id = datadog::urlencode(exposure_schedule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::AllocationExposureScheduleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<StartExposureScheduleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Stops a progressive rollout and marks it as aborted.
    pub async fn stop_exposure_schedule(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::AllocationExposureScheduleResponse,
        datadog::Error<StopExposureScheduleError>,
    > {
        match self
            .stop_exposure_schedule_with_http_info(exposure_schedule_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Stops a progressive rollout and marks it as aborted.
    pub async fn stop_exposure_schedule_with_http_info(
        &self,
        exposure_schedule_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AllocationExposureScheduleResponse>,
        datadog::Error<StopExposureScheduleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.stop_exposure_schedule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/exposure-schedules/{exposure_schedule_id}/stop",
            local_configuration.get_operation_host(local_operation_id),
            exposure_schedule_id = datadog::urlencode(exposure_schedule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::AllocationExposureScheduleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<StopExposureScheduleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Unarchives a previously archived feature flag, making it visible in the main list again.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// If backend approvals are enabled and the flag requires approval, a Terraform-attributed
    /// unarchive returns 403 instead of creating a suggestion, unless the caller has the Feature Flag
    /// Approvals Override permission.
    pub async fn unarchive_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        params: UnarchiveFeatureFlagOptionalParams,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagResponse,
        datadog::Error<UnarchiveFeatureFlagError>,
    > {
        match self
            .unarchive_feature_flag_with_http_info(feature_flag_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Unarchives a previously archived feature flag, making it visible in the main list again.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// If backend approvals are enabled and the flag requires approval, a Terraform-attributed
    /// unarchive returns 403 instead of creating a suggestion, unless the caller has the Feature Flag
    /// Approvals Override permission.
    pub async fn unarchive_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        params: UnarchiveFeatureFlagOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<UnarchiveFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.unarchive_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/unarchive",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UnarchiveFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates targeting rules (allocations) for a feature flag in an environment. This operation
    /// replaces the existing allocation set with the request payload.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// When approval is required, combining allocation replacement with `default_variant_key`
    /// returns `400 Bad Request`. Omit that parameter and submit the default variant change
    /// separately with `CreateFlagSuggestion` using the `DEFAULT_VARIANT` property and the variant ID.
    pub async fn update_allocations_for_feature_flag_in_environment(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::OverwriteAllocationsRequest,
        params: UpdateAllocationsForFeatureFlagInEnvironmentOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListAllocationsResponse,
        datadog::Error<UpdateAllocationsForFeatureFlagInEnvironmentError>,
    > {
        match self
            .update_allocations_for_feature_flag_in_environment_with_http_info(
                feature_flag_id,
                environment_id,
                body,
                params,
            )
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Updates targeting rules (allocations) for a feature flag in an environment. This operation
    /// replaces the existing allocation set with the request payload.
    ///
    /// When backend approvals are enabled and this change requires approval, callers without
    /// the Feature Flag Approvals Override permission receive `201 Created` with a persisted
    /// suggestion. The change is not applied until the suggestion is approved and applied.
    /// Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`,
    /// `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    ///
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but
    /// not yet applied, returns `409 Conflict` without applying the change, including for callers with
    /// override permission or when approval is no longer required.
    ///
    /// When approval is required, combining allocation replacement with `default_variant_key`
    /// returns `400 Bad Request`. Omit that parameter and submit the default variant change
    /// separately with `CreateFlagSuggestion` using the `DEFAULT_VARIANT` property and the variant ID.
    pub async fn update_allocations_for_feature_flag_in_environment_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::OverwriteAllocationsRequest,
        params: UpdateAllocationsForFeatureFlagInEnvironmentOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListAllocationsResponse>,
        datadog::Error<UpdateAllocationsForFeatureFlagInEnvironmentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_allocations_for_feature_flag_in_environment";

        // unbox and build optional parameters
        let default_variant_key = params.default_variant_key;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/environments/{environment_id}/allocations",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        if let Some(ref local_query_param) = default_variant_key {
            local_req_builder =
                local_req_builder.query(&[("default_variant_key", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListAllocationsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateAllocationsForFeatureFlagInEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates an existing feature flag's metadata, including its name,
    /// description, distribution channel, and tags. Does not modify targeting rules or allocations.
    ///
    /// To change the owning team, update `tags` and include a tag of the form
    /// `team:<team-handle>` in the array. `tags` is a full replacement of the
    /// existing tag set (including any `team:` tag), so include every tag you
    /// want to keep, not just the ones you're adding.
    ///
    /// To change the lifecycle, set `staleness_status` to `ACTIVE` (temporary) or `PERMANENT`.
    /// Either value clears any snooze; omit it to keep the lifecycle. Send `staleness_status` in a
    /// separate request from `distribution_channel` or `variants`. Do not copy the top-level
    /// `staleness_status` from a response into the request: that legacy response field is always
    /// `ACTIVE`, so copying it makes a `PERMANENT` flag temporary.
    ///
    /// When backend approvals are enabled and a distribution channel change in a request without
    /// `variants` requires approval, callers without the Feature Flag Approvals Override permission
    /// receive `201 Created` with a suggestion instead of an updated flag. No fields in the request
    /// are applied. The suggestion contains only the distribution channel change. To update other
    /// fields, such as name, description, JSON schema, and tags, send a separate request without
    /// `distribution_channel`.
    ///
    /// While backend approvals are enabled, a request that includes `distribution_channel` and not
    /// `variants` returns `409 Conflict` if a distribution channel suggestion for the flag is pending,
    /// or approved but not yet applied. No fields are applied, including for callers with override
    /// permission.
    ///
    /// When backend approvals are enabled and the flag requires approval, a Terraform-attributed
    /// update requires the Feature Flag Approvals Override permission, even for a metadata-only edit.
    /// Without that permission the request returns 403 and creates no suggestion.
    ///
    /// Include `variants` to replace the flag's variants in the same transaction as the other changes.
    /// While backend approvals are enabled, if the flag requires approval and a request with `variants`
    /// edits or deletes existing variants or changes `distribution_channel`, the request returns 403
    /// unless the caller has the Feature Flag Approvals Override permission. A 403 response creates no
    /// suggestion. Otherwise the request returns 409 when a pending suggestion exists for a changed
    /// `distribution_channel`, or when a variant suggestion is pending and the request edits or deletes
    /// any existing variant. For non-Terraform requests, adding variants needs no approval and does not
    /// conflict with pending suggestions, the same as creating a single variant.
    pub async fn update_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateFeatureFlagRequest,
        params: UpdateFeatureFlagOptionalParams,
    ) -> Result<crate::datadogV2::model::FeatureFlagResponse, datadog::Error<UpdateFeatureFlagError>>
    {
        match self
            .update_feature_flag_with_http_info(feature_flag_id, body, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Updates an existing feature flag's metadata, including its name,
    /// description, distribution channel, and tags. Does not modify targeting rules or allocations.
    ///
    /// To change the owning team, update `tags` and include a tag of the form
    /// `team:<team-handle>` in the array. `tags` is a full replacement of the
    /// existing tag set (including any `team:` tag), so include every tag you
    /// want to keep, not just the ones you're adding.
    ///
    /// To change the lifecycle, set `staleness_status` to `ACTIVE` (temporary) or `PERMANENT`.
    /// Either value clears any snooze; omit it to keep the lifecycle. Send `staleness_status` in a
    /// separate request from `distribution_channel` or `variants`. Do not copy the top-level
    /// `staleness_status` from a response into the request: that legacy response field is always
    /// `ACTIVE`, so copying it makes a `PERMANENT` flag temporary.
    ///
    /// When backend approvals are enabled and a distribution channel change in a request without
    /// `variants` requires approval, callers without the Feature Flag Approvals Override permission
    /// receive `201 Created` with a suggestion instead of an updated flag. No fields in the request
    /// are applied. The suggestion contains only the distribution channel change. To update other
    /// fields, such as name, description, JSON schema, and tags, send a separate request without
    /// `distribution_channel`.
    ///
    /// While backend approvals are enabled, a request that includes `distribution_channel` and not
    /// `variants` returns `409 Conflict` if a distribution channel suggestion for the flag is pending,
    /// or approved but not yet applied. No fields are applied, including for callers with override
    /// permission.
    ///
    /// When backend approvals are enabled and the flag requires approval, a Terraform-attributed
    /// update requires the Feature Flag Approvals Override permission, even for a metadata-only edit.
    /// Without that permission the request returns 403 and creates no suggestion.
    ///
    /// Include `variants` to replace the flag's variants in the same transaction as the other changes.
    /// While backend approvals are enabled, if the flag requires approval and a request with `variants`
    /// edits or deletes existing variants or changes `distribution_channel`, the request returns 403
    /// unless the caller has the Feature Flag Approvals Override permission. A 403 response creates no
    /// suggestion. Otherwise the request returns 409 when a pending suggestion exists for a changed
    /// `distribution_channel`, or when a variant suggestion is pending and the request edits or deletes
    /// any existing variant. For non-Terraform requests, adding variants needs no approval and does not
    /// conflict with pending suggestions, the same as creating a single variant.
    pub async fn update_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateFeatureFlagRequest,
        params: UpdateFeatureFlagOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<UpdateFeatureFlagError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Enables or disables the approval requirement for a feature flag. Requires the Feature
    /// Flag Write permission and contributor or editor access to the flag. Disabling approvals
    /// also requires the Feature Flag Approvals Override permission, even if approvals are already disabled.
    /// This operation updates the setting directly and does not create a suggestion. Changing the setting
    /// returns `409 Conflict` when a pending experiment request or a running approved experiment uses the flag.
    pub async fn update_feature_flag_approvals(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateFeatureFlagApprovalsRequest,
    ) -> Result<
        crate::datadogV2::model::FeatureFlagResponse,
        datadog::Error<UpdateFeatureFlagApprovalsError>,
    > {
        match self
            .update_feature_flag_approvals_with_http_info(feature_flag_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Enables or disables the approval requirement for a feature flag. Requires the Feature
    /// Flag Write permission and contributor or editor access to the flag. Disabling approvals
    /// also requires the Feature Flag Approvals Override permission, even if approvals are already disabled.
    /// This operation updates the setting directly and does not create a suggestion. Changing the setting
    /// returns `409 Conflict` when a pending experiment request or a running approved experiment uses the flag.
    pub async fn update_feature_flag_approvals_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateFeatureFlagApprovalsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::FeatureFlagResponse>,
        datadog::Error<UpdateFeatureFlagApprovalsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_feature_flag_approvals";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/require-approval",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::FeatureFlagResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateFeatureFlagApprovalsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates an environment's name, DD_ENV values, and settings.
    ///
    /// Every request must include `name` and `queries`, even when changing only subject authorization or evaluation data settings.
    /// To preserve the current name and DD_ENV values, get the environment first and include those values in the request.
    ///
    /// Omitting `is_production` or `require_feature_flag_approval` resets that setting to `false`.
    /// Include their current values to preserve them. Omitting `observe_full_evaluation_data` preserves its current value. Omitting either subject authorization field preserves its stored value. Set `subject_authorization_oidc_provider_id` to `null` to clear the association while subject authorization is disabled. The following requests return `400 Bad Request`: enabling subject authorization without a provider, an unrecognized `subject_authorization_state` value, a malformed or zero UUID provider ID, or an unregistered provider ID. If the provider registry is unavailable, a new provider ID returns `503 Service Unavailable`. Omitted, cleared, or unchanged provider IDs skip the registry check, including when enabling a retained provider. Saving does not verify provider eligibility or key publication, so a successful save does not mean the environment is ready for assignment requests. Concurrent policy changes return `409 Conflict`; reload the environment and retry.
    pub async fn update_feature_flags_environment(
        &self,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateEnvironmentRequest,
    ) -> Result<
        crate::datadogV2::model::EnvironmentResponse,
        datadog::Error<UpdateFeatureFlagsEnvironmentError>,
    > {
        match self
            .update_feature_flags_environment_with_http_info(environment_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Updates an environment's name, DD_ENV values, and settings.
    ///
    /// Every request must include `name` and `queries`, even when changing only subject authorization or evaluation data settings.
    /// To preserve the current name and DD_ENV values, get the environment first and include those values in the request.
    ///
    /// Omitting `is_production` or `require_feature_flag_approval` resets that setting to `false`.
    /// Include their current values to preserve them. Omitting `observe_full_evaluation_data` preserves its current value. Omitting either subject authorization field preserves its stored value. Set `subject_authorization_oidc_provider_id` to `null` to clear the association while subject authorization is disabled. The following requests return `400 Bad Request`: enabling subject authorization without a provider, an unrecognized `subject_authorization_state` value, a malformed or zero UUID provider ID, or an unregistered provider ID. If the provider registry is unavailable, a new provider ID returns `503 Service Unavailable`. Omitted, cleared, or unchanged provider IDs skip the registry check, including when enabling a retained provider. Saving does not verify provider eligibility or key publication, so a successful save does not mean the environment is ready for assignment requests. Concurrent policy changes return `409 Conflict`; reload the environment and retry.
    pub async fn update_feature_flags_environment_with_http_info(
        &self,
        environment_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateEnvironmentRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::EnvironmentResponse>,
        datadog::Error<UpdateFeatureFlagsEnvironmentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_feature_flags_environment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/environments/{environment_id}",
            local_configuration.get_operation_host(local_operation_id),
            environment_id = datadog::urlencode(environment_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::EnvironmentResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateFeatureFlagsEnvironmentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Partially updates a saved filter. Supports both `LIST` and `RULES` filters.
    /// Supply at least one of `name`, `description`, or `targeting_rules`. Omitted or null fields
    /// are preserved. Supplying `targeting_rules` replaces the entire collection and propagates
    /// changes to every feature flag that references the saved filter.
    /// Metadata-only updates do not require edit permission or approval on those feature flags.
    /// Rule updates require edit permission on all consumer flags and are rejected when approval
    /// is required, unless the caller has the `feature_flag_approvals_override` permission.
    /// The optional `last_updated_at` field detects stale updates. It does not set the update time.
    pub async fn update_saved_filter_attributes(
        &self,
        saved_filter_id: uuid::Uuid,
        body: crate::datadogV2::model::PatchSavedFilterRequest,
    ) -> Result<
        crate::datadogV2::model::SavedFilterResponse,
        datadog::Error<UpdateSavedFilterAttributesError>,
    > {
        match self
            .update_saved_filter_attributes_with_http_info(saved_filter_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Partially updates a saved filter. Supports both `LIST` and `RULES` filters.
    /// Supply at least one of `name`, `description`, or `targeting_rules`. Omitted or null fields
    /// are preserved. Supplying `targeting_rules` replaces the entire collection and propagates
    /// changes to every feature flag that references the saved filter.
    /// Metadata-only updates do not require edit permission or approval on those feature flags.
    /// Rule updates require edit permission on all consumer flags and are rejected when approval
    /// is required, unless the caller has the `feature_flag_approvals_override` permission.
    /// The optional `last_updated_at` field detects stale updates. It does not set the update time.
    pub async fn update_saved_filter_attributes_with_http_info(
        &self,
        saved_filter_id: uuid::Uuid,
        body: crate::datadogV2::model::PatchSavedFilterRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SavedFilterResponse>,
        datadog::Error<UpdateSavedFilterAttributesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_saved_filter_attributes";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/saved-filters/{saved_filter_id}",
            local_configuration.get_operation_host(local_operation_id),
            saved_filter_id = datadog::urlencode(saved_filter_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::SavedFilterResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateSavedFilterAttributesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates the name and value of an existing variant on a feature flag.
    /// When backend approvals are enabled and this change requires approval, callers without the Feature Flag Approvals Override permission receive `201 Created` with a persisted suggestion, in the same format as the `GetFlagSuggestion` response. The change is not applied until the suggestion is approved and applied. Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`, `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but not yet applied, returns `409 Conflict` without applying the change, including for callers with override permission or when approval is no longer required.
    pub async fn update_variant_for_feature_flag(
        &self,
        feature_flag_id: uuid::Uuid,
        variant_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateVariantRequest,
        params: UpdateVariantForFeatureFlagOptionalParams,
    ) -> Result<(), datadog::Error<UpdateVariantForFeatureFlagError>> {
        match self
            .update_variant_for_feature_flag_with_http_info(
                feature_flag_id,
                variant_id,
                body,
                params,
            )
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Updates the name and value of an existing variant on a feature flag.
    /// When backend approvals are enabled and this change requires approval, callers without the Feature Flag Approvals Override permission receive `201 Created` with a persisted suggestion, in the same format as the `GetFlagSuggestion` response. The change is not applied until the suggestion is approved and applied. Use the returned suggestion ID with `GetFlagSuggestion`, `ApproveFlagSuggestion`, `RejectFlagSuggestion`, or `DeleteFlagSuggestion`.
    /// While backend approvals are enabled, a conflicting suggestion that is pending, or approved but not yet applied, returns `409 Conflict` without applying the change, including for callers with override permission or when approval is no longer required.
    pub async fn update_variant_for_feature_flag_with_http_info(
        &self,
        feature_flag_id: uuid::Uuid,
        variant_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateVariantRequest,
        params: UpdateVariantForFeatureFlagOptionalParams,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UpdateVariantForFeatureFlagError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_variant_for_feature_flag";

        // unbox and build optional parameters
        let creation_source = params.creation_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/feature-flags/{feature_flag_id}/variants/{variant_id}",
            local_configuration.get_operation_host(local_operation_id),
            feature_flag_id = datadog::urlencode(feature_flag_id.to_string()),
            variant_id = datadog::urlencode(variant_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        if let Some(ref local_query_param) = creation_source {
            local_req_builder =
                local_req_builder.query(&[("creation_source", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<UpdateVariantForFeatureFlagError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
