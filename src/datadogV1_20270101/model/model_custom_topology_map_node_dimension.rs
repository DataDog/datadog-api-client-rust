// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Slot in the node where the value will go.
///
///     +-----------+
///     | title     |
///     | subtitle  |
///     +-----------|
///     | values[0] |
///     | values[1] |
///     | ...       |
///     +-----------+
///
/// All dimensions must be unique.
///
/// If several dataset rows project onto the same (non-id) dimension, the last
/// non-null value wins.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CustomTopologyMapNodeDimension {
    CustomTopologyMapNodeDimensionEnum(
        Box<crate::datadogV1_20270101::model::CustomTopologyMapNodeDimensionEnum>,
    ),
    CustomTopologyMapValueColumnName(String),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CustomTopologyMapNodeDimension {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CustomTopologyMapNodeDimensionEnum>,
        >(value.clone())
        {
            match *_v {
				crate::datadogV1_20270101::model::CustomTopologyMapNodeDimensionEnum::UnparsedObject(_v) => {},
				_ => {
					return Ok(CustomTopologyMapNodeDimension::CustomTopologyMapNodeDimensionEnum(_v))
				}
			}
        }
        if let Ok(_v) = serde_json::from_value::<String>(value.clone()) {
            return Ok(CustomTopologyMapNodeDimension::CustomTopologyMapValueColumnName(_v));
        }

        return Ok(CustomTopologyMapNodeDimension::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
