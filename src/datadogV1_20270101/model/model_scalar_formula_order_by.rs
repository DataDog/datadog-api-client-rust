// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// One column to sort a scalar request's rows by: a group-by tag column by `name`, or a formula by its zero-based `index`
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ScalarFormulaOrderBy {
    FormulaOrderByGroup(Box<crate::datadogV1_20270101::model::FormulaOrderByGroup>),
    FormulaOrderByFormulaIndex(Box<crate::datadogV1_20270101::model::FormulaOrderByFormulaIndex>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ScalarFormulaOrderBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FormulaOrderByGroup>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ScalarFormulaOrderBy::FormulaOrderByGroup(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FormulaOrderByFormulaIndex>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ScalarFormulaOrderBy::FormulaOrderByFormulaIndex(_v));
            }
        }

        return Ok(ScalarFormulaOrderBy::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
