// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Data Projection Query.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DataProjectionQuery {
    AggregateAugmentedQuery(Box<crate::datadogV1_20270101::model::AggregateAugmentedQuery>),
    EventsPlatformDataProjectionQueryDefinition(
        Box<crate::datadogV1_20270101::model::EventsPlatformDataProjectionQueryDefinition>,
    ),
    DatasetListQuery(Box<crate::datadogV1_20270101::model::DatasetListQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DataProjectionQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::AggregateAugmentedQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DataProjectionQuery::AggregateAugmentedQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventsPlatformDataProjectionQueryDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DataProjectionQuery::EventsPlatformDataProjectionQueryDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DatasetListQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DataProjectionQuery::DatasetListQuery(_v));
            }
        }

        return Ok(DataProjectionQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
