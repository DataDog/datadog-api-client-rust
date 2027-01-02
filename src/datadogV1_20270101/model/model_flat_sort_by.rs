// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Sort spec for the "flat" heatgrid nesting display.
///
/// Flat mode means every series — regardless of which query or group-by
/// produced it — is treated as a separate row. Sort is therefore defined by
/// a single property:
///   - `value`: reduce each series' timeseries values to a scalar using
///     `aggregation`, then sort by that scalar.
///   - `label`: sort alphabetically by the series' display label.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FlatSortBy {
    FlatSortByValue(Box<crate::datadogV1_20270101::model::FlatSortByValue>),
    FlatSortByLabel(Box<crate::datadogV1_20270101::model::FlatSortByLabel>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for FlatSortBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FlatSortByValue>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FlatSortBy::FlatSortByValue(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FlatSortByLabel>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FlatSortBy::FlatSortByLabel(_v));
            }
        }

        return Ok(FlatSortBy::UnparsedObject(crate::datadog::UnparsedObject {
            value,
        }));
    }
}
