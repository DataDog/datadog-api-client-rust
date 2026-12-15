// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityIaCCustomRulePlatform {
    ANSIBLE,
    CICD,
    CLOUDFORMATION,
    DOCKER_COMPOSE,
    DOCKERFILE,
    KUBERNETES,
    TERRAFORM,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityIaCCustomRulePlatform {
    fn to_string(&self) -> String {
        match self {
            Self::ANSIBLE => String::from("ansible"),
            Self::CICD => String::from("cicd"),
            Self::CLOUDFORMATION => String::from("cloudformation"),
            Self::DOCKER_COMPOSE => String::from("docker_compose"),
            Self::DOCKERFILE => String::from("dockerfile"),
            Self::KUBERNETES => String::from("kubernetes"),
            Self::TERRAFORM => String::from("terraform"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityIaCCustomRulePlatform {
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRulePlatform {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "ansible" => Self::ANSIBLE,
            "cicd" => Self::CICD,
            "cloudformation" => Self::CLOUDFORMATION,
            "docker_compose" => Self::DOCKER_COMPOSE,
            "dockerfile" => Self::DOCKERFILE,
            "kubernetes" => Self::KUBERNETES,
            "terraform" => Self::TERRAFORM,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
