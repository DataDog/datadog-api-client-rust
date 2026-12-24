// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Query union for event-list stream widget requests.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ListStreamQuery {
    EventsPlatformListStreamQuery(
        Box<crate::datadogV1_20270101::model::EventsPlatformListStreamQuery>,
    ),
    LogsStreamQuery(Box<crate::datadogV1_20270101::model::LogsStreamQuery>),
    LogsPatternStreamQuery(Box<crate::datadogV1_20270101::model::LogsPatternStreamQuery>),
    LogsTransactionStreamQuery(Box<crate::datadogV1_20270101::model::LogsTransactionStreamQuery>),
    AuditStreamQuery(Box<crate::datadogV1_20270101::model::AuditStreamQuery>),
    TraceStreamQuery(Box<crate::datadogV1_20270101::model::TraceStreamQuery>),
    IndexedListStreamQuery(Box<crate::datadogV1_20270101::model::IndexedListStreamQuery>),
    EventStreamQuery(Box<crate::datadogV1_20270101::model::EventStreamQuery>),
    PatternListStreamQuery(Box<crate::datadogV1_20270101::model::PatternListStreamQuery>),
    RumStreamQuery(Box<crate::datadogV1_20270101::model::RumStreamQuery>),
    BasicListStreamQuery(Box<crate::datadogV1_20270101::model::BasicListStreamQuery>),
    ApmRecommendationsStreamQuery(
        Box<crate::datadogV1_20270101::model::ApmRecommendationsStreamQuery>,
    ),
    DoraListStreamQuery(Box<crate::datadogV1_20270101::model::DoraListStreamQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ListStreamQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventsPlatformListStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::EventsPlatformListStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LogsStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::LogsStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LogsPatternStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::LogsPatternStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LogsTransactionStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::LogsTransactionStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::AuditStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::AuditStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TraceStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::TraceStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::IndexedListStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::IndexedListStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::EventStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::PatternListStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::PatternListStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RumStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::RumStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::BasicListStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::BasicListStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ApmRecommendationsStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::ApmRecommendationsStreamQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DoraListStreamQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ListStreamQuery::DoraListStreamQuery(_v));
            }
        }

        return Ok(ListStreamQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
