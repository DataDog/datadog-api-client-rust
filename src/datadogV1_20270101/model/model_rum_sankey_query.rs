// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Rum Sankey Query.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RumSankeyQuery {
    RumSourceSankeyQuery(Box<crate::datadogV1_20270101::model::RumSourceSankeyQuery>),
    RumTargetSankeyQuery(Box<crate::datadogV1_20270101::model::RumTargetSankeyQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for RumSankeyQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RumSourceSankeyQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RumSankeyQuery::RumSourceSankeyQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RumTargetSankeyQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RumSankeyQuery::RumTargetSankeyQuery(_v));
            }
        }

        return Ok(RumSankeyQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
