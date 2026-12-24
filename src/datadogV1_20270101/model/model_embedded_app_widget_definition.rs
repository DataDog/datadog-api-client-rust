// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The embedded app widget displays an App Builder app on a dashboard. Exactly one of `app_id` or `template_id` must be provided; they cannot be provided together.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum EmbeddedAppWidgetDefinition {
    EmbeddedAppWidgetDefinitionAppId(
        Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinitionAppId>,
    ),
    EmbeddedAppWidgetDefinitionTemplateId(
        Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinitionTemplateId>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for EmbeddedAppWidgetDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinitionAppId>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EmbeddedAppWidgetDefinition::EmbeddedAppWidgetDefinitionAppId(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::EmbeddedAppWidgetDefinitionTemplateId>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(EmbeddedAppWidgetDefinition::EmbeddedAppWidgetDefinitionTemplateId(_v));
            }
        }

        return Ok(EmbeddedAppWidgetDefinition::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
