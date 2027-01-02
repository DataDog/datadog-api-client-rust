// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Base query union for Product Analytics Extended
/// Supports standard event queries and occurrence-based queries
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BaseProductAnalyticsQuery {
    ProductAnalyticsEventQuery(Box<crate::datadogV1_20270101::model::ProductAnalyticsEventQuery>),
    ProductAnalyticsEventOccurrenceQuery(
        Box<crate::datadogV1_20270101::model::ProductAnalyticsEventOccurrenceQuery>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for BaseProductAnalyticsQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ProductAnalyticsEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(BaseProductAnalyticsQuery::ProductAnalyticsEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ProductAnalyticsEventOccurrenceQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(BaseProductAnalyticsQuery::ProductAnalyticsEventOccurrenceQuery(_v));
            }
        }

        return Ok(BaseProductAnalyticsQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
