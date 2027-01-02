// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Column width configuration for list stream widgets.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ListStreamColumnWidth {
    F64(f64),
    ListStreamColumnDefaultWidthLiteral(
        Box<crate::datadogV1_20270101::model::ListStreamColumnDefaultWidthLiteral>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ListStreamColumnWidth {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<f64>(value.clone()) {
            return Ok(ListStreamColumnWidth::F64(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ListStreamColumnDefaultWidthLiteral>,
        >(value.clone())
        {
            match *_v {
				crate::datadogV1_20270101::model::ListStreamColumnDefaultWidthLiteral::UnparsedObject(_v) => {},
				_ => {
					return Ok(ListStreamColumnWidth::ListStreamColumnDefaultWidthLiteral(_v))
				}
			}
        }

        return Ok(ListStreamColumnWidth::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
