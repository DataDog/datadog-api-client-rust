// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Dataset List Request Query.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DatasetListRequestQuery {
    DatasetListQuery(Box<crate::datadogV1_20270101::model::DatasetListQuery>),
    RelationalDataQuery(Box<crate::datadogV1_20270101::model::RelationalDataQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DatasetListRequestQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DatasetListQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DatasetListRequestQuery::DatasetListQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::RelationalDataQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DatasetListRequestQuery::RelationalDataQuery(_v));
            }
        }

        return Ok(DatasetListRequestQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
