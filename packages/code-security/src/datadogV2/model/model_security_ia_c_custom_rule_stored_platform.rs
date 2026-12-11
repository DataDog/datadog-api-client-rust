// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityIaCCustomRuleStoredPlatform {
    ANSIBLE,
    AZURE_RESOURCE_MANAGER,
    BUILDAH,
    CICD,
    CLOUDFORMATION,
    COMMON,
    CROSSPLANE,
    DOCKER_COMPOSE,
    DOCKERFILE,
    GOOGLE_DEPLOYMENT_MANAGER,
    GRPC,
    KNATIVE,
    KUBERNETES,
    OPENAPI,
    PULUMI,
    SERVERLESS_FW,
    TERRAFORM,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityIaCCustomRuleStoredPlatform {
    fn to_string(&self) -> String {
        match self {
            Self::ANSIBLE => String::from("ansible"),
            Self::AZURE_RESOURCE_MANAGER => String::from("azure_resource_manager"),
            Self::BUILDAH => String::from("buildah"),
            Self::CICD => String::from("cicd"),
            Self::CLOUDFORMATION => String::from("cloudformation"),
            Self::COMMON => String::from("common"),
            Self::CROSSPLANE => String::from("crossplane"),
            Self::DOCKER_COMPOSE => String::from("docker_compose"),
            Self::DOCKERFILE => String::from("dockerfile"),
            Self::GOOGLE_DEPLOYMENT_MANAGER => String::from("google_deployment_manager"),
            Self::GRPC => String::from("grpc"),
            Self::KNATIVE => String::from("knative"),
            Self::KUBERNETES => String::from("kubernetes"),
            Self::OPENAPI => String::from("openapi"),
            Self::PULUMI => String::from("pulumi"),
            Self::SERVERLESS_FW => String::from("serverless_fw"),
            Self::TERRAFORM => String::from("terraform"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityIaCCustomRuleStoredPlatform {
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleStoredPlatform {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "ansible" => Self::ANSIBLE,
            "azure_resource_manager" => Self::AZURE_RESOURCE_MANAGER,
            "buildah" => Self::BUILDAH,
            "cicd" => Self::CICD,
            "cloudformation" => Self::CLOUDFORMATION,
            "common" => Self::COMMON,
            "crossplane" => Self::CROSSPLANE,
            "docker_compose" => Self::DOCKER_COMPOSE,
            "dockerfile" => Self::DOCKERFILE,
            "google_deployment_manager" => Self::GOOGLE_DEPLOYMENT_MANAGER,
            "grpc" => Self::GRPC,
            "knative" => Self::KNATIVE,
            "kubernetes" => Self::KUBERNETES,
            "openapi" => Self::OPENAPI,
            "pulumi" => Self::PULUMI,
            "serverless_fw" => Self::SERVERLESS_FW,
            "terraform" => Self::TERRAFORM,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
