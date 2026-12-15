// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

pub mod api;
pub use self::api::api_incidents;
pub use self::api::api_on_call;
pub use self::api::api_on_call_paging;
pub mod model;
