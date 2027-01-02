// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Widget Display Style Display.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum WidgetDisplayStyleDisplay {
    WidgetDisplayStyleDisplayStacked(
        Box<crate::datadogV1_20270101::model::WidgetDisplayStyleDisplayStacked>,
    ),
    WidgetDisplayStyleDisplayFlat(
        Box<crate::datadogV1_20270101::model::WidgetDisplayStyleDisplayFlat>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for WidgetDisplayStyleDisplay {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetDisplayStyleDisplayStacked>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetDisplayStyleDisplay::WidgetDisplayStyleDisplayStacked(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetDisplayStyleDisplayFlat>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetDisplayStyleDisplay::WidgetDisplayStyleDisplayFlat(_v));
            }
        }

        return Ok(WidgetDisplayStyleDisplay::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
