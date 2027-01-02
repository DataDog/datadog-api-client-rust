// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Widget Time.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum WidgetTime {
    WidgetTimeFixed(Box<crate::datadogV1_20270101::model::WidgetTimeFixed>),
    WidgetTimeLive(Box<crate::datadogV1_20270101::model::WidgetTimeLive>),
    WidgetTimeVariant3(Box<crate::datadogV1_20270101::model::WidgetTimeVariant3>),
    WidgetTimeLiveSpan(Box<crate::datadogV1_20270101::model::WidgetTimeLiveSpan>),
    WidgetTimeVariant5(Box<crate::datadogV1_20270101::model::WidgetTimeVariant5>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for WidgetTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetTimeFixed>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetTime::WidgetTimeFixed(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetTimeLive>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetTime::WidgetTimeLive(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetTimeVariant3>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetTime::WidgetTimeVariant3(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetTimeLiveSpan>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetTime::WidgetTimeLiveSpan(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WidgetTimeVariant5>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(WidgetTime::WidgetTimeVariant5(_v));
            }
        }

        return Ok(WidgetTime::UnparsedObject(crate::datadog::UnparsedObject {
            value,
        }));
    }
}
