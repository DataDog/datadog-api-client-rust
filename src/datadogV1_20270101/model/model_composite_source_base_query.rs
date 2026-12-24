// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Query types which can be used as base queries in the composite queries API
/// These can be used as the left side of a joined query, which this API calls the base_query
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CompositeSourceBaseQuery {
    FormulaAndFunctionMetricQueryDefinition(
        Box<crate::datadogV1_20270101::model::FormulaAndFunctionMetricQueryDefinition>,
    ),
    CompositeEventsPlatformQueryDefinition(
        Box<crate::datadogV1_20270101::model::CompositeEventsPlatformQueryDefinition>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CompositeSourceBaseQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FormulaAndFunctionMetricQueryDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CompositeSourceBaseQuery::FormulaAndFunctionMetricQueryDefinition(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CompositeEventsPlatformQueryDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CompositeSourceBaseQuery::CompositeEventsPlatformQueryDefinition(_v));
            }
        }

        return Ok(CompositeSourceBaseQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
