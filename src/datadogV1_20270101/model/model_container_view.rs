// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The set of resource kinds that can be surfaced in the container orchestration widgets.
/// It doesn't include image-centric views from the Live Processes product yet.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ContainerView {
    OrchestrationView(Box<crate::datadogV1_20270101::model::OrchestrationView>),
    ContainerViewEnum(Box<crate::datadogV1_20270101::model::ContainerViewEnum>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ContainerView {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::OrchestrationView>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::OrchestrationView::UnparsedObject(_v) => {}
                _ => return Ok(ContainerView::OrchestrationView(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ContainerViewEnum>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::ContainerViewEnum::UnparsedObject(_v) => {}
                _ => return Ok(ContainerView::ContainerViewEnum(_v)),
            }
        }

        return Ok(ContainerView::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
