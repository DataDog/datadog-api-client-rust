// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Scatterplot Projection Dimensions Item Dimension.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ScatterplotProjectionDimensionsItemDimension {
    ScatterplotProjectionDimensionsItemDimensionGroup(
        Box<crate::datadogV1_20270101::model::ScatterplotProjectionDimensionsItemDimensionGroup>,
    ),
    ScatterPlotDimension(Box<crate::datadogV1_20270101::model::ScatterPlotDimension>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ScatterplotProjectionDimensionsItemDimension {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<
                crate::datadogV1_20270101::model::ScatterplotProjectionDimensionsItemDimensionGroup,
            >,
        >(value.clone())
        {
            match *_v {
				crate::datadogV1_20270101::model::ScatterplotProjectionDimensionsItemDimensionGroup::UnparsedObject(_v) => {},
				_ => {
					return Ok(ScatterplotProjectionDimensionsItemDimension::ScatterplotProjectionDimensionsItemDimensionGroup(_v))
				}
			}
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterPlotDimension>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::ScatterPlotDimension::UnparsedObject(_v) => {}
                _ => {
                    return Ok(
                        ScatterplotProjectionDimensionsItemDimension::ScatterPlotDimension(_v),
                    )
                }
            }
        }

        return Ok(
            ScatterplotProjectionDimensionsItemDimension::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
