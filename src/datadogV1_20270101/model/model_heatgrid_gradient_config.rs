// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Continuous-gradient color configuration.
///
/// `source: 'preset'` means "use the default colors and stop configuration
/// of the named palette." `source: 'custom'` materializes the stops in the
/// tile-def directly.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HeatgridGradientConfig {
    HeatgridGradientConfigGradient(
        Box<crate::datadogV1_20270101::model::HeatgridGradientConfigGradient>,
    ),
    HeatgridGradientConfigGradient2(
        Box<crate::datadogV1_20270101::model::HeatgridGradientConfigGradient2>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for HeatgridGradientConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatgridGradientConfigGradient>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatgridGradientConfig::HeatgridGradientConfigGradient(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatgridGradientConfigGradient2>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatgridGradientConfig::HeatgridGradientConfigGradient2(_v));
            }
        }

        return Ok(HeatgridGradientConfig::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
