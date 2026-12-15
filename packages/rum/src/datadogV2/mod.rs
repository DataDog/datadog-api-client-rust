// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

pub mod api;
pub use self::api::api_rum;
pub use self::api::api_rum_config;
pub use self::api::api_rum_insights;
pub use self::api::api_rum_managed_archives;
pub use self::api::api_rum_metrics;
pub use self::api::api_rum_operations;
pub use self::api::api_rum_recovery;
pub use self::api::api_rum_remote_config;
pub use self::api::api_rum_retention_filters;
pub use self::api::api_rum_retention_quotas;
pub use self::api::api_rum_teams_ownership;
pub mod model;
