// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Retention Search Cohort Criteria Time Interval Value.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RetentionSearchCohortCriteriaTimeIntervalValue {
    CalendarIntervalDay(Box<crate::datadogV1_20270101::model::CalendarIntervalDay>),
    CalendarIntervalWeek(Box<crate::datadogV1_20270101::model::CalendarIntervalWeek>),
    CalendarIntervalMonth(Box<crate::datadogV1_20270101::model::CalendarIntervalMonth>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for RetentionSearchCohortCriteriaTimeIntervalValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CalendarIntervalDay>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RetentionSearchCohortCriteriaTimeIntervalValue::CalendarIntervalDay(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CalendarIntervalWeek>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    RetentionSearchCohortCriteriaTimeIntervalValue::CalendarIntervalWeek(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::CalendarIntervalMonth>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    RetentionSearchCohortCriteriaTimeIntervalValue::CalendarIntervalMonth(_v),
                );
            }
        }

        return Ok(
            RetentionSearchCohortCriteriaTimeIntervalValue::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
