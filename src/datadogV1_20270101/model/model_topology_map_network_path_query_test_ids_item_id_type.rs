// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TopologyMapNetworkPathQueryTestIdsItemIdType {
    TEST_ID,
    TEST_CONFIG_ID,
    TEST_RESULT_ID,
    ON_DEMAND_TASK_ID,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for TopologyMapNetworkPathQueryTestIdsItemIdType {
    fn to_string(&self) -> String {
        match self {
            Self::TEST_ID => String::from("test_id"),
            Self::TEST_CONFIG_ID => String::from("test_config_id"),
            Self::TEST_RESULT_ID => String::from("test_result_id"),
            Self::ON_DEMAND_TASK_ID => String::from("on_demand_task_id"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for TopologyMapNetworkPathQueryTestIdsItemIdType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::UnparsedObject(v) => v.serialize(serializer),
            _ => serializer.serialize_str(self.to_string().as_str()),
        }
    }
}

impl<'de> Deserialize<'de> for TopologyMapNetworkPathQueryTestIdsItemIdType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "test_id" => Self::TEST_ID,
            "test_config_id" => Self::TEST_CONFIG_ID,
            "test_result_id" => Self::TEST_RESULT_ID,
            "on_demand_task_id" => Self::ON_DEMAND_TASK_ID,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
