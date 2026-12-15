// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The value of a compute in a bucket, a number for a `total` compute or a list of points for a
/// `timeseries` compute.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RecommendationsAggregateBucketValue {
    RecommendationsAggregateBucketValueSingleNumber(f64),
    RecommendationsAggregateBucketValueTimeseries(
        Vec<crate::datadogV2::model::RecommendationsAggregateBucketValueTimeseriesPoint>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for RecommendationsAggregateBucketValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<f64>(value.clone()) {
            return Ok(RecommendationsAggregateBucketValue::RecommendationsAggregateBucketValueSingleNumber(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV2::model::RecommendationsAggregateBucketValueTimeseriesPoint>,
        >(value.clone())
        {
            return Ok(
                RecommendationsAggregateBucketValue::RecommendationsAggregateBucketValueTimeseries(
                    _v,
                ),
            );
        }

        return Ok(RecommendationsAggregateBucketValue::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
