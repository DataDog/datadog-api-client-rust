// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Cell Scope Cohort Target.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CellScopeCohortTarget {
    CellScopeCohortTargetIndex(Box<crate::datadogV1_20270101::model::CellScopeCohortTargetIndex>),
    CellScopeCohortTargetAggregation(
        Box<crate::datadogV1_20270101::model::CellScopeCohortTargetAggregation>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CellScopeCohortTarget {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CellScopeCohortTargetIndex>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CellScopeCohortTarget::CellScopeCohortTargetIndex(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CellScopeCohortTargetAggregation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CellScopeCohortTarget::CellScopeCohortTargetAggregation(_v));
            }
        }

        return Ok(CellScopeCohortTarget::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
