// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Object containing the information of a state change. Its `reason` explains why the state changed and
/// determines which other attributes are present.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum IssueStateChangeAttributes {
    IssueStateChangeByUnknownAttributes(Box<crate::datadogV2::model::IssueStateChangeByUnknownAttributes>),
	IssueStateChangeByUserAttributes(Box<crate::datadogV2::model::IssueStateChangeByUserAttributes>),
	IssueStateChangeByPublicApiAttributes(Box<crate::datadogV2::model::IssueStateChangeByPublicApiAttributes>),
	IssueStateChangeByBitsErrorTrackingAttributes(Box<crate::datadogV2::model::IssueStateChangeByBitsErrorTrackingAttributes>),
	IssueStateChangeByAssignmentAttributes(Box<crate::datadogV2::model::IssueStateChangeByAssignmentAttributes>),
	IssueStateChangeByCaseCreationAttributes(Box<crate::datadogV2::model::IssueStateChangeByCaseCreationAttributes>),
	IssueStateChangeByCaseSyncAttributes(Box<crate::datadogV2::model::IssueStateChangeByCaseSyncAttributes>),
	IssueStateChangeByAutoResolveUndetectedRecommendationsAttributes(Box<crate::datadogV2::model::IssueStateChangeByAutoResolveUndetectedRecommendationsAttributes>),
	IssueStateChangeByAutoResolveNaiveAttributes(Box<crate::datadogV2::model::IssueStateChangeByAutoResolveNaiveAttributes>),
	IssueStateChangeByAutoResolveVersionAwareAttributes(Box<crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareAttributes>),
	IssueStateChangeByRegressionNaiveAttributes(Box<crate::datadogV2::model::IssueStateChangeByRegressionNaiveAttributes>),
	IssueStateChangeByRegressionVersionAwareAttributes(Box<crate::datadogV2::model::IssueStateChangeByRegressionVersionAwareAttributes>),
	IssueStateChangeByIssueWatchAttributes(Box<crate::datadogV2::model::IssueStateChangeByIssueWatchAttributes>),
	IssueStateChangeByPullRequestLinkAttributes(Box<crate::datadogV2::model::IssueStateChangeByPullRequestLinkAttributes>),
	UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for IssueStateChangeAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByUnknownAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByUnknownAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByUserAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByUserAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByPublicApiAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByPublicApiAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByBitsErrorTrackingAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByBitsErrorTrackingAttributes(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByAssignmentAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByAssignmentAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByCaseCreationAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByCaseCreationAttributes(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByCaseSyncAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByCaseSyncAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::IssueStateChangeByAutoResolveUndetectedRecommendationsAttributes>>(value.clone()) {
			if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByAutoResolveUndetectedRecommendationsAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByAutoResolveNaiveAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByAutoResolveNaiveAttributes(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByAutoResolveVersionAwareAttributes(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByRegressionNaiveAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByRegressionNaiveAttributes(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByRegressionVersionAwareAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByRegressionVersionAwareAttributes(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByIssueWatchAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IssueStateChangeAttributes::IssueStateChangeByIssueWatchAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IssueStateChangeByPullRequestLinkAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    IssueStateChangeAttributes::IssueStateChangeByPullRequestLinkAttributes(_v),
                );
            }
        }

        return Ok(IssueStateChangeAttributes::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
