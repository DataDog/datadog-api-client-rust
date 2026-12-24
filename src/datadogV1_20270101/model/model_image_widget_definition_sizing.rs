// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// How to size the image in the widget, mapped to CSS `object-fit`: `fill`, `contain` (default), `cover`, `none`, or `scale-down`. Legacy aliases `zoom`, `fit`, and `center` are also accepted; numeric values are accepted for legacy compatibility but have no effect.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ImageWidgetDefinitionSizing {
    F64(f64),
    ImageSizing(Box<crate::datadogV1_20270101::model::ImageSizing>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ImageWidgetDefinitionSizing {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<f64>(value.clone()) {
            return Ok(ImageWidgetDefinitionSizing::F64(_v));
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV1_20270101::model::ImageSizing>>(
            value.clone(),
        ) {
            match *_v {
                crate::datadogV1_20270101::model::ImageSizing::UnparsedObject(_v) => {}
                _ => return Ok(ImageWidgetDefinitionSizing::ImageSizing(_v)),
            }
        }

        return Ok(ImageWidgetDefinitionSizing::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
