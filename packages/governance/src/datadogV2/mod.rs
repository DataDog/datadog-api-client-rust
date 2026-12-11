// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

pub mod api;
pub use self::api::api_audit;
pub use self::api::api_data_deletion;
pub use self::api::api_governance_console;
pub use self::api::api_high_availability_multi_region;
pub use self::api::api_tag_rules;
pub mod model;
