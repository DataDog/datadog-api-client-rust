// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// An array of related resources, returned when the `include` query parameter is used.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum IssueIncluded {
    IssueCase(Box<crate::datadogV2::model::IssueCase>),
    IssueUser(Box<crate::datadogV2::model::IssueUser>),
    IssueTeam(Box<crate::datadogV2::model::IssueTeam>),
    IssuePullRequest(Box<crate::datadogV2::model::IssuePullRequest>),
    IssueWatch(Box<crate::datadogV2::model::IssueWatch>),
    IssueSample(Box<crate::datadogV2::model::IssueSample>),
    IssueStateChange(Box<crate::datadogV2::model::IssueStateChange>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for IssueIncluded {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueCase>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueCase(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueUser>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueUser(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueTeam>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueTeam(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssuePullRequest>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssuePullRequest(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueWatch>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueWatch(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueSample>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueSample(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IssueStateChange>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueIncluded::IssueStateChange(_v));
            }
        }

        return Ok(IssueIncluded::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
