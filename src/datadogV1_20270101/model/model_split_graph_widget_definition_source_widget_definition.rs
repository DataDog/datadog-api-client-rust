// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Definition of the widget to split across multiple graphs.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SplitGraphWidgetDefinitionSourceWidgetDefinition {
    BarChartWidgetDefinition(Box<crate::datadogV1_20270101::model::BarChartWidgetDefinition>),
    ChangeWidgetDefinition(Box<crate::datadogV1_20270101::model::ChangeWidgetDefinition>),
    DistributionWidgetDefinition(
        Box<crate::datadogV1_20270101::model::DistributionWidgetDefinition>,
    ),
    GeomapWidgetDefinition(Box<crate::datadogV1_20270101::model::GeomapWidgetDefinition>),
    HeatgridWidgetDefinition(Box<crate::datadogV1_20270101::model::HeatgridWidgetDefinition>),
    TableWidgetDefinition(Box<crate::datadogV1_20270101::model::TableWidgetDefinition>),
    QueryValueWidgetDefinition(Box<crate::datadogV1_20270101::model::QueryValueWidgetDefinition>),
    ScatterPlotWidgetDefinition(Box<crate::datadogV1_20270101::model::ScatterPlotWidgetDefinition>),
    SunburstWidgetDefinition(Box<crate::datadogV1_20270101::model::SunburstWidgetDefinition>),
    TimeseriesWidgetDefinition(Box<crate::datadogV1_20270101::model::TimeseriesWidgetDefinition>),
    ToplistWidgetDefinition(Box<crate::datadogV1_20270101::model::ToplistWidgetDefinition>),
    TreeMapWidgetDefinition(Box<crate::datadogV1_20270101::model::TreeMapWidgetDefinition>),
    WildcardWidgetDefinition(Box<crate::datadogV1_20270101::model::WildcardWidgetDefinition>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for SplitGraphWidgetDefinitionSourceWidgetDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::BarChartWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::BarChartWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::ChangeWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::DistributionWidgetDefinition(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::GeomapWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatgridWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::HeatgridWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TableWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::TableWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::QueryValueWidgetDefinition(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterPlotWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::ScatterPlotWidgetDefinition(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SunburstWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::SunburstWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::TimeseriesWidgetDefinition(
                        _v,
                    ),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::ToplistWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TreeMapWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::TreeMapWidgetDefinition(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::WildcardWidgetDefinition>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    SplitGraphWidgetDefinitionSourceWidgetDefinition::WildcardWidgetDefinition(_v),
                );
            }
        }

        return Ok(
            SplitGraphWidgetDefinitionSourceWidgetDefinition::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
