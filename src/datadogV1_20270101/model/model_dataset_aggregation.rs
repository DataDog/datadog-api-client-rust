// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Aggregation function for dataset queries.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DatasetAggregation {
    DatasetAggregationNone(Box<crate::datadogV1_20270101::model::DatasetAggregationNone>),
    EventsAggregator(Box<crate::datadogV1_20270101::model::EventsAggregator>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DatasetAggregation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DatasetAggregationNone>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::DatasetAggregationNone::UnparsedObject(_v) => {}
                _ => return Ok(DatasetAggregation::DatasetAggregationNone(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventsAggregator>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::EventsAggregator::UnparsedObject(_v) => {}
                _ => return Ok(DatasetAggregation::EventsAggregator(_v)),
            }
        }

        return Ok(DatasetAggregation::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
