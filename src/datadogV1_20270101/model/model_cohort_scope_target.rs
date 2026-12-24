// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Cohort Scope Target.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CohortScopeTarget {
    CohortScopeTargetIndex(Box<crate::datadogV1_20270101::model::CohortScopeTargetIndex>),
    CohortScopeTargetAggregation(
        Box<crate::datadogV1_20270101::model::CohortScopeTargetAggregation>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CohortScopeTarget {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CohortScopeTargetIndex>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CohortScopeTarget::CohortScopeTargetIndex(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CohortScopeTargetAggregation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CohortScopeTarget::CohortScopeTargetAggregation(_v));
            }
        }

        return Ok(CohortScopeTarget::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
