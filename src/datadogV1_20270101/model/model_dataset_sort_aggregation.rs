// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The aggregation to use for sorting. Can be one of the EventsAggregation enum values or 'group' to sort on a grouping column
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DatasetSortAggregation {
    DatasetSortAggregationEnum(Box<crate::datadogV1_20270101::model::DatasetSortAggregationEnum>),
    EventsAggregator(Box<crate::datadogV1_20270101::model::EventsAggregator>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DatasetSortAggregation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DatasetSortAggregationEnum>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::DatasetSortAggregationEnum::UnparsedObject(
                    _v,
                ) => {}
                _ => return Ok(DatasetSortAggregation::DatasetSortAggregationEnum(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EventsAggregator>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::EventsAggregator::UnparsedObject(_v) => {}
                _ => return Ok(DatasetSortAggregation::EventsAggregator(_v)),
            }
        }

        return Ok(DatasetSortAggregation::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
