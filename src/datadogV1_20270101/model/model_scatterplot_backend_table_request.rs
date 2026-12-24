// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Scatterplot Backend Table Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ScatterplotBackendTableRequest {
    MetricRequest(Box<crate::datadogV1_20270101::model::MetricRequest>),
    ScatterplotBackendTableRequestFormula(
        Box<crate::datadogV1_20270101::model::ScatterplotBackendTableRequestFormula>,
    ),
    ScatterplotBackendTableRequestDataProjection(
        Box<crate::datadogV1_20270101::model::ScatterplotBackendTableRequestDataProjection>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ScatterplotBackendTableRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV1_20270101::model::MetricRequest>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(ScatterplotBackendTableRequest::MetricRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterplotBackendTableRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    ScatterplotBackendTableRequest::ScatterplotBackendTableRequestFormula(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterplotBackendTableRequestDataProjection>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    ScatterplotBackendTableRequest::ScatterplotBackendTableRequestDataProjection(
                        _v,
                    ),
                );
            }
        }

        return Ok(ScatterplotBackendTableRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
