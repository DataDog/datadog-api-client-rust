// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Targets either a specific step or a path between steps in a funnel analysis for FormulaGraphQuery `compute` or `group_by`.
///
/// Use this for flexible queries that focus on either individual steps or transitions between them in the graph.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GraphTarget {
    GraphTargetNode(Box<crate::datadogV1_20270101::model::GraphTargetNode>),
    GraphTargetPath(Box<crate::datadogV1_20270101::model::GraphTargetPath>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for GraphTarget {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GraphTargetNode>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GraphTarget::GraphTargetNode(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GraphTargetPath>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GraphTarget::GraphTargetPath(_v));
            }
        }

        return Ok(GraphTarget::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
