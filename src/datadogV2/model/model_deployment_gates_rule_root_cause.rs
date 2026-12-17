// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// One cause of a failed Bits Deployment Analysis rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DeploymentGatesRuleRootCause {
    DeploymentGatesRuleCodeChangeRootCause(
        Box<crate::datadogV2::model::DeploymentGatesRuleCodeChangeRootCause>,
    ),
    DeploymentGatesRuleInfraRootCause(
        Box<crate::datadogV2::model::DeploymentGatesRuleInfraRootCause>,
    ),
    DeploymentGatesRuleServiceRootCause(
        Box<crate::datadogV2::model::DeploymentGatesRuleServiceRootCause>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DeploymentGatesRuleRootCause {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::DeploymentGatesRuleCodeChangeRootCause>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    DeploymentGatesRuleRootCause::DeploymentGatesRuleCodeChangeRootCause(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::DeploymentGatesRuleInfraRootCause>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DeploymentGatesRuleRootCause::DeploymentGatesRuleInfraRootCause(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::DeploymentGatesRuleServiceRootCause>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DeploymentGatesRuleRootCause::DeploymentGatesRuleServiceRootCause(_v));
            }
        }

        return Ok(DeploymentGatesRuleRootCause::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
