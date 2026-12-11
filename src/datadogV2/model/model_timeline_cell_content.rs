// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The content payload of a timeline cell, varying by cell type. Cell types without a typed payload do not match any of these schemas, so strictly typed clients receive their `cell_content` unparsed.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TimelineCellContent {
    TimelineCellContentComment(Box<crate::datadogV2::model::TimelineCellContentComment>),
    TimelineCellContentCaseCreated(Box<crate::datadogV2::model::TimelineCellContentCaseCreated>),
    TimelineCellContentLifecycle(Box<crate::datadogV2::model::TimelineCellContentLifecycle>),
    TimelineCellContentAttributeUpdate(
        Box<crate::datadogV2::model::TimelineCellContentAttributeUpdate>,
    ),
    TimelineCellContentCustomAttributeUpdate(
        Box<crate::datadogV2::model::TimelineCellContentCustomAttributeUpdate>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TimelineCellContent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::TimelineCellContentComment>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimelineCellContent::TimelineCellContentComment(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::TimelineCellContentCaseCreated>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimelineCellContent::TimelineCellContentCaseCreated(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::TimelineCellContentLifecycle>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimelineCellContent::TimelineCellContentLifecycle(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::TimelineCellContentAttributeUpdate>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimelineCellContent::TimelineCellContentAttributeUpdate(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::TimelineCellContentCustomAttributeUpdate>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimelineCellContent::TimelineCellContentCustomAttributeUpdate(_v));
            }
        }

        return Ok(TimelineCellContent::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
