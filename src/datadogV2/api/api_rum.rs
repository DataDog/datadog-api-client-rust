// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use async_stream::try_stream;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use futures_core::stream::Stream;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// DeleteSourcemapsOptionalParams is a struct for passing parameters to the method [`RUMAPI::delete_sourcemaps`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct DeleteSourcemapsOptionalParams {
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub symbol_type: Option<crate::datadogV2::model::SourcemapSymbolType>,
    /// Filter by service names (multiple values allowed). Required for
    /// `js`, `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`.
    pub filter_service: Option<Vec<String>>,
    /// Filter by version values (multiple values allowed, maximum 10).
    /// Required for `js`, `jvm`, `react`, and `flutter` map kinds, and for
    /// `wasm` with `symbol_type=sourcemap`.
    pub filter_version: Option<Vec<String>>,
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub filter_variant: Option<Vec<String>>,
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub filter_id: Option<Vec<String>>,
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub filter_build_id: Option<Vec<String>>,
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub filter_uuid: Option<Vec<String>>,
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub filter_platform: Option<Vec<String>>,
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub filter_build_number: Option<Vec<String>>,
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub filter_bundle_name: Option<Vec<String>>,
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub filter_arch: Option<Vec<String>>,
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub filter_symbol_source: Option<Vec<String>>,
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub filter_origin: Option<Vec<String>>,
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub filter_origin_version: Option<Vec<String>>,
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub filter_filename: Option<String>,
    /// Filter by debug ID (single value). Supported for `react`.
    pub filter_debug_id: Option<String>,
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub filter_gnu_build_id: Option<String>,
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub filter_go_build_id: Option<String>,
    /// Filter by file hash (single value). Supported for `elf`.
    pub filter_file_hash: Option<String>,
}

impl DeleteSourcemapsOptionalParams {
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub fn symbol_type(mut self, value: crate::datadogV2::model::SourcemapSymbolType) -> Self {
        self.symbol_type = Some(value);
        self
    }
    /// Filter by service names (multiple values allowed). Required for
    /// `js`, `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`.
    pub fn filter_service(mut self, value: Vec<String>) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Filter by version values (multiple values allowed, maximum 10).
    /// Required for `js`, `jvm`, `react`, and `flutter` map kinds, and for
    /// `wasm` with `symbol_type=sourcemap`.
    pub fn filter_version(mut self, value: Vec<String>) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub fn filter_variant(mut self, value: Vec<String>) -> Self {
        self.filter_variant = Some(value);
        self
    }
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub fn filter_id(mut self, value: Vec<String>) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub fn filter_build_id(mut self, value: Vec<String>) -> Self {
        self.filter_build_id = Some(value);
        self
    }
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub fn filter_uuid(mut self, value: Vec<String>) -> Self {
        self.filter_uuid = Some(value);
        self
    }
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub fn filter_platform(mut self, value: Vec<String>) -> Self {
        self.filter_platform = Some(value);
        self
    }
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub fn filter_build_number(mut self, value: Vec<String>) -> Self {
        self.filter_build_number = Some(value);
        self
    }
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub fn filter_bundle_name(mut self, value: Vec<String>) -> Self {
        self.filter_bundle_name = Some(value);
        self
    }
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub fn filter_arch(mut self, value: Vec<String>) -> Self {
        self.filter_arch = Some(value);
        self
    }
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub fn filter_symbol_source(mut self, value: Vec<String>) -> Self {
        self.filter_symbol_source = Some(value);
        self
    }
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin(mut self, value: Vec<String>) -> Self {
        self.filter_origin = Some(value);
        self
    }
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin_version(mut self, value: Vec<String>) -> Self {
        self.filter_origin_version = Some(value);
        self
    }
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub fn filter_filename(mut self, value: String) -> Self {
        self.filter_filename = Some(value);
        self
    }
    /// Filter by debug ID (single value). Supported for `react`.
    pub fn filter_debug_id(mut self, value: String) -> Self {
        self.filter_debug_id = Some(value);
        self
    }
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub fn filter_gnu_build_id(mut self, value: String) -> Self {
        self.filter_gnu_build_id = Some(value);
        self
    }
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub fn filter_go_build_id(mut self, value: String) -> Self {
        self.filter_go_build_id = Some(value);
        self
    }
    /// Filter by file hash (single value). Supported for `elf`.
    pub fn filter_file_hash(mut self, value: String) -> Self {
        self.filter_file_hash = Some(value);
        self
    }
}

/// GetRUMApplicationsOptionalParams is a struct for passing parameters to the method [`RUMAPI::get_rum_applications`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetRUMApplicationsOptionalParams {
    /// Only return applications for which RUM event processing is enabled (`true`) or not (`false`).
    pub filter_rum_enabled: Option<bool>,
    /// Only return applications for which Product Analytics is enabled (`true`) or not (`false`).
    pub filter_product_analytics_enabled: Option<bool>,
    /// Only return applications that run in error-focused mode (`true`) or not (`false`).
    pub filter_error_focused_mode_enabled: Option<bool>,
    /// Only return applications that have an SDK remote configuration (`true`) or not (`false`).
    pub filter_remote_config_enabled: Option<bool>,
    /// Only return applications with this RUM event processing state.
    pub filter_rum_event_processing_state: Option<crate::datadogV2::model::RUMEventProcessingState>,
    /// Only return applications with this Product Analytics retention state.
    pub filter_product_analytics_retention_state:
        Option<crate::datadogV2::model::RUMProductAnalyticsRetentionState>,
}

impl GetRUMApplicationsOptionalParams {
    /// Only return applications for which RUM event processing is enabled (`true`) or not (`false`).
    pub fn filter_rum_enabled(mut self, value: bool) -> Self {
        self.filter_rum_enabled = Some(value);
        self
    }
    /// Only return applications for which Product Analytics is enabled (`true`) or not (`false`).
    pub fn filter_product_analytics_enabled(mut self, value: bool) -> Self {
        self.filter_product_analytics_enabled = Some(value);
        self
    }
    /// Only return applications that run in error-focused mode (`true`) or not (`false`).
    pub fn filter_error_focused_mode_enabled(mut self, value: bool) -> Self {
        self.filter_error_focused_mode_enabled = Some(value);
        self
    }
    /// Only return applications that have an SDK remote configuration (`true`) or not (`false`).
    pub fn filter_remote_config_enabled(mut self, value: bool) -> Self {
        self.filter_remote_config_enabled = Some(value);
        self
    }
    /// Only return applications with this RUM event processing state.
    pub fn filter_rum_event_processing_state(
        mut self,
        value: crate::datadogV2::model::RUMEventProcessingState,
    ) -> Self {
        self.filter_rum_event_processing_state = Some(value);
        self
    }
    /// Only return applications with this Product Analytics retention state.
    pub fn filter_product_analytics_retention_state(
        mut self,
        value: crate::datadogV2::model::RUMProductAnalyticsRetentionState,
    ) -> Self {
        self.filter_product_analytics_retention_state = Some(value);
        self
    }
}

/// GetSourcemapsOptionalParams is a struct for passing parameters to the method [`RUMAPI::get_sourcemaps`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSourcemapsOptionalParams {
    /// The debug ID of the JavaScript source map, in UUID format. When provided,
    /// filename, service, and version are not required and are ignored.
    pub debug_id: Option<uuid::Uuid>,
    /// The path to the source map file. Required when `debug_id` is omitted.
    pub filename: Option<String>,
    /// The service name associated with the source map. Required when `debug_id` is omitted.
    pub service: Option<String>,
    /// The version of the service associated with the source map. Required when `debug_id` is omitted.
    pub version: Option<String>,
}

impl GetSourcemapsOptionalParams {
    /// The debug ID of the JavaScript source map, in UUID format. When provided,
    /// filename, service, and version are not required and are ignored.
    pub fn debug_id(mut self, value: uuid::Uuid) -> Self {
        self.debug_id = Some(value);
        self
    }
    /// The path to the source map file. Required when `debug_id` is omitted.
    pub fn filename(mut self, value: String) -> Self {
        self.filename = Some(value);
        self
    }
    /// The service name associated with the source map. Required when `debug_id` is omitted.
    pub fn service(mut self, value: String) -> Self {
        self.service = Some(value);
        self
    }
    /// The version of the service associated with the source map. Required when `debug_id` is omitted.
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
}

/// ListRUMEventsOptionalParams is a struct for passing parameters to the method [`RUMAPI::list_rum_events`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListRUMEventsOptionalParams {
    /// Search query following the [RUM search syntax](<https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>). Defaults to `*`.
    pub filter_query: Option<String>,
    /// Minimum time for requested events, inclusive. Accepts date math (for example `now-15m`), an ISO 8601 date, or a timestamp in milliseconds. Defaults to `now-15m`.
    pub filter_from: Option<String>,
    /// Maximum time for requested events. Accepts the same formats as `filter[from]`. Defaults to `now`.
    pub filter_to: Option<String>,
    /// Order of events in results, by event timestamp.
    pub sort: Option<crate::datadogV2::model::RUMSort>,
    /// Cursor to get the next page of results, taken from `meta.page.after` or `links.next` of the previous response. Use it with the same other parameters.
    pub page_cursor: Option<String>,
    /// Maximum number of events in the response. Between 1 and 1000.
    pub page_limit: Option<i32>,
}

impl ListRUMEventsOptionalParams {
    /// Search query following the [RUM search syntax](<https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>). Defaults to `*`.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Minimum time for requested events, inclusive. Accepts date math (for example `now-15m`), an ISO 8601 date, or a timestamp in milliseconds. Defaults to `now-15m`.
    pub fn filter_from(mut self, value: String) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Maximum time for requested events. Accepts the same formats as `filter[from]`. Defaults to `now`.
    pub fn filter_to(mut self, value: String) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Order of events in results, by event timestamp.
    pub fn sort(mut self, value: crate::datadogV2::model::RUMSort) -> Self {
        self.sort = Some(value);
        self
    }
    /// Cursor to get the next page of results, taken from `meta.page.after` or `links.next` of the previous response. Use it with the same other parameters.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of events in the response. Between 1 and 1000.
    pub fn page_limit(mut self, value: i32) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListSourcemapsOptionalParams is a struct for passing parameters to the method [`RUMAPI::list_sourcemaps`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSourcemapsOptionalParams {
    /// Set to `debug_id` to browse JavaScript source maps indexed by debug ID.
    /// Only supported for `mapkind=js`. Omit for service/version searches or a
    /// specific `filter[debug_id]` lookup. In debug-ID browse mode, service,
    /// version, and filename filters are not supported.
    pub search_by: Option<crate::datadogV2::model::SourcemapSearchBy>,
    /// The type of source map. Defaults to `js`.
    pub mapkind: Option<crate::datadogV2::model::SourcemapMapKind>,
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub symbol_type: Option<crate::datadogV2::model::SourcemapSymbolType>,
    /// Cursor for the next page of a JavaScript listing. Use the value from
    /// `meta.page.next_cursor` and keep the same search mode and filters.
    /// Omit on the first request. Not supported for other map kinds or for
    /// a specific `filter[debug_id]` lookup without `search_by=debug_id`.
    pub page_after: Option<String>,
    /// The number of results per page. Defaults to 100. Must be at least 1; values above 1000 are capped at 1000.
    pub page_size: Option<i64>,
    /// Legacy page number, starting from 1. Prefer `page[after]` for JavaScript
    /// listings. Not supported with `search_by=debug_id`. Other map kinds
    /// default to page 1 when pagination parameters are omitted.
    pub page_number: Option<i64>,
    /// Filter by service names (multiple values allowed). Required for
    /// `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`. Also required for `js` unless
    /// searching by `filter[debug_id]` or browsing with `search_by=debug_id`.
    pub filter_service: Option<Vec<String>>,
    /// Filter by version values (multiple values allowed). Required for
    /// `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`. Also required for `js` unless
    /// searching by `filter[debug_id]` or browsing with `search_by=debug_id`.
    pub filter_version: Option<Vec<String>>,
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub filter_variant: Option<Vec<String>>,
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub filter_id: Option<Vec<String>>,
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub filter_build_id: Option<Vec<String>>,
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub filter_uuid: Option<Vec<String>>,
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub filter_platform: Option<Vec<String>>,
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub filter_build_number: Option<Vec<String>>,
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub filter_bundle_name: Option<Vec<String>>,
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub filter_arch: Option<Vec<String>>,
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub filter_symbol_source: Option<Vec<String>>,
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub filter_origin: Option<Vec<String>>,
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub filter_origin_version: Option<Vec<String>>,
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub filter_filename: Option<String>,
    /// Filter by a single debug ID in UUID format. Supported for `js` and `react`.
    /// For `js`, the lookup returns at most one result and does not require
    /// service/version filters. For `react`, service/version filters remain required.
    pub filter_debug_id: Option<uuid::Uuid>,
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub filter_gnu_build_id: Option<String>,
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub filter_go_build_id: Option<String>,
    /// Filter by file hash (single value). Supported for `elf`.
    pub filter_file_hash: Option<String>,
}

impl ListSourcemapsOptionalParams {
    /// Set to `debug_id` to browse JavaScript source maps indexed by debug ID.
    /// Only supported for `mapkind=js`. Omit for service/version searches or a
    /// specific `filter[debug_id]` lookup. In debug-ID browse mode, service,
    /// version, and filename filters are not supported.
    pub fn search_by(mut self, value: crate::datadogV2::model::SourcemapSearchBy) -> Self {
        self.search_by = Some(value);
        self
    }
    /// The type of source map. Defaults to `js`.
    pub fn mapkind(mut self, value: crate::datadogV2::model::SourcemapMapKind) -> Self {
        self.mapkind = Some(value);
        self
    }
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub fn symbol_type(mut self, value: crate::datadogV2::model::SourcemapSymbolType) -> Self {
        self.symbol_type = Some(value);
        self
    }
    /// Cursor for the next page of a JavaScript listing. Use the value from
    /// `meta.page.next_cursor` and keep the same search mode and filters.
    /// Omit on the first request. Not supported for other map kinds or for
    /// a specific `filter[debug_id]` lookup without `search_by=debug_id`.
    pub fn page_after(mut self, value: String) -> Self {
        self.page_after = Some(value);
        self
    }
    /// The number of results per page. Defaults to 100. Must be at least 1; values above 1000 are capped at 1000.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Legacy page number, starting from 1. Prefer `page[after]` for JavaScript
    /// listings. Not supported with `search_by=debug_id`. Other map kinds
    /// default to page 1 when pagination parameters are omitted.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Filter by service names (multiple values allowed). Required for
    /// `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`. Also required for `js` unless
    /// searching by `filter[debug_id]` or browsing with `search_by=debug_id`.
    pub fn filter_service(mut self, value: Vec<String>) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Filter by version values (multiple values allowed). Required for
    /// `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`. Also required for `js` unless
    /// searching by `filter[debug_id]` or browsing with `search_by=debug_id`.
    pub fn filter_version(mut self, value: Vec<String>) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub fn filter_variant(mut self, value: Vec<String>) -> Self {
        self.filter_variant = Some(value);
        self
    }
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub fn filter_id(mut self, value: Vec<String>) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub fn filter_build_id(mut self, value: Vec<String>) -> Self {
        self.filter_build_id = Some(value);
        self
    }
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub fn filter_uuid(mut self, value: Vec<String>) -> Self {
        self.filter_uuid = Some(value);
        self
    }
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub fn filter_platform(mut self, value: Vec<String>) -> Self {
        self.filter_platform = Some(value);
        self
    }
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub fn filter_build_number(mut self, value: Vec<String>) -> Self {
        self.filter_build_number = Some(value);
        self
    }
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub fn filter_bundle_name(mut self, value: Vec<String>) -> Self {
        self.filter_bundle_name = Some(value);
        self
    }
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub fn filter_arch(mut self, value: Vec<String>) -> Self {
        self.filter_arch = Some(value);
        self
    }
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub fn filter_symbol_source(mut self, value: Vec<String>) -> Self {
        self.filter_symbol_source = Some(value);
        self
    }
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin(mut self, value: Vec<String>) -> Self {
        self.filter_origin = Some(value);
        self
    }
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin_version(mut self, value: Vec<String>) -> Self {
        self.filter_origin_version = Some(value);
        self
    }
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub fn filter_filename(mut self, value: String) -> Self {
        self.filter_filename = Some(value);
        self
    }
    /// Filter by a single debug ID in UUID format. Supported for `js` and `react`.
    /// For `js`, the lookup returns at most one result and does not require
    /// service/version filters. For `react`, service/version filters remain required.
    pub fn filter_debug_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_debug_id = Some(value);
        self
    }
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub fn filter_gnu_build_id(mut self, value: String) -> Self {
        self.filter_gnu_build_id = Some(value);
        self
    }
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub fn filter_go_build_id(mut self, value: String) -> Self {
        self.filter_go_build_id = Some(value);
        self
    }
    /// Filter by file hash (single value). Supported for `elf`.
    pub fn filter_file_hash(mut self, value: String) -> Self {
        self.filter_file_hash = Some(value);
        self
    }
}

/// RestoreSourcemapsOptionalParams is a struct for passing parameters to the method [`RUMAPI::restore_sourcemaps`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct RestoreSourcemapsOptionalParams {
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub symbol_type: Option<crate::datadogV2::model::SourcemapSymbolType>,
    /// Filter by service names (multiple values allowed). Required for
    /// `js`, `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`.
    pub filter_service: Option<Vec<String>>,
    /// Filter by version values (multiple values allowed, maximum 10).
    /// Required for `js`, `jvm`, `react`, and `flutter` map kinds, and for
    /// `wasm` with `symbol_type=sourcemap`.
    pub filter_version: Option<Vec<String>>,
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub filter_variant: Option<Vec<String>>,
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub filter_id: Option<Vec<String>>,
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub filter_build_id: Option<Vec<String>>,
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub filter_uuid: Option<Vec<String>>,
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub filter_platform: Option<Vec<String>>,
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub filter_build_number: Option<Vec<String>>,
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub filter_bundle_name: Option<Vec<String>>,
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub filter_arch: Option<Vec<String>>,
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub filter_symbol_source: Option<Vec<String>>,
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub filter_origin: Option<Vec<String>>,
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub filter_origin_version: Option<Vec<String>>,
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub filter_filename: Option<String>,
    /// Filter by debug ID (single value). Supported for `react`.
    pub filter_debug_id: Option<String>,
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub filter_gnu_build_id: Option<String>,
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub filter_go_build_id: Option<String>,
    /// Filter by file hash (single value). Supported for `elf`.
    pub filter_file_hash: Option<String>,
}

impl RestoreSourcemapsOptionalParams {
    /// WASM symbol representation. Only supported for `mapkind=wasm`.
    /// Defaults to `dwarf`, which requires `filter[build_id]`. `sourcemap`
    /// requires `filter[service]` and `filter[version]`.
    pub fn symbol_type(mut self, value: crate::datadogV2::model::SourcemapSymbolType) -> Self {
        self.symbol_type = Some(value);
        self
    }
    /// Filter by service names (multiple values allowed). Required for
    /// `js`, `jvm`, `react`, and `flutter` map kinds, and for `wasm` with
    /// `symbol_type=sourcemap`.
    pub fn filter_service(mut self, value: Vec<String>) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Filter by version values (multiple values allowed, maximum 10).
    /// Required for `js`, `jvm`, `react`, and `flutter` map kinds, and for
    /// `wasm` with `symbol_type=sourcemap`.
    pub fn filter_version(mut self, value: Vec<String>) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Filter by variant values (multiple values allowed). Supported for `jvm`.
    pub fn filter_variant(mut self, value: Vec<String>) -> Self {
        self.filter_variant = Some(value);
        self
    }
    /// Filter by source map ID values (multiple values allowed). Supported for all map kinds.
    pub fn filter_id(mut self, value: Vec<String>) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Filter by build ID values (multiple values allowed). Supported for `jvm`,
    /// `ndk`, `il2cpp`, `wasm`, and `portable_pdb`. Required for `wasm` with
    /// `symbol_type=dwarf`.
    pub fn filter_build_id(mut self, value: Vec<String>) -> Self {
        self.filter_build_id = Some(value);
        self
    }
    /// Filter by UUID values (multiple values allowed). Supported for `ios`.
    pub fn filter_uuid(mut self, value: Vec<String>) -> Self {
        self.filter_uuid = Some(value);
        self
    }
    /// Filter by platform values (multiple values allowed). Supported for `react`.
    pub fn filter_platform(mut self, value: Vec<String>) -> Self {
        self.filter_platform = Some(value);
        self
    }
    /// Filter by build number values (multiple values allowed). Supported for `react`.
    pub fn filter_build_number(mut self, value: Vec<String>) -> Self {
        self.filter_build_number = Some(value);
        self
    }
    /// Filter by bundle name values (multiple values allowed). Supported for `react`.
    pub fn filter_bundle_name(mut self, value: Vec<String>) -> Self {
        self.filter_bundle_name = Some(value);
        self
    }
    /// Filter by architecture values (multiple values allowed). Supported
    /// for `flutter`, `elf`, and `ndk`.
    pub fn filter_arch(mut self, value: Vec<String>) -> Self {
        self.filter_arch = Some(value);
        self
    }
    /// Filter by symbol source values (multiple values allowed). Supported for `elf`.
    pub fn filter_symbol_source(mut self, value: Vec<String>) -> Self {
        self.filter_symbol_source = Some(value);
        self
    }
    /// Filter by origin values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin(mut self, value: Vec<String>) -> Self {
        self.filter_origin = Some(value);
        self
    }
    /// Filter by origin version values (multiple values allowed). Supported for `elf`.
    pub fn filter_origin_version(mut self, value: Vec<String>) -> Self {
        self.filter_origin_version = Some(value);
        self
    }
    /// Filter by filename (single value). Supported for `js`, `elf`, `ndk`, `wasm`, and `portable_pdb`.
    pub fn filter_filename(mut self, value: String) -> Self {
        self.filter_filename = Some(value);
        self
    }
    /// Filter by debug ID (single value). Supported for `react`.
    pub fn filter_debug_id(mut self, value: String) -> Self {
        self.filter_debug_id = Some(value);
        self
    }
    /// Filter by GNU build ID (single value). Supported for `elf`.
    pub fn filter_gnu_build_id(mut self, value: String) -> Self {
        self.filter_gnu_build_id = Some(value);
        self
    }
    /// Filter by Go build ID (single value). Supported for `elf`.
    pub fn filter_go_build_id(mut self, value: String) -> Self {
        self.filter_go_build_id = Some(value);
        self
    }
    /// Filter by file hash (single value). Supported for `elf`.
    pub fn filter_file_hash(mut self, value: String) -> Self {
        self.filter_file_hash = Some(value);
        self
    }
}

/// AggregateRUMEventsError is a struct for typed errors of method [`RUMAPI::aggregate_rum_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AggregateRUMEventsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// AggregateRUMTimeseriesError is a struct for typed errors of method [`RUMAPI::aggregate_rum_timeseries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AggregateRUMTimeseriesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateRUMApplicationError is a struct for typed errors of method [`RUMAPI::create_rum_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateRUMApplicationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteRUMApplicationError is a struct for typed errors of method [`RUMAPI::delete_rum_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteRUMApplicationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSourcemapsError is a struct for typed errors of method [`RUMAPI::delete_sourcemaps`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSourcemapsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetRUMApplicationError is a struct for typed errors of method [`RUMAPI::get_rum_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetRUMApplicationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetRUMApplicationsError is a struct for typed errors of method [`RUMAPI::get_rum_applications`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetRUMApplicationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetRUMGeoIPProcessingError is a struct for typed errors of method [`RUMAPI::get_rum_geo_ip_processing`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetRUMGeoIPProcessingError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetServiceRepositoryInfoError is a struct for typed errors of method [`RUMAPI::get_service_repository_info`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetServiceRepositoryInfoError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSourcemapsError is a struct for typed errors of method [`RUMAPI::get_sourcemaps`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSourcemapsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListRUMEventsError is a struct for typed errors of method [`RUMAPI::list_rum_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListRUMEventsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSourcemapsError is a struct for typed errors of method [`RUMAPI::list_sourcemaps`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSourcemapsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// QueryRUMTimeseriesError is a struct for typed errors of method [`RUMAPI::query_rum_timeseries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QueryRUMTimeseriesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RestoreSourcemapsError is a struct for typed errors of method [`RUMAPI::restore_sourcemaps`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RestoreSourcemapsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchRUMEventsError is a struct for typed errors of method [`RUMAPI::search_rum_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchRUMEventsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateRUMApplicationError is a struct for typed errors of method [`RUMAPI::update_rum_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateRUMApplicationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateRUMGeoIPProcessingError is a struct for typed errors of method [`RUMAPI::update_rum_geo_ip_processing`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateRUMGeoIPProcessingError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage your Real User Monitoring (RUM) applications, and search or aggregate your RUM events over HTTP. See the [RUM & Session Replay page](<https://docs.datadoghq.com/real_user_monitoring/>) for more information.
#[derive(Debug, Clone)]
pub struct RUMAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for RUMAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl RUMAPI {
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

    /// Aggregate RUM events into buckets of computed metrics and timeseries. Use this endpoint for counts, percentiles, top-N breakdowns, and timeseries. To read individual events, use `SearchRUMEvents` or `ListRUMEvents`.
    ///
    /// `filter` selects the events with the [RUM search syntax][1] and a time range (`from` and `to` accept date math such as `now-15m`, ISO 8601 dates, and timestamps in milliseconds). Each `compute` rule produces one value (`type: total`) or one list of time points (`type: timeseries`) per bucket, keyed `c0`, `c1`, and so on, in the response. Each `group_by` rule splits the events into buckets by a facet, returned in `by`. Use `histogram` on a numeric facet to bucket it by ranges.
    ///
    /// [1]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn aggregate_rum_events(
        &self,
        body: crate::datadogV2::model::RUMAggregateRequest,
    ) -> Result<
        crate::datadogV2::model::RUMAnalyticsAggregateResponse,
        datadog::Error<AggregateRUMEventsError>,
    > {
        match self.aggregate_rum_events_with_http_info(body).await {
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

    /// Aggregate RUM events into buckets of computed metrics and timeseries. Use this endpoint for counts, percentiles, top-N breakdowns, and timeseries. To read individual events, use `SearchRUMEvents` or `ListRUMEvents`.
    ///
    /// `filter` selects the events with the [RUM search syntax][1] and a time range (`from` and `to` accept date math such as `now-15m`, ISO 8601 dates, and timestamps in milliseconds). Each `compute` rule produces one value (`type: total`) or one list of time points (`type: timeseries`) per bucket, keyed `c0`, `c1`, and so on, in the response. Each `group_by` rule splits the events into buckets by a facet, returned in `by`. Use `histogram` on a numeric facet to bucket it by ranges.
    ///
    /// [1]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn aggregate_rum_events_with_http_info(
        &self,
        body: crate::datadogV2::model::RUMAggregateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMAnalyticsAggregateResponse>,
        datadog::Error<AggregateRUMEventsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.aggregate_rum_events";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/analytics/aggregate",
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
            match serde_json::from_str::<crate::datadogV2::model::RUMAnalyticsAggregateResponse>(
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
            let local_entity: Option<AggregateRUMEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Compute min, max, avg, and sum over samples for the requested RUM Performance Timeseries signal from one
    /// RUM application and session within an inclusive time window.
    ///
    /// The count is the number of included timestamps. Empty columns have null aggregation values. Invalid stored
    /// events and batches with incompatible value columns are skipped. If no valid events match, the result is
    /// empty. Duplicate timestamps are retained. Permission checks may return legacy string errors in the `errors`
    /// array.
    pub async fn aggregate_rum_timeseries(
        &self,
        session_id: uuid::Uuid,
        application_id: uuid::Uuid,
        timeseries_name: crate::datadogV2::model::RUMTimeseriesName,
        from: i64,
        to: i64,
        aggregations: Vec<crate::datadogV2::model::RUMTimeseriesAggregation>,
    ) -> Result<
        crate::datadogV2::model::RUMTimeseriesAggregateResponse,
        datadog::Error<AggregateRUMTimeseriesError>,
    > {
        match self
            .aggregate_rum_timeseries_with_http_info(
                session_id,
                application_id,
                timeseries_name,
                from,
                to,
                aggregations,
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

    /// Compute min, max, avg, and sum over samples for the requested RUM Performance Timeseries signal from one
    /// RUM application and session within an inclusive time window.
    ///
    /// The count is the number of included timestamps. Empty columns have null aggregation values. Invalid stored
    /// events and batches with incompatible value columns are skipped. If no valid events match, the result is
    /// empty. Duplicate timestamps are retained. Permission checks may return legacy string errors in the `errors`
    /// array.
    pub async fn aggregate_rum_timeseries_with_http_info(
        &self,
        session_id: uuid::Uuid,
        application_id: uuid::Uuid,
        timeseries_name: crate::datadogV2::model::RUMTimeseriesName,
        from: i64,
        to: i64,
        aggregations: Vec<crate::datadogV2::model::RUMTimeseriesAggregation>,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMTimeseriesAggregateResponse>,
        datadog::Error<AggregateRUMTimeseriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.aggregate_rum_timeseries";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/query/timeseries/aggregate",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("session_id", &session_id.to_string())]);
        local_req_builder =
            local_req_builder.query(&[("application_id", &application_id.to_string())]);
        local_req_builder =
            local_req_builder.query(&[("timeseries_name", &timeseries_name.to_string())]);
        local_req_builder = local_req_builder.query(&[("from", &from.to_string())]);
        local_req_builder = local_req_builder.query(&[("to", &to.to_string())]);
        local_req_builder = local_req_builder.query(&[(
            "aggregations",
            &aggregations
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<String>>()
                .join(",")
                .to_string(),
        )]);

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
            match serde_json::from_str::<crate::datadogV2::model::RUMTimeseriesAggregateResponse>(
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
            let local_entity: Option<AggregateRUMTimeseriesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a RUM application in your organization.
    /// The application ID is generated by Datadog and returned in `data.attributes.application_id`. A client token is created with the application and returned in `data.attributes.client_token`. Use both to initialize the RUM SDK.
    /// The application is created with the default retention filters unless `create_default_retention_filters` is `false`.
    pub async fn create_rum_application(
        &self,
        body: crate::datadogV2::model::RUMApplicationCreateRequest,
    ) -> Result<
        crate::datadogV2::model::RUMApplicationResponse,
        datadog::Error<CreateRUMApplicationError>,
    > {
        match self.create_rum_application_with_http_info(body).await {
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

    /// Create a RUM application in your organization.
    /// The application ID is generated by Datadog and returned in `data.attributes.application_id`. A client token is created with the application and returned in `data.attributes.client_token`. Use both to initialize the RUM SDK.
    /// The application is created with the default retention filters unless `create_default_retention_filters` is `false`.
    pub async fn create_rum_application_with_http_info(
        &self,
        body: crate::datadogV2::model::RUMApplicationCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMApplicationResponse>,
        datadog::Error<CreateRUMApplicationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_rum_application";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications",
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
            match serde_json::from_str::<crate::datadogV2::model::RUMApplicationResponse>(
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
            let local_entity: Option<CreateRUMApplicationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete an existing RUM application in your organization.
    /// The application is disabled and its client token is revoked, so the RUM SDK stops sending events for it. The application cannot be re-enabled through the API, and its application ID cannot be reused.
    /// Deleting an application with Product Analytics enabled requires the `product_analytics_apps_write` permission.
    pub async fn delete_rum_application(
        &self,
        id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteRUMApplicationError>> {
        match self.delete_rum_application_with_http_info(id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete an existing RUM application in your organization.
    /// The application is disabled and its client token is revoked, so the RUM SDK stops sending events for it. The application cannot be re-enabled through the API, and its application ID cannot be reused.
    /// Deleting an application with Product Analytics enabled requires the `product_analytics_apps_write` permission.
    pub async fn delete_rum_application_with_http_info(
        &self,
        id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteRUMApplicationError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_rum_application";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
            let local_entity: Option<DeleteRUMApplicationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes source maps matching the specified filter criteria. Supports
    /// dry-run mode to preview which source maps would be deleted without
    /// performing the actual deletion.
    pub async fn delete_sourcemaps(
        &self,
        mapkind: crate::datadogV2::model::SourcemapMapKind,
        dry_run: bool,
        params: DeleteSourcemapsOptionalParams,
    ) -> Result<crate::datadogV2::model::SourcemapsResponse, datadog::Error<DeleteSourcemapsError>>
    {
        match self
            .delete_sourcemaps_with_http_info(mapkind, dry_run, params)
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

    /// Deletes source maps matching the specified filter criteria. Supports
    /// dry-run mode to preview which source maps would be deleted without
    /// performing the actual deletion.
    pub async fn delete_sourcemaps_with_http_info(
        &self,
        mapkind: crate::datadogV2::model::SourcemapMapKind,
        dry_run: bool,
        params: DeleteSourcemapsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SourcemapsResponse>,
        datadog::Error<DeleteSourcemapsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_sourcemaps";

        // unbox and build optional parameters
        let symbol_type = params.symbol_type;
        let filter_service = params.filter_service;
        let filter_version = params.filter_version;
        let filter_variant = params.filter_variant;
        let filter_id = params.filter_id;
        let filter_build_id = params.filter_build_id;
        let filter_uuid = params.filter_uuid;
        let filter_platform = params.filter_platform;
        let filter_build_number = params.filter_build_number;
        let filter_bundle_name = params.filter_bundle_name;
        let filter_arch = params.filter_arch;
        let filter_symbol_source = params.filter_symbol_source;
        let filter_origin = params.filter_origin;
        let filter_origin_version = params.filter_origin_version;
        let filter_filename = params.filter_filename;
        let filter_debug_id = params.filter_debug_id;
        let filter_gnu_build_id = params.filter_gnu_build_id;
        let filter_go_build_id = params.filter_go_build_id;
        let filter_file_hash = params.filter_file_hash;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/sourcemaps",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("mapkind", &mapkind.to_string())]);
        local_req_builder = local_req_builder.query(&[("dry_run", &dry_run.to_string())]);
        if let Some(ref local_query_param) = symbol_type {
            local_req_builder =
                local_req_builder.query(&[("symbol_type", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_service {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[service]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[version]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_variant {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[variant]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_id {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_uuid {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[uuid]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_platform {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[platform]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_number {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_number]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_bundle_name {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[bundle_name]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_arch {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[arch]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_symbol_source {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[symbol_source]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin_version]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_filename {
            local_req_builder =
                local_req_builder.query(&[("filter[filename]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_debug_id {
            local_req_builder =
                local_req_builder.query(&[("filter[debug_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gnu_build_id {
            local_req_builder = local_req_builder
                .query(&[("filter[gnu_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_go_build_id {
            local_req_builder =
                local_req_builder.query(&[("filter[go_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_file_hash {
            local_req_builder =
                local_req_builder.query(&[("filter[file_hash]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SourcemapsResponse>(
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
            let local_entity: Option<DeleteSourcemapsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the RUM application with the given ID in your organization.
    /// Unlike `GetRUMApplications`, the response includes the `client_token` used to initialize the RUM SDK.
    pub async fn get_rum_application(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::RUMApplicationResponse,
        datadog::Error<GetRUMApplicationError>,
    > {
        match self.get_rum_application_with_http_info(id).await {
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

    /// Get the RUM application with the given ID in your organization.
    /// Unlike `GetRUMApplications`, the response includes the `client_token` used to initialize the RUM SDK.
    pub async fn get_rum_application_with_http_info(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMApplicationResponse>,
        datadog::Error<GetRUMApplicationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_rum_application";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::RUMApplicationResponse>(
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
            let local_entity: Option<GetRUMApplicationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the enabled RUM applications of your organization. Applications deleted with `DeleteRUMApplication` are not returned.
    /// The response is not paginated and does not include the `client_token`. Use `GetRUMApplication` to retrieve it.
    /// Use the `application_id` of an item as the `id` path parameter of the other application operations, and as `@application.id` in RUM event queries.
    pub async fn get_rum_applications(
        &self,
        params: GetRUMApplicationsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::RUMApplicationsResponse,
        datadog::Error<GetRUMApplicationsError>,
    > {
        match self.get_rum_applications_with_http_info(params).await {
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

    /// List the enabled RUM applications of your organization. Applications deleted with `DeleteRUMApplication` are not returned.
    /// The response is not paginated and does not include the `client_token`. Use `GetRUMApplication` to retrieve it.
    /// Use the `application_id` of an item as the `id` path parameter of the other application operations, and as `@application.id` in RUM event queries.
    pub async fn get_rum_applications_with_http_info(
        &self,
        params: GetRUMApplicationsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMApplicationsResponse>,
        datadog::Error<GetRUMApplicationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_rum_applications";

        // unbox and build optional parameters
        let filter_rum_enabled = params.filter_rum_enabled;
        let filter_product_analytics_enabled = params.filter_product_analytics_enabled;
        let filter_error_focused_mode_enabled = params.filter_error_focused_mode_enabled;
        let filter_remote_config_enabled = params.filter_remote_config_enabled;
        let filter_rum_event_processing_state = params.filter_rum_event_processing_state;
        let filter_product_analytics_retention_state =
            params.filter_product_analytics_retention_state;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_rum_enabled {
            local_req_builder =
                local_req_builder.query(&[("filter[rum_enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_product_analytics_enabled {
            local_req_builder = local_req_builder.query(&[(
                "filter[product_analytics_enabled]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_error_focused_mode_enabled {
            local_req_builder = local_req_builder.query(&[(
                "filter[error_focused_mode_enabled]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_remote_config_enabled {
            local_req_builder = local_req_builder.query(&[(
                "filter[remote_config_enabled]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_rum_event_processing_state {
            local_req_builder = local_req_builder.query(&[(
                "filter[rum_event_processing_state]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_product_analytics_retention_state {
            local_req_builder = local_req_builder.query(&[(
                "filter[product_analytics_retention_state]",
                &local_query_param.to_string(),
            )]);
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
            match serde_json::from_str::<crate::datadogV2::model::RUMApplicationsResponse>(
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
            let local_entity: Option<GetRUMApplicationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the GeoIP processing configuration of a RUM application, which controls whether the client IP and the geolocation attributes derived from it are removed from collected events.
    pub async fn get_rum_geo_ip_processing(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::RUMGeoIPProcessingResponse,
        datadog::Error<GetRUMGeoIPProcessingError>,
    > {
        match self.get_rum_geo_ip_processing_with_http_info(app_id).await {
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

    /// Get the GeoIP processing configuration of a RUM application, which controls whether the client IP and the geolocation attributes derived from it are removed from collected events.
    pub async fn get_rum_geo_ip_processing_with_http_info(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMGeoIPProcessingResponse>,
        datadog::Error<GetRUMGeoIPProcessingError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_rum_geo_ip_processing";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications/{app_id}/geoip_processing",
            local_configuration.get_operation_host(local_operation_id),
            app_id = datadog::urlencode(app_id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::RUMGeoIPProcessingResponse>(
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
            let local_entity: Option<GetRUMGeoIPProcessingError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the repository URL and commit SHA associated with a debug ID or a given service and version.
    /// Provide either `debug_id`, or both `service` and `version`. When `debug_id` is set, it takes precedence.
    pub async fn get_service_repository_info(
        &self,
        body: crate::datadogV2::model::ServiceRepositoryInfoRequest,
    ) -> Result<
        crate::datadogV2::model::ServiceRepositoryInfoResponse,
        datadog::Error<GetServiceRepositoryInfoError>,
    > {
        match self.get_service_repository_info_with_http_info(body).await {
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

    /// Returns the repository URL and commit SHA associated with a debug ID or a given service and version.
    /// Provide either `debug_id`, or both `service` and `version`. When `debug_id` is set, it takes precedence.
    pub async fn get_service_repository_info_with_http_info(
        &self,
        body: crate::datadogV2::model::ServiceRepositoryInfoRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ServiceRepositoryInfoResponse>,
        datadog::Error<GetServiceRepositoryInfoError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_service_repository_info";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/sourcemaps/service_repository_info",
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
            match serde_json::from_str::<crate::datadogV2::model::ServiceRepositoryInfoResponse>(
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
            let local_entity: Option<GetServiceRepositoryInfoError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieves the content of a specific JavaScript source map file. Provide either
    /// `debug_id` with a UUID, or all three of `filename`, `service`, and `version`.
    /// When `debug_id` is provided, filename, service, and version are not required
    /// and are ignored.
    ///
    /// **Examples:** the following commands use the US1 API host. Replace the host
    /// with the API host for your site, and the filename, service, version, and
    /// debug ID with values from your organization. Use `--get` so curl sends the
    /// parameters in the query string.
    ///
    /// **1. Retrieve a source map by debug ID**
    ///
    /// Provide `debug_id` with a UUID. No filename, service, or version is required.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "debug_id=00000000-0000-4000-8000-000000000001"
    /// ```
    ///
    /// **2. Retrieve a source map by service and version**
    ///
    /// Provide `filename` together with `service` and `version`.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "filename=js/bundle.min.js.map" \
    ///   --data-urlencode "service=my-web-service" \
    ///   --data-urlencode "version=1.0.0"
    /// ```
    pub async fn get_sourcemaps(
        &self,
        params: GetSourcemapsOptionalParams,
    ) -> Result<crate::datadogV2::model::SourcemapFileResponse, datadog::Error<GetSourcemapsError>>
    {
        match self.get_sourcemaps_with_http_info(params).await {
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

    /// Retrieves the content of a specific JavaScript source map file. Provide either
    /// `debug_id` with a UUID, or all three of `filename`, `service`, and `version`.
    /// When `debug_id` is provided, filename, service, and version are not required
    /// and are ignored.
    ///
    /// **Examples:** the following commands use the US1 API host. Replace the host
    /// with the API host for your site, and the filename, service, version, and
    /// debug ID with values from your organization. Use `--get` so curl sends the
    /// parameters in the query string.
    ///
    /// **1. Retrieve a source map by debug ID**
    ///
    /// Provide `debug_id` with a UUID. No filename, service, or version is required.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "debug_id=00000000-0000-4000-8000-000000000001"
    /// ```
    ///
    /// **2. Retrieve a source map by service and version**
    ///
    /// Provide `filename` together with `service` and `version`.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "filename=js/bundle.min.js.map" \
    ///   --data-urlencode "service=my-web-service" \
    ///   --data-urlencode "version=1.0.0"
    /// ```
    pub async fn get_sourcemaps_with_http_info(
        &self,
        params: GetSourcemapsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SourcemapFileResponse>,
        datadog::Error<GetSourcemapsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_sourcemaps";

        // unbox and build optional parameters
        let debug_id = params.debug_id;
        let filename = params.filename;
        let service = params.service;
        let version = params.version;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/sourcemaps",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = debug_id {
            local_req_builder =
                local_req_builder.query(&[("debug_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filename {
            local_req_builder =
                local_req_builder.query(&[("filename", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = service {
            local_req_builder =
                local_req_builder.query(&[("service", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = version {
            local_req_builder =
                local_req_builder.query(&[("version", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SourcemapFileResponse>(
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
            let local_entity: Option<GetSourcemapsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the RUM events that match a RUM search query within a time range. Use this endpoint to see your latest RUM events with a simple query. For long filters, use `SearchRUMEvents`. To compute counts, percentiles, or timeseries, use `AggregateRUMEvents`.
    ///
    /// The query follows the [RUM search syntax][2]. Without `filter[from]` and `filter[to]`, the endpoint searches the last 15 minutes.
    ///
    /// [Results are paginated][1]: `page[limit]` is at most 1000 (default 10). When more results are available, the response contains `meta.page.after` and `links.next`. Request `links.next`, or send `meta.page.after` as `page[cursor]` with the same other parameters, and repeat until they are absent.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    /// [2]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn list_rum_events(
        &self,
        params: ListRUMEventsOptionalParams,
    ) -> Result<crate::datadogV2::model::RUMEventsResponse, datadog::Error<ListRUMEventsError>>
    {
        match self.list_rum_events_with_http_info(params).await {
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

    pub fn list_rum_events_with_pagination(
        &self,
        mut params: ListRUMEventsOptionalParams,
    ) -> impl Stream<
        Item = Result<crate::datadogV2::model::RUMEvent, datadog::Error<ListRUMEventsError>>,
    > + '_ {
        try_stream! {
            let mut page_size: i32 = 10;
            if params.page_limit.is_none() {
                params.page_limit = Some(page_size);
            } else {
                page_size = params.page_limit.unwrap().clone();
            }
            loop {
                let resp = self.list_rum_events(params.clone()).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(meta) = resp.meta else { break };
                let Some(page) = meta.page else { break };
                let Some(after) = page.after else { break };

                params.page_cursor = Some(after);
            }
        }
    }

    /// Returns the RUM events that match a RUM search query within a time range. Use this endpoint to see your latest RUM events with a simple query. For long filters, use `SearchRUMEvents`. To compute counts, percentiles, or timeseries, use `AggregateRUMEvents`.
    ///
    /// The query follows the [RUM search syntax][2]. Without `filter[from]` and `filter[to]`, the endpoint searches the last 15 minutes.
    ///
    /// [Results are paginated][1]: `page[limit]` is at most 1000 (default 10). When more results are available, the response contains `meta.page.after` and `links.next`. Request `links.next`, or send `meta.page.after` as `page[cursor]` with the same other parameters, and repeat until they are absent.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    /// [2]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn list_rum_events_with_http_info(
        &self,
        params: ListRUMEventsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMEventsResponse>,
        datadog::Error<ListRUMEventsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_rum_events";

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let sort = params.sort;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/events",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_from {
            local_req_builder =
                local_req_builder.query(&[("filter[from]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder =
                local_req_builder.query(&[("filter[to]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::RUMEventsResponse>(&local_content)
            {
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
            let local_entity: Option<ListRUMEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieves a paginated list of source maps. Send filters as query parameters,
    /// not in a JSON request body. `mapkind` defaults to `js`.
    ///
    /// For JavaScript source maps, choose one of the three request shapes below.
    ///
    /// **Examples:** the following commands use the US1 API host. Replace the host with
    /// the API host for your site, and the service, version, debug ID, and cursor with
    /// values from your organization. Use `--get` so curl sends the filters in the query
    /// string; `-X GET` with `--data-urlencode` sends them in the request body instead.
    ///
    /// **1. List by service and version**
    ///
    /// Provide both `filter[service]` and `filter[version]` to search source maps
    /// indexed by service and version. Omit `search_by`.
    ///
    /// **Pagination:** prefer cursor pagination. Omit `page[after]` and `page[number]`
    /// on the first request. To get the next page, pass `meta.page.next_cursor` as
    /// `page[after]`, keeping the same filters. Continue until
    /// `meta.page.has_more_results` is `false`. Do not decode or modify the cursor.
    /// Legacy page-number pagination is also supported, starting at `page[number]=1`.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "filter[service]=my-web-service" \
    ///   --data-urlencode "filter[version]=1.0.0" \
    ///   --data-urlencode "page[size]=10"
    /// ```
    ///
    /// **2. Find a specific JavaScript debug ID**
    ///
    /// Provide `filter[debug_id]` with a UUID. Service and version filters are not
    /// required. Omit `search_by`.
    ///
    /// **Pagination:** the lookup returns at most one result, so no pagination is
    /// needed. `page[after]` is not supported.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "filter[debug_id]=00000000-0000-4000-8000-000000000001"
    /// ```
    ///
    /// **3. Browse source maps indexed by debug ID**
    ///
    /// Set `search_by=debug_id` without specifying a debug ID. Do not send service,
    /// version, or filename filters in this mode.
    ///
    /// **Pagination:** this mode requires cursor pagination; `page[number]` is not
    /// supported. Omit `page[after]` on the first request. To get the next page, pass
    /// `meta.page.next_cursor` as `page[after]`, keeping the same search mode and
    /// filters. Continue until `meta.page.has_more_results` is `false`. Do not decode
    /// or modify the cursor.
    ///
    /// First page:
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "search_by=debug_id" \
    ///   --data-urlencode "page[size]=10"
    /// ```
    ///
    /// Next page:
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "search_by=debug_id" \
    ///   --data-urlencode "page[size]=10" \
    ///   --data-urlencode "page[after]=<meta.page.next_cursor>"
    /// ```
    ///
    /// For other map kinds, use `page[number]`, starting at 1.
    pub async fn list_sourcemaps(
        &self,
        params: ListSourcemapsOptionalParams,
    ) -> Result<crate::datadogV2::model::ListSourcemapsResponse, datadog::Error<ListSourcemapsError>>
    {
        match self.list_sourcemaps_with_http_info(params).await {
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

    /// Retrieves a paginated list of source maps. Send filters as query parameters,
    /// not in a JSON request body. `mapkind` defaults to `js`.
    ///
    /// For JavaScript source maps, choose one of the three request shapes below.
    ///
    /// **Examples:** the following commands use the US1 API host. Replace the host with
    /// the API host for your site, and the service, version, debug ID, and cursor with
    /// values from your organization. Use `--get` so curl sends the filters in the query
    /// string; `-X GET` with `--data-urlencode` sends them in the request body instead.
    ///
    /// **1. List by service and version**
    ///
    /// Provide both `filter[service]` and `filter[version]` to search source maps
    /// indexed by service and version. Omit `search_by`.
    ///
    /// **Pagination:** prefer cursor pagination. Omit `page[after]` and `page[number]`
    /// on the first request. To get the next page, pass `meta.page.next_cursor` as
    /// `page[after]`, keeping the same filters. Continue until
    /// `meta.page.has_more_results` is `false`. Do not decode or modify the cursor.
    /// Legacy page-number pagination is also supported, starting at `page[number]=1`.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "filter[service]=my-web-service" \
    ///   --data-urlencode "filter[version]=1.0.0" \
    ///   --data-urlencode "page[size]=10"
    /// ```
    ///
    /// **2. Find a specific JavaScript debug ID**
    ///
    /// Provide `filter[debug_id]` with a UUID. Service and version filters are not
    /// required. Omit `search_by`.
    ///
    /// **Pagination:** the lookup returns at most one result, so no pagination is
    /// needed. `page[after]` is not supported.
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "filter[debug_id]=00000000-0000-4000-8000-000000000001"
    /// ```
    ///
    /// **3. Browse source maps indexed by debug ID**
    ///
    /// Set `search_by=debug_id` without specifying a debug ID. Do not send service,
    /// version, or filename filters in this mode.
    ///
    /// **Pagination:** this mode requires cursor pagination; `page[number]` is not
    /// supported. Omit `page[after]` on the first request. To get the next page, pass
    /// `meta.page.next_cursor` as `page[after]`, keeping the same search mode and
    /// filters. Continue until `meta.page.has_more_results` is `false`. Do not decode
    /// or modify the cursor.
    ///
    /// First page:
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "search_by=debug_id" \
    ///   --data-urlencode "page[size]=10"
    /// ```
    ///
    /// Next page:
    ///
    /// ```bash
    /// curl -sS --get "<https://api.datadoghq.com/api/v2/sourcemaps/list"> \
    ///   -H "Accept: application/json" \
    ///   -H "Authorization: Bearer ${DD_BEARER_TOKEN}" \
    ///   --data-urlencode "mapkind=js" \
    ///   --data-urlencode "search_by=debug_id" \
    ///   --data-urlencode "page[size]=10" \
    ///   --data-urlencode "page[after]=<meta.page.next_cursor>"
    /// ```
    ///
    /// For other map kinds, use `page[number]`, starting at 1.
    pub async fn list_sourcemaps_with_http_info(
        &self,
        params: ListSourcemapsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListSourcemapsResponse>,
        datadog::Error<ListSourcemapsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_sourcemaps";

        // unbox and build optional parameters
        let search_by = params.search_by;
        let mapkind = params.mapkind;
        let symbol_type = params.symbol_type;
        let page_after = params.page_after;
        let page_size = params.page_size;
        let page_number = params.page_number;
        let filter_service = params.filter_service;
        let filter_version = params.filter_version;
        let filter_variant = params.filter_variant;
        let filter_id = params.filter_id;
        let filter_build_id = params.filter_build_id;
        let filter_uuid = params.filter_uuid;
        let filter_platform = params.filter_platform;
        let filter_build_number = params.filter_build_number;
        let filter_bundle_name = params.filter_bundle_name;
        let filter_arch = params.filter_arch;
        let filter_symbol_source = params.filter_symbol_source;
        let filter_origin = params.filter_origin;
        let filter_origin_version = params.filter_origin_version;
        let filter_filename = params.filter_filename;
        let filter_debug_id = params.filter_debug_id;
        let filter_gnu_build_id = params.filter_gnu_build_id;
        let filter_go_build_id = params.filter_go_build_id;
        let filter_file_hash = params.filter_file_hash;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/sourcemaps/list",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = search_by {
            local_req_builder =
                local_req_builder.query(&[("search_by", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = mapkind {
            local_req_builder =
                local_req_builder.query(&[("mapkind", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = symbol_type {
            local_req_builder =
                local_req_builder.query(&[("symbol_type", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_after {
            local_req_builder =
                local_req_builder.query(&[("page[after]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_service {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[service]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[version]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_variant {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[variant]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_id {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_uuid {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[uuid]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_platform {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[platform]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_number {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_number]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_bundle_name {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[bundle_name]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_arch {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[arch]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_symbol_source {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[symbol_source]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin_version]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_filename {
            local_req_builder =
                local_req_builder.query(&[("filter[filename]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_debug_id {
            local_req_builder =
                local_req_builder.query(&[("filter[debug_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gnu_build_id {
            local_req_builder = local_req_builder
                .query(&[("filter[gnu_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_go_build_id {
            local_req_builder =
                local_req_builder.query(&[("filter[go_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_file_hash {
            local_req_builder =
                local_req_builder.query(&[("filter[file_hash]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ListSourcemapsResponse>(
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
            let local_entity: Option<ListSourcemapsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Return samples for the requested RUM Performance Timeseries signal from one RUM application and session
    /// within an inclusive time window.
    ///
    /// The value columns are aligned with timestamps returned as decimal strings in Unix nanoseconds to preserve
    /// browser precision. Invalid stored events and batches with incompatible value columns are skipped. If no valid
    /// events match, the result is empty. Duplicate timestamps are retained. Permission checks may return legacy
    /// string errors in the `errors` array.
    pub async fn query_rum_timeseries(
        &self,
        session_id: uuid::Uuid,
        application_id: uuid::Uuid,
        timeseries_name: crate::datadogV2::model::RUMTimeseriesName,
        from: i64,
        to: i64,
    ) -> Result<
        crate::datadogV2::model::RUMTimeseriesResponse,
        datadog::Error<QueryRUMTimeseriesError>,
    > {
        match self
            .query_rum_timeseries_with_http_info(
                session_id,
                application_id,
                timeseries_name,
                from,
                to,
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

    /// Return samples for the requested RUM Performance Timeseries signal from one RUM application and session
    /// within an inclusive time window.
    ///
    /// The value columns are aligned with timestamps returned as decimal strings in Unix nanoseconds to preserve
    /// browser precision. Invalid stored events and batches with incompatible value columns are skipped. If no valid
    /// events match, the result is empty. Duplicate timestamps are retained. Permission checks may return legacy
    /// string errors in the `errors` array.
    pub async fn query_rum_timeseries_with_http_info(
        &self,
        session_id: uuid::Uuid,
        application_id: uuid::Uuid,
        timeseries_name: crate::datadogV2::model::RUMTimeseriesName,
        from: i64,
        to: i64,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMTimeseriesResponse>,
        datadog::Error<QueryRUMTimeseriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.query_rum_timeseries";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/query/timeseries",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("session_id", &session_id.to_string())]);
        local_req_builder =
            local_req_builder.query(&[("application_id", &application_id.to_string())]);
        local_req_builder =
            local_req_builder.query(&[("timeseries_name", &timeseries_name.to_string())]);
        local_req_builder = local_req_builder.query(&[("from", &from.to_string())]);
        local_req_builder = local_req_builder.query(&[("to", &to.to_string())]);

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
            match serde_json::from_str::<crate::datadogV2::model::RUMTimeseriesResponse>(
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
            let local_entity: Option<QueryRUMTimeseriesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Restores previously deleted source maps matching the specified filter
    /// criteria. Supports dry-run mode to preview which source maps would be
    /// restored without performing the actual restoration.
    pub async fn restore_sourcemaps(
        &self,
        mapkind: crate::datadogV2::model::SourcemapMapKind,
        dry_run: bool,
        params: RestoreSourcemapsOptionalParams,
    ) -> Result<crate::datadogV2::model::SourcemapsResponse, datadog::Error<RestoreSourcemapsError>>
    {
        match self
            .restore_sourcemaps_with_http_info(mapkind, dry_run, params)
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

    /// Restores previously deleted source maps matching the specified filter
    /// criteria. Supports dry-run mode to preview which source maps would be
    /// restored without performing the actual restoration.
    pub async fn restore_sourcemaps_with_http_info(
        &self,
        mapkind: crate::datadogV2::model::SourcemapMapKind,
        dry_run: bool,
        params: RestoreSourcemapsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SourcemapsResponse>,
        datadog::Error<RestoreSourcemapsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.restore_sourcemaps";

        // unbox and build optional parameters
        let symbol_type = params.symbol_type;
        let filter_service = params.filter_service;
        let filter_version = params.filter_version;
        let filter_variant = params.filter_variant;
        let filter_id = params.filter_id;
        let filter_build_id = params.filter_build_id;
        let filter_uuid = params.filter_uuid;
        let filter_platform = params.filter_platform;
        let filter_build_number = params.filter_build_number;
        let filter_bundle_name = params.filter_bundle_name;
        let filter_arch = params.filter_arch;
        let filter_symbol_source = params.filter_symbol_source;
        let filter_origin = params.filter_origin;
        let filter_origin_version = params.filter_origin_version;
        let filter_filename = params.filter_filename;
        let filter_debug_id = params.filter_debug_id;
        let filter_gnu_build_id = params.filter_gnu_build_id;
        let filter_go_build_id = params.filter_go_build_id;
        let filter_file_hash = params.filter_file_hash;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/sourcemaps/restore",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("mapkind", &mapkind.to_string())]);
        local_req_builder = local_req_builder.query(&[("dry_run", &dry_run.to_string())]);
        if let Some(ref local_query_param) = symbol_type {
            local_req_builder =
                local_req_builder.query(&[("symbol_type", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_service {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[service]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[version]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_variant {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[variant]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_id {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_uuid {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[uuid]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_platform {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[platform]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_build_number {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[build_number]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_bundle_name {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[bundle_name]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_arch {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[arch]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_symbol_source {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[symbol_source]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_origin_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[origin_version]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_filename {
            local_req_builder =
                local_req_builder.query(&[("filter[filename]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_debug_id {
            local_req_builder =
                local_req_builder.query(&[("filter[debug_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gnu_build_id {
            local_req_builder = local_req_builder
                .query(&[("filter[gnu_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_go_build_id {
            local_req_builder =
                local_req_builder.query(&[("filter[go_build_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_file_hash {
            local_req_builder =
                local_req_builder.query(&[("filter[file_hash]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SourcemapsResponse>(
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
            let local_entity: Option<RestoreSourcemapsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns the RUM events that match a RUM search query within a time range, as a list of individual events. Use this endpoint when the filter is too long for a query string, or to set `options`. To compute counts, percentiles, or timeseries instead of reading events, use `AggregateRUMEvents`.
    ///
    /// The query follows the [RUM search syntax][2]. `filter.from` and `filter.to` accept date math (`now-15m`), ISO 8601 dates, and timestamps in milliseconds.
    ///
    /// [Results are paginated][1]: `page.limit` is at most 1000 (default 10). When more results are available, the response contains `meta.page.after`. Send it as `page.cursor`, with the same `filter` and `sort`, to get the next page, and repeat until `meta.page.after` is absent.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    /// [2]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn search_rum_events(
        &self,
        body: crate::datadogV2::model::RUMSearchEventsRequest,
    ) -> Result<crate::datadogV2::model::RUMEventsResponse, datadog::Error<SearchRUMEventsError>>
    {
        match self.search_rum_events_with_http_info(body).await {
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

    pub fn search_rum_events_with_pagination(
        &self,
        mut body: crate::datadogV2::model::RUMSearchEventsRequest,
    ) -> impl Stream<
        Item = Result<crate::datadogV2::model::RUMEvent, datadog::Error<SearchRUMEventsError>>,
    > + '_ {
        try_stream! {
            let mut page_size: i32 = 10;
            if body.page.is_none() {
                body.page = Some(crate::datadogV2::model::RUMQueryPageOptions::new());
            }
            if body.page.as_ref().unwrap().limit.is_none() {
                body.page.as_mut().unwrap().limit = Some(page_size);
            } else {
                page_size = body.page.as_ref().unwrap().limit.unwrap().clone();
            }
            loop {
                let resp = self.search_rum_events( body.clone(),).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(meta) = resp.meta else { break };
                let Some(page) = meta.page else { break };
                let Some(after) = page.after else { break };

                body.page.as_mut().unwrap().cursor = Some(after);
            }
        }
    }

    /// Returns the RUM events that match a RUM search query within a time range, as a list of individual events. Use this endpoint when the filter is too long for a query string, or to set `options`. To compute counts, percentiles, or timeseries instead of reading events, use `AggregateRUMEvents`.
    ///
    /// The query follows the [RUM search syntax][2]. `filter.from` and `filter.to` accept date math (`now-15m`), ISO 8601 dates, and timestamps in milliseconds.
    ///
    /// [Results are paginated][1]: `page.limit` is at most 1000 (default 10). When more results are available, the response contains `meta.page.after`. Send it as `page.cursor`, with the same `filter` and `sort`, to get the next page, and repeat until `meta.page.after` is absent.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    /// [2]: <https://docs.datadoghq.com/real_user_monitoring/explorer/search_syntax/>
    pub async fn search_rum_events_with_http_info(
        &self,
        body: crate::datadogV2::model::RUMSearchEventsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMEventsResponse>,
        datadog::Error<SearchRUMEventsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_rum_events";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/events/search",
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
            match serde_json::from_str::<crate::datadogV2::model::RUMEventsResponse>(&local_content)
            {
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
            let local_entity: Option<SearchRUMEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the RUM application with the given ID in your organization.
    /// This is a partial update: only the attributes present in the request are changed. `data.id` must match the `id` path parameter.
    pub async fn update_rum_application(
        &self,
        id: uuid::Uuid,
        body: crate::datadogV2::model::RUMApplicationUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::RUMApplicationResponse,
        datadog::Error<UpdateRUMApplicationError>,
    > {
        match self.update_rum_application_with_http_info(id, body).await {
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

    /// Update the RUM application with the given ID in your organization.
    /// This is a partial update: only the attributes present in the request are changed. `data.id` must match the `id` path parameter.
    pub async fn update_rum_application_with_http_info(
        &self,
        id: uuid::Uuid,
        body: crate::datadogV2::model::RUMApplicationUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMApplicationResponse>,
        datadog::Error<UpdateRUMApplicationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_rum_application";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::RUMApplicationResponse>(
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
            let local_entity: Option<UpdateRUMApplicationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the GeoIP processing configuration of a RUM application.
    /// This is a partial update: only the attributes present in the request are changed. `data.type` must be `rum_geoip_processing` and `data.id` must match the `app_id` path parameter, otherwise `409` is returned. `409` is also returned when the RUM pipelines of the organization change during the update: retry the request. The error `detail` tells the two cases apart.
    pub async fn update_rum_geo_ip_processing(
        &self,
        app_id: uuid::Uuid,
        body: crate::datadogV2::model::RUMGeoIPProcessingUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::RUMGeoIPProcessingResponse,
        datadog::Error<UpdateRUMGeoIPProcessingError>,
    > {
        match self
            .update_rum_geo_ip_processing_with_http_info(app_id, body)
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

    /// Update the GeoIP processing configuration of a RUM application.
    /// This is a partial update: only the attributes present in the request are changed. `data.type` must be `rum_geoip_processing` and `data.id` must match the `app_id` path parameter, otherwise `409` is returned. `409` is also returned when the RUM pipelines of the organization change during the update: retry the request. The error `detail` tells the two cases apart.
    pub async fn update_rum_geo_ip_processing_with_http_info(
        &self,
        app_id: uuid::Uuid,
        body: crate::datadogV2::model::RUMGeoIPProcessingUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RUMGeoIPProcessingResponse>,
        datadog::Error<UpdateRUMGeoIPProcessingError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_rum_geo_ip_processing";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/applications/{app_id}/geoip_processing",
            local_configuration.get_operation_host(local_operation_id),
            app_id = datadog::urlencode(app_id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::RUMGeoIPProcessingResponse>(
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
            let local_entity: Option<UpdateRUMGeoIPProcessingError> =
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
