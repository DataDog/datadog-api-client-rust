// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Cohort Query.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CohortQuery {
    RumCohortQuery(Box<crate::datadogV1_20270101::model::RumCohortQuery>),
    ProductAnalyticsCohortQuery(Box<crate::datadogV1_20270101::model::ProductAnalyticsCohortQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CohortQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RumCohortQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CohortQuery::RumCohortQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ProductAnalyticsCohortQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CohortQuery::ProductAnalyticsCohortQuery(_v));
            }
        }

        return Ok(CohortQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
